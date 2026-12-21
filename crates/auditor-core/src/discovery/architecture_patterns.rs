//! Reconhecimento determinístico e aditivo de padrões arquiteturais.
//!
//! Este módulo reaproveita responsabilidades sugeridas, arestas já analisadas
//! e pacotes declarados. Ele não lê arquivos novamente, não cria contrato,
//! não emite achados e não atribui selo de qualidade. Um padrão reconhecido é
//! sempre uma hipótese com evidência verificável.
//!
//! A separação entre intenção documentada e interpretação por IA pertence a
//! fases posteriores; aqui apenas a estrutura observada é descrita.

use std::collections::BTreeSet;

use serde::Serialize;

use super::components::{ComponentConfidence, ComponentTopology};
use super::responsibilities::{self, DirectoryResponsibility};
use crate::analysis::Analysis;

/// Estado da hipótese sobre um padrão arquitetural.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ArchitecturePatternState {
    /// Mais de um tipo de evidência convergiu, incluindo arestas quando exigidas.
    Observed,
    /// Sinais compatíveis, porém insuficientes para uma hipótese mais forte.
    Possible,
    /// Não há sinais suficientes; nenhuma conclusão é tirada.
    NotEnoughEvidence,
}

impl ArchitecturePatternState {
    /// Identificador estável usado em JSON.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Observed => "observed",
            Self::Possible => "possible",
            Self::NotEnoughEvidence => "not_enough_evidence",
        }
    }

    /// Texto legível usado em terminal, Markdown e interface.
    pub fn label(self) -> &'static str {
        match self {
            Self::Observed => "observado",
            Self::Possible => "possível",
            Self::NotEnoughEvidence => "evidência insuficiente",
        }
    }
}

/// Evidência curta e verificável de um padrão sugerido.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PatternEvidence {
    /// Caminho relativo à raiz do projeto.
    pub path: String,
    /// Linha da declaração observada, quando houver.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    /// Motivo pelo qual esta evidência contribui para a hipótese.
    pub detail: String,
}

/// Observação aditiva sobre um padrão arquitetural provável.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ArchitecturePatternObservation {
    /// Identificador estável, por exemplo `pattern.clean_hexagonal`.
    pub id: &'static str,
    /// Nome legível em linguagem comum.
    pub name: &'static str,
    /// Força da hipótese, nunca uma aprovação de arquitetura.
    pub state: ArchitecturePatternState,
    /// Confiança qualitativa na escala já usada pela descoberta.
    pub confidence: ComponentConfidence,
    /// Evidências que sustentam a hipótese, com caminho e linha quando houver.
    pub evidence: Vec<PatternEvidence>,
    /// Sinais verificáveis que apontam na direção contrária.
    pub contradictions: Vec<String>,
    /// O que esta observação não consegue determinar.
    pub limitations: Vec<String>,
}

#[derive(Clone)]
struct ResponsibilityView {
    path: String,
    canonicals: BTreeSet<String>,
    confidence: ComponentConfidence,
    evidence: Vec<String>,
}

impl From<&DirectoryResponsibility> for ResponsibilityView {
    fn from(value: &DirectoryResponsibility) -> Self {
        Self {
            path: value.path.clone(),
            canonicals: value.candidates.iter().cloned().collect(),
            confidence: value.confidence,
            evidence: value.evidence.clone(),
        }
    }
}

impl ResponsibilityView {
    fn primary(&self) -> Option<&str> {
        self.canonicals.iter().next().map(String::as_str)
    }

    fn has(&self, canonical: &str) -> bool {
        self.canonicals.iter().any(|item| item == canonical)
    }
}

#[derive(Clone)]
struct PatternEdge {
    from: String,
    to: String,
    from_path: String,
    to_path: String,
    path: String,
    line: Option<usize>,
    target: String,
}

