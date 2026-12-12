//! Verificações rápidas que não dependem de `auditor.toml`.
//!
//! O check-up usa somente relações já classificadas pela descoberta. Ele
//! produz achados de revisão, nunca conclusões de violação arquitetural: sem
//! contrato aprovado não há regra declarada que possa ser contrariada.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use crate::analysis::{AnalysisCoverage, is_source_file};
use crate::discovery::Inventory;
use crate::discovery::candidates::{ObservedDependency, ObservedResolution};
use crate::findings::{Finding, Severity, explanation_for};
use crate::report::{CheckupCheck, CheckupSection, CheckupStatus};
use crate::rules::stable_hash;

/// Identificador estável da verificação de ciclos no check-up.
///
/// É distinto de `dep.cycle`: aquele depende de contrato e tem severidade de
/// conformidade; este é apenas um sinal observado em arquivos.
pub const RULE_CHECKUP_CYCLE: &str = "checkup.cycle";

/// Identificador estável da verificação de blocos repetidos no check-up.
pub const RULE_CHECKUP_DUPLICATED_BLOCK: &str = "checkup.duplicated_block";

/// Identificador estável da verificação de concentração no check-up.
pub const RULE_CHECKUP_CONCENTRATION: &str = "checkup.concentration";

/// Identificador est?vel da verifica??o de importa??es locais n?o resolvidas.
///
/// Diferente de `dep.unresolved` (contrato), este sinal n?o decide viola??o:
/// ele destaca caminhos relativos literais que o analisador n?o conseguiu
/// associar a um arquivo do invent?rio.
pub const RULE_CHECKUP_UNRESOLVED_LOCAL_IMPORT: &str = "checkup.unresolved_local_import";

/// Máximo de arestas mostradas na evidência de um componente.
const CYCLE_EVIDENCE_LIMIT: usize = 8;

/// Linhas consecutivas mínimas para um bloco repetido.
const DUPLICATED_BLOCK_MIN_LINES: usize = 4;

/// Caracteres mínimos, após normalização, em cada linha do bloco.
const DUPLICATED_BLOCK_MIN_CHARS: usize = 12;

/// Localizações visíveis na evidência de um bloco repetido.
const DUPLICATED_BLOCK_EVIDENCE_LIMIT: usize = 3;

/// Origens ou destinos distintos mínimos para sinalizar concentração.
const CONCENTRATION_MIN_DEGREE: usize = 3;

/// Exemplos visíveis por lado na evidência de concentração.
const CONCENTRATION_EVIDENCE_LIMIT: usize = 5;

/// Aresta interna com origem e destino associáveis a arquivos do inventário.
struct GraphEdge<'a> {
    from: &'a str,
    to: &'a str,
    observation: &'a ObservedDependency,
}

/// Arestas internas com destino inequívoco, reutilizadas pelas verificações de grafo.
fn internal_edges(observations: &[ObservedDependency]) -> Vec<GraphEdge<'_>> {
    observations
        .iter()
        .filter(|observation| {
            observation.resolution == ObservedResolution::Resolved
                && observation.resolved_path.is_some()
        })
        .map(|observation| GraphEdge {
            from: observation.source.as_str(),
            to: observation
                .resolved_path
                .as_deref()
                .expect("filtered observation must have a resolved path"),
            observation,
        })
        .collect()
}

/// Resultado de uma verificação a partir da quantidade de achados e da cobertura.
fn status_for(findings: usize, coverage: &AnalysisCoverage) -> CheckupStatus {
    if coverage.code_files_analyzed == 0 {
        CheckupStatus::NotVerified
    } else if findings == 0 {
        CheckupStatus::NoFindings
    } else {
        CheckupStatus::NeedsReview
    }
}

/// Avalia somente ciclos, com os dados já produzidos pelo núcleo.
///
/// Esta função permanece disponível para testes determinísticos do grafo; o
/// pipeline usa [`evaluate_project`], que acrescenta as demais verificações.
pub fn evaluate(
    observations: &[ObservedDependency],
    coverage: &AnalysisCoverage,
) -> (Vec<Finding>, CheckupSection) {
    let internal = internal_edges(observations);
    let mut adjacency: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for edge in &internal {
        adjacency
            .entry(edge.from.to_owned())
            .or_default()
            .insert(edge.to.to_owned());
    }

    let components = cyclic_components(&adjacency);
    let findings: Vec<Finding> = components
        .iter()
        .filter(|component| component.len() > 1)
        .map(|component| cycle_finding(component, &internal))
        .collect();

    let detail = if coverage.code_files_analyzed == 0 {
        "Nenhum arquivo de código foi analisado; não há grafo para verificar ciclos.".to_owned()
    } else {
        format!(
            "{} ligação(ões) interna(s) resolvida(s) em {} arquivo(s) analisado(s); ligações dinâmicas e sem analisador não entram nesta verificação.",
            internal.len(),
            coverage.code_files_analyzed
        )
    };

    let section = CheckupSection {
        checks: vec![CheckupCheck {
            id: RULE_CHECKUP_CYCLE.to_owned(),
            label: "Ciclos entre arquivos".to_owned(),
            status: status_for(findings.len(), coverage),
            detail,
            finding_count: findings.len(),
        }],
        limitations: vec![
            "Ciclos do check-up usam somente importações estáticas resolvidas para arquivos incluídos; carregamento dinâmico e código gerado podem não aparecer."
                .to_owned(),
        ],
        observations: Vec::new(),
    };

    (findings, section)
}

