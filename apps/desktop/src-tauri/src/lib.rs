//! Adaptador Tauri da aplicação desktop.
//!
//! Este crate não contém regras de auditoria: ele traduz chamadas da interface
//! para funções públicas de `auditor-core` e devolve os modelos serializados
//! produzidos pelo núcleo.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use auditor_ai::{
    AiProviderConfig, AiRequest, AiTask, AssistedAnalysis, AssistedBuilderSuggestion,
    LocalChatAdapter, SendAuthorization, build_discovery_request,
};
use auditor_core::ai_context;
use auditor_core::analysis::{self, Analysis};
use auditor_core::audit::{self, DiscoveryReport, ProjectRun};
use auditor_core::builder::{
    self, BuilderProfile, ContractDiff, ContractDraft, DraftEffects, DraftLayer, SaveAuthorization,
    SaveOutcome, ValidationResult,
};
use auditor_core::contract::{self, load_contract};
use auditor_core::discovery::discover;
use auditor_core::history::{History, RunSummary};
use auditor_core::report::AuditReport;
use serde::Serialize;
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

/// Nome do banco dentro do diretório de dados fornecido por Tauri.
fn database_in(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("auditor.db")
}

/// Nome do manifesto das raízes registradas pelo aplicativo.
const REGISTERED_PROJECTS: &str = "registered-projects.txt";

/// Caminho do manifesto dentro do diretório de dados fornecido por Tauri.
fn registration_file(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(REGISTERED_PROJECTS)
}

static LOG_FILE: OnceLock<PathBuf> = OnceLock::new();

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

fn init_diagnostics(app_data_dir: &Path) -> PathBuf {
    let log_path = app_data_dir.join("desktop-startup.log");
    let _ = fs::create_dir_all(app_data_dir);
    let _ = LOG_FILE.set(log_path.clone());
    log_event(
        "desktop.start",
        &format!(
            "pid={} version={}",
            std::process::id(),
            env!("CARGO_PKG_VERSION")
        ),
    );
    log_event("desktop.app_data_dir", &app_data_dir.to_string_lossy());
    log_path
}

fn log_event(kind: &str, message: &str) {
    let Some(path) = LOG_FILE.get() else {
        return;
    };
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(
            file,
            "[{}] {} {}",
            now_ms(),
            kind,
            message.replace('\n', "\\n")
        );
    }
}

fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let payload = if let Some(s) = info.payload().downcast_ref::<&str>() {
            (*s).to_owned()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "panic sem mensagem".to_owned()
        };
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()))
            .unwrap_or_else(|| "local desconhecido".to_owned());
        log_event("desktop.panic", &format!("{location} - {payload}"));
    }));
}

/// Recebe eventos de diagnóstico do frontend (JS) e grava no log local.
#[tauri::command]
fn log_frontend_event(event: String, payload: String) -> Result<(), String> {
    let trimmed: String = payload.chars().take(4000).collect();
    log_event("frontend", &format!("{event} {trimmed}"));
    Ok(())
}

/// Registra uma raiz sem resolver links simbólicos e sem duplicar linhas.
///
/// O manifesto é lido pelo desinstalador para remover somente os
/// `auditor.toml` dos projetos que o aplicativo registrou explicitamente.
fn register_project_at(file: &Path, root: &Path) -> Result<(), String> {
    let absolute = std::path::absolute(root)
        .map_err(|error| format!("caminho inválido {}: {error}", root.display()))?;
    if !absolute.is_dir() {
        return Err(format!("a raiz não é um diretório: {}", absolute.display()));
    }

    let line = absolute.to_string_lossy();
    if line.contains('\r') || line.contains('\n') {
        return Err("o caminho da raiz não pode conter quebras de linha".to_string());
    }

    let mut content = fs::read_to_string(file).unwrap_or_default();
    if content.lines().any(|existing| existing == line) {
        return Ok(());
    }
    if !content.is_empty() && !content.ends_with('\n') {
        content.push('\n');
    }
    content.push_str(&line);
    content.push('\n');

    if let Some(parent) = file.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("diretório de dados indisponível: {error}"))?;
    }
    fs::write(file, content).map_err(|error| format!("falha ao registrar projeto: {error}"))
}

/// Caminho padrão do histórico em uma instalação Tauri, fora da pasta do aplicativo.
#[tauri::command]
fn default_database(app: tauri::AppHandle) -> Result<String, String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?;
    Ok(database_in(&app_data_dir).to_string_lossy().into_owned())
}

/// Executa a auditoria completa na raiz informada.
#[tauri::command]
fn audit_project(path: String) -> Result<AuditReport, String> {
    audit::audit_project(Path::new(&path)).map_err(|error| error.to_string())
}

/// Executa verificações rápidas sem usar o contrato eventualmente presente.
#[tauri::command]
fn checkup_project(path: String) -> Result<AuditReport, String> {
    audit::checkup_project(Path::new(&path)).map_err(|error| error.to_string())
}

