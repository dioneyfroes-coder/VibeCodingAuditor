//! Validação da resposta do provedor antes de qualquer apresentação.
//!
//! A resposta é uma interpretação assistida, nunca um resultado determinístico.
//! Campos desconhecidos são rejeitados e toda citação precisa apontar para uma
//! evidência realmente enviada.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::request::AiRequest;

/// Tamanho máximo da resposta serializada, em bytes.
const MAX_RESPONSE_BYTES: usize = 65_536;
/// Número máximo de citações aceitas.
const MAX_CITATIONS: usize = 12;

/// Confiança qualitativa declarada pelo assistente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiConfidence {
    /// Evidência fraca ou contraditória.
    Low,
    /// Interpretação plausível, mas dependente de revisão.
    Medium,
    /// Evidência direta nos trechos fornecidos.
    High,
}

/// Citação verificável de uma evidência enviada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AiCitation {
    /// ID exato de `AiRequest.evidence`.
    pub evidence_id: String,
    /// Trecho literal presente na evidência.
    pub quote: String,
}

/// Interpretação assistida devolvida pelo adaptador.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AiResponse {
    /// Resumo curto em linguagem comum.
    pub summary: String,
    /// Interpretação fundamentada nas evidências.
    pub interpretation: String,
    /// Citações verificáveis, ordenadas pelo assistente.
    #[serde(default)]
    pub citations: Vec<AiCitation>,
    /// Ressalvas obrigatórias sobre o que a resposta não prova.
    #[serde(default)]
    pub limitations: Vec<String>,
    /// Confiança declarada pelo assistente.
    pub confidence: AiConfidence,
}

/// Resposta recusada pela validação local.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AiValidationError {
    /// Texto recebido não é JSON ou tem campos inesperados.
    InvalidJson(String),
    /// Campo obrigatório vazio.
    EmptyField(&'static str),
    /// Campo obrigatório grande demais.
    FieldTooLong(&'static str),
    /// Citação aponta para ID não enviado.
    UnknownEvidence(String),
    /// Aspas citadas não aparecem na evidência.
    QuoteNotInEvidence(String),
    /// Resposta excedeu o limite de tamanho.
    TooManyCitations,
    /// Nenhuma ressalva foi informada.
    MissingLimitations,
    /// Resposta serializada excedeu o limite.
    ResponseTooLarge,
}

impl fmt::Display for AiValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidJson(message) => write!(formatter, "JSON inválido: {message}"),
            Self::EmptyField(field) => write!(formatter, "campo vazio: {field}"),
            Self::FieldTooLong(field) => write!(formatter, "campo grande demais: {field}"),
            Self::UnknownEvidence(id) => write!(formatter, "evidência não enviada: {id}"),
            Self::QuoteNotInEvidence(id) => {
                write!(formatter, "aspas não encontradas na evidência: {id}")
            }
            Self::TooManyCitations => write!(formatter, "muitas citações; máximo {MAX_CITATIONS}"),
            Self::MissingLimitations => formatter.write_str("resposta sem limitações"),
            Self::ResponseTooLarge => {
                write!(formatter, "resposta excede {MAX_RESPONSE_BYTES} bytes")
            }
        }
    }
}

impl std::error::Error for AiValidationError {}

/// Interpreta o JSON e valida a resposta contra o pedido original.
pub fn parse_and_validate(raw: &str, request: &AiRequest) -> Result<AiResponse, AiValidationError> {
    let response: AiResponse = serde_json::from_str(raw)
        .map_err(|error| AiValidationError::InvalidJson(error.to_string()))?;
    response.validate(request)?;
    Ok(response)
}