const MAX_EVIDENCE_PER_PATTERN: usize = 24;
const LAYER_GROUPS: &[&str] = &["apresentação", "aplicação", "domínio", "infraestrutura"];
const CORE_GROUPS: &[&str] = &["domínio", "aplicação", "tipos", "infraestrutura"];

/// Reconhece padrões a partir do material determinístico já produzido.
pub fn recognize(
    analysis: &Analysis,
    topology: &ComponentTopology,
) -> Vec<ArchitecturePatternObservation> {
    let mut views = Vec::new();
    for component in &topology.components {
        views.extend(
            component
                .directory_responsibilities
                .iter()
                .filter(|responsibility| !is_sample_project_path(&responsibility.path))
                .map(ResponsibilityView::from),
        );
    }

    let edges = collect_edges(analysis, &views);
    let mut limitations = BTreeSet::new();
    limitations.insert(
        "padrão reconhecido é hipótese com evidência, não aprovação de arquitetura nem regra de conformidade"
            .to_owned(),
    );
    limitations.insert(
        "somente diretórios com responsabilidade sugerida e arestas de linguagens com analisador entram nesta observação"
            .to_owned(),
    );
    limitations.insert(
        "integrações entre processos e pacotes externos não são usadas como arestas de responsabilidade"
            .to_owned(),
    );
    limitations.insert(
        "projetos de exemplo em tests/fixtures e validation/targets são dados de teste e não entram na hipótese sobre a arquitetura do projeto"
            .to_owned(),
    );
    limitations.insert(
        "a lista de evidências é uma amostra determinística de até 24 itens por padrão".to_owned(),
    );
    if views.is_empty() {
        limitations.insert(
            "nenhuma responsabilidade de diretório foi sugerida; nomes isolados não foram classificados"
                .to_owned(),
        );
    }
    let limitations: Vec<String> = limitations.into_iter().collect();

    vec![
        layered_monolith(&views, &edges, &limitations),
        clean_hexagonal(&views, &edges, &limitations),
        modular_monolith(&views, &edges, topology, &limitations),
    ]
}

fn collect_edges(analysis: &Analysis, views: &[ResponsibilityView]) -> Vec<PatternEdge> {
    let mut edges = Vec::new();
    for edge in &analysis.edges {
        if is_sample_project_path(&edge.path) {
            continue;
        }
        let Some(from_view) = responsibility_for_path(&edge.path, views) else {
            continue;
        };
        let Some(to_view) = responsibility_for_target(&edge.to, views) else {
            continue;
        };
        if from_view.path == to_view.path {
            continue;
        }
        let (Some(from), Some(to)) = (from_view.primary(), to_view.primary()) else {
            continue;
        };
        edges.push(PatternEdge {
            from: from.to_owned(),
            to: to.to_owned(),
            from_path: from_view.path.clone(),
            to_path: to_view.path.clone(),
            path: edge.path.clone(),
            line: edge.line,
            target: edge.to.clone(),
        });
    }
    edges
}

fn responsibility_for_path<'a>(
    file: &str,
    views: &'a [ResponsibilityView],
) -> Option<&'a ResponsibilityView> {
    views
        .iter()
        .filter(|view| path_under_dir(&view.path, file))
        .max_by_key(|view| view.path.len())
}

fn responsibility_for_target<'a>(
    target: &str,
    views: &'a [ResponsibilityView],
) -> Option<&'a ResponsibilityView> {
    let normalized = normalize_target(target);
    let segments: Vec<&str> = normalized
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    if segments.is_empty() {
        return None;
    }
    if let Some(exact) = views.iter().find(|view| view.path == normalized) {
        return Some(exact);
    }
    // Nomes de diretório observados são mais específicos que aliases genéricos
    // como "client", que também pode significar apresentação.
    for segment in segments.iter().rev() {
        if let Some(by_leaf) = views
            .iter()
            .filter(|view| view.path.rsplit('/').next() == Some(*segment))
            .min_by_key(|view| view.path.len())
        {
            return Some(by_leaf);
        }
    }
    for segment in segments.iter().rev() {
        if let Some(canonical) = responsibilities::canonical_for_name(segment)
            && let Some(view) = views
                .iter()
                .filter(|view| view.has(canonical))
                .min_by_key(|view| view.path.len())
        {
            return Some(view);
        }
    }
    None
}

