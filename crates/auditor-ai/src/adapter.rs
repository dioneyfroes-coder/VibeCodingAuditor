//! Adaptador de chat em loopback, separado do núcleo determinístico.
//!
//! Nenhuma requisição acontece sem uma confirmação explícita construída por
//! `SendAuthorization::explicit()`. O transporte padrão usa HTTP, mas os testes
//! usam um transporte em memória e não abrem conexão.

use std::fmt;
use std::time::Duration;

use auditor_core::ai_context::mask_secrets;
use serde::Serialize;

use crate::analysis::{AiAnalysisValidationError, AssistedAnalysis, parse_and_validate_analysis};
use crate::builder_suggestion::{AssistedBuilderSuggestion, parse_and_validate_builder_suggestion};
use crate::config::{AiConfigError, AiProviderConfig};
use crate::request::{AiRequest, AiTask};
use crate::response::{AiResponse, AiValidationError, parse_and_validate};

/// Mensagem no formato comum de APIs de chat.
#[derive(Debug, Serialize)]
struct ChatMessage {
    role: &'static str,
    content: String,
}

/// Corpo enviado ao serviço local.
#[derive(Debug, Serialize)]
struct ChatBody {
    model: String,
    messages: Vec<ChatMessage>,
    temperature: f32,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    response_format: Option<serde_json::Value>,
}

/// Autorização explícita para um único envio.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SendAuthorization {
    confirmed: bool,
}

impl SendAuthorization {
    /// Constrói a autorização que deve existir somente após confirmação da pessoa.
    pub fn explicit() -> Self {
        Self { confirmed: true }
    }

    /// Indica se a confirmação existe.
    pub fn is_confirmed(self) -> bool {
        self.confirmed
    }
}

/// Falha previsível do adaptador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AiError {
    /// Configuração recusada antes do envio.
    Config(AiConfigError),
    /// Pedido não corresponde à configuração aprovada.
    RequestMismatch,
    /// Envio tentado sem confirmação explícita.
    SendNotAuthorized,
    /// Pessoa cancelou antes do envio.
    Cancelled,
    /// Serviço local não respondeu dentro do timeout.
    Timeout,
    /// Serviço recusou a autenticação, se houver.
    Authentication,
    /// Serviço local indisponível ou sobrecarregado.
    Unavailable(String),
    /// Erro HTTP com corpo de diagnóstico já mascarado.
    ProviderStatus {
        /// Código HTTP recebido.
        status: u16,
        /// Trecho curto e mascarado devolvido pelo serviço.
        body: String,
    },
    /// JSON recebido não passou na validação local.
    InvalidResponse(AiValidationError),
    /// Análise contextual recebida não passou na validação local.
    InvalidContextualResponse(AiAnalysisValidationError),
    /// Falha de transporte sem classificação mais específica.
    Transport(String),
}

impl fmt::Display for AiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(error) => write!(formatter, "configuração inválida: {error}"),
            Self::RequestMismatch => formatter.write_str("pedido não corresponde à configuração"),
            Self::SendNotAuthorized => formatter.write_str("envio exige confirmação explícita"),
            Self::Cancelled => formatter.write_str("envio cancelado pelo usuário"),
            Self::Timeout => formatter.write_str("tempo limite excedido"),
            Self::Authentication => formatter.write_str("autenticação recusada pelo serviço"),
            Self::Unavailable(message) => write!(formatter, "serviço indisponível: {message}"),
            Self::ProviderStatus { status, body } => {
                write!(formatter, "serviço respondeu {status}: {body}")
            }
            Self::InvalidResponse(error) => write!(formatter, "resposta inválida: {error}"),
            Self::InvalidContextualResponse(error) => {
                write!(formatter, "análise contextual inválida: {error}")
            }
            Self::Transport(message) => write!(formatter, "falha de transporte: {message}"),
        }
    }
}

impl std::error::Error for AiError {}

/// Fronteira de rede do adaptador, não exposta fora do crate.
pub(crate) trait ChatTransport: fmt::Debug {
    /// Envia o corpo já serializado e devolve o texto bruto da resposta.
    fn send(&self, endpoint: &str, timeout_ms: u64, body: &str) -> Result<String, AiError>;
}

/// Transporte HTTP usado em produção; endpoint restrito a loopback.
///
/// Envia o pedido no formato OpenAI de `/v1/chat/completions` e devolve somente
/// o texto de `choices[0].message.content`, que é o conteúdo validado contra o
/// schema solicitado. Os validadores nunca recebem o envelope HTTP inteiro.
#[derive(Debug, Default)]
pub(crate) struct LoopbackTransport;

impl ChatTransport for LoopbackTransport {
    fn send(&self, endpoint: &str, timeout_ms: u64, body: &str) -> Result<String, AiError> {
        ensure_rustls_crypto_provider();
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_millis(timeout_ms))
            .build()
            .map_err(|error| AiError::Transport(safe_excerpt(&error.to_string())))?;
        let response = client
            .post(endpoint)
            .header("content-type", "application/json")
            .body(body.to_owned())
            .send()
            .map_err(classify_reqwest)?;
        let status = response.status().as_u16();
        let text = response
            .text()
            .map_err(|error| AiError::Transport(safe_excerpt(&error.to_string())))?;
        if !(200..300).contains(&status) {
            return Err(classify_status(status, &text));
        }
        extract_chat_message_content(&text)
    }
}