/// Avalia todas as verificações do check-up a partir do projeto descoberto.
/// Avalia todas as verificações do check-up a partir do projeto descoberto.
pub fn evaluate_project(
    root: &Path,
    inventory: &Inventory,
    observations: &[ObservedDependency],
    coverage: &AnalysisCoverage,
) -> (Vec<Finding>, CheckupSection) {
    let (mut findings, cycle) = evaluate(observations, coverage);
    let mut checks = cycle.checks;
    let mut limitations = cycle.limitations;

    let (duplicated, duplicated_check, duplicated_limits) =
        duplicated_block_check(root, inventory, coverage);
    findings.extend(duplicated);
    checks.push(duplicated_check);
    limitations.extend(duplicated_limits);

    let (concentrated, concentration_check) = concentration_check(observations, coverage);
    findings.extend(concentrated);
    checks.push(concentration_check);

    let (unresolved_local, unresolved_check) =
        unresolved_local_import_check(observations, coverage);
    findings.extend(unresolved_local);
    checks.push(unresolved_check);

    limitations.extend(maintenance_limitations(root));
    limitations.sort();
    limitations.dedup();

    (
        findings,
        CheckupSection {
            checks,
            limitations,
            observations: Vec::new(),
        },
    )
}
/// Monta um achado de revisão para um componente com mais de um arquivo.
fn cycle_finding(component: &[String], internal: &[GraphEdge<'_>]) -> Finding {
    let members: BTreeSet<&str> = component.iter().map(String::as_str).collect();
    let mut edges: Vec<&GraphEdge<'_>> = internal
        .iter()
        .filter(|edge| members.contains(edge.from) && members.contains(edge.to))
        .collect();
    edges.sort_by(|left, right| {
        (
            left.from,
            left.to,
            left.observation.line.unwrap_or(0),
            left.observation.evidence.as_deref().unwrap_or(""),
        )
            .cmp(&(
                right.from,
                right.to,
                right.observation.line.unwrap_or(0),
                right.observation.evidence.as_deref().unwrap_or(""),
            ))
    });
    edges.dedup_by(|left, right| {
        left.from == right.from
            && left.to == right.to
            && left.observation.line == right.observation.line
    });

    let first = edges.first().copied();
    let names = component.join(", ");
    Finding {
        id: format!("{}:{}", RULE_CHECKUP_CYCLE, component.join("->")),
        rule_id: RULE_CHECKUP_CYCLE.to_owned(),
        severity: Severity::NeedsReview,
        title: format!("Ciclo entre arquivos observados: {names}"),
        message: format!(
            "As ligações observadas entre arquivos formam um caminho que volta ao ponto de partida: {names}."
        ),
        path: first
            .map(|edge| edge.from.to_owned())
            .unwrap_or_else(|| component[0].clone()),
        line_start: first.and_then(|edge| edge.observation.line),
        line_end: first.and_then(|edge| edge.observation.line),
        evidence: Some(cycle_evidence(&edges)),
        expected:
            "Sem contrato, o check-up não decide se o ciclo é permitido; ele mostra o que foi observado."
                .to_owned(),
        suggestion: "Revise as ligações indicadas. Se o ciclo for indesejado, ajuste o código; se for intencional, registre a decisão antes de mudar."
            .to_owned(),
        confidence: None,
        explanation: Some(explanation_for(RULE_CHECKUP_CYCLE, Severity::NeedsReview)),
    }
}

/// Evidência limitada, ordenada e rastreável das arestas internas.
fn cycle_evidence(edges: &[&GraphEdge<'_>]) -> String {
    let shown = edges.len().min(CYCLE_EVIDENCE_LIMIT);
    let mut parts: Vec<String> = edges[..shown]
        .iter()
        .map(|edge| {
            let origin = match edge.observation.line {
                Some(line) => format!("{}:{}", edge.observation.source, line),
                None => edge.observation.source.clone(),
            };
            match edge.observation.evidence.as_deref() {
                Some(evidence) if !evidence.is_empty() => {
                    format!("{origin} -> {} [{evidence}]", edge.to)
                }
                _ => format!("{origin} -> {}", edge.to),
            }
        })
        .collect();
    if edges.len() > shown {
        parts.push(format!(
            "+{} ligação(ões) adicional(is) no ciclo",
            edges.len() - shown
        ));
    }
    parts.join("; ")
}

/// Componentes fortemente conectados, com ordem determinística.
fn cyclic_components(adjacency: &BTreeMap<String, BTreeSet<String>>) -> Vec<Vec<String>> {
    let mut nodes: BTreeSet<String> = adjacency.keys().cloned().collect();
    for targets in adjacency.values() {
        nodes.extend(targets.iter().cloned());
    }

    let mut indices: BTreeMap<String, usize> = BTreeMap::new();
    let mut lowlinks: BTreeMap<String, usize> = BTreeMap::new();
    let mut stack: Vec<String> = Vec::new();
    let mut on_stack: BTreeSet<String> = BTreeSet::new();
    let mut components: Vec<Vec<String>> = Vec::new();
    let mut next_index = 0_usize;

    for root in nodes {
        if indices.contains_key(&root) {
            continue;
        }
        discover(
            &root,
            &mut next_index,
            &mut indices,
            &mut lowlinks,
            &mut stack,
            &mut on_stack,
        );
        let mut frames = vec![(root.clone(), neighbors(&root, adjacency), 0_usize)];

        while let Some(frame) = frames.last_mut() {
            let current = frame.0.clone();
            if frame.2 < frame.1.len() {
                let target = frame.1[frame.2].clone();
                frame.2 += 1;
                if !indices.contains_key(&target) {
                    discover(
                        &target,
                        &mut next_index,
                        &mut indices,
                        &mut lowlinks,
                        &mut stack,
                        &mut on_stack,
                    );
                    frames.push((target.clone(), neighbors(&target, adjacency), 0));
                } else if on_stack.contains(&target) {
                    let target_index = indices[&target];
                    let current_low = lowlinks
                        .get_mut(&current)
                        .expect("visited node must have a lowlink");
                    if target_index < *current_low {
                        *current_low = target_index;
                    }
                }
                continue;
            }

            let (finished, _, _) = frames.pop().expect("frame must exist");
            if lowlinks[&finished] == indices[&finished] {
                let mut component = Vec::new();
                loop {
                    let member = stack.pop().expect("stack must contain the component root");
                    on_stack.remove(&member);
                    let is_root = member == finished;
                    component.push(member);
                    if is_root {
                        break;
                    }
                }
                component.sort();
                components.push(component);
            }

            if let Some(parent_frame) = frames.last_mut() {
                let parent = parent_frame.0.clone();
                let child_low = lowlinks[&finished];
                let parent_low = lowlinks
                    .get_mut(&parent)
                    .expect("parent must have a lowlink");
                if child_low < *parent_low {
                    *parent_low = child_low;
                }
            }
        }
    }

    components.sort();
    components
}

/// Registra a entrada de um arquivo na busca de Tarjan.
fn discover(
    node: &str,
    next_index: &mut usize,
    indices: &mut BTreeMap<String, usize>,
    lowlinks: &mut BTreeMap<String, usize>,
    stack: &mut Vec<String>,
    on_stack: &mut BTreeSet<String>,
) {
    indices.insert(node.to_owned(), *next_index);
    lowlinks.insert(node.to_owned(), *next_index);
    *next_index += 1;
    stack.push(node.to_owned());
    on_stack.insert(node.to_owned());
}

/// Destinos ordenados de um arquivo; arquivos sem saída têm vizinhos vazios.
fn neighbors(node: &str, adjacency: &BTreeMap<String, BTreeSet<String>>) -> Vec<String> {
    adjacency
        .get(node)
        .map(|targets| targets.iter().cloned().collect())
        .unwrap_or_default()
}

/// Localização de uma janela de linhas normalizadas candidate a duplicação.
#[derive(Debug, Clone, PartialEq, Eq)]
struct BlockLocation {
    path: String,
    start: usize,
    end: usize,
}

/// Normaliza uma linha de forma conservadora para comparar blocos repetidos.
///
/// Linhas curtas, comentários, importações e pontuação isolada ficam de fora:
/// eles são fontes frequentes de repetição sem significado arquitetural.
fn normalized_source_line(line: &str) -> Option<String> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if [
        "//", "/*", "*/", "*", "#", "--", "\"\"\"", "import ", "from ", "use ", "export ",
        "require(",
    ]
    .iter()
    .any(|marker| lower.starts_with(marker))
    {
        return None;
    }

    let normalized = trimmed.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.chars().count() < DUPLICATED_BLOCK_MIN_CHARS {
        return None;
    }
    let punctuation_only = normalized
        .chars()
        .all(|character| "{}()[];,.:<>=".contains(character));
    if punctuation_only {
        return None;
    }
    Some(normalized)
}

/// Junta janelas sobrepostas do mesmo arquivo em uma única localização.
fn merge_block_locations(mut locations: Vec<BlockLocation>) -> Vec<BlockLocation> {
    locations.sort_by(|left, right| {
        (left.path.as_str(), left.start, left.end).cmp(&(
            right.path.as_str(),
            right.start,
            right.end,
        ))
    });
    let mut merged: Vec<BlockLocation> = Vec::new();
    for location in locations {
        if let Some(last) = merged.last_mut()
            && last.path == location.path
            && location.start <= last.end.saturating_add(1)
        {
            last.end = last.end.max(location.end);
            continue;
        }
        merged.push(location);
    }
    merged
}

/// Evidência curta e rastreável do bloco repetido, sem copiar o código do projeto.
fn duplicated_block_evidence(hash: u64, locations: &[BlockLocation]) -> String {
    let shown = locations.len().min(DUPLICATED_BLOCK_EVIDENCE_LIMIT);
    let mut parts: Vec<String> = locations[..shown]
        .iter()
        .map(|location| {
            if location.start == location.end {
                format!("{}:{}", location.path, location.start)
            } else {
                format!("{}:{}-{}", location.path, location.start, location.end)
            }
        })
        .collect();
    if locations.len() > shown {
        parts.push(format!(
            "+{} localização(ões) adicional(is)",
            locations.len() - shown
        ));
    }
    format!("bloco normalizado {:016x} em {}", hash, parts.join(", "))
}

/// Verifica blocos consecutivos repetidos entre arquivos de código incluídos.
fn duplicated_block_check(
    root: &Path,
    inventory: &Inventory,
    coverage: &AnalysisCoverage,
) -> (Vec<Finding>, CheckupCheck, Vec<String>) {
    let mut limitations = Vec::new();
    let no_verification = || CheckupCheck {
        id: RULE_CHECKUP_DUPLICATED_BLOCK.to_owned(),
        label: "Blocos repetidos".to_owned(),
        status: CheckupStatus::NotVerified,
        detail: "Nenhum arquivo de código foi lido; não há blocos para comparar.".to_owned(),
        finding_count: 0,
    };
    if coverage.code_files_analyzed == 0 {
        return (Vec::new(), no_verification(), limitations);
    }

    let mut windows: BTreeMap<u64, Vec<BlockLocation>> = BTreeMap::new();
    let mut files_read = 0_usize;
    for file in &inventory.files {
        if !is_source_file(file.extension.as_deref()) {
            continue;
        }
        let path = root.join(&file.path);
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(_) => {
                limitations.push(format!(
                    "Não foi possível ler {} para procurar blocos repetidos.",
                    file.path
                ));
                continue;
            }
        };
        files_read += 1;
        let lines: Vec<Option<String>> = text.lines().map(normalized_source_line).collect();
        for start in 0..lines
            .len()
            .saturating_add(1)
            .saturating_sub(DUPLICATED_BLOCK_MIN_LINES)
        {
            let window = &lines[start..start + DUPLICATED_BLOCK_MIN_LINES];
            if window.iter().any(Option::is_none) {
                continue;
            }
            let normalized = window
                .iter()
                .map(|line| line.as_deref().expect("filtered window has all lines"))
                .collect::<Vec<_>>()
                .join("\n");
            windows
                .entry(stable_hash(&normalized))
                .or_default()
                .push(BlockLocation {
                    path: file.path.clone(),
                    start: start + 1,
                    end: start + DUPLICATED_BLOCK_MIN_LINES,
                });
        }
    }

    let mut findings = Vec::new();
    for (hash, raw_locations) in windows {
        let locations = merge_block_locations(raw_locations);
        let distinct_files = locations
            .iter()
            .map(|location| location.path.as_str())
            .collect::<BTreeSet<_>>()
            .len();
        if distinct_files < 2 {
            continue;
        }
        let first = &locations[0];
        let file_count = distinct_files;
        findings.push(Finding {
            id: format!("{}:{hash:016x}", RULE_CHECKUP_DUPLICATED_BLOCK),
            rule_id: RULE_CHECKUP_DUPLICATED_BLOCK.to_owned(),
            severity: Severity::NeedsReview,
            title: "Bloco de código repetido em mais de um arquivo".to_owned(),
            message: format!(
                "Um bloco com {DUPLICATED_BLOCK_MIN_LINES} ou mais linhas semelhantes após normalização aparece em {file_count} arquivos incluídos."
            ),
            path: first.path.clone(),
            line_start: Some(first.start),
            line_end: Some(first.end),
            evidence: Some(duplicated_block_evidence(hash, &locations)),
            expected: "Repetição de código deve ser revisada antes de ser aceita como intencional."
                .to_owned(),
            suggestion: "Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada."
                .to_owned(),
            confidence: None,
            explanation: Some(explanation_for(
                RULE_CHECKUP_DUPLICATED_BLOCK,
                Severity::NeedsReview,
            )),
        });
    }

    let detail = format!(
        "{} bloco(s) repetido(s) em {} arquivo(s) lido(s); cada bloco tem {}+ linhas com {}+ caracteres por linha após normalização.",
        findings.len(),
        files_read,
        DUPLICATED_BLOCK_MIN_LINES,
        DUPLICATED_BLOCK_MIN_CHARS
    );
    limitations.push(
        "Blocos repetidos comparam texto normalizado: espaços, comentários, importações e linhas curtas ficam de fora; renomeações e semântica não são detectadas."
            .to_owned(),
    );
    let finding_count = findings.len();
    (
        findings,
        CheckupCheck {
            id: RULE_CHECKUP_DUPLICATED_BLOCK.to_owned(),
            label: "Blocos repetidos".to_owned(),
            status: status_for(finding_count, coverage),
            detail,
            finding_count,
        },
        limitations,
    )
}

