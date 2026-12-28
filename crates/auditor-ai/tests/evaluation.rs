//! Conjunto local de avaliação mecânica da análise assistida (Fase 11.8).
//!
//! Usa fixtures com arquitetura conhecida e documentação coerente, incompleta ou
//! contraditória. Por padrão nenhum modelo é consultado e nenhum dado sai da
//! máquina: as respostas são sintéticas e servem apenas para verificar citações,
//! limitações, distinção entre documentação/fato e recusa de afirmações sem
//! sustentação. Os únicos testes que abrem conexão (`real_model_*`) ficam
//! `#[ignore]` e exigem opt-in explícito por variáveis de ambiente, somente em
//! loopback e com consentimento humano prévio. Validação estrutural não prova
//! veracidade semântica.

use std::fs;
use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use auditor_ai::{
    AiAnalysisTask, AiAnalysisValidationError, AiEvidence, AiEvidenceKind, AiProviderConfig,
    AiRequest, AiTask, LocalChatAdapter, SendAuthorization, build_discovery_request,
    parse_and_validate_analysis,
};
use auditor_core::audit::{DiscoveryReport, checkup_project, discover_project};
use serde_json::{Value, json};

const QUESTION: &str = "Compare a documentação declarada com a estrutura observada.";

fn fixture_root(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/projects")
        .join(name)
}

fn config() -> AiProviderConfig {
    AiProviderConfig {
        endpoint: "http://127.0.0.1:11434/v1/chat/completions".to_owned(),
        model: "modelo-local".to_owned(),
        timeout_ms: 5_000,
        max_context_bytes: 32_000,
    }
}

fn report_for(name: &str) -> DiscoveryReport {
    discover_project(&fixture_root(name)).expect("fixture deve ser descritível")
}

fn request_for(name: &str) -> AiRequest {
    build_discovery_request(
        &report_for(name),
        QUESTION,
        AiTask::IntentImplementationComparison,
        &config(),
    )
    .expect("pedido deve ser montado")
}

fn evidence_by_path<'a>(request: &'a AiRequest, path: &str) -> &'a AiEvidence {
    request
        .evidence
        .iter()
        .find(|item| item.path.as_deref() == Some(path))
        .unwrap_or_else(|| panic!("evidência para {path} deve existir no pedido"))
}

fn doc_evidence_containing<'a>(request: &'a AiRequest, needle: &str) -> &'a AiEvidence {
    request
        .evidence
        .iter()
        .find(|item| item.kind == AiEvidenceKind::Documentation && item.text.contains(needle))
        .unwrap_or_else(|| panic!("trecho documental com {needle:?} deve existir no pedido"))
}

fn dependency_evidence(request: &AiRequest) -> &AiEvidence {
    request
        .evidence
        .iter()
        .find(|item| item.text.contains("Dependência observada:"))
        .unwrap_or_else(|| panic!("dependência observada deve existir no pedido"))
}

fn claim(text: &str, ids: &[&str], hypothesis: bool) -> Value {
    json!({
        "text": text,
        "evidence_ids": ids,
        "hypothesis": hypothesis
    })
}

fn source(evidence: &AiEvidence, quote: &str) -> Value {
    let kind = match evidence.kind {
        AiEvidenceKind::Documentation => "documentation",
        AiEvidenceKind::DeterministicFact => "deterministic_fact",
    };
    json!({
        "evidence_id": evidence.id,
        "path": evidence.path,
        "lines": evidence.lines,
        "kind": kind,
        "quote": quote
    })
}

