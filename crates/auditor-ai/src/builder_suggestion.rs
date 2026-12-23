//! Sugestão assistida de perfil para o Architecture Builder.
//!
//! A resposta é fechada e limitada aos três perfis já suportados pelo núcleo.
//! Ela nunca aplica a sugestão nem grava `auditor.toml`: apenas apresenta uma
//! justificativa rastreável para a pessoa decidir.

use serde::{Deserialize, Serialize};

use crate::analysis::{AiAnalysisValidationError, AiClaim, is_unknown_claim, validate_claims};
use crate::request::{AiRequest, AiTask};

/// Versão do schema de sugestão ao Builder.
pub const BUILDER_SUGGESTION_SCHEMA_VERSION: u32 = 1;

/// Perfis aceitos pelo núcleo para o Architecture Builder.
pub const BUILDER_PROFILES: [&str; 3] = ["modular_monolith", "layered_monolith", "clean_hexagonal"];

/// Sugestão validada de perfil, sem efeito sobre o rascunho.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AiBuilderSuggestion {
    /// Versão do schema.
    pub schema_version: u32,
    /// Tarefa executada.
    pub task: AiTask,
    /// Perfil sugerido, ou nulo quando não há evidência suficiente.
    pub profile: Option<String>,
    /// Justificativa com citações verificáveis.
    pub rationale: Vec<AiClaim>,
    /// Limitações obrigatórias.
    pub limitations: Vec<String>,
}

/// Sugestão acompanhada da identificação local da execução assistida.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AssistedBuilderSuggestion {
    /// Provedor local usado.
    pub provider: &'static str,
    /// Modelo configurado no serviço local.
    pub model: String,
    /// Data da execução em segundos desde a época Unix (UTC).
    pub executed_at_epoch_seconds: u64,
    /// Sugestão validada.
    pub suggestion: AiBuilderSuggestion,
}

impl AssistedBuilderSuggestion {
    /// Monta o resultado com metadados preenchidos localmente, nunca pelo modelo.
    pub fn local(
        suggestion: AiBuilderSuggestion,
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
            suggestion,
        }
    }
}

/// Interpreta e valida a sugestão contra o pedido original.
pub fn parse_and_validate_builder_suggestion(
    raw: &str,
    request: &AiRequest,
) -> Result<AiBuilderSuggestion, AiAnalysisValidationError> {
    let suggestion: AiBuilderSuggestion = serde_json::from_str(raw)
        .map_err(|error| AiAnalysisValidationError::InvalidJson(error.to_string()))?;
    validate_builder_suggestion(&suggestion, request)?;
    Ok(suggestion)
}

