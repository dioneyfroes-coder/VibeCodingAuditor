use std::fmt;

use serde::{Deserialize, Serialize};

use crate::request::{AiEvidenceKind, AiRequest, AiTask};

/// Versão do schema de análise contextual assistida.
pub const AI_ANALYSIS_SCHEMA_VERSION: u32 = 1;

/// Tipo de análise solicitada, compartilhado com o pedido.
pub type AiAnalysisTask = AiTask;

/// Afirmação rastreável da resposta.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AiClaim {
    /// Texto curto em linguagem comum.
    pub text: String,
    /// IDs de evidências que sustentam a afirmação.
    #[serde(default)]
    pub evidence_ids: Vec<String>,
    /// Verdadeiro quando for hipótese/abertura, não fato sustentado.
    #[serde(default)]
    pub hypothesis: bool,
}

/// Referência de fonte exibível.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AiSource {
    /// ID da evidência citada.
    pub evidence_id: String,
    /// Caminho local, quando houver.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Intervalo de linhas, quando houver.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lines: Option<String>,
    /// Origem declarada: "documentation" ou "deterministic_fact".
    pub kind: String,
    /// Aspa curta verificada localmente.
    pub quote: String,
}

/// Resposta estruturada da análise contextual assistida.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AiContextualAnalysis {
    /// Versão do schema.
    pub schema_version: u32,
    /// Tarefa executada.
    pub task: AiAnalysisTask,
    /// O que a documentação diz que o projeto faz.
    pub project_summary: Vec<AiClaim>,
    /// Padrão/arquitetura declarada.
    pub declared_architecture: Vec<AiClaim>,
    /// Estrutura observada no código/fatos.
    pub observed_structure: Vec<AiClaim>,
    /// Compatibilidades sustentadas por evidência.
    pub compatibilities: Vec<AiClaim>,
    /// Divergências sustentadas por evidência.
    pub divergences: Vec<AiClaim>,
    /// Hipóteses que precisam de confirmação humana.
    pub hypotheses: Vec<AiClaim>,
    /// Riscos/impactos sem exagero.
    pub risks: Vec<AiClaim>,
    /// Próximos passos pequenos e ordenados.
    pub next_steps: Vec<String>,
    /// Perguntas em aberto.
    pub open_questions: Vec<String>,
    /// Fontes verificáveis.
    #[serde(default)]
    pub sources: Vec<AiSource>,
    /// Limitações obrigatórias.
    #[serde(default)]
    pub limitations: Vec<String>,
    /// Confiança qualitativa.
    pub confidence: crate::response::AiConfidence,
}

/// Análise contextual acompanhada da identificação da execução assistida.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AssistedAnalysis {
    /// Provedor local usado.
    pub provider: &'static str,
    /// Modelo configurado no serviço local.
    pub model: String,
    /// Data da execução em segundos desde a época Unix (UTC).
    pub executed_at_epoch_seconds: u64,
    /// Análise validada.
    pub analysis: AiContextualAnalysis,
}

impl AssistedAnalysis {
    /// Monta o resultado com metadados preenchidos localmente, nunca pelo modelo.
    pub fn local(
        analysis: AiContextualAnalysis,
        model: String,
        now: std::time::SystemTime,
    ) -> Self {
        let executed_at_epoch_seconds = now
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        Self {
            provider: "local_chat_loopback",
            model,
            executed_at_epoch_seconds,
            analysis,
        }
    }
}

/// Erro de validação da análise contextual.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AiAnalysisValidationError {
    InvalidJson(String),
    UnsupportedSchemaVersion(u32),
    TaskMismatch,
    EmptyField(&'static str),
    MissingEvidence(&'static str),
    UnknownEvidence(String),
    QuoteNotInEvidence(String),
    SourceKindMismatch(String),
    MissingLimitations,
    FactualClaimWithoutCitation(&'static str),
    UnsupportedProfile(String),
}

impl fmt::Display for AiAnalysisValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidJson(msg) => write!(f, "JSON inválido: {msg}"),
            Self::UnsupportedSchemaVersion(v) => write!(f, "versão de schema não suportada: {v}"),
            Self::TaskMismatch => f.write_str("task não corresponde ao pedido"),
            Self::EmptyField(field) => write!(f, "campo vazio: {field}"),
            Self::MissingEvidence(field) => write!(f, "afirmação factual sem evidência: {field}"),
            Self::UnknownEvidence(id) => write!(f, "evidência não enviada: {id}"),
            Self::QuoteNotInEvidence(id) => write!(f, "aspas não encontradas na evidência: {id}"),
            Self::SourceKindMismatch(id) => {
                write!(f, "tipo da fonte não confere com a evidência: {id}")
            }
            Self::MissingLimitations => f.write_str("resposta sem limitações"),
            Self::FactualClaimWithoutCitation(field) => {
                write!(f, "afirmação factual sem citação verificável em {field}")
            }
            Self::UnsupportedProfile(profile) => write!(f, "perfil não suportado: {profile}"),
        }
    }
}