/// Gera o contexto local de um achado, ou do relatório inteiro, para revisão.
///
/// O texto é recalculado pelo núcleo a partir da raiz atual: a interface não
/// reavalia regras e não envia o relatório de volta ao adaptador. Nenhum
/// arquivo é gravado e nenhum serviço externo é contatado.
#[tauri::command]
fn ai_context(path: String, finding: Option<String>, checkup: bool) -> Result<String, String> {
    let root = Path::new(&path);
    let report = if checkup {
        audit::checkup_project(root).map_err(|error| error.to_string())?
    } else {
        match audit::project_run(root).map_err(|error| error.to_string())? {
            audit::ProjectRun::Compliance(run) => run.report,
            audit::ProjectRun::Discovery(_) => {
                return Err(
                    "descoberta não produz achados; execute um check-up ou audite com contrato"
                        .to_owned(),
                );
            }
        }
    };
    ai_context::context(&report, finding.as_deref()).map_err(|error| error.to_string())
}

/// Pergunta fixa usada para pedir uma sugestão de perfil ao Builder.
#[cfg(test)]
const BUILDER_SUGGESTION_QUESTION: &str = "Qual dos perfis existentes (modular_monolith, layered_monolith, clean_hexagonal) é mais compatível com as evidências observadas? Justifique com citações ou diga que não foi possível determinar.";

/// Prévia do pedido exato que seria enviado, sem abrir conexão.
#[derive(Debug, Serialize)]
struct AiPreview {
    /// Pedido determinístico produzido em `auditor-ai`.
    request: AiRequest,
    /// Impressão digital conferida antes de qualquer envio autorizado.
    fingerprint: String,
    /// Destino configurado, sempre em loopback nesta fase.
    destination: String,
    /// Modalidade de processamento, sempre local no MVP.
    processing: &'static str,
}

/// Configuração padrão do provedor local, sem modelos embutidos nem credenciais.
#[tauri::command]
fn ai_provider_defaults() -> AiProviderConfig {
    AiProviderConfig::default()
}

/// Monta e exibe o pedido completo antes de qualquer envio.
#[tauri::command]
fn ai_preview(
    path: String,
    question: String,
    task: AiTask,
    config: AiProviderConfig,
) -> Result<AiPreview, String> {
    let request = build_ai_request(Path::new(&path), &question, task, &config)?;
    Ok(AiPreview {
        fingerprint: request.fingerprint(),
        destination: format!("{} ({})", config.endpoint, config.model),
        processing: "local",
        request,
    })
}

/// Envia o pedido previamente exibido somente com autorização explícita.
#[tauri::command]
fn ai_analyze(
    path: String,
    question: String,
    task: AiTask,
    config: AiProviderConfig,
    expected_fingerprint: String,
    confirmed: bool,
) -> Result<AssistedAnalysis, String> {
    let request = build_ai_request(Path::new(&path), &question, task, &config)?;
    ensure_preview_matches(&request, &expected_fingerprint)?;
    log_event(
        "ai.analyze",
        &format!(
            "task={:?} model={} bytes={} fingerprint={} confirmed={}",
            request.task,
            config.model,
            request.context_used_bytes,
            request.fingerprint(),
            confirmed
        ),
    );
    LocalChatAdapter::new(config)
        .map_err(|error| error.to_string())?
        .analyze_contextual(&request, authorization(confirmed))
        .map_err(|error| error.to_string())
}

/// Pede ao provedor local uma sugestão de perfil para o Builder, sem aplicá-la.
#[tauri::command]
fn ai_builder_suggestion(
    path: String,
    question: String,
    config: AiProviderConfig,
    expected_fingerprint: String,
    confirmed: bool,
) -> Result<AssistedBuilderSuggestion, String> {
    let request = build_ai_request(
        Path::new(&path),
        &question,
        AiTask::BuilderProfileSuggestion,
        &config,
    )?;
    ensure_preview_matches(&request, &expected_fingerprint)?;
    log_event(
        "ai.builder_suggestion",
        &format!(
            "model={} bytes={} fingerprint={} confirmed={}",
            config.model,
            request.context_used_bytes,
            request.fingerprint(),
            confirmed
        ),
    );
    LocalChatAdapter::new(config)
        .map_err(|error| error.to_string())?
        .analyze_builder_suggestion(&request, authorization(confirmed))
        .map_err(|error| error.to_string())
}

/// Revela um arquivo citado no explorador do sistema, sem executar seu conteúdo.
#[tauri::command]
fn reveal_ai_source(root: String, path: String, lines: Option<String>) -> Result<String, String> {
    let root_path = Path::new(&root);
    let root_canon =
        fs::canonicalize(root_path).map_err(|error| format!("raiz indisponível: {error}"))?;
    let candidate = Path::new(&path);
    if candidate.is_absolute() {
        return Err("caminho absoluto não é permitido; use o caminho relativo à raiz".to_owned());
    }
    let target = fs::canonicalize(root_path.join(candidate))
        .map_err(|_| "arquivo citado não encontrado na raiz".to_owned())?;
    if !target.starts_with(&root_canon) {
        return Err("o caminho citado aponta para fora da raiz; não foi aberto".to_owned());
    }
    if !target.is_file() {
        return Err("a fonte citada não é um arquivo".to_owned());
    }
    if cfg!(not(windows)) {
        return Err("revelar arquivo no explorador está disponível somente no Windows".to_owned());
    }
    let status = std::process::Command::new("explorer.exe")
        .arg(format!("/select,{}", target.display()))
        .status()
        .map_err(|error| format!("falha ao abrir o explorador: {error}"))?;
    if !status.success() {
        return Err("o explorador não confirmou a abertura do arquivo".to_owned());
    }
    Ok(match lines {
        Some(range) if !range.trim().is_empty() => format!("{} ({range})", target.display()),
        _ => target.display().to_string(),
    })
}