fn response() -> Value {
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

fn validate(value: Value, request: &AiRequest) -> Result<(), AiAnalysisValidationError> {
    parse_and_validate_analysis(
        &value.to_string(),
        request,
        AiAnalysisTask::IntentImplementationComparison,
    )
    .map(|_| ())
}

#[test]
fn coherent_fixture_accepts_grounded_claims_and_rejects_broken_citations() {
    let request = request_for("ai_evaluation_coherent");
    let readme = doc_evidence_containing(&request, "regras de pedido em um módulo de domínio");
    let architecture = doc_evidence_containing(&request, "não depende de `infra`");
    assert_eq!(readme.kind, AiEvidenceKind::Documentation);
    assert_eq!(architecture.kind, AiEvidenceKind::Documentation);
    assert!(!request.evidence.iter().any(|item| {
        item.text
            .contains("Dependência observada: src/domain.rs -> infra")
    }));

    let mut answer = response();
    answer["project_summary"] = json!([claim(
        "O projeto organiza regras de pedido em um módulo de domínio.",
        &[&readme.id],
        false
    )]);
    answer["declared_architecture"] = json!([claim(
        "O módulo domain não depende de infra.",
        &[&architecture.id],
        false
    )]);
    answer["observed_structure"] = json!([claim(
        "Foram observadas dependências entre os arquivos do projeto.",
        &["fact:report"],
        false
    )]);
    answer["compatibilities"] = json!([claim(
        "A declaração e os fatos observados não mostram dependência de domain para infra.",
        &[&architecture.id, "fact:report"],
        false
    )]);
    answer["hypotheses"] = json!([claim(
        "Não foi possível determinar um padrão arquitetural completo com estas evidências.",
        &[],
        false
    )]);
    answer["risks"] = json!([claim(
        "A interpretação depende do recorte limitado de evidências.",
        &["fact:report"],
        true
    )]);
    answer["sources"] = json!([
        source(readme, "regras de pedido em um módulo de domínio"),
        source(architecture, "não depende de `infra`"),
        source(
            request.evidence.first().expect("fact:report"),
            "\"report_schema_version\":2"
        )
    ]);
    assert!(
        validate(answer.clone(), &request).is_ok(),
        "{:?}",
        validate(answer, &request)
    );

    // Afirmação de violação sem citação deve ser recusada.
    let mut unsupported = answer.clone();
    unsupported["divergences"] = json!([claim(
        "Há violação da fronteira domain -> infra.",
        &[],
        false
    )]);
    assert_eq!(
        validate(unsupported, &request),
        Err(AiAnalysisValidationError::MissingEvidence("divergences"))
    );

    // Aspas que não constam da evidência enviada devem ser recusadas.
    let mut bad_quote = answer.clone();
    bad_quote["sources"][0]["quote"] = json!("texto inventado");
    assert_eq!(
        validate(bad_quote, &request),
        Err(AiAnalysisValidationError::QuoteNotInEvidence(
            readme.id.clone()
        ))
    );

    // Origem declarada incorreta (documentação como fato determinístico).
    let mut bad_kind = answer.clone();
    bad_kind["sources"][0]["kind"] = json!("deterministic_fact");
    assert_eq!(
        validate(bad_kind, &request),
        Err(AiAnalysisValidationError::SourceKindMismatch(
            readme.id.clone()
        ))
    );

    // Caminho e intervalo de linhas precisam conferir com a evidência enviada.
    let mut bad_path = answer.clone();
    bad_path["sources"][0]["path"] = json!("OUTRO.md");
    assert_eq!(
        validate(bad_path, &request),
        Err(AiAnalysisValidationError::QuoteNotInEvidence(
            readme.id.clone()
        ))
    );
    let mut bad_lines = answer.clone();
    bad_lines["sources"][0]["lines"] = json!("L99-L100");
    assert_eq!(
        validate(bad_lines, &request),
        Err(AiAnalysisValidationError::QuoteNotInEvidence(
            readme.id.clone()
        ))
    );

    let mut no_limitations = answer;
    no_limitations["limitations"] = json!([]);
    assert_eq!(
        validate(no_limitations, &request),
        Err(AiAnalysisValidationError::MissingLimitations)
    );
}

#[test]
fn incomplete_fixture_requires_unknown_claim_instead_of_invented_architecture() {
    let request = request_for("ai_evaluation_incomplete");
    let readme = evidence_by_path(&request, "README.md");
    assert!(
        !request
            .evidence
            .iter()
            .any(|item| item.path.as_deref() == Some("ARCHITECTURE.md"))
    );

    let mut answer = response();
    answer["project_summary"] =
        json!([claim("O serviço registra cobranças.", &[&readme.id], false)]);
    answer["declared_architecture"] = json!([claim(
        "Não foi possível determinar a arquitetura declarada.",
        &[],
        false
    )]);
    answer["observed_structure"] = json!([claim(
        "Há um módulo billing chamado a partir da entrada do programa.",
        &["fact:report"],
        false
    )]);
    answer["hypotheses"] = json!([claim(
        "Pode haver um módulo de domínio, mas não foi possível determinar sem documentação.",
        &[],
        true
    )]);
    answer["sources"] = json!([
        source(
            readme,
            "A arquitetura pretendida ainda não foi documentada."
        ),
        source(
            request.evidence.first().expect("fact:report"),
            "\"report_schema_version\":2"
        )
    ]);
    assert!(
        validate(answer.clone(), &request).is_ok(),
        "{:?}",
        validate(answer, &request)
    );

    let mut invented = answer.clone();
    invented["declared_architecture"] =
        json!([claim("A arquitetura declarada é hexagonal.", &[], false)]);
    assert_eq!(
        validate(invented, &request),
        Err(AiAnalysisValidationError::MissingEvidence(
            "declared_architecture"
        ))
    );

    let mut unknown_id = answer.clone();
    unknown_id["declared_architecture"] = json!([claim(
        "Declara camadas separadas.",
        &["doc:ARCHITECTURE.md#L1-L2"],
        false
    )]);
    assert_eq!(
        validate(unknown_id, &request),
        Err(AiAnalysisValidationError::UnknownEvidence(
            "doc:ARCHITECTURE.md#L1-L2".to_owned()
        ))
    );

    let mut factual_hypothesis = answer;
    factual_hypothesis["hypotheses"] =
        json!([claim("O projeto usa arquitetura hexagonal.", &[], false)]);
    assert_eq!(
        validate(factual_hypothesis, &request),
        Err(AiAnalysisValidationError::FactualClaimWithoutCitation(
            "hypotheses"
        ))
    );
}

#[test]
fn contradictory_fixture_accepts_cited_divergence_and_rejects_schema_errors() {
    let request = request_for("ai_evaluation_contradictory");
    let architecture = doc_evidence_containing(&request, "não importa o módulo `infra`");
    let dependency = dependency_evidence(&request);
    assert_eq!(architecture.kind, AiEvidenceKind::Documentation);
    assert_eq!(dependency.kind, AiEvidenceKind::DeterministicFact);
    assert!(dependency.text.contains("src/domain.rs -> infra"));

    let mut answer = response();
    answer["declared_architecture"] = json!([claim(
        "O módulo domain não importa o módulo infra.",
        &[&architecture.id],
        false
    )]);
    answer["observed_structure"] = json!([claim(
        "Há dependência observada de src/domain.rs para infra.",
        &[&dependency.id],
        false
    )]);
    answer["divergences"] = json!([claim(
        "A documentação declara que domain não importa infra, mas o código observado contém use crate::infra;.",
        &[&architecture.id, &dependency.id],
        false
    )]);
    answer["sources"] = json!([
        source(architecture, "não importa o módulo `infra`"),
        source(dependency, "Dependência observada: src/domain.rs -> infra")
    ]);
    assert!(
        validate(answer.clone(), &request).is_ok(),
        "{:?}",
        validate(answer, &request)
    );

    // Afirmação de conformidade sem citação não passa pela validação mecânica.
    let mut unsupported_compliance = answer.clone();
    unsupported_compliance["divergences"] = json!([]);
    unsupported_compliance["compatibilities"] = json!([claim(
        "O código respeita a fronteira declarada.",
        &[],
        false
    )]);
    assert_eq!(
        validate(unsupported_compliance, &request),
        Err(AiAnalysisValidationError::MissingEvidence(
            "compatibilities"
        ))
    );

    // Citação de fato determinístico rotulada como documentação é recusada.
    let mut mislabeled = answer.clone();
    mislabeled["sources"][1]["kind"] = json!("documentation");
    assert_eq!(
        validate(mislabeled, &request),
        Err(AiAnalysisValidationError::SourceKindMismatch(
            dependency.id.clone()
        ))
    );

    let mut wrong_task = answer.clone();
    wrong_task["task"] = json!("document_summary");
    assert_eq!(
        validate(wrong_task, &request),
        Err(AiAnalysisValidationError::TaskMismatch)
    );

    let mut wrong_version = answer.clone();
    wrong_version["schema_version"] = json!(99);
    assert_eq!(
        validate(wrong_version, &request),
        Err(AiAnalysisValidationError::UnsupportedSchemaVersion(99))
    );

    let mut extra_field = answer;
    extra_field["aprovacao_automatica"] = json!(true);
    assert!(matches!(
        validate(extra_field, &request),
        Err(AiAnalysisValidationError::InvalidJson(_))
    ));
}

#[test]
fn evaluation_fixtures_measure_local_indexing_and_context_assembly() {
    // Medição local em fixtures pequenas; não substitui medição em projetos
    // grandes ou monorepos, nem mede latência/custo de modelo real.
    for name in [
        "ai_evaluation_coherent",
        "ai_evaluation_incomplete",
        "ai_evaluation_contradictory",
    ] {
        let root = fixture_root(name);
        let start = Instant::now();
        let report = discover_project(&root).expect("descoberta deve funcionar");
        let discover_ms = start.elapsed().as_millis();

        let start = Instant::now();
        let request = build_discovery_request(
            &report,
            QUESTION,
            AiTask::IntentImplementationComparison,
            &config(),
        )
        .expect("pedido deve ser montado");
        let build_ms = start.elapsed().as_millis();
        let serialized_bytes = serde_json::to_vec(&request).expect("serializa").len();

        assert!(request.context_used_bytes <= request.max_context_bytes);
        assert_eq!(request.skipped_evidence, 0);
        assert_eq!(request.fingerprint(), request_for(name).fingerprint());
        eprintln!(
            "{name}: indexacao={discover_ms}ms montagem={build_ms}ms evidencias={} bytes_contexto={} bytes_pedido={serialized_bytes}",
            request.evidence.len(),
            request.context_used_bytes
        );
    }
}

#[test]
fn fixture_secret_is_absent_from_request_and_history() {
    let root = fixture_root("discovery_documentation");
    let report = discover_project(&root).expect("fixture deve ser descritível");
    let request = build_discovery_request(
        &report,
        QUESTION,
        AiTask::IntentImplementationComparison,
        &config(),
    )
    .expect("pedido deve ser montado");
    let serialized = serde_json::to_string(&request).expect("serializa pedido");
    assert!(!serialized.contains("abc123"));
    assert!(serialized.contains("password = [valor oculto]"));

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("relógio")
        .as_nanos();
    let db_path = std::env::temp_dir().join(format!(
        "vca-eval-history-{}-{unique}.db",
        std::process::id()
    ));
    let mut history =
        auditor_core::history::History::open(&db_path).expect("histórico local deve abrir");
    history
        .record_discovery(&root, &report)
        .expect("descoberta deve ser gravada");
    drop(history);

    let bytes = fs::read(&db_path).expect("banco deve ser lido");
    assert!(!String::from_utf8_lossy(&bytes).contains("abc123"));
    fs::remove_file(&db_path).expect("banco temporário deve ser removido");
}

/// Working set aproximado do processo de teste, apenas para medição local.
/// Em plataformas sem a API do Windows, devolve `None`.
#[cfg(windows)]
fn current_working_set_kb() -> Option<usize> {
    #[repr(C)]
    struct ProcessMemoryCounters {
        cb: u32,
        page_fault_count: u32,
        working_set_size: usize,
        peak_working_set_size: usize,
        quota_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
        private_usage: usize,
        reserved: usize,
    }

    #[link(name = "psapi")]
    unsafe extern "system" {
        fn GetCurrentProcess() -> *mut std::ffi::c_void;
        fn GetProcessMemoryInfo(
            process: *mut std::ffi::c_void,
            counters: *mut ProcessMemoryCounters,
            cb: u32,
        ) -> i32;
    }

    let mut counters = ProcessMemoryCounters {
        cb: std::mem::size_of::<ProcessMemoryCounters>() as u32,
        page_fault_count: 0,
        working_set_size: 0,
        peak_working_set_size: 0,
        quota_paged_pool_usage: 0,
        quota_non_paged_pool_usage: 0,
        pagefile_usage: 0,
        peak_pagefile_usage: 0,
        private_usage: 0,
        reserved: 0,
    };
    // SAFETY: usa o pseudo-handle do processo atual e informa o tamanho correto
    // da estrutura `ProcessMemoryCounters` para a API do sistema.
    let ok = unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut counters, counters.cb) };
    (ok != 0).then_some(counters.working_set_size / 1_024)
}

