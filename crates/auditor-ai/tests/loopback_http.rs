//! Testes do transporte HTTP real (`LoopbackTransport`) contra um servidor
//! mínimo em loopback criado pela própria std (sem dependência externa).
//!
//! Diferente dos testes unitários do adaptador, que injetam um transporte em
//! memória, estes testes exercitam `reqwest::blocking::Client` e o protocolo
//! OpenAI-compatible de `/v1/chat/completions` ponta a ponta dentro da máquina.
//! Nenhum dado sai de `127.0.0.1`.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use auditor_ai::{
    AiError, AiProviderConfig, AiTask, LocalChatAdapter, SendAuthorization, build_discovery_request,
};
use auditor_core::audit::discover_project;
use serde_json::{Value, json};

fn request_for(endpoint: &str) -> auditor_ai::AiRequest {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/projects/ai_evaluation_coherent");
    let report = discover_project(&root).expect("fixture deve ser descritível");
    let cfg = AiProviderConfig {
        endpoint: endpoint.to_owned(),
        model: "modelo-teste".to_owned(),
        timeout_ms: 5_000,
        max_context_bytes: 262_144,
    };
    build_discovery_request(
        &report,
        "Compare a documentação declarada com a estrutura observada.",
        AiTask::IntentImplementationComparison,
        &cfg,
    )
    .expect("pedido deve ser montado")
}

fn valid_analysis_json() -> Value {
    json!({
        "schema_version": 1,
        "task": "intent_implementation_comparison",
        "project_summary": [],
        "declared_architecture": [],
        "observed_structure": [],
        "compatibilities": [],
        "divergences": [],
        "hypotheses": [],
        "risks": [],
        "next_steps": ["Revisar manualmente as referências listadas."],
        "open_questions": ["A arquitetura declarada corresponde à intenção da equipe?"],
        "sources": [],
        "limitations": ["Interpretação assistida; requer revisão humana."],
        "confidence": "medium"
    })
}

fn chat_completion_envelope(content: &str) -> String {
    json!({
        "id": "chatcmpl-teste",
        "object": "chat.completion",
        "created": 1,
        "model": "modelo-teste",
        "choices": [{
            "index": 0,
            "message": {"role": "assistant", "content": content},
            "finish_reason": "stop"
        }]
    })
    .to_string()
}

/// Sobe um servidor HTTP que atende exatamente uma requisição em loopback.
///
/// Devolve `(endpoint, receiver_do_corpo_recebido)`. A thread encerra ao fim
/// de uma única conexão, sem varrer rede nem executar arquivos do projeto.
fn serve_once(status: u16, response_body: String) -> (String, Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind em loopback");
    let addr = listener.local_addr().expect("endereço local");
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        if let Ok((stream, _)) = listener.accept() {
            let _ = handle_one_connection(stream, status, &response_body, &tx);
        }
    });

    (format!("http://{addr}/v1/chat/completions"), rx)
}

fn handle_one_connection(
    mut stream: TcpStream,
    status: u16,
    response_body: &str,
    tx: &mpsc::Sender<String>,
) -> std::io::Result<()> {
    stream.set_read_timeout(Some(std::time::Duration::from_secs(5)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut content_length = 0_usize;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 || line == "\r\n" {
            break;
        }
        if let Some(value) = line.to_ascii_lowercase().strip_prefix("content-length:") {
            content_length = value.trim().parse().unwrap_or(0);
        }
    }
    let mut body = vec![0_u8; content_length];
    reader.read_exact(&mut body)?;
    let _ = tx.send(String::from_utf8_lossy(&body).to_string());

    let reason = match status {
        200 => "OK",
        503 => "Service Unavailable",
        _ => "Status",
    };
    let response = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response_body}",
        response_body.len()
    );
    stream.write_all(response.as_bytes())?;
    stream.flush()
}

#[test]
fn loopback_http_transport_unwraps_chat_completion_envelope() {
    let envelope = chat_completion_envelope(&valid_analysis_json().to_string());
    let (endpoint, rx) = serve_once(200, envelope);
    let cfg = AiProviderConfig {
        endpoint: endpoint.clone(),
        model: "modelo-teste".to_owned(),
        timeout_ms: 5_000,
        max_context_bytes: 262_144,
    };
    let request = request_for(&endpoint);
    let adapter = LocalChatAdapter::new(cfg).expect("config loopback válida");

    let assisted = adapter
        .analyze_contextual(&request, SendAuthorization::explicit())
        .expect("envelope OpenAI válido deve ser extraído e validado");

    assert_eq!(assisted.provider, "local_chat_loopback");
    assert_eq!(assisted.model, "modelo-teste");
    assert_eq!(assisted.analysis.schema_version, 1);

    let sent_body = rx
        .recv_timeout(std::time::Duration::from_secs(5))
        .expect("servidor deve ter recebido o corpo");
    let sent_json: Value = serde_json::from_str(&sent_body).expect("corpo enviado é JSON");
    assert_eq!(sent_json["model"], "modelo-teste");
    assert_eq!(sent_json["response_format"]["type"], "json_schema");
    assert_eq!(
        sent_json["response_format"]["json_schema"]["schema"]["properties"]["task"]["const"],
        "intent_implementation_comparison"
    );
    assert_eq!(sent_json["stream"], false);
    assert_eq!(
        sent_json["messages"].as_array().map(Vec::len),
        Some(2),
        "deve enviar mensagens system e user"
    );
}

#[test]
fn loopback_http_transport_rejects_envelope_without_message_content() {
    let (endpoint, _rx) = serve_once(200, r#"{"id":"chatcmpl-vazio","choices":[]}"#.to_owned());
    let cfg = AiProviderConfig {
        endpoint: endpoint.clone(),
        model: "modelo-teste".to_owned(),
        timeout_ms: 5_000,
        max_context_bytes: 262_144,
    };
    let request = request_for(&endpoint);
    let adapter = LocalChatAdapter::new(cfg).expect("config loopback válida");

    let error = adapter
        .analyze_contextual(&request, SendAuthorization::explicit())
        .expect_err("envelope sem choices não pode virar análise válida");
    assert!(matches!(
        error,
        AiError::InvalidResponse(_) | AiError::InvalidContextualResponse(_)
    ));
}

#[test]
fn loopback_http_transport_classifies_http_errors() {
    let (endpoint, _rx) = serve_once(503, "model is loading".to_owned());
    let cfg = AiProviderConfig {
        endpoint: endpoint.clone(),
        model: "modelo-teste".to_owned(),
        timeout_ms: 5_000,
        max_context_bytes: 262_144,
    };
    let request = request_for(&endpoint);
    let adapter = LocalChatAdapter::new(cfg).expect("config loopback válida");

    let error = adapter
        .analyze_contextual(&request, SendAuthorization::explicit())
        .expect_err("HTTP 503 deve ser erro de indisponibilidade");
    assert!(
        matches!(error, AiError::Unavailable(_)),
        "erro obtido: {error:?}"
    );
}