fn build_ai_request(
    root: &Path,
    question: &str,
    task: AiTask,
    config: &AiProviderConfig,
) -> Result<AiRequest, String> {
    config.validate().map_err(|error| error.to_string())?;
    let report = audit::discover_project(root).map_err(|error| error.to_string())?;
    build_discovery_request(&report, question, task, config).map_err(|error| error.to_string())
}

fn ensure_preview_matches(request: &AiRequest, expected_fingerprint: &str) -> Result<(), String> {
    if request.fingerprint() != expected_fingerprint {
        return Err(
            "o conteúdo revisado mudou desde a prévia; prepare uma nova prévia antes de autorizar"
                .to_owned(),
        );
    }
    Ok(())
}

fn authorization(confirmed: bool) -> SendAuthorization {
    if confirmed {
        SendAuthorization::explicit()
    } else {
        SendAuthorization::default()
    }
}

/// Produz o grafo de dependências com as classificações feitas pelo núcleo.
#[tauri::command]
fn analyze_project(path: String) -> Result<Analysis, String> {
    let root = Path::new(&path);
    let contract = load_contract(&root.join("auditor.toml")).map_err(|error| error.to_string())?;
    let inventory = discover(root, &contract).map_err(|error| error.to_string())?;
    analysis::analyze(root, &contract, &inventory).map_err(|error| error.to_string())
}

/// Devolve o texto do `auditor.toml` para visualização somente leitura.
#[tauri::command]
fn read_contract(path: String) -> Result<String, String> {
    let contract_path = Path::new(&path).join("auditor.toml");
    fs::read_to_string(contract_path).map_err(|error| error.to_string())
}

/// Detecta a raiz com ou sem contrato e escolhe o modo no núcleo.
#[tauri::command]
fn load_project(path: String) -> Result<ProjectRun, String> {
    audit::project_run(Path::new(&path)).map_err(|error| error.to_string())
}

/// Produz a descoberta somente leitura para a tela inicial do assistente.
#[tauri::command]
fn discover_project(path: String) -> Result<DiscoveryReport, String> {
    audit::discover_project(Path::new(&path)).map_err(|error| error.to_string())
}

/// Inicia o rascunho a partir da descoberta ou de um contrato existente.
#[tauri::command]
fn start_draft(path: String) -> Result<ContractDraft, String> {
    let root = Path::new(&path);
    let contract_path = root.join("auditor.toml");
    if contract_path.exists() {
        let contract = load_contract(&contract_path).map_err(|error| error.to_string())?;
        Ok(builder::draft_from_contract(&contract))
    } else {
        let report = audit::discover_project(root).map_err(|error| error.to_string())?;
        Ok(builder::draft_from_discovery(&report))
    }
}

/// Devolve as camadas iniciais do preset escolhido, calculadas no núcleo.
#[tauri::command]
fn preset_layers(profile: String) -> Result<Vec<DraftLayer>, String> {
    let profile = match profile.as_str() {
        "modular_monolith" => BuilderProfile::ModularMonolith,
        "layered_monolith" => BuilderProfile::LayeredMonolith,
        "clean_hexagonal" => BuilderProfile::CleanHexagonal,
        other => return Err(format!("perfil desconhecido: {other}")),
    };
    Ok(builder::preset_layers(profile))
}

/// Valida escolhas sem tratar decisões pendentes como falha operacional.
#[tauri::command]
fn validate_contract_draft(draft: ContractDraft) -> Result<ValidationResult, String> {
    builder::validate_draft_result(&draft).map_err(|error| error.to_string())
}

/// Devolve a prévia TOML do rascunho, sem gravar nenhum arquivo.
#[tauri::command]
fn preview_contract(draft: ContractDraft) -> Result<String, String> {
    let contract = builder::validate_draft(&draft).map_err(|error| error.to_string())?;
    contract::render_contract(&contract).map_err(|error| error.to_string())
}

/// Descreve os efeitos do rascunho com os identificadores de regra do núcleo.
#[tauri::command]
fn draft_effects(draft: ContractDraft) -> DraftEffects {
    builder::draft_effects(&draft)
}