impl std::error::Error for AiAnalysisValidationError {}

/// Interpreta e valida análise contextual contra o pedido original.
pub fn parse_and_validate_analysis(
    raw: &str,
    request: &AiRequest,
    expected_task: AiAnalysisTask,
) -> Result<AiContextualAnalysis, AiAnalysisValidationError> {
    let analysis: AiContextualAnalysis = serde_json::from_str(raw)
        .map_err(|e| AiAnalysisValidationError::InvalidJson(e.to_string()))?;
    validate_analysis(&analysis, request, expected_task)?;
    Ok(analysis)
}

fn evidence_kind_name(kind: &AiEvidenceKind) -> &'static str {
    match kind {
        AiEvidenceKind::DeterministicFact => "deterministic_fact",
        AiEvidenceKind::Documentation => "documentation",
    }
}

fn validate_analysis(
    analysis: &AiContextualAnalysis,
    request: &AiRequest,
    expected_task: AiAnalysisTask,
) -> Result<(), AiAnalysisValidationError> {
    if analysis.schema_version != AI_ANALYSIS_SCHEMA_VERSION {
        return Err(AiAnalysisValidationError::UnsupportedSchemaVersion(
            analysis.schema_version,
        ));
    }
    if analysis.task != expected_task {
        return Err(AiAnalysisValidationError::TaskMismatch);
    }
    if analysis.limitations.is_empty() || analysis.limitations.iter().any(|l| l.trim().is_empty()) {
        return Err(AiAnalysisValidationError::MissingLimitations);
    }
    if analysis.next_steps.iter().any(|s| s.trim().is_empty()) {
        return Err(AiAnalysisValidationError::EmptyField("next_steps"));
    }
    if analysis.open_questions.iter().any(|s| s.trim().is_empty()) {
        return Err(AiAnalysisValidationError::EmptyField("open_questions"));
    }

    for (field, claims, factual) in [
        ("project_summary", &analysis.project_summary, true),
        (
            "declared_architecture",
            &analysis.declared_architecture,
            true,
        ),
        ("observed_structure", &analysis.observed_structure, true),
        ("compatibilities", &analysis.compatibilities, true),
        ("divergences", &analysis.divergences, true),
        ("hypotheses", &analysis.hypotheses, false),
        ("risks", &analysis.risks, true),
    ] {
        validate_claims(field, claims, request, factual)?;
    }

    for source in &analysis.sources {
        let evidence = request
            .evidence
            .iter()
            .find(|item| item.id == source.evidence_id)
            .ok_or_else(|| {
                AiAnalysisValidationError::UnknownEvidence(source.evidence_id.clone())
            })?;
        if source.quote.trim().is_empty() || !evidence.text.contains(&source.quote) {
            return Err(AiAnalysisValidationError::QuoteNotInEvidence(
                source.evidence_id.clone(),
            ));
        }
        if evidence_kind_name(&evidence.kind) != source.kind {
            return Err(AiAnalysisValidationError::SourceKindMismatch(
                source.evidence_id.clone(),
            ));
        }
        if let Some(path) = &source.path
            && evidence.path.as_ref() != Some(path)
        {
            return Err(AiAnalysisValidationError::QuoteNotInEvidence(
                source.evidence_id.clone(),
            ));
        }
        if let Some(lines) = &source.lines
            && evidence.lines.as_ref() != Some(lines)
        {
            return Err(AiAnalysisValidationError::QuoteNotInEvidence(
                source.evidence_id.clone(),
            ));
        }
    }

    Ok(())
}