impl AiResponse {
    /// Confere limites, campos obrigatórios e citações verificáveis.
    pub fn validate(&self, request: &AiRequest) -> Result<(), AiValidationError> {
        if self.summary.trim().is_empty() {
            return Err(AiValidationError::EmptyField("summary"));
        }
        if self.interpretation.trim().is_empty() {
            return Err(AiValidationError::EmptyField("interpretation"));
        }
        if self.summary.chars().count() > 2_000 {
            return Err(AiValidationError::FieldTooLong("summary"));
        }
        if self.interpretation.chars().count() > 12_000 {
            return Err(AiValidationError::FieldTooLong("interpretation"));
        }
        if self.citations.len() > MAX_CITATIONS {
            return Err(AiValidationError::TooManyCitations);
        }
        if self.limitations.is_empty() {
            return Err(AiValidationError::MissingLimitations);
        }
        for limitation in &self.limitations {
            if limitation.trim().is_empty() {
                return Err(AiValidationError::EmptyField("limitations"));
            }
            if limitation.chars().count() > 1_000 {
                return Err(AiValidationError::FieldTooLong("limitations"));
            }
        }
        for citation in &self.citations {
            if citation.evidence_id.trim().is_empty() || citation.quote.trim().is_empty() {
                return Err(AiValidationError::EmptyField("citations"));
            }
            let evidence = request
                .evidence
                .iter()
                .find(|item| item.id == citation.evidence_id)
                .ok_or_else(|| AiValidationError::UnknownEvidence(citation.evidence_id.clone()))?;
            if !evidence.text.contains(&citation.quote) {
                return Err(AiValidationError::QuoteNotInEvidence(
                    citation.evidence_id.clone(),
                ));
            }
        }
        let serialized = serde_json::to_string(self)
            .map_err(|error| AiValidationError::InvalidJson(error.to_string()))?;
        if serialized.len() > MAX_RESPONSE_BYTES {
            return Err(AiValidationError::ResponseTooLarge);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{AiConfidence, AiValidationError, parse_and_validate};
    use crate::config::AiProviderConfig;
    use crate::request::{
        AiBuildError, AiEvidence, AiEvidenceKind, AiRequest, SYSTEM_PROMPT, build_request,
    };
    use auditor_core::audit::discover_project;
    use std::path::PathBuf;

    fn fixture_request() -> AiRequest {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/projects/discovery_documentation");
        let report = discover_project(&root).expect("fixture deve ser descriptível");
        let config = AiProviderConfig {
            model: "modelo-local".to_owned(),
            ..AiProviderConfig::default()
        };
        build_request(&report, "Resuma a arquitetura.", &config).expect("pedido válido")
    }

    fn manual_request() -> AiRequest {
        AiRequest {
            schema_version: crate::request::AI_SCHEMA_VERSION,
            task: crate::request::AiTask::IntentImplementationComparison,
            model: "modelo-local".to_owned(),
            question: "Resuma.".to_owned(),
            system_prompt: SYSTEM_PROMPT.to_owned(),
            evidence: vec![AiEvidence {
                id: "doc:README.md#L1-L2".to_owned(),
                kind: AiEvidenceKind::Documentation,
                path: Some("README.md".to_owned()),
                lines: Some("L1-L2".to_owned()),
                text: "Linha um.\nLinha dois.".to_owned(),
            }],
            context_used_bytes: 128,
            max_context_bytes: 1_024,
            skipped_evidence: 0,
            limitations: Vec::new(),
        }
    }

    #[test]
    fn grounded_response_is_accepted() {
        let raw = r#"{
            "summary": "O projeto descreve módulos.",
            "interpretation": "Os trechos indicam separação em camadas.",
            "citations": [{"evidence_id":"doc:README.md#L1-L2","quote":"Linha dois."}],
            "limitations": ["Apenas os trechos fornecidos foram avaliados."],
            "confidence": "medium"
        }"#;
        let response = parse_and_validate(raw, &manual_request()).expect("resposta válida");
        assert_eq!(response.confidence, AiConfidence::Medium);
        assert_eq!(response.citations.len(), 1);
    }

    #[test]
    fn deterministic_fields_are_rejected() {
        let raw = r#"{
            "summary": "Resumo",
            "interpretation": "Interpretação",
            "rule_id": "regra.inventada",
            "limitations": ["Limitação"],
            "confidence": "low"
        }"#;
        let error = parse_and_validate(raw, &manual_request()).expect_err("campo deve falhar");
        assert!(matches!(error, AiValidationError::InvalidJson(_)));
        assert!(error.to_string().contains("rule_id"));
    }

    #[test]
    fn citations_must_exist_and_match_the_evidence() {
        let base = r#"{
            "summary": "Resumo",
            "interpretation": "Interpretação",
            "citations": [{"evidence_id":"doc:inexistente#L1-L2","quote":"Linha"}],
            "limitations": ["Limitação"],
            "confidence": "low"
        }"#;
        assert_eq!(
            parse_and_validate(base, &manual_request()).unwrap_err(),
            AiValidationError::UnknownEvidence("doc:inexistente#L1-L2".to_owned())
        );

        let wrong_quote = base
            .replace("doc:inexistente#L1-L2", "doc:README.md#L1-L2")
            .replace("\"quote\":\"Linha\"", "\"quote\":\"Linha tres\"");
        assert_eq!(
            parse_and_validate(&wrong_quote, &manual_request()).unwrap_err(),
            AiValidationError::QuoteNotInEvidence("doc:README.md#L1-L2".to_owned())
        );
    }

    #[test]
    fn limitations_are_obligatory() {
        let raw = r#"{
            "summary": "Resumo",
            "interpretation": "Interpretação",
            "citations": [],
            "limitations": [],
            "confidence": "high"
        }"#;
        assert_eq!(
            parse_and_validate(raw, &manual_request()).unwrap_err(),
            AiValidationError::MissingLimitations
        );
    }

    #[test]
    fn request_from_fixture_can_be_validated_with_a_real_evidence_id() {
        let request = fixture_request();
        let id = request
            .evidence
            .iter()
            .find(|item| item.id.starts_with("doc:"))
            .map(|item| item.id.clone())
            .expect("fixture deve ter documentação");
        let raw = format!(
            r#"{{
                "summary": "Resumo",
                "interpretation": "Interpretação",
                "citations": [{{"evidence_id":"{id}","quote":"texto inexistente 12345"}}],
                "limitations": ["Revisão humana necessária."],
                "confidence": "low"
            }}"#
        );
        let error = parse_and_validate(&raw, &request).unwrap_err();
        assert!(matches!(error, AiValidationError::QuoteNotInEvidence(_)));
    }

    #[test]
    fn build_error_is_not_confused_with_validation_error() {
        let config = AiProviderConfig {
            model: "modelo-local".to_owned(),
            ..AiProviderConfig::default()
        };
        assert!(matches!(
            build_request(
                &discover_project(
                    &PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                        .join("../../tests/fixtures/projects/discovery_documentation")
                )
                .expect("fixture"),
                "",
                &config
            ),
            Err(AiBuildError::EmptyQuestion)
        ));
    }
}