/// Instala o provedor padrão do `rustls` quando o binário que unificou as
/// features do `reqwest` exige TLS mas ainda não configurou provedor.
///
/// O `tauri-plugin-updater` ativa `reqwest/rustls-no-provider` na desktop; sem
/// este passo `Client::builder().build()` entra em panic na thread interna do
/// `reqwest` e derruba o processo inteiro da aplicação. Respeita provedor já
/// instalado pelo processo e é seguro em chamadas concorrentes.
fn ensure_rustls_crypto_provider() {
    if rustls::crypto::CryptoProvider::get_default().is_none() {
        let _ = rustls::crypto::ring::default_provider().install_default();
    }
}

/// Extrai `choices[0].message.content` de uma resposta de chat compatível com
/// OpenAI, recusando envelope incompleto ou sem texto antes da validação.
fn extract_chat_message_content(text: &str) -> Result<String, AiError> {
    #[derive(serde::Deserialize)]
    struct ChatCompletionEnvelope {
        choices: Vec<ChatCompletionChoice>,
    }
    #[derive(serde::Deserialize)]
    struct ChatCompletionChoice {
        message: ChatCompletionMessage,
    }
    #[derive(serde::Deserialize)]
    struct ChatCompletionMessage {
        content: Option<String>,
    }

    let envelope: ChatCompletionEnvelope = serde_json::from_str(text).map_err(|error| {
        AiError::InvalidResponse(AiValidationError::InvalidJson(safe_excerpt(
            &error.to_string(),
        )))
    })?;
    envelope
        .choices
        .into_iter()
        .next()
        .and_then(|choice| choice.message.content)
        .ok_or_else(|| {
            AiError::InvalidResponse(AiValidationError::InvalidJson(
                "resposta do provedor sem choices[0].message.content em texto".to_owned(),
            ))
        })
}

/// Adaptador com configuração já validada e transporte interno.
#[derive(Debug)]
pub struct LocalChatAdapter {
    config: AiProviderConfig,
    transport: Box<dyn ChatTransport>,
}

impl LocalChatAdapter {
    /// Cria o adaptador padrão, sem abrir conexão.
    pub fn new(config: AiProviderConfig) -> Result<Self, AiError> {
        Self::with_transport(config, LoopbackTransport)
    }

    /// Cria o adaptador com um transporte interno, usado nos testes.
    pub(crate) fn with_transport<T: ChatTransport + 'static>(
        config: AiProviderConfig,
        transport: T,
    ) -> Result<Self, AiError> {
        config.validate().map_err(AiError::Config)?;
        Ok(Self {
            config,
            transport: Box::new(transport),
        })
    }

    /// Configuração validada usada pelo adaptador.
    pub fn config(&self) -> &AiProviderConfig {
        &self.config
    }

    /// Envia o pedido somente após confirmação explícita.
    pub fn analyze(
        &self,
        request: &AiRequest,
        authorization: SendAuthorization,
    ) -> Result<AiResponse, AiError> {
        self.analyze_with(request, authorization, || false)
    }

    /// Envia o pedido com uma função de cancelamento verificada antes da rede.
    ///
    /// O cancelamento durante uma requisição já iniciada não é suportado nesta
    /// fase; a interface deve bloquear novos envios enquanto uma execução está
    /// em andamento. O formato legado não envia `response_format`.
    pub fn analyze_with<C: FnMut() -> bool>(
        &self,
        request: &AiRequest,
        authorization: SendAuthorization,
        cancelled: C,
    ) -> Result<AiResponse, AiError> {
        let raw = self.send_prepared(request, authorization, None, cancelled)?;
        parse_and_validate(&raw, request).map_err(AiError::InvalidResponse)
    }

    /// Envia o pedido e valida a análise contextual estruturada, com identificação
    /// do provedor local, modelo e data da execução.
    pub fn analyze_contextual(
        &self,
        request: &AiRequest,
        authorization: SendAuthorization,
    ) -> Result<AssistedAnalysis, AiError> {
        if request.task == AiTask::BuilderProfileSuggestion {
            return Err(AiError::RequestMismatch);
        }
        let raw = self.send_prepared(
            request,
            authorization,
            Some(contextual_response_format(request.task)),
            || false,
        )?;
        let analysis = parse_and_validate_analysis(&raw, request, request.task)
            .map_err(AiError::InvalidContextualResponse)?;
        Ok(AssistedAnalysis::local(
            analysis,
            request.model.clone(),
            std::time::SystemTime::now(),
        ))
    }

    /// Solicita uma sugestão de perfil ao Builder, validada e identificada localmente.
    pub fn analyze_builder_suggestion(
        &self,
        request: &AiRequest,
        authorization: SendAuthorization,
    ) -> Result<AssistedBuilderSuggestion, AiError> {
        if request.task != AiTask::BuilderProfileSuggestion {
            return Err(AiError::RequestMismatch);
        }
        let raw = self.send_prepared(
            request,
            authorization,
            Some(builder_response_format()),
            || false,
        )?;
        let suggestion = parse_and_validate_builder_suggestion(&raw, request)
            .map_err(AiError::InvalidContextualResponse)?;
        Ok(AssistedBuilderSuggestion::local(
            suggestion,
            request.model.clone(),
            std::time::SystemTime::now(),
        ))
    }

    fn send_prepared<C: FnMut() -> bool>(
        &self,
        request: &AiRequest,
        authorization: SendAuthorization,
        response_format: Option<serde_json::Value>,
        mut cancelled: C,
    ) -> Result<String, AiError> {
        if !authorization.is_confirmed() {
            return Err(AiError::SendNotAuthorized);
        }
        if cancelled() {
            return Err(AiError::Cancelled);
        }
        self.config.validate().map_err(AiError::Config)?;
        if !self.config.is_loopback() || request.model != self.config.model {
            return Err(AiError::RequestMismatch);
        }
        if request.evidence.is_empty() {
            return Err(AiError::RequestMismatch);
        }

        let body = chat_body(request, response_format)?;
        self.transport
            .send(&self.config.endpoint, self.config.timeout_ms, &body)
    }
}

