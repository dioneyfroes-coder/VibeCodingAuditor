//! Verificações rápidas que não dependem de `auditor.toml`.
//!
//! O check-up usa somente relações já classificadas pela descoberta. Ele
//! produz achados de revisão, nunca conclusões de violação arquitetural: sem
//! contrato aprovado não há regra declarada que possa ser contrariada.

use std::collections::{BTreeMap, BTreeSet};

use crate::analysis::AnalysisCoverage;
use crate::discovery::candidates::{ObservedDependency, ObservedResolution};
use crate::findings::{Finding, Severity, explanation_for};
use crate::report::{CheckupCheck, CheckupSection, CheckupStatus};

/// Identificador estável da verificação de ciclos no check-up.
///
/// É distinto de `dep.cycle`: aquele depende de contrato e tem severidade de
/// conformidade; este é apenas um sinal observado em arquivos.
pub const RULE_CHECKUP_CYCLE: &str = "checkup.cycle";

/// Máximo de arestas mostradas na evidência de um componente.
const CYCLE_EVIDENCE_LIMIT: usize = 8;

/// Aresta interna com origem e destino associáveis a arquivos do inventário.
struct GraphEdge<'a> {
    from: &'a str,
    to: &'a str,
    observation: &'a ObservedDependency,
}

/// Avalia as verificações do check-up a partir de dados já produzidos pelo núcleo.
pub fn evaluate(
    observations: &[ObservedDependency],
    coverage: &AnalysisCoverage,
) -> (Vec<Finding>, CheckupSection) {
    let internal: Vec<GraphEdge<'_>> = observations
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
        .collect();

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

    let status = if coverage.code_files_analyzed == 0 {
        CheckupStatus::NotVerified
    } else if findings.is_empty() {
        CheckupStatus::NoFindings
    } else {
        CheckupStatus::NeedsReview
    };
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
            status,
            detail,
            finding_count: findings.len(),
        }],
        limitations: vec![
            "Ciclos do check-up usam somente importações estáticas resolvidas para arquivos incluídos; carregamento dinâmico e código gerado podem não aparecer."
                .to_owned(),
        ],
    };

    (findings, section)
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
}