/// Mostra o diff entre o contrato atual e a prévia, sem gravar arquivos.
#[tauri::command]
fn contract_diff(path: String, draft: ContractDraft) -> Result<ContractDiff, String> {
    let root = Path::new(&path);
    let contract_path = root.join("auditor.toml");
    let current = match fs::read_to_string(&contract_path) {
        Ok(text) => text,
        Err(source) if source.kind() == io::ErrorKind::NotFound => String::new(),
        Err(source) => return Err(source.to_string()),
    };
    let contract = builder::validate_draft(&draft).map_err(|error| error.to_string())?;
    let preview = contract::render_contract(&contract).map_err(|error| error.to_string())?;
    let mut diff = builder::contract_diff(&current, &preview);
    diff.exists = contract_path
        .try_exists()
        .map_err(|error| error.to_string())?;
    Ok(diff)
}

/// Grava o contrato aprovado e executa a conformidade, tudo no núcleo.
#[tauri::command]
fn save_contract(
    path: String,
    draft: ContractDraft,
    authorization: SaveAuthorization,
) -> Result<SaveOutcome, String> {
    builder::save_draft(Path::new(&path), &draft, &authorization).map_err(|error| error.to_string())
}

/// Lista execuções gravadas no banco local, da mais recente para a mais antiga.
#[tauri::command]
fn history_list(
    database: String,
    project: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<RunSummary>, String> {
    let store = History::open(Path::new(&database)).map_err(|error| error.to_string())?;
    store
        .list(project.as_deref(), limit.unwrap_or(50))
        .map_err(|error| error.to_string())
}

/// Registra a execução discriminada pelo núcleo, em qualquer modo suportado.
#[tauri::command]
fn history_record(path: String, database: String, checkup: Option<bool>) -> Result<i64, String> {
    let root = Path::new(&path);
    let mut store = History::open(Path::new(&database)).map_err(|error| error.to_string())?;
    if checkup.unwrap_or(false) {
        let report = audit::checkup_project(root).map_err(|error| error.to_string())?;
        return store
            .record(root, &report)
            .map_err(|error| error.to_string());
    }
    let run = audit::project_run(root).map_err(|error| error.to_string())?;
    store
        .record_run(root, &run)
        .map_err(|error| error.to_string())
}

/// Registra a raiz para que a desinstalação saiba quais contratos remover.
#[tauri::command]
fn register_project(app: tauri::AppHandle, path: String) -> Result<(), String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?;
    register_project_at(&registration_file(&app_data_dir), Path::new(&path))
}

/// Abre o seletor de pasta como janela filha, ancorada à janela principal.
#[tauri::command]
async fn select_project_folder(
    app: tauri::AppHandle,
    window: tauri::Window,
) -> Result<Option<String>, String> {
    let (sender, mut receiver) = tauri::async_runtime::channel(1);
    app.dialog()
        .file()
        .set_parent(&window)
        .set_title("Selecionar projeto")
        .pick_folder(move |folder| {
            let _ = sender.blocking_send(folder.map(|path| path.to_string()));
        });
    receiver
        .recv()
        .await
        .ok_or_else(|| "seletor de pasta encerrado sem resposta".to_string())
}