/// Monta o corpo compatível com API de chat sem incluir credenciais.
///
/// `response_format` (quando presente) pede saída `json_schema`, que o servidor
/// local converte em gramática GBNF na decodificação. Ele não altera mensagens,
/// `Schema: v1` nem temperatura, e nunca substitui os validadores locais.
fn chat_body(
    request: &AiRequest,
    response_format: Option<serde_json::Value>,
) -> Result<String, AiError> {
    let evidence = serde_json::to_string(&request.evidence)
        .map_err(|error| AiError::Transport(safe_excerpt(&error.to_string())))?;
    let user_content = format!(
        "Schema: v{}\nTarefa: {}\nPergunta: {}\n\nEvidências autorizadas (JSON):\n{evidence}\n\nRessalvas:\n{}",
        request.schema_version,
        serde_json::to_string(&request.task).unwrap_or_else(|_| "desconhecida".to_owned()),
        request.question,
        request.limitations.join("\n")
    );
    let body = ChatBody {
        model: request.model.clone(),
        messages: vec![
            ChatMessage {
                role: "system",
                content: request.system_prompt.clone(),
            },
            ChatMessage {
                role: "user",
                content: user_content,
            },
        ],
        temperature: 0.1,
        stream: false,
        response_format,
    };
    serde_json::to_string(&body)
        .map_err(|error| AiError::Transport(safe_excerpt(&error.to_string())))
}

/// Nome serializado de `AiTask`, espelhando `serde(rename_all = "snake_case")`.
fn task_name(task: AiTask) -> &'static str {
    match task {
        AiTask::DocumentSummary => "document_summary",
        AiTask::PatternRecognition => "pattern_recognition",
        AiTask::IntentImplementationComparison => "intent_implementation_comparison",
        AiTask::BuilderProfileSuggestion => "builder_profile_suggestion",
    }
}

/// Schema JSON de `AiClaim` com as três chaves exigidas pelo `prompt v2`.
///
/// Continuam a cargo do validador local: existência de `evidence_ids` no pedido,
/// evidência mínima em afirmação factual e regra de `hypothesis` em `hypotheses`.
fn claim_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "properties": {
            "text": { "type": "string", "minLength": 1 },
            "evidence_ids": {
                "type": "array",
                "items": { "type": "string" }
            },
            "hypothesis": { "type": "boolean" }
        },
        "required": ["text", "evidence_ids", "hypothesis"],
        "additionalProperties": false
    })
}

/// Lista possivelmente vazia de afirmações (`AiClaim`).
fn claim_array_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "array",
        "items": claim_schema()
    })
}

/// Lista de textos não vazios que admite lista vazia (`next_steps`, `open_questions`).
fn text_array_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "array",
        "items": { "type": "string", "minLength": 1 }
    })
}

/// `limitations` com ao menos um texto não vazio, como exige o validador local.
fn limitations_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "array",
        "minItems": 1,
        "items": { "type": "string", "minLength": 1 }
    })
}

/// `response_format` (`json_schema`) para a análise contextual de 14 chaves.
///
/// `sources` omite `path` e `lines` de propósito: o `prompt v2` manda omiti-los e
/// o validador local só confere esses campos quando presentes. As chaves saem em
/// ordem alfabética (o `serde_json` do workspace não ativa `preserve_order`), o
/// que é válido para o `serde` e não viola o prompt.
fn contextual_response_format(task: AiTask) -> serde_json::Value {
    serde_json::json!({
        "type": "json_schema",
        "json_schema": {
            "name": "ai_contextual_analysis",
            "strict": true,
            "schema": {
                "type": "object",
                "properties": {
                    "schema_version": { "const": 1 },
                    "task": { "const": task_name(task) },
                    "project_summary": claim_array_schema(),
                    "declared_architecture": claim_array_schema(),
                    "observed_structure": claim_array_schema(),
                    "compatibilities": claim_array_schema(),
                    "divergences": claim_array_schema(),
                    "hypotheses": claim_array_schema(),
                    "risks": claim_array_schema(),
                    "next_steps": text_array_schema(),
                    "open_questions": text_array_schema(),
                    "sources": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "evidence_id": { "type": "string" },
                                "kind": {
                                    "type": "string",
                                    "enum": ["documentation", "deterministic_fact"]
                                },
                                "quote": { "type": "string", "minLength": 1 }
                            },
                            "required": ["evidence_id", "kind", "quote"],
                            "additionalProperties": false
                        }
                    },
                    "limitations": limitations_schema(),
                    "confidence": {
                        "type": "string",
                        "enum": ["low", "medium", "high"]
                    }
                },
                "required": [
                    "schema_version",
                    "task",
                    "project_summary",
                    "declared_architecture",
                    "observed_structure",
                    "compatibilities",
                    "divergences",
                    "hypotheses",
                    "risks",
                    "next_steps",
                    "open_questions",
                    "sources",
                    "limitations",
                    "confidence"
                ],
                "additionalProperties": false
            }
        }
    })
}