fn normalize_target(target: &str) -> String {
    let without_crate = target.trim().trim_start_matches("crate::");
    let normalized = without_crate.replace('\\', "/").replace("::", "/");
    normalized
        .trim_start_matches("./")
        .trim_start_matches("../")
        .trim_end_matches(".rs")
        .trim_end_matches(".ts")
        .trim_end_matches(".tsx")
        .trim_end_matches(".js")
        .trim_end_matches(".jsx")
        .to_owned()
}

/// Projetos de exemplo são dados de teste, não estrutura do projeto auditado.
fn is_sample_project_path(path: &str) -> bool {
    let normalized = path.replace('\\', "/");
    ["tests/fixtures", "validation/targets"]
        .iter()
        .any(|prefix| {
            normalized == *prefix
                || normalized.starts_with(&format!("{prefix}/"))
                || normalized.contains(&format!("/{prefix}/"))
        })
}

fn path_under_dir(directory: &str, file: &str) -> bool {
    file == directory
        || file
            .strip_prefix(directory)
            .is_some_and(|rest| rest.starts_with('/'))
}

fn views_for<'a>(canonical: &str, views: &'a [ResponsibilityView]) -> Vec<&'a ResponsibilityView> {
    views.iter().filter(|view| view.has(canonical)).collect()
}

fn confidently_present(canonical: &str, views: &[ResponsibilityView]) -> bool {
    views_for(canonical, views)
        .iter()
        .any(|view| view.confidence >= ComponentConfidence::Media)
}

fn evidence_for_views(canonical: &str, views: &[ResponsibilityView]) -> Vec<PatternEvidence> {
    let mut evidence = Vec::new();
    for view in views_for(canonical, views) {
        evidence.push(PatternEvidence {
            path: view.path.clone(),
            line: None,
            detail: format!(
                "responsabilidade sugerida: {canonical} ({})",
                view.confidence.as_str()
            ),
        });
        for signal in view.evidence.iter().take(2) {
            evidence.push(PatternEvidence {
                path: view.path.clone(),
                line: None,
                detail: format!("sinal local: {signal}"),
            });
        }
    }
    evidence
}

fn evidence_for_edges<'a, I>(edges: I) -> Vec<PatternEvidence>
where
    I: Iterator<Item = &'a PatternEdge>,
{
    edges
        .map(|edge| PatternEvidence {
            path: edge.path.clone(),
            line: edge.line,
            detail: format!(
                "aresta observada de {} para {} (destino no código: {})",
                edge.from, edge.to, edge.target
            ),
        })
        .collect()
}

fn contradictions(edges: &[PatternEdge], pairs: &[(&str, &str)]) -> Vec<String> {
    let result: BTreeSet<String> = edges
        .iter()
        .filter(|edge| pairs.contains(&(edge.from.as_str(), edge.to.as_str())))
        .map(|edge| {
            let position = match edge.line {
                Some(line) => format!(":{}", line),
                None => String::new(),
            };
            format!(
                "{} -> {} em {}{} (destino: {})",
                edge.from, edge.to, edge.path, position, edge.target
            )
        })
        .collect();
    result.into_iter().collect()
}

fn sort_dedup(evidence: &mut Vec<PatternEvidence>) {
    evidence.sort_by(|left, right| {
        (&left.path, left.line, &left.detail).cmp(&(&right.path, right.line, &right.detail))
    });
    evidence.dedup();
}

fn sorted(mut values: Vec<String>) -> Vec<String> {
    values.sort();
    values.dedup();
    values
}