/// Inicia a aplicação com apenas os comandos explícitos acima disponíveis.
pub fn run() {
    install_panic_hook();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
            let log_path = init_diagnostics(&app_data_dir);
            log_event("desktop.setup", "setup iniciado");
            if app.get_webview_window("main").is_some() {
                log_event("desktop.window", "janela principal encontrada");
            } else {
                log_event("desktop.window", "janela principal NAO encontrada");
            }
            log_event("desktop.log_file", &log_path.to_string_lossy());
            Ok(())
        })
        .on_page_load(|window, payload| {
            let event = match payload.event() {
                tauri::webview::PageLoadEvent::Started => "started",
                tauri::webview::PageLoadEvent::Finished => "finished",
            };
            log_event(
                "desktop.page_load",
                &format!("label={} {event} url={}", window.label(), payload.url()),
            );
        })
        .invoke_handler(tauri::generate_handler![
            default_database,
            audit_project,
            checkup_project,
            ai_context,
            ai_provider_defaults,
            ai_preview,
            ai_analyze,
            ai_builder_suggestion,
            reveal_ai_source,
            analyze_project,
            read_contract,
            load_project,
            discover_project,
            start_draft,
            preset_layers,
            validate_contract_draft,
            preview_contract,
            draft_effects,
            contract_diff,
            save_contract,
            history_list,
            history_record,
            register_project,
            select_project_folder,
            log_frontend_event
        ])
        .build(tauri::generate_context!())
        .expect("falha ao iniciar a aplicação desktop")
        .run(|_app, event| match &event {
            tauri::RunEvent::ExitRequested { .. } => log_event("desktop.exit_requested", ""),
            tauri::RunEvent::Exit => log_event("desktop.exit", ""),
            tauri::RunEvent::Ready => log_event("desktop.ready", ""),
            _ => {}
        });
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    /// Raiz de uma fixture de projeto, relativa ao crate do adaptador.
    fn project_fixture(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../tests/fixtures/projects")
            .join(name)
    }

    #[test]
    fn database_is_kept_inside_the_application_data_directory() {
        let app_data = PathBuf::from("app-data").join("com.vibecodingauditor.desktop");
        assert_eq!(database_in(&app_data), app_data.join("auditor.db"));
    }

    #[test]
    fn registration_file_is_kept_inside_the_application_data_directory() {
        let app_data = PathBuf::from("app-data").join("com.vibecodingauditor.desktop");
        assert_eq!(
            registration_file(&app_data),
            app_data.join("registered-projects.txt")
        );
    }

    #[test]
    fn register_project_at_records_an_absolute_root_only_once() {
        let project = TempProject::new("clean");
        let file = std::env::temp_dir().join(format!(
            "vca-registro-{}-{}.txt",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("relógio do sistema")
                .as_nanos()
        ));

        register_project_at(&file, &project.0).expect("project must be registered");
        register_project_at(&file, &project.0).expect("duplicate must be ignored");
        let content = fs::read_to_string(&file).expect("manifest must exist");
        let expected = std::path::absolute(&project.0)
            .expect("absolute path")
            .to_string_lossy()
            .into_owned();

        assert_eq!(content.lines().count(), 1);
        assert_eq!(content.trim_end(), expected);
        let _ = fs::remove_file(&file);
    }

    #[test]
    fn register_project_at_rejects_a_missing_root() {
        let file = std::env::temp_dir().join(format!(
            "vca-registro-inexistente-{}.txt",
            std::process::id()
        ));
        let missing = std::env::temp_dir().join("vca-raiz-inexistente-para-registro");

        let error = register_project_at(&file, &missing).expect_err("missing root must fail");

        assert!(error.contains("não é um diretório"), "{error}");
        assert!(
            !file.exists(),
            "no manifest should be created for a failed registration"
        );
    }

    #[test]
    fn audit_command_delegates_to_the_core() {
        let root = project_fixture("clean");
        let from_command =
            audit_project(root.to_string_lossy().into_owned()).expect("command must succeed");
        let from_core = auditor_core::audit::audit_project(&root).expect("core must succeed");

        assert_eq!(from_command, from_core);
        assert!(!from_command.has_findings());
    }

    #[test]
    fn audit_command_exposes_v2_layer_finding_without_adapter_rules() {
        let root = project_fixture("layer_boundaries");
        let from_command =
            audit_project(root.to_string_lossy().into_owned()).expect("command must succeed");
        let from_core = auditor_core::audit::audit_project(&root).expect("core must succeed");

        assert_eq!(from_command, from_core);
        assert!(from_command.findings.iter().any(|finding| {
            finding.rule_id == "dep.layer_not_allowed"
                && finding.id
                    == "dep.layer_not_allowed:application:infrastructure:src/application/rules.rs"
        }));
    }

    #[test]
    fn checkup_command_delegates_to_the_core_without_rules() {
        let root = project_fixture("checkup_cycle");
        let from_command =
            checkup_project(root.to_string_lossy().into_owned()).expect("command must succeed");
        let from_core = auditor_core::audit::checkup_project(&root).expect("core must succeed");

        assert_eq!(from_command, from_core);
        assert_eq!(
            from_command.mode,
            auditor_core::audit::ExecutionMode::Checkup
        );
        assert!(from_command.checkup.is_some());
        assert!(from_command.findings.iter().any(|finding| {
            finding.rule_id == "checkup.cycle"
                && finding.severity == auditor_core::findings::Severity::NeedsReview
        }));
    }

    #[test]
    fn analyze_command_delegates_to_the_core() {
        let root = project_fixture("dependencies");
        let contract = load_contract(&root.join("auditor.toml")).expect("contract must load");
        let inventory = discover(&root, &contract).expect("discovery must succeed");
        let from_core = analysis::analyze(&root, &contract, &inventory).expect("core must succeed");
        let from_command =
            analyze_project(root.to_string_lossy().into_owned()).expect("command must succeed");

        assert_eq!(from_command, from_core);
        assert_eq!(from_command.edges.len(), 6);
    }

    #[test]
    fn contract_command_returns_the_project_contract() {
        let root = project_fixture("partial");
        let text =
            read_contract(root.to_string_lossy().into_owned()).expect("command must succeed");

        assert!(text.contains("schema_version = 1"));
        assert!(text.contains("projeto-parcial"));
    }

    #[test]
    fn load_project_command_detects_the_execution_mode() {
        let missing = project_fixture("discovery_no_contract");
        let from_command =
            load_project(missing.to_string_lossy().into_owned()).expect("command must succeed");
        let from_core = audit::project_run(&missing).expect("core must succeed");
        assert_eq!(from_command, from_core);
        assert_eq!(
            from_command.mode(),
            auditor_core::audit::ExecutionMode::Discovery
        );

        let present = project_fixture("clean");
        let from_command =
            load_project(present.to_string_lossy().into_owned()).expect("command must succeed");
        assert_eq!(
            from_command.mode(),
            auditor_core::audit::ExecutionMode::Compliance
        );
    }

    /// Cópia temporária de uma fixture, removida ao fim do teste.
    struct TempProject(PathBuf);

    impl TempProject {
        fn new(fixture: &str) -> Self {
            use std::sync::atomic::{AtomicU64, Ordering};
            use std::time::{SystemTime, UNIX_EPOCH};

            static NEXT: AtomicU64 = AtomicU64::new(0);
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("relógio do sistema")
                .as_nanos();
            let root = std::env::temp_dir().join(format!(
                "auditor-tauri-e46-{}-{nanos}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            copy_directory(&project_fixture(fixture), &root);
            Self(root)
        }

        fn text(&self) -> String {
            self.0.to_string_lossy().into_owned()
        }
    }

    impl Drop for TempProject {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn copy_directory(from: &Path, to: &Path) {
        std::fs::create_dir_all(to).expect("destino da cópia");
        for entry in std::fs::read_dir(from).expect("origem da cópia") {
            let entry = entry.expect("entrada legível");
            let target = to.join(entry.file_name());
            if entry.file_type().expect("tipo da entrada").is_dir() {
                copy_directory(&entry.path(), &target);
            } else {
                std::fs::copy(entry.path(), &target).expect("arquivo copiado");
            }
        }
    }

    #[test]
    fn contract_diff_command_delegates_to_the_core() {
        let root = project_fixture("clean");
        let draft = start_draft(root.to_string_lossy().into_owned()).expect("draft must start");
        let current = read_contract(root.to_string_lossy().into_owned()).expect("contract text");
        let from_command =
            contract_diff(root.to_string_lossy().into_owned(), draft.clone()).expect("command");

        let contract = builder::validate_draft(&draft).expect("draft must be valid");
        let preview = contract::render_contract(&contract).expect("preview must render");
        let mut from_core = builder::contract_diff(&current, &preview);
        from_core.exists = true;

        assert_eq!(from_command, from_core);
        assert!(from_command.exists);
    }

    #[test]
    fn save_contract_command_refuses_overwrite_without_confirmation() {
        let project = TempProject::new("clean");
        let path = project.0.join("auditor.toml");
        let original = std::fs::read_to_string(&path).expect("contract must exist");
        let draft = start_draft(project.text()).expect("draft must start");

        let error = save_contract(project.text(), draft, SaveAuthorization::Create)
            .expect_err("create must not overwrite");
        assert!(error.contains("substituição exige confirmação"), "{error}");
        assert_eq!(
            std::fs::read_to_string(&path).expect("contract preserved"),
            original
        );
    }

    #[test]
    fn save_contract_command_delegates_to_the_core() {
        let command_project = TempProject::new("discovery_no_contract");
        let core_project = TempProject::new("discovery_no_contract");
        let draft = builder::empty_draft("delegado");

        let from_command = save_contract(
            command_project.text(),
            draft.clone(),
            SaveAuthorization::Create,
        )
        .expect("command must save");
        let from_core = builder::save_draft(&core_project.0, &draft, &SaveAuthorization::Create)
            .expect("core must save");

        assert_eq!(from_command.saved, from_core.saved);
        assert_eq!(from_command.replaced, from_core.replaced);
        assert_eq!(from_command.run.mode, from_core.run.mode);
        assert_eq!(from_command.run.contract, from_core.run.contract);
        assert_eq!(
            from_command.run.report.summary,
            from_core.run.report.summary
        );
    }

    #[test]
    fn history_record_command_records_discovery_with_explicit_mode() {
        let project = TempProject::new("discovery_no_contract");
        let database = project.0.join("historico.db");
        let database_text = database.to_string_lossy().into_owned();

        let id = history_record(project.text(), database_text.clone(), None)
            .expect("discovery run must be recorded");
        let store = History::open(Path::new(&database_text)).expect("history must open");
        let detail = store.get(id).expect("recorded run must be readable");

        assert_eq!(
            detail.run.execution_mode,
            auditor_core::audit::ExecutionMode::Discovery
        );
        assert_eq!(detail.run.contract_identity, None);
        assert_eq!(detail.run.schema_version, 0);
        assert!(detail.findings.is_empty());
    }

    #[test]
    fn history_record_command_accepts_an_explicit_checkup_run() {
        let project = TempProject::new("checkup_cycle");
        let database = project.0.join("checkup.db");
        let database_text = database.to_string_lossy().into_owned();

        let id = history_record(project.text(), database_text.clone(), Some(true))
            .expect("check-up run must be recorded");
        let store = History::open(Path::new(&database_text)).expect("history must open");
        let detail = store.get(id).expect("recorded run must be readable");

        assert_eq!(
            detail.run.execution_mode,
            auditor_core::audit::ExecutionMode::Checkup
        );
        assert_eq!(detail.run.contract_identity, None);
        assert_eq!(detail.findings.len(), 1);
        assert_eq!(detail.findings[0].rule_id, "checkup.cycle");
    }

    #[test]
    fn discover_command_delegates_to_the_core() {
        let root = project_fixture("discovery_candidates");
        let from_command =
            discover_project(root.to_string_lossy().into_owned()).expect("command must succeed");
        let from_core = audit::discover_project(&root).expect("core must succeed");

        assert_eq!(from_command, from_core);
        assert_eq!(from_command.candidates.candidate_modules.len(), 3);
    }

    #[test]
    fn start_draft_command_uses_suggestions_without_a_contract() {
        let root = project_fixture("discovery_candidates");
        let draft = start_draft(root.to_string_lossy().into_owned()).expect("command must succeed");

        assert_eq!(draft.modules.len(), 3);
        assert!(draft.modules.iter().all(|module| module.needs_confirmation));
        assert!(!draft.pending_decisions.is_empty());
    }

    #[test]
    fn start_draft_command_uses_the_existing_contract() {
        let root = project_fixture("clean");
        let draft = start_draft(root.to_string_lossy().into_owned()).expect("command must succeed");

        assert!(!draft.modules.is_empty());
        assert!(
            draft
                .modules
                .iter()
                .all(|module| !module.needs_confirmation)
        );
        assert!(draft.pending_decisions.is_empty());
    }

    #[test]
    fn validation_command_keeps_pending_choices_as_interface_state() {
        let mut draft = start_draft(project_fixture("clean").to_string_lossy().into_owned())
            .expect("draft must start");
        let accepted = validate_contract_draft(draft.clone()).expect("command must succeed");
        assert!(accepted.valid);
        assert!(accepted.identity.is_some());

        draft.modules[0].needs_confirmation = true;
        let rejected = validate_contract_draft(draft).expect("command must succeed");
        assert!(!rejected.valid);
        assert!(rejected.identity.is_none());
        assert!(rejected.errors[0].contains("módulo ainda não confirmado"));
    }

    #[test]
    fn preview_command_uses_the_official_serializer() {
        let draft = start_draft(project_fixture("clean").to_string_lossy().into_owned())
            .expect("draft must start");
        let text = preview_contract(draft.clone()).expect("command must succeed");
        let contract = auditor_core::contract::parse_contract(&text).expect("TOML must be valid");

        assert_eq!(contract.schema_version, 3);
        assert_eq!(
            text,
            auditor_core::contract::render_contract(&contract).expect("core must render")
        );
    }

    #[test]
    fn preset_layers_command_uses_the_core_preset() {
        let layers = preset_layers("clean_hexagonal".to_owned()).expect("command must succeed");

        assert_eq!(
            layers,
            builder::preset_layers(BuilderProfile::CleanHexagonal)
        );
        assert_eq!(layers.len(), 4);
        assert!(preset_layers("desconhecido".to_owned()).is_err());
    }

    #[test]
    fn effects_command_delegates_to_the_core() {
        let draft = start_draft(project_fixture("clean").to_string_lossy().into_owned())
            .expect("draft must start");
        let from_command = draft_effects(draft.clone());
        let from_core = auditor_core::builder::draft_effects(&draft);

        assert_eq!(from_command, from_core);
        assert!(
            from_command
                .rule_ids
                .contains(&"dep.not_allowed".to_owned())
        );
        assert!(
            !from_command
                .rule_ids
                .contains(&"dep.layer_not_allowed".to_owned())
        );
    }

    #[test]
    fn ai_context_command_delegates_to_the_core() {
        let root = project_fixture("checkup_cycle");
        let report = audit::checkup_project(&root).expect("core must succeed");
        let id = report.findings[0].id.clone();
        let text = ai_context(root.to_string_lossy().into_owned(), Some(id.clone()), true)
            .expect("command must succeed");

        assert_eq!(
            text,
            ai_context::context(&report, Some(&id)).expect("core must succeed")
        );
        assert!(text.contains("checkup.cycle"));
        assert!(text.contains("Revise antes de copiar"));
    }

    #[test]
    fn ai_context_command_refuses_unknown_finding_and_discovery() {
        let root = project_fixture("checkup_cycle");
        let error = ai_context(
            root.to_string_lossy().into_owned(),
            Some("inexistente".to_owned()),
            true,
        )
        .expect_err("unknown finding must fail");
        assert!(error.contains("achado não encontrado"));

        let discovery = project_fixture("discovery_no_contract");
        let error = ai_context(discovery.to_string_lossy().into_owned(), None, false)
            .expect_err("discovery must not produce a context");
        assert!(error.contains("descoberta"));
    }

    fn ai_config() -> AiProviderConfig {
        AiProviderConfig {
            model: "modelo-local".to_owned(),
            ..AiProviderConfig::default()
        }
    }

    #[test]
    fn ai_preview_is_deterministic_and_loopback_only() {
        let root = project_fixture("discovery_documentation");
        let path = root.to_string_lossy().into_owned();
        let first = ai_preview(
            path.clone(),
            "O que a documentação declara?".to_owned(),
            AiTask::DocumentSummary,
            ai_config(),
        )
        .expect("prévia deve ser montada");
        let second = ai_preview(
            path,
            "O que a documentação declara?".to_owned(),
            AiTask::DocumentSummary,
            ai_config(),
        )
        .expect("prévia deve ser determinística");

        assert_eq!(first.fingerprint, second.fingerprint);
        assert_eq!(first.processing, "local");
        assert!(first.destination.contains("127.0.0.1"));
        assert!(
            first
                .request
                .evidence
                .iter()
                .any(|item| item.id == "fact:report")
        );
        assert!(
            first
                .request
                .evidence
                .iter()
                .any(|item| item.kind == auditor_ai::AiEvidenceKind::Documentation)
        );
        let serialized = serde_json::to_string(&first.request).expect("serialização");
        assert!(!serialized.contains("abc123"));

        let remote = AiProviderConfig {
            endpoint: "http://api.example.com/v1/chat/completions".to_owned(),
            ..ai_config()
        };
        assert!(
            ai_preview(
                root.to_string_lossy().into_owned(),
                "Pergunta.".to_owned(),
                AiTask::DocumentSummary,
                remote
            )
            .is_err()
        );
    }

    #[test]
    fn ai_analyze_requires_confirmation_and_matching_preview() {
        let path = project_fixture("discovery_documentation")
            .to_string_lossy()
            .into_owned();
        let preview = ai_preview(
            path.clone(),
            "Compare declaração e código.".to_owned(),
            AiTask::IntentImplementationComparison,
            ai_config(),
        )
        .expect("prévia deve ser montada");

        let unconfirmed = ai_analyze(
            path.clone(),
            "Compare declaração e código.".to_owned(),
            AiTask::IntentImplementationComparison,
            ai_config(),
            preview.fingerprint.clone(),
            false,
        )
        .expect_err("sem confirmação não deve enviar");
        assert!(
            unconfirmed.contains("confirmação explícita"),
            "{unconfirmed}"
        );

        let changed = ai_analyze(
            path,
            "Compare declaração e código.".to_owned(),
            AiTask::IntentImplementationComparison,
            ai_config(),
            "0000000000000000".to_owned(),
            true,
        )
        .expect_err("prévia divergente não deve enviar");
        assert!(changed.contains("mudou desde a prévia"), "{changed}");
    }

    #[test]
    fn ai_builder_suggestion_requires_confirmation_and_matching_preview() {
        let path = project_fixture("discovery_documentation")
            .to_string_lossy()
            .into_owned();
        let preview = ai_preview(
            path.clone(),
            BUILDER_SUGGESTION_QUESTION.to_owned(),
            AiTask::BuilderProfileSuggestion,
            ai_config(),
        )
        .expect("prévia deve ser montada");
        assert!(
            preview
                .request
                .system_prompt
                .contains("builder_profile_suggestion")
        );

        let unconfirmed = ai_builder_suggestion(
            path.clone(),
            BUILDER_SUGGESTION_QUESTION.to_owned(),
            ai_config(),
            preview.fingerprint.clone(),
            false,
        )
        .expect_err("sem confirmação não deve enviar");
        assert!(
            unconfirmed.contains("confirmação explícita"),
            "{unconfirmed}"
        );

        let changed = ai_builder_suggestion(
            path,
            BUILDER_SUGGESTION_QUESTION.to_owned(),
            ai_config(),
            "0000000000000000".to_owned(),
            true,
        )
        .expect_err("prévia divergente não deve enviar");
        assert!(changed.contains("mudou desde a prévia"), "{changed}");
    }

    #[test]
    fn ai_preview_masks_obvious_secret_from_selected_document() {
        let root = std::env::temp_dir().join(format!("vca-ai-preview-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("src")).expect("src");
        fs::write(root.join("src/lib.rs"), "pub fn ok() {}\n").expect("code");
        fs::write(
            root.join("README.md"),
            "password = abc123\nArquitetura em camadas.",
        )
        .expect("readme");
        let config = AiProviderConfig {
            model: "modelo-local".to_owned(),
            ..AiProviderConfig::default()
        };
        let preview = ai_preview(
            root.to_string_lossy().to_string(),
            "Explique o projeto".to_owned(),
            AiTask::DocumentSummary,
            config,
        )
        .expect("preview");
        let serialized = serde_json::to_string(&preview.request).expect("serializa");
        assert!(!serialized.contains("abc123"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn ai_commands_refuse_remote_endpoint_before_building() {
        let path = project_fixture("discovery_documentation")
            .to_string_lossy()
            .into_owned();
        let config = AiProviderConfig {
            endpoint: "https://api.example.com/v1/chat/completions".to_owned(),
            model: "modelo-local".to_owned(),
            ..AiProviderConfig::default()
        };
        let error = ai_preview(path, "Explique".to_owned(), AiTask::DocumentSummary, config)
            .expect_err("endpoint remoto deve falhar");
        assert!(error.contains("endpoint") || error.contains("loopback") || error.contains("HTTP"));
    }

    #[test]
    fn reveal_ai_source_refuses_paths_outside_the_root() {
        let root = project_fixture("discovery_documentation");
        let path = root.to_string_lossy().into_owned();
        let escaped = reveal_ai_source(
            path.clone(),
            "../../../../Cargo.toml".to_owned(),
            Some("L1-L2".to_owned()),
        )
        .expect_err("caminho fora da raiz deve ser recusado");
        assert!(escaped.contains("fora da raiz"), "{escaped}");

        let absolute = reveal_ai_source(
            path,
            root.join("README.md").to_string_lossy().into_owned(),
            None,
        )
        .expect_err("caminho absoluto deve ser recusado");
        assert!(absolute.contains("absoluto"), "{absolute}");
    }
}