/// `response_format` (`json_schema`) para a sugestão de perfil do Builder (5 chaves).
///
/// `profile` aceita somente `BUILDER_PROFILES` ou `null`, e `rationale` tem ao
/// menos um item. O acoplamento entre `profile` e `rationale` (`hypothesis`,
/// `evidence_ids` ou texto de desconhecimento) continua só no validador local.
fn builder_response_format() -> serde_json::Value {
    serde_json::json!({
        "type": "json_schema",
        "json_schema": {
            "name": "ai_builder_suggestion",
            "strict": true,
            "schema": {
                "type": "object",
                "properties": {
                    "schema_version": { "const": 1 },
                    "task": { "const": "builder_profile_suggestion" },
                    "profile": {
                        "enum": [
                            "modular_monolith",
                            "layered_monolith",
                            "clean_hexagonal",
                            null
                        ]
                    },
                    "rationale": {
                        "type": "array",
                        "minItems": 1,
                        "items": claim_schema()
                    },
                    "limitations": limitations_schema()
                },
                "required": [
                    "schema_version",
                    "task",
                    "profile",
                    "rationale",
                    "limitations"
                ],
                "additionalProperties": false
            }
        }
    })
}

/// Classifica falhas do cliente HTTP sem revelar o corpo da requisição.
fn classify_reqwest(error: reqwest::Error) -> AiError {
    if error.is_timeout() {
        AiError::Timeout
    } else if error.is_connect() {
        AiError::Unavailable(safe_excerpt(&error.to_string()))
    } else {
        AiError::Transport(safe_excerpt(&error.to_string()))
    }
}

/// Classifica códigos HTTP com resposta curta e mascarada.
fn classify_status(status: u16, body: &str) -> AiError {
    let excerpt = safe_excerpt(body);
    match status {
        401 | 403 => AiError::Authentication,
        429 | 500..=599 => AiError::Unavailable(excerpt),
        _ => AiError::ProviderStatus {
            status,
            body: excerpt,
        },
    }
}