fn observation(
    id: &'static str,
    name: &'static str,
    state: ArchitecturePatternState,
    confidence: ComponentConfidence,
    mut evidence: Vec<PatternEvidence>,
    contradictions: Vec<String>,
    limitations: &[String],
) -> ArchitecturePatternObservation {
    sort_dedup(&mut evidence);
    evidence.truncate(MAX_EVIDENCE_PER_PATTERN);
    ArchitecturePatternObservation {
        id,
        name,
        state,
        confidence,
        evidence,
        contradictions: sorted(contradictions),
        limitations: limitations.to_vec(),
    }
}

fn layered_monolith(
    views: &[ResponsibilityView],
    edges: &[PatternEdge],
    limitations: &[String],
) -> ArchitecturePatternObservation {
    let mut evidence = Vec::new();
    for canonical in LAYER_GROUPS {
        evidence.extend(evidence_for_views(canonical, views));
    }
    let layer_edges: Vec<&PatternEdge> = edges
        .iter()
        .filter(|edge| {
            LAYER_GROUPS.contains(&edge.from.as_str())
                && LAYER_GROUPS.contains(&edge.to.as_str())
                && edge.from != edge.to
        })
        .collect();
    evidence.extend(evidence_for_edges(layer_edges.iter().copied()));

    let strong = LAYER_GROUPS
        .iter()
        .filter(|canonical| confidently_present(canonical, views))
        .count();
    let named = LAYER_GROUPS
        .iter()
        .filter(|canonical| !views_for(canonical, views).is_empty())
        .count();
    let (state, confidence) = if strong >= 3 && layer_edges.len() >= 2 {
        (
            ArchitecturePatternState::Observed,
            ComponentConfidence::Media,
        )
    } else if strong >= 2 || named >= 2 {
        (
            ArchitecturePatternState::Possible,
            ComponentConfidence::Baixa,
        )
    } else {
        (
            ArchitecturePatternState::NotEnoughEvidence,
            ComponentConfidence::Undetermined,
        )
    };

    observation(
        "pattern.layered_monolith",
        "Arquitetura em camadas",
        state,
        confidence,
        evidence,
        contradictions(
            edges,
            &[
                ("domínio", "apresentação"),
                ("domínio", "aplicação"),
                ("aplicação", "apresentação"),
                ("aplicação", "infraestrutura"),
            ],
        ),
        limitations,
    )
}

fn clean_hexagonal(
    views: &[ResponsibilityView],
    edges: &[PatternEdge],
    limitations: &[String],
) -> ArchitecturePatternObservation {
    let mut evidence = Vec::new();
    for canonical in CORE_GROUPS {
        evidence.extend(evidence_for_views(canonical, views));
    }
    let inward: Vec<&PatternEdge> = edges
        .iter()
        .filter(|edge| {
            (edge.from == "infraestrutura"
                && matches!(edge.to.as_str(), "aplicação" | "domínio" | "tipos"))
                || (edge.from == "aplicação" && matches!(edge.to.as_str(), "domínio" | "tipos"))
        })
        .collect();
    evidence.extend(evidence_for_edges(inward.iter().copied()));

    let strong = CORE_GROUPS
        .iter()
        .filter(|canonical| confidently_present(canonical, views))
        .count();
    let named = CORE_GROUPS
        .iter()
        .filter(|canonical| !views_for(canonical, views).is_empty())
        .count();
    let (state, confidence) = if strong == CORE_GROUPS.len() && inward.len() >= 2 {
        (
            ArchitecturePatternState::Observed,
            ComponentConfidence::Media,
        )
    } else if named > 0 {
        (
            ArchitecturePatternState::Possible,
            ComponentConfidence::Baixa,
        )
    } else {
        (
            ArchitecturePatternState::NotEnoughEvidence,
            ComponentConfidence::Undetermined,
        )
    };

    observation(
        "pattern.clean_hexagonal",
        "Clean/Hexagonal (portas e adaptadores)",
        state,
        confidence,
        evidence,
        contradictions(
            edges,
            &[
                ("domínio", "infraestrutura"),
                ("domínio", "apresentação"),
                ("aplicação", "apresentação"),
                ("aplicação", "infraestrutura"),
            ],
        ),
        limitations,
    )
}