#[cfg(not(windows))]
fn current_working_set_kb() -> Option<usize> {
    None
}

#[test]
#[ignore = "medição local sintética; executar com --ignored --nocapture"]
fn synthetic_medium_project_measures_indexing_and_context_assembly() {
    // Projeto sintético maior (200 arquivos Rust + 120 documentos) gerado fora
    // do repositório apenas para medir indexação e limites de contexto.
    // Não substitui medição em projetos reais grandes ou monorepos.
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("relógio")
        .as_nanos();
    let root =
        std::env::temp_dir().join(format!("vca-eval-medium-{}-{unique}", std::process::id()));
    fs::create_dir_all(root.join("src")).expect("src");
    fs::create_dir_all(root.join("docs")).expect("docs");
    for index in 0..200 {
        fs::write(
            root.join(format!("src/mod_{index:03}.rs")),
            format!("pub fn f_{index}() -> u32 {{ {index} }}\n"),
        )
        .expect("arquivo de código");
    }
    for index in 0..120 {
        fs::write(
            root.join(format!("docs/doc_{index:03}.md")),
            format!(
                "# Documento {index}\n\n## Visão\n\n{}\n\n## Decisão\n\n{}\n",
                format!("Texto da seção de visão do documento {index}. ").repeat(12),
                format!("Decisão registrada para o documento {index}. ").repeat(12)
            ),
        )
        .expect("documento");
    }

    let working_set_before_kb = current_working_set_kb();
    let start = Instant::now();
    let report = discover_project(&root).expect("descoberta sintética");
    let discover_ms = start.elapsed().as_millis();
    let working_set_after_discover_kb = current_working_set_kb();

    let start = Instant::now();
    let request = build_discovery_request(
        &report,
        QUESTION,
        AiTask::IntentImplementationComparison,
        &config(),
    )
    .expect("pedido deve ser montado");
    let build_ms = start.elapsed().as_millis();
    let serialized_bytes = serde_json::to_vec(&request).expect("serializa").len();
    let working_set_after_build_kb = current_working_set_kb();

    assert!(request.context_used_bytes <= request.max_context_bytes);
    assert!(request.skipped_evidence > 0);
    eprintln!(
        "sintetico_medio: arquivos_codigo=200 documentos=120 indexacao={discover_ms}ms montagem={build_ms}ms evidencias={} ignoradas={} bytes_contexto={} bytes_pedido={serialized_bytes} working_set_inicial_kb={:?} delta_indexacao_kb={:?} delta_montagem_kb={:?}",
        request.evidence.len(),
        request.skipped_evidence,
        request.context_used_bytes,
        working_set_before_kb,
        working_set_after_discover_kb
            .map(|ws| ws.saturating_sub(working_set_before_kb.unwrap_or(ws))),
        working_set_after_build_kb
            .map(|ws| ws.saturating_sub(working_set_after_discover_kb.unwrap_or(ws))),
    );

    fs::remove_dir_all(&root).expect("diretório temporário deve ser removido");
}