pub(crate) fn validate_claims(
    field: &'static str,
    claims: &[AiClaim],
    request: &AiRequest,
    factual_section: bool,
) -> Result<(), AiAnalysisValidationError> {
    for claim in claims {
        if claim.text.trim().is_empty() {
            return Err(AiAnalysisValidationError::EmptyField(field));
        }
        for id in &claim.evidence_ids {
            if !request.evidence.iter().any(|item| &item.id == id) {
                return Err(AiAnalysisValidationError::UnknownEvidence(id.clone()));
            }
        }
        if factual_section
            && !claim.hypothesis
            && !is_unknown_claim(&claim.text)
            && claim.evidence_ids.is_empty()
        {
            return Err(AiAnalysisValidationError::MissingEvidence(field));
        }
        if field == "hypotheses" && !claim.hypothesis && !is_unknown_claim(&claim.text) {
            return Err(AiAnalysisValidationError::FactualClaimWithoutCitation(
                field,
            ));
        }
    }
    Ok(())
}

pub(crate) fn is_unknown_claim(text: &str) -> bool {
    let lower = text.to_lowercase();
    lower.contains("não foi possível determinar")
        || lower.contains("nao foi possivel determinar")
        || lower.contains("não foi possivel determinar")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::request::{AiEvidence, AiRequest, SYSTEM_PROMPT};
    use crate::response::AiConfidence;

    fn request() -> AiRequest {
        AiRequest {
            schema_version: crate::request::AI_SCHEMA_VERSION,
            task: crate::request::AiTask::IntentImplementationComparison,
            model: "modelo-local".to_owned(),
            question: "Compare intenção e código.".to_owned(),
            system_prompt: SYSTEM_PROMPT.to_owned(),
            evidence: vec![
                AiEvidence {
                    id: "doc:README.md#L1-L2".to_owned(),
                    kind: AiEvidenceKind::Documentation,
                    path: Some("README.md".to_owned()),
                    lines: Some("L1-L2".to_owned()),
                    text: "O projeto declara arquitetura hexagonal.".to_owned(),
                },
                AiEvidence {
                    id: "fact:report".to_owned(),
                    kind: AiEvidenceKind::DeterministicFact,
                    path: None,
                    lines: None,
                    text: "Dependência observada: domain -> infra.".to_owned(),
                },
            ],
            context_used_bytes: 128,
            max_context_bytes: 1024,
            skipped_evidence: 0,
            limitations: vec!["limitado".to_owned()],
        }
    }

    fn valid_json() -> String {
        r#"{
          "schema_version": 1,
          "task": "intent_implementation_comparison",
          "project_summary": [{"text":"A documentação declara objetivo X.","evidence_ids":["doc:README.md#L1-L2"],"hypothesis":false}],
          "declared_architecture": [{"text":"Declara arquitetura hexagonal.","evidence_ids":["doc:README.md#L1-L2"],"hypothesis":false}],
          "observed_structure": [{"text":"Foi observada dependência domain -> infra.","evidence_ids":["fact:report"],"hypothesis":false}],
          "compatibilities": [{"text":"Há intenção arquitetural declarada.","evidence_ids":["doc:README.md#L1-L2"],"hypothesis":false}],
          "divergences": [{"text":"Há indício de divergência entre declaração e dependência observada.","evidence_ids":["doc:README.md#L1-L2","fact:report"],"hypothesis":false}],
          "hypotheses": [{"text":"Pode haver violação de fronteira, mas precisa revisão humana.","evidence_ids":["fact:report"],"hypothesis":true}],
          "risks": [{"text":"Acoplamento pode aumentar custo de mudança.","evidence_ids":["fact:report"],"hypothesis":true}],
          "next_steps": ["Revisar a dependência apontada."],
          "open_questions": ["A dependência é intencional?"],
          "sources": [{"evidence_id":"doc:README.md#L1-L2","path":"README.md","lines":"L1-L2","kind":"documentation","quote":"arquitetura hexagonal"}],
          "limitations": ["Interpretação assistida; revisar manualmente."],
          "confidence": "medium"
        }"#.to_owned()
    }

    #[test]
    fn accepts_grounded_analysis() {
        let analysis = parse_and_validate_analysis(
            &valid_json(),
            &request(),
            AiAnalysisTask::IntentImplementationComparison,
        )
        .expect("análise válida");
        assert_eq!(analysis.confidence, AiConfidence::Medium);
    }

    #[test]
    fn rejects_factual_claim_without_citation() {
        let raw = valid_json().replace(
            r#"{"text":"Foi observada dependência domain -> infra.","evidence_ids":["fact:report"],"hypothesis":false}"#,
            r#"{"text":"Foi observada dependência domain -> infra.","evidence_ids":[],"hypothesis":false}"#,
        );
        let err = parse_and_validate_analysis(
            &raw,
            &request(),
            AiAnalysisTask::IntentImplementationComparison,
        )
        .expect_err("deve falhar");
        assert!(matches!(
            err,
            AiAnalysisValidationError::MissingEvidence("observed_structure")
                | AiAnalysisValidationError::FactualClaimWithoutCitation("observed_structure")
        ));
    }

    #[test]
    fn rejects_unknown_or_invalid_source() {
        let raw = valid_json().replace("doc:README.md#L1-L2", "doc:nao-existe#L1-L1");
        let err = parse_and_validate_analysis(
            &raw,
            &request(),
            AiAnalysisTask::IntentImplementationComparison,
        )
        .expect_err("deve falhar");
        assert!(matches!(err, AiAnalysisValidationError::UnknownEvidence(_)));
    }

    #[test]
    fn rejects_source_quote_not_present() {
        let raw = valid_json().replace("arquitetura hexagonal", "texto inventado");
        let err = parse_and_validate_analysis(
            &raw,
            &request(),
            AiAnalysisTask::IntentImplementationComparison,
        )
        .expect_err("deve falhar");
        assert!(matches!(
            err,
            AiAnalysisValidationError::QuoteNotInEvidence(_)
        ));
    }

    #[test]
    fn accepts_unknown_determination_without_fake_citation() {
        let raw = r#"{
          "schema_version": 1,
          "task": "document_summary",
          "project_summary": [{"text":"Não foi possível determinar o objetivo do projeto.","evidence_ids":[],"hypothesis":false}],
          "declared_architecture": [{"text":"Não foi possível determinar.","evidence_ids":[],"hypothesis":false}],
          "observed_structure": [{"text":"Não foi possível determinar.","evidence_ids":[],"hypothesis":false}],
          "compatibilities": [],
          "divergences": [],
          "hypotheses": [{"text":"Pode haver documentação fora dos trechos selecionados.","evidence_ids":[],"hypothesis":true}],
          "risks": [],
          "next_steps": ["Selecionar documentação relevante."],
          "open_questions": ["Qual documento descreve a arquitetura?"],
          "sources": [],
          "limitations": ["Sem evidência documental suficiente."],
          "confidence": "low"
        }"#;
        let analysis =
            parse_and_validate_analysis(raw, &request(), AiAnalysisTask::DocumentSummary)
                .expect("resposta de incerteza é válida");
        assert_eq!(analysis.confidence, AiConfidence::Low);
    }

    #[test]
    fn rejects_empty_quote_and_uncited_risk() {
        let raw = valid_json().replace("\"quote\":\"arquitetura hexagonal\"", "\"quote\":\"\"");
        assert!(matches!(
            parse_and_validate_analysis(
                &raw,
                &request(),
                AiAnalysisTask::IntentImplementationComparison
            ),
            Err(AiAnalysisValidationError::QuoteNotInEvidence(_))
        ));

        let raw = valid_json().replace(
            r#"{"text":"Acoplamento pode aumentar custo de mudança.","evidence_ids":["fact:report"],"hypothesis":true}"#,
            r#"{"text":"Acoplamento aumenta custo de mudança.","evidence_ids":[],"hypothesis":false}"#,
        );
        assert!(matches!(
            parse_and_validate_analysis(
                &raw,
                &request(),
                AiAnalysisTask::IntentImplementationComparison
            ),
            Err(AiAnalysisValidationError::MissingEvidence("risks"))
        ));
    }

    #[test]
    fn rejects_wrong_task_or_schema() {
        let raw = valid_json().replace("\"schema_version\": 1", "\"schema_version\": 2");
        let err = parse_and_validate_analysis(
            &raw,
            &request(),
            AiAnalysisTask::IntentImplementationComparison,
        )
        .expect_err("deve falhar");
        assert!(matches!(
            err,
            AiAnalysisValidationError::UnsupportedSchemaVersion(2)
        ));
    }
}