fn validate_builder_suggestion(
    suggestion: &AiBuilderSuggestion,
    request: &AiRequest,
) -> Result<(), AiAnalysisValidationError> {
    if suggestion.schema_version != BUILDER_SUGGESTION_SCHEMA_VERSION {
        return Err(AiAnalysisValidationError::UnsupportedSchemaVersion(
            suggestion.schema_version,
        ));
    }
    if suggestion.task != AiTask::BuilderProfileSuggestion {
        return Err(AiAnalysisValidationError::TaskMismatch);
    }
    if suggestion.limitations.is_empty()
        || suggestion.limitations.iter().any(|l| l.trim().is_empty())
    {
        return Err(AiAnalysisValidationError::MissingLimitations);
    }
    if suggestion.rationale.is_empty() {
        return Err(AiAnalysisValidationError::EmptyField("rationale"));
    }
    validate_claims("rationale", &suggestion.rationale, request, true)?;

    match &suggestion.profile {
        Some(profile) if !BUILDER_PROFILES.contains(&profile.as_str()) => {
            return Err(AiAnalysisValidationError::UnsupportedProfile(
                profile.clone(),
            ));
        }
        Some(_) => {
            let grounded = suggestion
                .rationale
                .iter()
                .any(|claim| !claim.hypothesis && !claim.evidence_ids.is_empty());
            if !grounded {
                return Err(AiAnalysisValidationError::FactualClaimWithoutCitation(
                    "rationale",
                ));
            }
        }
        None => {
            let unknown = suggestion
                .rationale
                .iter()
                .any(|claim| is_unknown_claim(&claim.text));
            if !unknown {
                return Err(AiAnalysisValidationError::FactualClaimWithoutCitation(
                    "profile",
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::request::{AI_SCHEMA_VERSION, AiEvidence, AiEvidenceKind, SYSTEM_PROMPT};

    fn request() -> AiRequest {
        AiRequest {
            schema_version: AI_SCHEMA_VERSION,
            task: AiTask::BuilderProfileSuggestion,
            model: "modelo-local".to_owned(),
            question: "Qual perfil é mais compatível?".to_owned(),
            system_prompt: SYSTEM_PROMPT.to_owned(),
            evidence: vec![AiEvidence {
                id: "doc:README.md#L1-L2".to_owned(),
                kind: AiEvidenceKind::Documentation,
                path: Some("README.md".to_owned()),
                lines: Some("L1-L2".to_owned()),
                text: "O projeto declara arquitetura hexagonal.".to_owned(),
            }],
            context_used_bytes: 128,
            max_context_bytes: 1024,
            skipped_evidence: 0,
            limitations: vec!["limitado".to_owned()],
        }
    }

    fn valid_json() -> String {
        r#"{
          "schema_version": 1,
          "task": "builder_profile_suggestion",
          "profile": "clean_hexagonal",
          "rationale": [{"text":"A documentação declara arquitetura hexagonal.","evidence_ids":["doc:README.md#L1-L2"],"hypothesis":false}],
          "limitations": ["Sugestão assistida; revisar manualmente."]
        }"#
        .to_owned()
    }

    #[test]
    fn accepts_grounded_builder_suggestion() {
        let parsed =
            parse_and_validate_builder_suggestion(&valid_json(), &request()).expect("válida");
        assert_eq!(parsed.profile.as_deref(), Some("clean_hexagonal"));
        assert_eq!(parsed.rationale.len(), 1);
    }

    #[test]
    fn rejects_unknown_profile() {
        let raw = valid_json().replace("clean_hexagonal", "microservices");
        assert!(matches!(
            parse_and_validate_builder_suggestion(&raw, &request()),
            Err(AiAnalysisValidationError::UnsupportedProfile(profile)) if profile == "microservices"
        ));
    }

    #[test]
    fn rejects_uncited_rationale() {
        let raw = valid_json().replace(
            r#""evidence_ids":["doc:README.md#L1-L2"]"#,
            r#""evidence_ids":[]"#,
        );
        assert!(matches!(
            parse_and_validate_builder_suggestion(&raw, &request()),
            Err(AiAnalysisValidationError::MissingEvidence("rationale"))
        ));
    }

    #[test]
    fn accepts_unknown_determination_without_profile() {
        let raw = r#"{
          "schema_version": 1,
          "task": "builder_profile_suggestion",
          "profile": null,
          "rationale": [{"text":"Não foi possível determinar o perfil com as evidências enviadas.","evidence_ids":[],"hypothesis":false}],
          "limitations": ["Sem evidência suficiente."]
        }"#;
        let parsed = parse_and_validate_builder_suggestion(raw, &request()).expect("válida");
        assert_eq!(parsed.profile, None);
    }

    #[test]
    fn rejects_rationale_with_unknown_evidence() {
        let raw = valid_json().replace("doc:README.md#L1-L2", "doc:inexistente#L9-L9");
        assert!(matches!(
            parse_and_validate_builder_suggestion(&raw, &request()),
            Err(AiAnalysisValidationError::UnknownEvidence(_))
        ));
    }

    #[test]
    fn rejects_profile_suggested_only_as_hypothesis() {
        let raw = valid_json().replace(r#""hypothesis":false"#, r#""hypothesis":true"#);
        assert!(matches!(
            parse_and_validate_builder_suggestion(&raw, &request()),
            Err(AiAnalysisValidationError::FactualClaimWithoutCitation(
                "rationale"
            ))
        ));
    }
}