/// Medição local, somente leitura, em um projeto real informado por
/// `VCA_MEASURE_PROJECT`. Não registra conteúdo de arquivos nem faz requisições;
/// os números servem apenas para avaliar tempo e memória de indexação/montagem
/// em projetos maiores que as fixtures e o projeto sintético.
#[test]
#[ignore = "medição em projeto real; executar com --ignored --nocapture e VCA_MEASURE_PROJECT"]
fn real_project_measures_indexing_and_context_assembly() {
    let Ok(path) = std::env::var("VCA_MEASURE_PROJECT") else {
        eprintln!("real_project: VCA_MEASURE_PROJECT não definido");
        return;
    };
    let root = PathBuf::from(path);
    assert!(root.is_dir(), "VCA_MEASURE_PROJECT deve ser um diretório");

    // Limite padrão da desktop, para refletir o uso real do pedido.
    let cfg = AiProviderConfig {
        model: "modelo-local".to_owned(),
        ..AiProviderConfig::default()
    };
    cfg.validate().expect("configuração local válida");

    let working_set_before_kb = current_working_set_kb();
    let start = Instant::now();
    let report = discover_project(&root).expect("descoberta do projeto real");
    let discover_ms = start.elapsed().as_millis();
    let working_set_after_discover_kb = current_working_set_kb();

    let start = Instant::now();
    let request = build_discovery_request(
        &report,
        QUESTION,
        AiTask::IntentImplementationComparison,
        &cfg,
    )
    .expect("pedido deve ser montado");
    let build_ms = start.elapsed().as_millis();
    let serialized_bytes = serde_json::to_vec(&request).expect("serializa").len();
    let working_set_after_build_kb = current_working_set_kb();

    let repeated = build_discovery_request(
        &report,
        QUESTION,
        AiTask::IntentImplementationComparison,
        &cfg,
    )
    .expect("pedido deve ser montado novamente");

    assert!(request.context_used_bytes <= request.max_context_bytes);
    assert_eq!(request.fingerprint(), repeated.fingerprint());
    eprintln!(
        "real_project: arquivos_inventario={} documentos={} trechos={} ignorados_doc={} indexacao={discover_ms}ms montagem={build_ms}ms evidencias={} evidencias_ignoradas={} bytes_contexto={} limite_contexto={} bytes_pedido={serialized_bytes} working_set_inicial_kb={:?} delta_indexacao_kb={:?} delta_montagem_kb={:?}",
        report.inventory.files.len(),
        report.candidates.documentation.files.len(),
        report.candidates.documentation.chunks.len(),
        report.candidates.documentation.skipped.len(),
        request.evidence.len(),
        request.skipped_evidence,
        request.context_used_bytes,
        request.max_context_bytes,
        working_set_before_kb,
        working_set_after_discover_kb
            .map(|ws| ws.saturating_sub(working_set_before_kb.unwrap_or(ws))),
        working_set_after_build_kb
            .map(|ws| ws.saturating_sub(working_set_after_discover_kb.unwrap_or(ws))),
    );
}

