//! Configuração do único provedor MVP: um serviço de chat em loopback.
//!
//! Este módulo não faz requisições. Ele apenas fixa os limites que serão
//! usados pelo adaptador e impede, por construção, endpoints remotos e chaves
//! de API nesta fase.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Endpoint local compatível com a forma de chat usada pelo adaptador.
fn default_endpoint() -> String {
    "http://127.0.0.1:11434/v1/chat/completions".to_owned()
}

/// Timeout padrão em milissegundos.
fn default_timeout_ms() -> u64 {
    15_000
}

/// Limite padrão de contexto, alinhado ao inventário de documentação.
fn default_max_context_bytes() -> usize {
    262_144
}

/// Configuração explícita e validável do provedor local.
///
/// Não existe campo de chave ou credencial: o MVP só aceita loopback e qualquer
/// campo desconhecido é rejeitado na desserialização.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AiProviderConfig {
    /// URL completa do endpoint de chat, restrita a `localhost`/loopback.
    #[serde(default = "default_endpoint")]
    pub endpoint: String,
    /// Nome do modelo que o serviço local deve usar.
    #[serde(default)]
    pub model: String,
    /// Tempo máximo de espera por uma resposta, em milissegundos.
    #[serde(default = "default_timeout_ms")]
    pub timeout_ms: u64,
    /// Limite máximo de evidências e instruções enviadas, em bytes.
    #[serde(default = "default_max_context_bytes")]
    pub max_context_bytes: usize,
}

impl Default for AiProviderConfig {
    fn default() -> Self {
        Self {
            endpoint: default_endpoint(),
            model: String::new(),
            timeout_ms: default_timeout_ms(),
            max_context_bytes: default_max_context_bytes(),
        }
    }
}

/// Configuração recusada antes de qualquer requisição.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiConfigError {
    /// A URL não é HTTP ou contém caracteres inesperados.
    InvalidEndpoint,
    /// O endpoint aponta para fora da máquina.
    NonLoopbackEndpoint,
    /// Nenhum modelo foi informado.
    MissingModel,
    /// Timeout fora da faixa permitida.
    InvalidTimeout,
    /// Limite de contexto fora da faixa permitida.
    InvalidContextLimit,
}

impl fmt::Display for AiConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidEndpoint => "endpoint inválido; use uma URL HTTP simples",
            Self::NonLoopbackEndpoint => {
                "endpoint remoto não é permitido no MVP; use localhost, 127.0.0.1 ou ::1"
            }
            Self::MissingModel => "modelo não informado",
            Self::InvalidTimeout => "timeout deve estar entre 1000 e 300000 ms",
            Self::InvalidContextLimit => "limite de contexto deve estar entre 1024 e 1048576 bytes",
        };
        formatter.write_str(message)
    }
}

impl std::error::Error for AiConfigError {}

impl AiProviderConfig {
    /// Valida a configuração sem abrir conexão nem ler arquivos.
    pub fn validate(&self) -> Result<(), AiConfigError> {
        if self.endpoint.is_empty()
            || self.endpoint.len() > 512
            || self.endpoint.chars().any(char::is_whitespace)
            || self.endpoint.contains('@')
            || !self.endpoint.starts_with("http://")
        {
            return Err(AiConfigError::InvalidEndpoint);
        }
        if !is_loopback_endpoint(&self.endpoint) {
            return Err(AiConfigError::NonLoopbackEndpoint);
        }
        if self.model.trim().is_empty()
            || self.model.len() > 200
            || self.model.chars().any(char::is_control)
        {
            return Err(AiConfigError::MissingModel);
        }
        if !(1_000..=300_000).contains(&self.timeout_ms) {
            return Err(AiConfigError::InvalidTimeout);
        }
        if !(1_024..=1_048_576).contains(&self.max_context_bytes) {
            return Err(AiConfigError::InvalidContextLimit);
        }
        Ok(())
    }

    /// Indica se o endpoint pode ser usado pelo MVP local.
    pub fn is_loopback(&self) -> bool {
        is_loopback_endpoint(&self.endpoint)
    }
}

/// Reconhece apenas hosts loopback, ignorando porta e caminho.
fn is_loopback_endpoint(endpoint: &str) -> bool {
    let Some(rest) = endpoint.strip_prefix("http://") else {
        return false;
    };
    let authority = rest
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default()
        .to_owned();
    if authority.is_empty() {
        return false;
    }
    let host = authority
        .rsplit_once('@')
        .map_or(authority.as_str(), |(_, h)| h);
    let host = if let Some(after_bracket) = host.strip_prefix('[') {
        let Some((host, _)) = after_bracket.split_once(']') else {
            return false;
        };
        host
    } else {
        host.split(':').next().unwrap_or(host)
    };
    matches!(host, "localhost" | "127.0.0.1" | "::1")
}

#[cfg(test)]
mod tests {
    use super::{AiConfigError, AiProviderConfig};

    #[test]
    fn default_config_is_missing_only_the_model() {
        let config = AiProviderConfig::default();
        assert_eq!(config.validate(), Err(AiConfigError::MissingModel));
        assert!(config.is_loopback());
    }

    #[test]
    fn remote_and_tricky_endpoints_are_rejected() {
        let mut config = AiProviderConfig {
            model: "modelo-local".to_owned(),
            ..AiProviderConfig::default()
        };

        config.endpoint = "http://api.example.com/v1/chat/completions".to_owned();
        assert_eq!(config.validate(), Err(AiConfigError::NonLoopbackEndpoint));

        config.endpoint = "https://localhost/v1/chat/completions".to_owned();
        assert_eq!(config.validate(), Err(AiConfigError::InvalidEndpoint));

        config.endpoint = "http://localhost@api.example.com/v1".to_owned();
        assert_eq!(config.validate(), Err(AiConfigError::InvalidEndpoint));

        config.endpoint = "http://api.example.com@localhost/v1".to_owned();
        assert_eq!(config.validate(), Err(AiConfigError::InvalidEndpoint));
    }

    #[test]
    fn loopback_endpoints_and_explicit_limits_are_accepted() {
        let mut config = AiProviderConfig {
            model: "modelo-local".to_owned(),
            ..AiProviderConfig::default()
        };
        for endpoint in [
            "http://127.0.0.1:11434/v1/chat/completions",
            "http://localhost:8080/v1/chat/completions",
            "http://[::1]:8080/v1/chat/completions",
        ] {
            config.endpoint = endpoint.to_owned();
            assert_eq!(config.validate(), Ok(()), "{endpoint}");
        }
    }

    #[test]
    fn credentials_cannot_be_added_to_the_config() {
        let raw = r#"{"model":"m","api_key":"segredo"}"#;
        let error = serde_json::from_str::<AiProviderConfig>(raw).expect_err("api_key deve falhar");
        assert!(error.to_string().contains("api_key"));
    }
}