fn modular_monolith(
    views: &[ResponsibilityView],
    edges: &[PatternEdge],
    topology: &ComponentTopology,
    limitations: &[String],
) -> ArchitecturePatternObservation {
    let mut evidence = Vec::new();
    for view in views_for("funcionalidades", views) {
        evidence.push(PatternEvidence {
            path: view.path.clone(),
            line: None,
            detail: format!(
                "responsabilidade sugerida: funcionalidades ({})",
                view.confidence.as_str()
            ),
        });
        for signal in view.evidence.iter().take(2) {
            evidence.push(PatternEvidence {
                path: view.path.clone(),
                line: None,
                detail: format!("sinal local: {signal}"),
            });
        }
    }
    let feature_edges: Vec<&PatternEdge> = edges
        .iter()
        .filter(|edge| {
            edge.from == "funcionalidades"
                && edge.to == "funcionalidades"
                && edge.from_path != edge.to_path
        })
        .collect();
    evidence.extend(evidence_for_edges(feature_edges.iter().copied()));

    let feature_views = views_for("funcionalidades", views);
    let single_package = topology.declared_packages.len() == 1;
    let (state, confidence) =
        if single_package && feature_views.len() >= 2 && !feature_edges.is_empty() {
            (
                ArchitecturePatternState::Observed,
                ComponentConfidence::Media,
            )
        } else if feature_views.len() >= 2 {
            (
                ArchitecturePatternState::Possible,
                ComponentConfidence::Baixa,
            )
        } else {
            (
                ArchitecturePatternState::NotEnoughEvidence,
                ComponentConfidence::Undetermined,
            )
        };

    let mut local = limitations.to_vec();
    local.push(
        "unidade de implantação é inferida de manifestos declarados; componentes sem manifesto não provam um único deploy"
            .to_owned(),
    );
    observation(
        "pattern.modular_monolith",
        "Monólito modular",
        state,
        confidence,
        evidence,
        Vec::new(),
        &local,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_normalization_keeps_only_local_leaf() {
        assert_eq!(
            normalize_target("crate::application::create_usecase"),
            "application/create_usecase"
        );
        assert_eq!(normalize_target("./domain.rs"), "domain");
        assert_eq!(normalize_target(""), "");
    }

    fn view(path: &str, canonical: &str) -> ResponsibilityView {
        ResponsibilityView {
            path: path.to_owned(),
            canonicals: BTreeSet::from([canonical.to_owned()]),
            confidence: ComponentConfidence::Media,
            evidence: Vec::new(),
        }
    }

    #[test]
    fn observed_directory_name_wins_over_a_generic_alias() {
        let views = [
            view("src/infrastructure", "infraestrutura"),
            view("src/ui", "apresentação"),
        ];
        let resolved = responsibility_for_target("../infrastructure/client", &views)
            .expect("target must resolve");
        assert_eq!(resolved.path, "src/infrastructure");
    }

    #[test]
    fn sample_project_paths_are_not_treated_as_project_architecture() {
        assert!(is_sample_project_path(
            "tests/fixtures/projects/demo/src/domain.rs"
        ));
        assert!(is_sample_project_path(
            "crates/core/tests/fixtures/demo/src/domain.rs"
        ));
        assert!(is_sample_project_path(
            "validation/targets/fake/src/domain/model.rs"
        ));
        assert!(!is_sample_project_path("crates/core/src/domain.rs"));
    }

    #[test]
    fn states_have_stable_identifiers_and_readable_labels() {
        assert_eq!(ArchitecturePatternState::Observed.as_str(), "observed");
        assert_eq!(ArchitecturePatternState::Possible.label(), "possível");
        assert_eq!(
            ArchitecturePatternState::NotEnoughEvidence.as_str(),
            "not_enough_evidence"
        );
    }
}