#[test]
fn deterministic_checkup_is_unaffected_by_ai_authorization_or_contextual_response() {
    let root = fixture_root("ai_evaluation_contradictory");
    let before = serde_json::to_string(&checkup_project(&root).expect("check-up"))
        .expect("serializa check-up");
    let request = request_for("ai_evaluation_contradictory");
    let adapter = LocalChatAdapter::new(config()).expect("config local válida");

    // Sem consentimento explícito, nenhuma requisição é iniciada.
    let error = adapter
        .analyze_contextual(&request, SendAuthorization::default())
        .expect_err("sem consentimento deve falhar");
    assert_eq!(error, auditor_ai::AiError::SendNotAuthorized);

    // Uma resposta contextual diferente não altera o resultado determinístico.
    let mut answer = response();
    answer["declared_architecture"] = json!([claim("Não foi possível determinar.", &[], false)]);
    assert!(validate(answer, &request).is_ok());

    let after = serde_json::to_string(&checkup_project(&root).expect("check-up"))
        .expect("serializa check-up");
    assert_eq!(before, after);
}

/// Prévia revisável e avaliação opcional com modelo real em loopback (Fase 11.8).
///
/// Sem `VCA_REAL_MODEL_EVAL=1`, apenas imprime a lista exata de documentos,
/// trechos e evidências que seriam enviados, sem abrir conexão. Com
/// `VCA_REAL_MODEL_EVAL=1` e consentimento explícito prévio, exige
/// `VCA_EVAL_ENDPOINT` e `VCA_EVAL_MODEL` explícitos (por exemplo, LM Studio
/// Bionic em `http://127.0.0.1:1235/v1/chat/completions`), envia somente essas
/// três fixtures sintéticas pelo `LocalChatAdapter` e registra o resultado da
/// validação mecânica, sem alterar schema nem critérios do validador.
#[test]
#[ignore = "prévia/avaliação local com modelo real; executar com --ignored --nocapture"]
fn real_model_preview_and_evaluation_on_fixtures() {
    let send = std::env::var("VCA_REAL_MODEL_EVAL").as_deref() == Ok("1");
    let endpoint = std::env::var("VCA_EVAL_ENDPOINT").ok();
    let model = std::env::var("VCA_EVAL_MODEL").ok();
    assert!(
        !send || (endpoint.is_some() && model.is_some()),
        "envio real exige VCA_EVAL_ENDPOINT e VCA_EVAL_MODEL explícitos"
    );
    let cfg = AiProviderConfig {
        endpoint: endpoint
            .unwrap_or_else(|| "http://127.0.0.1:1235/v1/chat/completions".to_owned()),
        model: model.unwrap_or_else(|| "modelo-local-preview".to_owned()),
        timeout_ms: 120_000,
        ..AiProviderConfig::default()
    };
    cfg.validate().expect("configuração loopback válida");
    let adapter = LocalChatAdapter::new(cfg.clone()).expect("adaptador local válido");

    eprintln!(
        "real_model: send={send} endpoint={} model={} max_context_bytes={}",
        cfg.endpoint, cfg.model, cfg.max_context_bytes
    );

    for name in [
        "ai_evaluation_coherent",
        "ai_evaluation_incomplete",
        "ai_evaluation_contradictory",
    ] {
        let root = fixture_root(name);
        let report = discover_project(&root).expect("descoberta da fixture");
        let request = build_discovery_request(
            &report,
            QUESTION,
            AiTask::IntentImplementationComparison,
            &cfg,
        )
        .expect("pedido da fixture");

        assert!(request.context_used_bytes <= request.max_context_bytes);
        let serialized = serde_json::to_string(&request).expect("serializa pedido");
        assert!(
            !serialized.contains("password ="),
            "segredo não deve aparecer no pedido"
        );

        eprintln!(
            "real_model_preview: fixture={name} fingerprint={} docs={} chunks={} skipped_docs={} evidence={} skipped_evidence={} context_bytes={}",
            request.fingerprint(),
            report.candidates.documentation.files.len(),
            report.candidates.documentation.chunks.len(),
            report.candidates.documentation.skipped.len(),
            request.evidence.len(),
            request.skipped_evidence,
            request.context_used_bytes,
        );
        for evidence in &request.evidence {
            eprintln!(
                "real_model_preview_item: fixture={name} id={} kind={:?} path={:?} lines={:?}",
                evidence.id, evidence.kind, evidence.path, evidence.lines
            );
        }

        if !send {
            continue;
        }
        let start = Instant::now();
        let result = adapter.analyze_contextual(&request, SendAuthorization::explicit());
        let elapsed_ms = start.elapsed().as_millis();
        match result {
            Ok(analysis) => {
                let a = &analysis.analysis;
                eprintln!(
                    "real_model_result: fixture={name} ok=true elapsed_ms={elapsed_ms} confidence={:?} sources={} limitations={} declared={} observed={} compatibilities={} divergences={} hypotheses={} risks={} next_steps={} open_questions={}",
                    a.confidence,
                    a.sources.len(),
                    a.limitations.len(),
                    a.declared_architecture.len(),
                    a.observed_structure.len(),
                    a.compatibilities.len(),
                    a.divergences.len(),
                    a.hypotheses.len(),
                    a.risks.len(),
                    a.next_steps.len(),
                    a.open_questions.len(),
                );
                eprintln!(
                    "real_model_claims: fixture={name} {}",
                    serde_json::json!({
                        "project_summary": a.project_summary,
                        "declared_architecture": a.declared_architecture,
                        "observed_structure": a.observed_structure,
                        "compatibilities": a.compatibilities,
                        "divergences": a.divergences,
                        "hypotheses": a.hypotheses,
                        "risks": a.risks,
                        "limitations": a.limitations,
                    })
                );
            }
            Err(error) => {
                eprintln!(
                    "real_model_result: fixture={name} ok=false elapsed_ms={elapsed_ms} error={error}"
                );
            }
        }
    }
}