/// Reduz e mascara diagnósticos antes de registrar qualquer erro.
fn safe_excerpt(text: &str) -> String {
    let masked = mask_secrets(text);
    let mut excerpt: String = masked.chars().take(512).collect();
    if masked.chars().count() > 512 {
        excerpt.push('…');
    }
    excerpt
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::path::PathBuf;
    use std::rc::Rc;

    use auditor_core::audit::discover_project;

    use super::{
        AiError, ChatTransport, LocalChatAdapter, SendAuthorization, classify_status,
        extract_chat_message_content, task_name,
    };
    use crate::analysis::{AI_ANALYSIS_SCHEMA_VERSION, AiAnalysisValidationError};
    use crate::builder_suggestion::BUILDER_PROFILES;
    use crate::config::AiConfigError;
    use crate::request::{AI_PROMPT_VERSION, AI_SCHEMA_VERSION, AiRequest, AiTask, build_request};
    use crate::response::AiConfidence;

    #[derive(Debug)]
    struct CapturingTransport {
        reply: String,
        captured: Rc<RefCell<Option<String>>>,
    }

    impl CapturingTransport {
        fn new(reply: String) -> Self {
            Self {
                reply,
                captured: Rc::new(RefCell::new(None)),
            }
        }

        fn handle(&self) -> Rc<RefCell<Option<String>>> {
            Rc::clone(&self.captured)
        }
    }

    impl ChatTransport for CapturingTransport {
        fn send(&self, _endpoint: &str, _timeout_ms: u64, body: &str) -> Result<String, AiError> {
            *self.captured.borrow_mut() = Some(body.to_owned());
            Ok(self.reply.clone())
        }
    }

    fn config() -> crate::config::AiProviderConfig {
        crate::config::AiProviderConfig {
            model: "modelo-local".to_owned(),
            ..crate::config::AiProviderConfig::default()
        }
    }

    fn request() -> AiRequest {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/projects/discovery_documentation");
        let report = discover_project(&root).expect("fixture deve ser descriptível");
        build_request(&report, "A documentação contradiz o código?", &config())
            .expect("pedido deve ser montado")
    }

    fn reply(request: &AiRequest) -> String {
        let evidence = request
            .evidence
            .iter()
            .find(|item| item.id.starts_with("doc:"))
            .expect("fixture deve ter documentação");
        let quote = evidence
            .text
            .lines()
            .next()
            .expect("evidência deve ter texto")
            .to_owned();
        format!(
            r#"{{
                "summary": "Resumo fundamentado.",
                "interpretation": "Interpretação assistida.",
                "citations": [{{"evidence_id":"{}","quote":"{}"}}],
                "limitations": ["Revisão humana necessária."],
                "confidence": "medium"
            }}"#,
            evidence.id,
            quote.replace('\\', "\\\\").replace('"', "\\\"")
        )
    }

    #[test]
    fn send_without_explicit_authorization_is_refused() {
        let transport = CapturingTransport::new(reply(&request()));
        let adapter =
            LocalChatAdapter::with_transport(config(), transport).expect("configuração válida");
        let result = adapter.analyze(&request(), SendAuthorization::default());
        assert_eq!(result, Err(AiError::SendNotAuthorized));
        assert!(adapter.config().is_loopback());
    }

    #[test]
    fn authorized_request_sends_only_prepared_evidence_and_validates_answer() {
        let request = request();
        let raw = reply(&request);
        let transport = CapturingTransport::new(raw);
        let captured = transport.handle();
        let adapter =
            LocalChatAdapter::with_transport(config(), transport).expect("configuração válida");
        let response = adapter
            .analyze(&request, SendAuthorization::explicit())
            .expect("resposta válida");

        assert_eq!(response.confidence, AiConfidence::Medium);
        let captured = captured.borrow();
        let body = captured
            .as_deref()
            .expect("transporte deve capturar o corpo");
        assert!(body.contains("system"));
        assert!(body.contains("Não execute comandos"));
        assert!(body.contains("Evidências autorizadas"));
        assert!(!body.contains("abc123"));
        assert!(!body.contains("api_key"));
    }

    fn contextual_reply(request: &AiRequest) -> String {
        let evidence = request
            .evidence
            .iter()
            .find(|item| item.id.starts_with("doc:"))
            .expect("fixture deve ter documentação");
        let quote = evidence
            .text
            .lines()
            .next()
            .expect("evidência deve ter texto")
            .to_owned();
        format!(
            r#"{{
                "schema_version": 1,
                "task": "intent_implementation_comparison",
                "project_summary": [{{"text":"A documentação declara o objetivo.","evidence_ids":["{}"],"hypothesis":false}}],
                "declared_architecture": [{{"text":"Declara padrão arquitetural.","evidence_ids":["{}"],"hypothesis":false}}],
                "observed_structure": [{{"text":"Fatos determinísticos resumidos.","evidence_ids":["fact:report"],"hypothesis":false}}],
                "compatibilities": [],
                "divergences": [],
                "hypotheses": [{{"text":"Pode haver lacuna fora dos trechos.","evidence_ids":[],"hypothesis":true}}],
                "risks": [],
                "next_steps": ["Revisar os trechos selecionados."],
                "open_questions": ["Há documentação complementar?"],
                "sources": [{{"evidence_id":"{}","path":"{}","lines":"{}","kind":"documentation","quote":"{}"}}],
                "limitations": ["Interpretação assistida; revisar manualmente."],
                "confidence": "medium"
            }}"#,
            evidence.id,
            evidence.id,
            evidence.id,
            evidence
                .path
                .as_deref()
                .unwrap_or_default()
                .replace('\\', "\\\\"),
            evidence
                .lines
                .as_deref()
                .unwrap_or_default()
                .replace('\\', "\\\\"),
            quote.replace('\\', "\\\\").replace('"', "\\\"")
        )
    }

    #[test]
    fn contextual_analysis_carries_provider_model_and_date() {
        let request = request();
        let raw = contextual_reply(&request);
        let transport = CapturingTransport::new(raw);
        let captured = transport.handle();
        let adapter =
            LocalChatAdapter::with_transport(config(), transport).expect("configuração válida");
        let assisted = adapter
            .analyze_contextual(&request, SendAuthorization::explicit())
            .expect("análise válida");

        assert_eq!(assisted.provider, "local_chat_loopback");
        assert_eq!(assisted.model, "modelo-local");
        assert!(assisted.executed_at_epoch_seconds > 0);
        assert_eq!(assisted.analysis.schema_version, 1);
        assert!(!assisted.analysis.sources[0].quote.is_empty());
        let body = captured.borrow();
        let body = body.as_deref().expect("corpo capturado");
        assert!(body.contains("Schema: v1"));
        assert!(body.contains("schema_version=1"));
        assert!(!body.contains("abc123"));
        assert!(!body.contains("api_key"));
    }

    #[test]
    fn contextual_analysis_requires_explicit_authorization() {
        let request = request();
        let transport = CapturingTransport::new(contextual_reply(&request));
        let adapter =
            LocalChatAdapter::with_transport(config(), transport).expect("configuração válida");
        assert_eq!(
            adapter.analyze_contextual(&request, SendAuthorization::default()),
            Err(AiError::SendNotAuthorized)
        );
    }

    #[test]
    fn invalid_contextual_analysis_does_not_replace_deterministic_result() {
        let request = request();
        let transport = CapturingTransport::new(r#"{"schema_version":1}"#.to_owned());
        let adapter =
            LocalChatAdapter::with_transport(config(), transport).expect("configuração válida");
        assert!(matches!(
            adapter.analyze_contextual(&request, SendAuthorization::explicit()),
            Err(AiError::InvalidContextualResponse(
                AiAnalysisValidationError::InvalidJson(_)
            ))
        ));
    }

    #[test]
    fn builder_suggestion_is_validated_and_identified_locally() {
        let mut request = request();
        request.task = AiTask::BuilderProfileSuggestion;
        let evidence = request.evidence[0].clone();
        let raw = format!(
            r#"{{
                "schema_version": 1,
                "task": "builder_profile_suggestion",
                "profile": "clean_hexagonal",
                "rationale": [{{"text":"Declara padrão arquitetural.","evidence_ids":["{}"],"hypothesis":false}}],
                "limitations": ["Sugestão assistida; confirmar manualmente."]
            }}"#,
            evidence.id
        );
        let transport = CapturingTransport::new(raw);
        let captured = transport.handle();
        let adapter =
            LocalChatAdapter::with_transport(config(), transport).expect("configuração válida");
        let assisted = adapter
            .analyze_builder_suggestion(&request, SendAuthorization::explicit())
            .expect("sugestão válida");

        assert_eq!(assisted.provider, "local_chat_loopback");
        assert_eq!(assisted.model, "modelo-local");
        assert!(assisted.executed_at_epoch_seconds > 0);
        assert_eq!(
            assisted.suggestion.profile.as_deref(),
            Some("clean_hexagonal")
        );
        let body = captured.borrow();
        assert!(
            body.as_deref()
                .expect("corpo capturado")
                .contains("Schema: v1")
        );
    }

    #[test]
    fn contextual_response_format_is_sent_without_changing_prompt_or_fingerprint() {
        let request = request();
        let fingerprint_before = request.fingerprint();
        let transport = CapturingTransport::new(contextual_reply(&request));
        let captured = transport.handle();
        let adapter =
            LocalChatAdapter::with_transport(config(), transport).expect("configuração válida");
        adapter
            .analyze_contextual(&request, SendAuthorization::explicit())
            .expect("análise válida");

        let body = captured.borrow();
        let sent: serde_json::Value =
            serde_json::from_str(body.as_deref().expect("corpo capturado"))
                .expect("corpo enviado é JSON");

        assert_eq!(AI_PROMPT_VERSION, 2);
        assert_eq!(AI_SCHEMA_VERSION, 1);
        assert_eq!(AI_ANALYSIS_SCHEMA_VERSION, 1);
        assert_eq!(request.fingerprint(), fingerprint_before);
        assert_eq!(sent["temperature"], serde_json::json!(0.1));
        assert_eq!(sent["stream"], serde_json::json!(false));
        assert_eq!(sent["messages"].as_array().map(Vec::len), Some(2));
        assert_eq!(
            sent["messages"][0]["content"],
            serde_json::json!(request.system_prompt)
        );
        let user_text = sent["messages"][1]["content"]
            .as_str()
            .expect("mensagem de usuário em texto");
        assert!(user_text.starts_with("Schema: v1\n"));
        assert!(!user_text.contains("response_format"));

        assert_eq!(
            sent["response_format"]["type"],
            serde_json::json!("json_schema")
        );
        let wrapper = &sent["response_format"]["json_schema"];
        assert_eq!(wrapper["name"], serde_json::json!("ai_contextual_analysis"));
        assert_eq!(wrapper["strict"], serde_json::json!(true));

        let schema = &wrapper["schema"];
        assert_eq!(schema["type"], serde_json::json!("object"));
        assert_eq!(schema["additionalProperties"], serde_json::json!(false));
        let props = schema["properties"].as_object().expect("properties objeto");
        let required = schema["required"].as_array().expect("required array");
        assert_eq!(props.len(), 14);
        assert_eq!(required.len(), 14);
        for key in [
            "schema_version",
            "task",
            "project_summary",
            "declared_architecture",
            "observed_structure",
            "compatibilities",
            "divergences",
            "hypotheses",
            "risks",
            "next_steps",
            "open_questions",
            "sources",
            "limitations",
            "confidence",
        ] {
            assert!(props.contains_key(key), "propriedade ausente: {key}");
            assert!(
                required.contains(&serde_json::json!(key)),
                "required ausente: {key}"
            );
        }

        assert_eq!(props["schema_version"], serde_json::json!({"const": 1}));
        assert_eq!(
            props["task"],
            serde_json::json!({"const": "intent_implementation_comparison"})
        );
        assert_eq!(
            props["confidence"]["enum"],
            serde_json::json!(["low", "medium", "high"])
        );
        assert_eq!(props["limitations"]["minItems"], serde_json::json!(1));
        assert!(props["next_steps"].get("minItems").is_none());
        assert!(props["open_questions"].get("minItems").is_none());

        for field in [
            "project_summary",
            "declared_architecture",
            "observed_structure",
            "compatibilities",
            "divergences",
            "hypotheses",
            "risks",
        ] {
            let item = &props[field]["items"];
            assert_eq!(props[field]["type"], serde_json::json!("array"));
            assert!(props[field].get("minItems").is_none());
            assert_eq!(item["additionalProperties"], serde_json::json!(false));
            assert_eq!(item["properties"].as_object().map(|m| m.len()), Some(3));
            assert_eq!(
                item["required"],
                serde_json::json!(["text", "evidence_ids", "hypothesis"])
            );
            assert_eq!(
                item["properties"]["hypothesis"]["type"],
                serde_json::json!("boolean")
            );
            assert_eq!(
                item["properties"]["evidence_ids"]["type"],
                serde_json::json!("array")
            );
        }

        let source_item = &props["sources"]["items"];
        assert_eq!(
            source_item["additionalProperties"],
            serde_json::json!(false)
        );
        assert_eq!(
            source_item["properties"].as_object().map(|m| m.len()),
            Some(3)
        );
        assert_eq!(
            source_item["required"],
            serde_json::json!(["evidence_id", "kind", "quote"])
        );
        assert!(source_item["properties"].get("path").is_none());
        assert!(source_item["properties"].get("lines").is_none());
        assert_eq!(
            source_item["properties"]["kind"]["enum"],
            serde_json::json!(["documentation", "deterministic_fact"])
        );
    }

    #[test]
    fn builder_response_format_matches_profiles_and_strict_local_rules() {
        let request = {
            let mut request = request();
            request.task = AiTask::BuilderProfileSuggestion;
            request
        };
        let raw = r#"{
            "schema_version": 1,
            "task": "builder_profile_suggestion",
            "profile": null,
            "rationale": [{"text":"Não foi possível determinar o perfil.","evidence_ids":[],"hypothesis":true}],
            "limitations": ["Sugestão assistida; confirmar manualmente."]
        }"#
        .to_owned();
        let transport = CapturingTransport::new(raw);
        let captured = transport.handle();
        let adapter =
            LocalChatAdapter::with_transport(config(), transport).expect("configuração válida");
        adapter
            .analyze_builder_suggestion(&request, SendAuthorization::explicit())
            .expect("sugestão com profile null válida");

        let body = captured.borrow();
        let sent: serde_json::Value =
            serde_json::from_str(body.as_deref().expect("corpo capturado"))
                .expect("corpo enviado é JSON");
        assert_eq!(
            sent["response_format"]["type"],
            serde_json::json!("json_schema")
        );
        assert_eq!(
            sent["response_format"]["json_schema"]["name"],
            serde_json::json!("ai_builder_suggestion")
        );
        let schema = &sent["response_format"]["json_schema"]["schema"];
        assert_eq!(schema["additionalProperties"], serde_json::json!(false));
        let props = schema["properties"].as_object().expect("properties objeto");
        assert_eq!(props.len(), 5);
        assert_eq!(schema["required"].as_array().map(Vec::len), Some(5));
        assert_eq!(props["schema_version"], serde_json::json!({"const": 1}));
        assert_eq!(
            props["task"],
            serde_json::json!({"const": "builder_profile_suggestion"})
        );

        let profile_enum = props["profile"]["enum"]
            .as_array()
            .expect("enum de profile array");
        assert_eq!(profile_enum.len(), BUILDER_PROFILES.len() + 1);
        assert!(profile_enum.contains(&serde_json::Value::Null));
        for profile in BUILDER_PROFILES {
            assert!(profile_enum.contains(&serde_json::json!(profile)));
        }

        assert_eq!(props["rationale"]["type"], serde_json::json!("array"));
        assert_eq!(props["rationale"]["minItems"], serde_json::json!(1));
        assert_eq!(
            props["rationale"]["items"]["additionalProperties"],
            serde_json::json!(false)
        );
        assert_eq!(props["limitations"]["minItems"], serde_json::json!(1));
    }

    #[test]
    fn legacy_analyze_does_not_send_response_format() {
        let request = request();
        let transport = CapturingTransport::new(reply(&request));
        let captured = transport.handle();
        let adapter =
            LocalChatAdapter::with_transport(config(), transport).expect("configuração válida");
        adapter
            .analyze(&request, SendAuthorization::explicit())
            .expect("resposta legada válida");

        let body = captured.borrow();
        let sent: serde_json::Value =
            serde_json::from_str(body.as_deref().expect("corpo capturado"))
                .expect("corpo enviado é JSON");
        assert!(sent.get("response_format").is_none());
        assert_eq!(sent["temperature"], serde_json::json!(0.1));
        assert_eq!(sent["stream"], serde_json::json!(false));
    }

    #[test]
    fn task_name_matches_serde_task_serialization() {
        for task in [
            AiTask::DocumentSummary,
            AiTask::PatternRecognition,
            AiTask::IntentImplementationComparison,
            AiTask::BuilderProfileSuggestion,
        ] {
            assert_eq!(
                serde_json::to_value(task).expect("task serializável"),
                serde_json::json!(task_name(task))
            );
        }
    }

    #[test]
    fn response_format_does_not_replace_strict_local_semantic_validation() {
        let request = request();

        let mut bad_quote: serde_json::Value =
            serde_json::from_str(&contextual_reply(&request)).expect("json válido");
        bad_quote["sources"][0]["quote"] =
            serde_json::json!("trecho que nao existe em nenhuma evidencia");
        let transport =
            CapturingTransport::new(serde_json::to_string(&bad_quote).expect("serializar json"));
        let captured = transport.handle();
        let adapter =
            LocalChatAdapter::with_transport(config(), transport).expect("configuração válida");
        let quote_error = adapter
            .analyze_contextual(&request, SendAuthorization::explicit())
            .expect_err("quote fora da evidência deve continuar reprovado");
        assert!(matches!(
            quote_error,
            AiError::InvalidContextualResponse(AiAnalysisValidationError::QuoteNotInEvidence(_))
        ));
        {
            let body = captured.borrow();
            let sent: serde_json::Value =
                serde_json::from_str(body.as_deref().expect("corpo capturado"))
                    .expect("corpo enviado é JSON");
            assert_eq!(
                sent["response_format"]["type"],
                serde_json::json!("json_schema")
            );
        }

        let mut no_evidence: serde_json::Value =
            serde_json::from_str(&contextual_reply(&request)).expect("json válido");
        no_evidence["project_summary"][0]["evidence_ids"] = serde_json::json!([]);
        let transport =
            CapturingTransport::new(serde_json::to_string(&no_evidence).expect("serializar json"));
        let adapter =
            LocalChatAdapter::with_transport(config(), transport).expect("configuração válida");
        let evidence_error = adapter
            .analyze_contextual(&request, SendAuthorization::explicit())
            .expect_err("fato sem evidência deve continuar reprovado");
        assert!(matches!(
            evidence_error,
            AiError::InvalidContextualResponse(AiAnalysisValidationError::MissingEvidence(
                "project_summary"
            ))
        ));
    }

    #[test]
    fn request_fingerprint_changes_with_evidence_or_question() {
        let request = request();
        let mut changed = request.clone();
        changed.question = "Outra pergunta.".to_owned();
        assert_eq!(request.fingerprint(), request.clone().fingerprint());
        assert_ne!(request.fingerprint(), changed.fingerprint());
    }

    #[test]
    fn cancellation_before_send_is_predictable() {
        let adapter =
            LocalChatAdapter::with_transport(config(), CapturingTransport::new(String::new()))
                .expect("configuração válida");
        let result = adapter.analyze_with(&request(), SendAuthorization::explicit(), || true);
        assert_eq!(result, Err(AiError::Cancelled));
    }

    #[test]
    fn remote_endpoint_is_refused_at_construction() {
        let config = crate::config::AiProviderConfig {
            endpoint: "http://api.example.com/v1/chat/completions".to_owned(),
            ..config()
        };
        assert_eq!(
            LocalChatAdapter::with_transport(config, CapturingTransport::new(String::new())).err(),
            Some(AiError::Config(AiConfigError::NonLoopbackEndpoint))
        );
    }

    #[test]
    fn chat_envelope_content_is_extracted_and_envelope_errors_are_masked() {
        let extracted = extract_chat_message_content(
            r#"{"id":"chatcmpl-1","object":"chat.completion","usage":{"total_tokens":10},"choices":[{"index":0,"message":{"role":"assistant","content":"{\"schema_version\":1}"}}]}"#,
        )
        .expect("envelope válido");
        assert_eq!(extracted, "{\"schema_version\":1}");

        assert!(matches!(
            extract_chat_message_content(r#"{"id":"x","choices":[]}"#),
            Err(AiError::InvalidResponse(_))
        ));
        assert!(matches!(
            extract_chat_message_content(r#"{"choices":[{"message":{"content":null}}]}"#),
            Err(AiError::InvalidResponse(_))
        ));

        let long_error =
            extract_chat_message_content("corpo invalido password = segredo-super-secreto")
                .expect_err("corpo fora do protocolo deve falhar");
        assert!(matches!(long_error, AiError::InvalidResponse(_)));
        assert!(!format!("{long_error:?}").contains("segredo-super-secreto"));
    }

    #[test]
    fn status_errors_are_classified_without_raw_secrets() {
        assert_eq!(classify_status(401, "sem acesso"), AiError::Authentication);
        assert!(matches!(
            classify_status(503, "indisponível"),
            AiError::Unavailable(_)
        ));
        assert_eq!(
            classify_status(400, "password = abc123"),
            AiError::ProviderStatus {
                status: 400,
                body: "password = [valor oculto]".to_owned()
            }
        );
    }

    #[test]
    fn truncated_or_invalid_json_fails_predictably() {
        let mut cfg = config();
        cfg.model = "modelo-local".to_owned();
        let transport = CapturingTransport::new(
            "{\"choices\":[{\"message\":{\"content\":\"{truncado\"}}]}".to_owned(),
        );
        let adapter = LocalChatAdapter::with_transport(cfg, transport).expect("config");
        let error = adapter
            .analyze(&request(), SendAuthorization::explicit())
            .expect_err("json truncado deve falhar");
        assert!(matches!(error, AiError::InvalidResponse(_)));

        let mut cfg = config();
        cfg.model = "modelo-local".to_owned();
        let transport = CapturingTransport::new("{\"choices\":[]}".to_owned());
        let adapter = LocalChatAdapter::with_transport(cfg, transport).expect("config");
        let error = adapter
            .analyze(&request(), SendAuthorization::explicit())
            .expect_err("resposta sem conteúdo deve falhar");
        assert!(matches!(error, AiError::InvalidResponse(_)));
    }

    #[test]
    fn request_body_has_no_tools_or_filesystem_access() {
        let mut cfg = config();
        cfg.model = "modelo-local".to_owned();
        let transport = CapturingTransport::new(reply(&request()));
        let captured = transport.handle();
        let adapter = LocalChatAdapter::with_transport(cfg, transport).expect("config");
        adapter
            .analyze(&request(), SendAuthorization::explicit())
            .expect("resposta válida");
        let body = captured.borrow().clone().expect("captured");
        let json: serde_json::Value = serde_json::from_str(&body).expect("json");
        assert!(json.get("tools").is_none());
        assert!(json.get("tool_choice").is_none());
        assert!(json.get("functions").is_none());
        assert!(json.get("function_call").is_none());
        let serialized = body.to_lowercase();
        assert!(!serialized.contains("filesystem"));
        assert!(!serialized.contains("terminal"));
    }

    #[test]
    fn connection_and_timeout_errors_are_classified() {
        #[derive(Debug)]
        struct ErrTransport;
        impl ChatTransport for ErrTransport {
            fn send(
                &self,
                _endpoint: &str,
                _timeout_ms: u64,
                _body: &str,
            ) -> Result<String, AiError> {
                Err(AiError::Unavailable("conexao recusada".to_owned()))
            }
        }
        let mut cfg = config();
        cfg.model = "modelo-local".to_owned();
        let adapter = LocalChatAdapter::with_transport(cfg, ErrTransport).expect("config");
        let error = adapter
            .analyze(&request(), SendAuthorization::explicit())
            .expect_err("conexão deve falhar");
        assert!(matches!(error, AiError::Unavailable(_)));

        #[derive(Debug)]
        struct TimeoutTransport;
        impl ChatTransport for TimeoutTransport {
            fn send(
                &self,
                _endpoint: &str,
                _timeout_ms: u64,
                _body: &str,
            ) -> Result<String, AiError> {
                Err(AiError::Timeout)
            }
        }
        let mut cfg = config();
        cfg.model = "modelo-local".to_owned();
        let adapter = LocalChatAdapter::with_transport(cfg, TimeoutTransport).expect("config");
        let error = adapter
            .analyze(&request(), SendAuthorization::explicit())
            .expect_err("timeout deve falhar");
        assert!(matches!(error, AiError::Timeout));
    }
}