/// Rótulo curto de uma ponta da aresta, com linha quando disponível.
fn graph_location_label(path: &str, line: Option<usize>) -> String {
    match line {
        Some(line) => format!("{path}:{line}"),
        None => path.to_owned(),
    }
}

/// Lista limitada de pontas de um grafo, em ordem estável.
fn graph_examples(edges: &[&GraphEdge<'_>], use_target: bool) -> String {
    let mut labels: Vec<String> = edges
        .iter()
        .map(|edge| {
            if use_target {
                graph_location_label(edge.to, edge.observation.line)
            } else {
                graph_location_label(edge.from, edge.observation.line)
            }
        })
        .collect();
    labels.sort();
    labels.dedup();
    let shown = labels.len().min(CONCENTRATION_EVIDENCE_LIMIT);
    let mut parts = labels[..shown].to_vec();
    if labels.len() > shown {
        parts.push(format!("+{} exemplo(s)", labels.len() - shown));
    }
    parts.join(", ")
}

/// Verifica arquivos com muitas origens ou destinos distintos no grafo resolvido.
fn concentration_check(
    observations: &[ObservedDependency],
    coverage: &AnalysisCoverage,
) -> (Vec<Finding>, CheckupCheck) {
    let internal = internal_edges(observations);
    let mut outgoing: BTreeMap<&str, Vec<&GraphEdge<'_>>> = BTreeMap::new();
    let mut incoming: BTreeMap<&str, Vec<&GraphEdge<'_>>> = BTreeMap::new();
    for edge in &internal {
        outgoing.entry(edge.from).or_default().push(edge);
        incoming.entry(edge.to).or_default().push(edge);
    }

    let mut nodes: BTreeSet<&str> = BTreeSet::new();
    for (node, edges) in &outgoing {
        let distinct = edges
            .iter()
            .map(|edge| edge.to)
            .collect::<BTreeSet<_>>()
            .len();
        if distinct >= CONCENTRATION_MIN_DEGREE {
            nodes.insert(node);
        }
    }
    for (node, edges) in &incoming {
        let distinct = edges
            .iter()
            .map(|edge| edge.from)
            .collect::<BTreeSet<_>>()
            .len();
        if distinct >= CONCENTRATION_MIN_DEGREE {
            nodes.insert(node);
        }
    }

    let mut findings = Vec::new();
    for node in nodes {
        let outgoing_edges = outgoing.get(node).cloned().unwrap_or_default();
        let incoming_edges = incoming.get(node).cloned().unwrap_or_default();
        let targets = outgoing_edges
            .iter()
            .map(|edge| edge.to)
            .collect::<BTreeSet<_>>()
            .len();
        let sources = incoming_edges
            .iter()
            .map(|edge| edge.from)
            .collect::<BTreeSet<_>>()
            .len();
        let mut evidence_parts = Vec::new();
        if sources > 0 {
            evidence_parts.push(format!(
                "recebe de {} ({sources} origem/ns)",
                graph_examples(&incoming_edges, false)
            ));
        }
        if targets > 0 {
            evidence_parts.push(format!(
                "aponta para {} ({targets} destino/s)",
                graph_examples(&outgoing_edges, true)
            ));
        }
        let first_edge = incoming_edges
            .first()
            .or_else(|| outgoing_edges.first())
            .copied();
        findings.push(Finding {
            id: format!("{}:{node}", RULE_CHECKUP_CONCENTRATION),
            rule_id: RULE_CHECKUP_CONCENTRATION.to_owned(),
            severity: Severity::NeedsReview,
            title: "Arquivo com muitas ligações observadas".to_owned(),
            message: format!(
                "O arquivo {node} aparece como destino de {sources} origem(ns) e origem de {targets} destino(s) distinto(s)."
            ),
            path: node.to_owned(),
            line_start: first_edge.and_then(|edge| edge.observation.line),
            line_end: first_edge.and_then(|edge| edge.observation.line),
            evidence: Some(evidence_parts.join("; ")),
            expected: "Concentração deve ser revisada no contexto do projeto, sem presunção de acoplamento indevido."
                .to_owned(),
            suggestion: "Confira se o arquivo é um ponto de integração legítimo antes de mudar a estrutura."
                .to_owned(),
            confidence: None,
            explanation: Some(explanation_for(
                RULE_CHECKUP_CONCENTRATION,
                Severity::NeedsReview,
            )),
        });
    }

    let detail = if coverage.code_files_analyzed == 0 {
        "Nenhum arquivo de código foi analisado; não há grafo para medir concentração.".to_owned()
    } else {
        format!(
            "{} arquivo(s) com {}+ origens ou destinos distintos entre {} ligação(ões) interna(s) resolvida(s); funções não são medidas.",
            findings.len(),
            CONCENTRATION_MIN_DEGREE,
            internal.len()
        )
    };
    let finding_count = findings.len();
    (
        findings,
        CheckupCheck {
            id: RULE_CHECKUP_CONCENTRATION.to_owned(),
            label: "Concentração de ligações".to_owned(),
            status: status_for(finding_count, coverage),
            detail,
            finding_count,
        },
    )
}

/// Lacunas de manutenção observadas apenas por nomes reconhecidos na raiz.
///
/// Nada aqui executa testes, lint ou formatação: a ausência de um nome
/// conhecido é uma limitação da varredura, nunca uma violação do projeto.
/// Verifica importações locais relativas que não foram resolvidas no inventário.
///
/// Sinal conservador: apenas alvos literais começando com `./` ou `../`.
/// Não conclui erro de arquitetura; aponta revisão quando o arquivo alvo
/// esperado não foi encontrado (ou o caminho saiu da raiz).
fn unresolved_local_import_check(
    observations: &[ObservedDependency],
    coverage: &AnalysisCoverage,
) -> (Vec<Finding>, CheckupCheck) {
    let mut items: Vec<&ObservedDependency> = observations
        .iter()
        .filter(|observation| {
            observation.resolution == ObservedResolution::Unresolved
                && is_local_relative_target(&observation.target)
        })
        .collect();
    items.sort_by(|left, right| {
        (
            left.source.as_str(),
            left.line.unwrap_or(0),
            left.target.as_str(),
            left.evidence.as_deref().unwrap_or(""),
        )
            .cmp(&(
                right.source.as_str(),
                right.line.unwrap_or(0),
                right.target.as_str(),
                right.evidence.as_deref().unwrap_or(""),
            ))
    });

    let mut seen: BTreeSet<(String, usize, String)> = BTreeSet::new();
    let mut findings = Vec::new();
    for observation in items {
        let key = (
            observation.source.clone(),
            observation.line.unwrap_or(0),
            observation.target.clone(),
        );
        if !seen.insert(key) {
            continue;
        }
        findings.push(unresolved_local_import_finding(observation));
    }

    let detail = if coverage.code_files_analyzed == 0 {
        "Nenhum arquivo de código foi analisado; não há importações para verificar.".to_owned()
    } else {
        format!(
            "{} importação(ões) local(is) relativa(s) não resolvida(s) em {} arquivo(s) analisado(s); imports não relativos e resoluções dinâmicas ficam fora desta verificação.",
            findings.len(),
            coverage.code_files_analyzed
        )
    };

    let check = CheckupCheck {
        id: RULE_CHECKUP_UNRESOLVED_LOCAL_IMPORT.to_owned(),
        label: "Importações locais não resolvidas".to_owned(),
        status: status_for(findings.len(), coverage),
        detail,
        finding_count: findings.len(),
    };
    (findings, check)
}

fn is_local_relative_target(target: &str) -> bool {
    target.starts_with("./") || target.starts_with("../") || target == "." || target == ".."
}

fn unresolved_local_import_finding(observation: &ObservedDependency) -> Finding {
    let line = observation.line;
    let evidence = match observation.evidence.as_deref() {
        Some(value) if !value.is_empty() => Some(value.to_owned()),
        _ => Some(format!("import local: {}", observation.target)),
    };
    let id = format!(
        "{}:{}:{}:{}",
        RULE_CHECKUP_UNRESOLVED_LOCAL_IMPORT,
        observation.source,
        line.unwrap_or(0),
        stable_hash(&format!("{}|{}", observation.target, observation.detail))
    );
    Finding {
        id,
        rule_id: RULE_CHECKUP_UNRESOLVED_LOCAL_IMPORT.to_owned(),
        severity: Severity::NeedsReview,
        title: format!("Importação local não resolvida em {}", observation.source),
        message: format!(
            "A importação relativa `{}` não foi associada a um arquivo do inventário: {}.",
            observation.target, observation.detail
        ),
        path: observation.source.clone(),
        line_start: line,
        line_end: line,
        evidence,
        expected: "Imports locais relativos devem apontar para arquivos existentes ou ser explicitamente justificados; quando não resolvem, é preciso revisar.".to_owned(),
        suggestion: "Confirme se o arquivo alvo existe e se o caminho/ extensão estão corretos. Se o caso depende de alias, gerado ou runtime, registre a limitação em vez de tratar como erro de arquitetura.".to_owned(),
        confidence: None,
        explanation: Some(explanation_for(
            RULE_CHECKUP_UNRESOLVED_LOCAL_IMPORT,
            Severity::NeedsReview,
        )),
    }
}

fn maintenance_limitations(root: &Path) -> Vec<String> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(_) => {
            return vec![
            "Não foi possível listar a raiz para verificar indícios de testes, lint e formatação."
                .to_owned(),
        ];
        }
    };

    let mut directories = BTreeSet::new();
    let mut files = BTreeSet::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false) {
            directories.insert(name);
        } else {
            files.insert(name);
        }
    }

    let mut limitations = Vec::new();
    let has_tests = directories
        .iter()
        .any(|name| ["tests", "test", "__tests__"].contains(&name.as_str()));
    if !has_tests {
        limitations.push(
            "Não foram encontrados diretórios `tests`, `test` ou `__tests__` na raiz; isso não prova ausência de testes."
                .to_owned(),
        );
    }

    let has_lint = files.iter().any(|name| {
        [
            "clippy.toml",
            ".clippy.toml",
            "eslint.config.",
            ".eslintrc",
            "biome.json",
            "ruff.toml",
            ".ruff.toml",
        ]
        .iter()
        .any(|candidate| name.as_str() == *candidate || name.starts_with(candidate))
    });
    if !has_lint {
        limitations.push(
            "Não foram encontrados arquivos de lint reconhecidos na raiz (`clippy.toml`, `eslint.config.*`, `.eslintrc*`, `biome.json`, `ruff.toml`); isso não prova ausência de lint."
                .to_owned(),
        );
    }

    let has_format = files.iter().any(|name| {
        [
            "rustfmt.toml",
            ".rustfmt.toml",
            ".editorconfig",
            ".prettierrc",
            "prettier.config.",
            "biome.json",
        ]
        .iter()
        .any(|candidate| name.as_str() == *candidate || name.starts_with(candidate))
    });
    if !has_format {
        limitations.push(
            "Não foram encontrados arquivos de formatação reconhecidos na raiz (`rustfmt.toml`, `.editorconfig`, `.prettierrc*`, `biome.json`); isso não prova ausência de formatação automática."
                .to_owned(),
        );
    }
    limitations
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::UnsupportedCodeExtension;

    fn coverage(analyzed: usize) -> AnalysisCoverage {
        AnalysisCoverage {
            code_files_included: analyzed,
            code_files_analyzed: analyzed,
            code_files_not_analyzed: 0,
            unsupported_code_extensions: Vec::<UnsupportedCodeExtension>::new(),
            partial: false,
        }
    }

    fn relation(source: &str, target: &str, line: usize) -> ObservedDependency {
        ObservedDependency {
            source: source.to_owned(),
            target: format!("./{target}"),
            resolution: ObservedResolution::Resolved,
            resolved_path: Some(target.to_owned()),
            detail: format!("resolvido para {target}"),
            line: Some(line),
            evidence: Some(format!("import {{ x }} from \"./{target}\";")),
        }
    }

    #[test]
    fn positive_fixture_creates_one_review_finding_with_traceable_edges() {
        let observations = vec![
            relation("src/a.ts", "src/b.ts", 1),
            relation("src/b.ts", "src/a.ts", 1),
        ];
        let (findings, section) = evaluate(&observations, &coverage(2));

        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].id, "checkup.cycle:src/a.ts->src/b.ts");
        assert_eq!(findings[0].rule_id, RULE_CHECKUP_CYCLE);
        assert_eq!(findings[0].severity, Severity::NeedsReview);
        assert_eq!(findings[0].path, "src/a.ts");
        let evidence = findings[0]
            .evidence
            .as_deref()
            .expect("evidence must exist");
        assert!(evidence.contains("src/a.ts:1 -> src/b.ts"));
        assert!(evidence.contains("src/b.ts:1 -> src/a.ts"));
        assert_eq!(section.checks[0].status, CheckupStatus::NeedsReview);
        assert_eq!(section.checks[0].finding_count, 1);
    }

    #[test]
    fn negative_fixture_has_no_finding_and_says_it_was_verified() {
        let observations = vec![relation("src/a.ts", "src/b.ts", 1)];
        let (findings, section) = evaluate(&observations, &coverage(2));

        assert!(findings.is_empty());
        assert_eq!(section.checks[0].status, CheckupStatus::NoFindings);
        assert_eq!(section.checks[0].finding_count, 0);
    }

    #[test]
    fn unresolved_and_ambiguous_targets_never_become_cycle_edges() {
        let mut unresolved = relation("src/a.ts", "src/b.ts", 1);
        unresolved.resolution = ObservedResolution::Unresolved;
        unresolved.resolved_path = None;
        let mut ambiguous = relation("src/b.ts", "src/a.ts", 1);
        ambiguous.resolution = ObservedResolution::Ambiguous;
        ambiguous.resolved_path = None;

        let (findings, section) = evaluate(&[unresolved, ambiguous], &coverage(2));
        assert!(findings.is_empty());
        assert_eq!(section.checks[0].status, CheckupStatus::NoFindings);
    }

    #[test]
    fn empty_coverage_is_reported_as_not_verified() {
        let (findings, section) = evaluate(&[], &coverage(0));
        assert!(findings.is_empty());
        assert_eq!(section.checks[0].status, CheckupStatus::NotVerified);
    }

    #[test]
    fn evidence_is_bounded_for_dense_components() {
        let observations: Vec<_> = (0..10)
            .flat_map(|index| {
                [
                    relation(&format!("src/a{index}.ts"), "src/hub.ts", 1),
                    relation("src/hub.ts", &format!("src/a{index}.ts"), 1),
                ]
            })
            .collect();
        let (findings, _) = evaluate(&observations, &coverage(11));

        assert_eq!(findings.len(), 1);
        let evidence = findings[0]
            .evidence
            .as_deref()
            .expect("evidence must exist");
        assert!(evidence.contains("+12 ligação(ões) adicional(is) no ciclo"));
    }

    /// Raiz de uma fixture usada pelas verificações adicionais do check-up.
    fn project_fixture(name: &str) -> std::path::PathBuf {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/projects")
            .join(name)
    }

    /// Inventário mínimo com os arquivos TypeScript informados.
    fn inventory(root: &std::path::Path, paths: &[&str]) -> Inventory {
        Inventory {
            root: root.to_path_buf(),
            files: paths
                .iter()
                .map(|path| crate::discovery::DiscoveredFile {
                    path: (*path).to_owned(),
                    extension: Some("ts".to_owned()),
                    size: 0,
                })
                .collect(),
            skipped: Vec::new(),
        }
    }

    #[test]
    fn duplicated_block_positive_fixture_has_one_traceable_review() {
        let root = project_fixture("checkup_duplicated_block");
        let inventory = inventory(&root, &["src/a.ts", "src/b.ts"]);
        let (findings, section) = evaluate_project(&root, &inventory, &[], &coverage(2));

        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule_id, RULE_CHECKUP_DUPLICATED_BLOCK);
        assert_eq!(findings[0].severity, Severity::NeedsReview);
        assert_eq!(findings[0].path, "src/a.ts");
        assert_eq!(findings[0].line_start, Some(2));
        assert_eq!(findings[0].line_end, Some(5));
        let evidence = findings[0]
            .evidence
            .as_deref()
            .expect("evidence must exist");
        assert!(evidence.contains("src/a.ts:2-5"));
        assert!(evidence.contains("src/b.ts:2-5"));
        assert!(findings[0].explanation.is_some());

        let duplicated = section
            .checks
            .iter()
            .find(|check| check.id == RULE_CHECKUP_DUPLICATED_BLOCK)
            .expect("duplicated check must exist");
        assert_eq!(duplicated.status, CheckupStatus::NeedsReview);
        assert_eq!(duplicated.finding_count, 1);
    }

    #[test]
    fn duplicated_block_negative_fixture_says_it_was_verified() {
        let root = project_fixture("checkup_duplicated_block_no");
        let inventory = inventory(&root, &["src/a.ts", "src/b.ts"]);
        let (findings, section) = evaluate_project(&root, &inventory, &[], &coverage(2));

        assert!(findings.is_empty());
        let duplicated = section
            .checks
            .iter()
            .find(|check| check.id == RULE_CHECKUP_DUPLICATED_BLOCK)
            .expect("duplicated check must exist");
        assert_eq!(duplicated.status, CheckupStatus::NoFindings);
        assert_eq!(duplicated.finding_count, 0);
    }

    #[test]
    fn concentration_positive_fixture_has_one_bounded_review() {
        let root = project_fixture("checkup_concentration");
        let inventory = inventory(&root, &["src/hub.ts", "src/a.ts", "src/b.ts", "src/c.ts"]);
        let observations = vec![
            relation("src/a.ts", "src/hub.ts", 1),
            relation("src/b.ts", "src/hub.ts", 1),
            relation("src/c.ts", "src/hub.ts", 1),
        ];
        let (findings, section) = evaluate_project(&root, &inventory, &observations, &coverage(4));

        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule_id, RULE_CHECKUP_CONCENTRATION);
        assert_eq!(findings[0].severity, Severity::NeedsReview);
        assert_eq!(findings[0].path, "src/hub.ts");
        let evidence = findings[0]
            .evidence
            .as_deref()
            .expect("evidence must exist");
        assert!(evidence.contains("src/a.ts:1"));
        assert!(evidence.contains("src/b.ts:1"));
        assert!(evidence.contains("src/c.ts:1"));
        assert!(findings[0].explanation.is_some());

        let concentrated = section
            .checks
            .iter()
            .find(|check| check.id == RULE_CHECKUP_CONCENTRATION)
            .expect("concentration check must exist");
        assert_eq!(concentrated.status, CheckupStatus::NeedsReview);
        assert_eq!(concentrated.finding_count, 1);
    }

    #[test]
    fn concentration_negative_fixture_has_no_finding_below_the_limit() {
        let root = project_fixture("checkup_concentration_no");
        let inventory = inventory(&root, &["src/hub.ts", "src/a.ts", "src/b.ts"]);
        let observations = vec![
            relation("src/a.ts", "src/hub.ts", 1),
            relation("src/b.ts", "src/hub.ts", 1),
        ];
        let (findings, section) = evaluate_project(&root, &inventory, &observations, &coverage(3));

        assert!(findings.is_empty());
        let concentrated = section
            .checks
            .iter()
            .find(|check| check.id == RULE_CHECKUP_CONCENTRATION)
            .expect("concentration check must exist");
        assert_eq!(concentrated.status, CheckupStatus::NoFindings);
        assert_eq!(concentrated.finding_count, 0);
    }

    #[test]
    fn unresolved_local_import_positive_fixture_reports_one_review() {
        let root = project_fixture("checkup_unresolved_local_import");
        let inventory = inventory(&root, &["src/a.ts"]);
        let observations = vec![ObservedDependency {
            source: "src/a.ts".to_owned(),
            target: "./missing".to_owned(),
            resolution: ObservedResolution::Unresolved,
            resolved_path: None,
            detail: "caminho relativo não resolvido no inventário".to_owned(),
            line: Some(1),
            evidence: Some("import { missing } from './missing';".to_owned()),
        }];
        let (findings, section) = evaluate_project(&root, &inventory, &observations, &coverage(1));

        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule_id, RULE_CHECKUP_UNRESOLVED_LOCAL_IMPORT);
        assert_eq!(findings[0].severity, Severity::NeedsReview);
        assert_eq!(findings[0].path, "src/a.ts");
        assert_eq!(findings[0].line_start, Some(1));
        assert!(
            findings[0]
                .evidence
                .as_deref()
                .unwrap_or("")
                .contains("./missing")
        );
        let check = section
            .checks
            .iter()
            .find(|c| c.id == RULE_CHECKUP_UNRESOLVED_LOCAL_IMPORT)
            .expect("check");
        assert_eq!(check.status, CheckupStatus::NeedsReview);
        assert_eq!(check.finding_count, 1);
    }

    #[test]
    fn unresolved_local_import_negative_fixture_is_verified_clean() {
        let root = project_fixture("checkup_unresolved_local_import_no");
        let inventory = inventory(&root, &["src/a.ts", "src/b.ts"]);
        let observations = vec![relation("src/a.ts", "src/b.ts", 1)];
        let (findings, section) = evaluate_project(&root, &inventory, &observations, &coverage(2));

        assert!(findings.is_empty());
        let check = section
            .checks
            .iter()
            .find(|c| c.id == RULE_CHECKUP_UNRESOLVED_LOCAL_IMPORT)
            .expect("check");
        assert_eq!(check.status, CheckupStatus::NoFindings);
        assert_eq!(check.finding_count, 0);
    }

    #[test]
    fn unresolved_non_relative_target_is_not_reported_as_local_import() {
        let root = project_fixture("checkup_unresolved_local_import_no");
        let inventory = inventory(&root, &["src/a.ts", "src/b.ts"]);
        let observations = vec![ObservedDependency {
            source: "src/a.ts".to_owned(),
            target: "axios".to_owned(),
            resolution: ObservedResolution::Unresolved,
            resolved_path: None,
            detail: "pacote não resolvido".to_owned(),
            line: Some(1),
            evidence: Some("import axios from 'axios';".to_owned()),
        }];
        let (findings, section) = evaluate_project(&root, &inventory, &observations, &coverage(2));

        assert!(
            findings.is_empty(),
            "non-relative unresolved must not trigger checkup.unresolved_local_import"
        );
        let check = section
            .checks
            .iter()
            .find(|c| c.id == RULE_CHECKUP_UNRESOLVED_LOCAL_IMPORT)
            .expect("check");
        assert_eq!(check.status, CheckupStatus::NoFindings);
    }

    #[test]
    fn maintenance_gaps_are_limitations_and_never_findings() {
        let root = project_fixture("checkup_cycle");
        let inventory = inventory(&root, &["src/a.ts", "src/b.ts"]);
        let observations = vec![
            relation("src/a.ts", "src/b.ts", 1),
            relation("src/b.ts", "src/a.ts", 1),
        ];
        let (findings, section) = evaluate_project(&root, &inventory, &observations, &coverage(2));

        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].rule_id, RULE_CHECKUP_CYCLE);
        assert!(
            section
                .limitations
                .iter()
                .any(|item| item.contains("testes"))
        );
        assert!(section.limitations.iter().any(|item| item.contains("lint")));
        assert!(
            section
                .limitations
                .iter()
                .any(|item| item.contains("formatação"))
        );
    }
}
