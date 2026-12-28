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
    /// em andamento.
    pub fn analyze_with<C: FnMut() -> bool>(
        &self,
        request: &AiRequest,
        authorization: SendAuthorization,
        cancelled: C,
    ) -> Result<AiResponse, AiError> {
        let raw = self.send_prepared(request, authorization, cancelled)?;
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
        let raw = self.send_prepared(request, authorization, || false)?;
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
        let raw = self.send_prepared(request, authorization, || false)?;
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

        let body = chat_body(request)?;
        self.transport
            .send(&self.config.endpoint, self.config.timeout_ms, &body)
    }
}

/// Monta o corpo compatível com API de chat sem incluir credenciais.
fn chat_body(request: &AiRequest) -> Result<String, AiError> {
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
    };
    serde_json::to_string(&body)
        .map_err(|error| AiError::Transport(safe_excerpt(&error.to_string())))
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
        extract_chat_message_content,
    };
    use crate::analysis::AiAnalysisValidationError;
    use crate::config::AiConfigError;
    use crate::request::{AiRequest, AiTask, build_request};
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
