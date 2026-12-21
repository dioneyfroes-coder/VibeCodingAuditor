use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

use clap::{CommandFactory, Parser, Subcommand, ValueEnum};

/// Auditor local de arquitetura de projetos.
#[derive(Parser, Debug)]
#[command(name = "vibe-coding-auditor-cli", version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Cria um modelo inicial de `auditor.toml` no diretório informado.
    Init {
        /// Diretório onde o modelo será criado (padrão: diretório atual).
        path: Option<PathBuf>,
    },
    /// Inventaria arquivos de um projeto a partir do `auditor.toml` da raiz.
    Scan {
        /// Diretório raiz do projeto a ser auditado.
        root: PathBuf,
    },
    /// Analisa dependências Rust e mostra o grafo de módulos do contrato.
    Analyze {
        /// Diretório raiz do projeto a ser auditado.
        root: PathBuf,
    },
    /// Executa descoberta explícita, mesmo quando existe contrato válido.
    Discover {
        /// Diretório raiz do projeto a ser descoberto.
        root: PathBuf,
        /// Formato do relatório.
        #[arg(long, value_enum, default_value = "text")]
        format: OutputFormat,
        /// Arquivo onde gravar o relatório; sem este argumento, imprime no terminal.
        #[arg(long)]
        output: Option<PathBuf>,
        /// Caminho extra de documentação, relativo à raiz; pode repetir.
        #[arg(long, value_name = "CAMINHO")]
        doc_path: Vec<String>,
        /// Limite de documentos selecionados.
        #[arg(long, value_name = "N", default_value_t = auditor_core::discovery::documentation::DEFAULT_MAX_FILES)]
        doc_max_files: usize,
        /// Limite por documento, em bytes.
        #[arg(long, value_name = "BYTES", default_value_t = auditor_core::discovery::documentation::DEFAULT_MAX_FILE_BYTES)]
        doc_max_file_bytes: u64,
        /// Limite total do contexto de documentação, em bytes.
        #[arg(long, value_name = "BYTES", default_value_t = auditor_core::discovery::documentation::DEFAULT_MAX_CONTEXT_BYTES)]
        doc_max_context_bytes: u64,
    },
    /// Executa verificações rápidas sem usar `auditor.toml`.
    Checkup {
        /// Diretório raiz do projeto a ser verificado.
        root: PathBuf,
        /// Formato do relatório.
        #[arg(long, value_enum, default_value = "text")]
        format: OutputFormat,
        /// Arquivo onde gravar o relatório; sem este argumento, imprime no terminal.
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Gera um contexto local para revisar e copiar manualmente para uma IA.
    Context {
        /// Diretório raiz do projeto já auditado.
        root: PathBuf,
        /// Identificador de um achado; sem este argumento, inclui todos.
        #[arg(long)]
        finding: Option<String>,
        /// Executa o check-up rápido em vez de escolher o modo pelo contrato.
        #[arg(long)]
        checkup: bool,
    },
    /// Aplica as regras e gera um relatório de auditoria.
    Audit {
        /// Diretório raiz do projeto a ser auditado.
        root: PathBuf,
        /// Formato do relatório.
        #[arg(long, value_enum, default_value = "text")]
        format: OutputFormat,
        /// Arquivo onde gravar o relatório; sem este argumento, imprime no terminal.
        #[arg(long)]
        output: Option<PathBuf>,
        /// Arquivo com saída de `git diff`; limita achados a arquivos e linhas alterados.
        #[arg(long, value_name = "ARQUIVO")]
        diff: Option<PathBuf>,
    },
    /// Registra, consulta e compara auditorias no banco local.
    History {
        /// Caminho do banco de histórico.
        #[arg(long, default_value = auditor_core::history::DEFAULT_DATABASE, global = true)]
        database: PathBuf,
        /// Operação de histórico desejada.
        #[command(subcommand)]
        action: HistoryCommands,
    },
}

/// Operações disponíveis no subcomando `history`.
#[derive(Subcommand, Debug)]
enum HistoryCommands {
    /// Executa a auditoria e grava o resultado no histórico.
    Record {
        /// Diretório raiz do projeto a ser auditado.
        root: PathBuf,
        /// Executa o check-up rápido em vez de escolher o modo pelo contrato.
        #[arg(long)]
        checkup: bool,
    },
    /// Lista execuções gravadas, da mais recente para a mais antiga.
    List {
        /// Filtra por nome de projeto do contrato.
        #[arg(long)]
        project: Option<String>,
        /// Número máximo de execuções mostradas.
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Mostra uma execução gravada com achados e limitações.
    Show {
        /// Identificador da execução.
        id: i64,
    },
    /// Compara duas execuções e separa achados novos, resolvidos e persistentes.
    Compare {
        /// Identificador da execução usada como linha de base.
        before: i64,
        /// Identificador da execução comparada com a linha de base.
        after: i64,
    },
}

/// Formato de saída aceito pelo subcomando `audit`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum OutputFormat {
    /// Texto legível no terminal.
    Text,
    /// JSON estruturado para consumo por outras ferramentas.
    Json,
    /// Markdown para revisão humana.
    Markdown,
}

impl From<OutputFormat> for auditor_core::report::ReportFormat {
    fn from(format: OutputFormat) -> Self {
        match format {
            OutputFormat::Text => Self::Text,
            OutputFormat::Json => Self::Json,
            OutputFormat::Markdown => Self::Markdown,
        }
    }
}

fn main() {
    let exit_code = match dispatch_command(Args::parse()) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("Falha operacional: {error}");
            2
        }
    };
    std::process::exit(i32::from(exit_code));
}

/// Despacha o comando selecionado e devolve o código de saída.
fn dispatch_command(args: Args) -> Result<u8, Box<dyn std::error::Error>> {
    match args.command {
        Some(Commands::Init { path }) => {
            let directory = path.unwrap_or_else(|| PathBuf::from("."));
            init_contract(&directory)?;
            Ok(0)
        }
        Some(Commands::Scan { root }) => {
            scan_project(&root)?;
            Ok(0)
        }
        Some(Commands::Analyze { root }) => {
            analyze_project(&root)?;
            Ok(0)
        }
        Some(Commands::Discover {
            root,
            format,
            output,
            doc_path,
            doc_max_files,
            doc_max_file_bytes,
            doc_max_context_bytes,
        }) => discover_command(
            &root,
            format,
            output.as_deref(),
            &documentation_options(
                doc_path,
                doc_max_files,
                doc_max_file_bytes,
                doc_max_context_bytes,
            ),
        ),
        Some(Commands::Checkup {
            root,
            format,
            output,
        }) => checkup_command(&root, format, output.as_deref()),
        Some(Commands::Context {
            root,
            finding,
            checkup,
        }) => context_command(&root, finding.as_deref(), checkup),
        Some(Commands::Audit {
            root,
            format,
            output,
            diff,
        }) => audit_command(&root, format, output.as_deref(), diff.as_deref()),
        Some(Commands::History { database, action }) => history_command(&database, action),
        None => {
            println!("{}", presentation_text());
            Args::command().print_help()?;
            println!();
            Ok(0)
        }
    }
}

/// Apresentação exibida quando a CLI é iniciada sem subcomando.
fn presentation_text() -> &'static str {
    "Vibe Coding Auditor — CLI de auditoria local.\nEste executável é a linha de comando; para a interface gráfica use auditor-desktop.exe.\n"
}

/// Escreve o modelo sem sobrescrever um contrato existente.
fn init_contract(directory: &Path) -> std::io::Result<()> {
    let target = directory.join("auditor.toml");
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&target)?;
    file.write_all(auditor_core::contract::EXAMPLE_CONTRACT.as_bytes())?;

    println!("Modelo criado em {}", target.display());
    println!("Revise e confirme o contrato antes de tratá-lo como aprovado.");
    Ok(())
}

/// Apresenta o inventário no modo escolhido pela presença do contrato.
fn scan_project(root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let scan = auditor_core::audit::scan_run(root)?;
    println!(
        "{}",
        auditor_core::audit::execution_mode_label(scan.mode, &scan.contract)
    );
    let inventory = scan.inventory;

    println!("Raiz: {}", inventory.root.display());
    println!("Arquivos incluídos: {}", inventory.files.len());
    for file in &inventory.files {
        println!(
            "  {} ({} bytes, ext: {:?})",
            file.path, file.size, file.extension
        );
    }
    println!("Entradas não incluídas: {}", inventory.skipped.len());
    Ok(())
}

/// Apresenta o grafo no modo escolhido pela presença do contrato.
fn analyze_project(root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let run = auditor_core::audit::analyze_run(root)?;
    println!(
        "{}",
        auditor_core::audit::execution_mode_label(run.mode, &run.contract)
    );
    let analysis = run.analysis;

    println!("Módulos: {}", analysis.modules.join(", "));
    if let Some(workspace) = &analysis.workspace {
        let packages: Vec<&str> = workspace
            .packages
            .iter()
            .map(|package| package.name.as_str())
            .collect();
        println!("Pacotes Cargo: {}", packages.join(", "));
        println!(
            "Dependências externas declaradas: {}",
            workspace.declared_dependencies.join(", ")
        );
    }

    println!("Arestas: {}", analysis.edges.len());
    for edge in &analysis.edges {
        match edge.line {
            Some(line) => println!(
                "  {} -> {} [{}] {}:{}",
                edge.from,
                edge.to,
                dependency_kind_label(edge.kind),
                edge.path,
                line
            ),
            None => println!(
                "  {} -> {} [{}] {}",
                edge.from,
                edge.to,
                dependency_kind_label(edge.kind),
                edge.path
            ),
        }
        if let Some(evidence) = &edge.evidence {
            println!("      evidência: {evidence}");
        }
    }

    println!("Revisão necessária: {}", analysis.reviews.len());
    for review in &analysis.reviews {
        match review.line {
            Some(line) => println!("  {}:{} — {}", review.path, line, review.detail),
            None => println!("  {} — {}", review.path, review.detail),
        }
    }

    println!("Pacotes observados: {}", analysis.external_packages.len());
    for relation in &analysis.external_packages {
        match relation.line {
            Some(line) => println!(
                "  {} [{}] {}:{}",
                relation.specifier,
                relation.state.as_str(),
                relation.path,
                line
            ),
            None => println!(
                "  {} [{}] {}",
                relation.specifier,
                relation.state.as_str(),
                relation.path
            ),
        }
        println!("      origem: {}", relation.origin);
        println!("      evidência: {}", relation.evidence);
    }

    println!("Declarações mod: {}", analysis.module_declarations.len());
    println!(
        "Cobertura do código: {} de {} arquivo(s) analisados",
        analysis.coverage.code_files_analyzed, analysis.coverage.code_files_included
    );
    if let Some(notice) = auditor_core::report::coverage_scope_notice(&analysis.coverage) {
        println!("{notice}");
    }
    if !analysis.coverage.unsupported_code_extensions.is_empty() {
        println!(
            "  sem analisador: {}",
            auditor_core::analysis::describe_unsupported_code_extensions(
                &analysis.coverage.unsupported_code_extensions
            )
        );
    }
    println!("Limitações: {}", analysis.limitations.len());
    for limitation in &analysis.limitations {
        println!("  - {limitation}");
    }

    if let Some(candidates) = run.candidates {
        println!("Módulos candidatos: {}", candidates.candidate_modules.len());
        for candidate in &candidates.candidate_modules {
            println!(
                "  - {} [{}] {} (confirmação necessária)",
                candidate.name,
                candidate.category.as_str(),
                candidate.path
            );
        }
        println!("Manifests reconhecidos: {}", candidates.manifests.len());
        for manifest in &candidates.manifests {
            println!(
                "  - {} [{}] [{}]",
                manifest.path,
                manifest.ecosystem.as_str(),
                manifest.status.as_str()
            );
            for package in &manifest.local_packages {
                let version = package.version.as_deref().unwrap_or("sem versão");
                println!(
                    "      pacote local: {} ({version}) em {}",
                    package.name, package.source_path
                );
            }
            for dependency in &manifest.dependencies {
                println!(
                    "      dependência: {} {} [{} / {}] — {}",
                    dependency.name,
                    dependency.version,
                    dependency.scope.as_str(),
                    dependency.destination.as_str(),
                    dependency.evidence
                );
            }
            for limitation in &manifest.limitations {
                println!("      limitação: {limitation}");
            }
        }
        println!(
            "Relações classificadas: {}",
            candidates.observed_dependencies.len()
        );
        for dependency in &candidates.observed_dependencies {
            println!(
                "  - {} -> {} [{}] {}",
                dependency.source,
                dependency.target,
                dependency.resolution.as_str(),
                dependency.detail
            );
        }
        println!("Ambiguidades: {}", candidates.ambiguities.len());
        for ambiguity in &candidates.ambiguities {
            println!("  - {} — {}", ambiguity.subject, ambiguity.detail);
        }
        println!(
            "Linguagens: {}",
            candidates
                .languages
                .iter()
                .map(|language| {
                    let analyzer = language
                        .analyzer
                        .as_deref()
                        .map(|name| format!(" ({name})"))
                        .unwrap_or_default();
                    format!("{}={}{}", language.extension, language.files, analyzer)
                })
                .collect::<Vec<_>>()
                .join(", ")
        );
        println!("Limitações da descoberta: {}", candidates.limitations.len());
        for limitation in &candidates.limitations {
            println!("  - {limitation}");
        }
    }

    Ok(())
}

/// Monta as opções locais de documentação a partir das flags da CLI.
fn documentation_options(
    extra_paths: Vec<String>,
    max_files: usize,
    max_file_bytes: u64,
    max_context_bytes: u64,
) -> auditor_core::discovery::documentation::DocumentationOptions {
    auditor_core::discovery::documentation::DocumentationOptions {
        extra_paths,
        max_files,
        max_file_bytes,
        max_context_bytes,
    }
}

/// Executa descoberta explícita e renderiza o relatório no destino escolhido.
fn discover_command(
    root: &Path,
    format: OutputFormat,
    output: Option<&Path>,
    documentation: &auditor_core::discovery::documentation::DocumentationOptions,
) -> Result<u8, Box<dyn std::error::Error>> {
    let report = auditor_core::audit::discover_run_with_options(root, documentation)?;
    write_report(report.render(format.into())?, output)?;
    Ok(0)
}

/// Executa o check-up rápido e renderiza o relatório no destino escolhido.
///
/// Achados de check-up são revisões, não violações: por isso o código de saída
/// permanece `0` mesmo quando há itens para examinar.
fn checkup_command(
    root: &Path,
    format: OutputFormat,
    output: Option<&Path>,
) -> Result<u8, Box<dyn std::error::Error>> {
    let report = auditor_core::audit::checkup_project(root)?;
    write_report(report.render(format.into())?, output)?;
    Ok(0)
}

/// Gera texto local para compartilhar manualmente um achado com uma IA.
///
/// Nenhum arquivo é gravado e nenhuma rede é acessada: a saída destina-se à
/// revisão da pessoa antes de qualquer cópia.
fn context_command(
    root: &Path,
    finding: Option<&str>,
    checkup: bool,
) -> Result<u8, Box<dyn std::error::Error>> {
    let report = if checkup {
        auditor_core::audit::checkup_project(root)?
    } else {
        match auditor_core::audit::project_run(root)? {
            auditor_core::audit::ProjectRun::Compliance(run) => run.report,
            auditor_core::audit::ProjectRun::Discovery(_) => {
                println!(
                    "Modo descoberta: não há achados que possam ser compartilhados como contexto."
                );
                return Ok(0);
            }
        }
    };

    println!("{}", auditor_core::ai_context::context(&report, finding)?);
    Ok(0)
}

/// Executa a auditoria, renderiza o relatório e o envia ao destino escolhido.
fn audit_command(
    root: &Path,
    format: OutputFormat,
    output: Option<&Path>,
    diff: Option<&Path>,
) -> Result<u8, Box<dyn std::error::Error>> {
    let (content, exit_code) = match auditor_core::audit::project_run(root)? {
        auditor_core::audit::ProjectRun::Discovery(report) => {
            if let Some(path) = diff {
                let patch = fs::read_to_string(path)?;
                let _ = auditor_core::diff::parse_unified_diff(&patch)?;
            }
            let report = if diff.is_some() {
                report.with_diff_note()
            } else {
                report
            };
            (report.render(format.into())?, 0)
        }
        auditor_core::audit::ProjectRun::Compliance(run) => {
            let report = match diff {
                Some(path) => {
                    let patch = fs::read_to_string(path)?;
                    let changes = auditor_core::diff::parse_unified_diff(&patch)?;
                    auditor_core::diff::scope_report(&run.report, &changes)
                }
                None => run.report,
            };
            let exit_code = audit_exit_code(&report);
            (report.render(format.into())?, exit_code)
        }
    };

    write_report(content, output)?;
    Ok(exit_code)
}

/// Grava o relatório no destino escolhido ou o imprime no terminal.
fn write_report(content: String, output: Option<&Path>) -> Result<(), Box<dyn std::error::Error>> {
    match output {
        Some(path) => {
            fs::write(path, content)?;
            println!("Relatório gravado em {}", path.display());
        }
        None => println!("{content}"),
    }
    Ok(())
}

/// Código `0` para execução sem achados e `1` quando há achados.
fn audit_exit_code(report: &auditor_core::report::AuditReport) -> u8 {
    if report.has_findings() { 1 } else { 0 }
}

/// Executa uma operação de histórico e devolve o código de saída.
fn history_command(
    database: &Path,
    action: HistoryCommands,
) -> Result<u8, Box<dyn std::error::Error>> {
    use auditor_core::history::{self, History};

    match action {
        HistoryCommands::Record { root, checkup } => {
            if checkup {
                let report = auditor_core::audit::checkup_project(&root)?;
                let mode = report.mode;
                let contract = report.contract.clone();
                let mut store = History::open(database)?;
                let id = store.record(&root, &report)?;
                println!("Execução #{id} gravada em {}", store.path().display());
                println!(
                    "{}",
                    auditor_core::audit::execution_mode_label(mode, &contract)
                );
                let detail = store.get(id)?;
                println!("{}", history::render_run_detail(&detail));
                return Ok(0);
            }

            let run = auditor_core::audit::project_run(&root)?;
            let mode = run.mode();
            let contract = run.contract().clone();
            let mut store = History::open(database)?;
            let id = store.record_run(&root, &run)?;
            println!("Execução #{id} gravada em {}", store.path().display());
            println!(
                "{}",
                auditor_core::audit::execution_mode_label(mode, &contract)
            );
            let detail = store.get(id)?;
            println!("{}", history::render_run_detail(&detail));
            let exit_code = match &run {
                auditor_core::audit::ProjectRun::Compliance(compliance) => {
                    audit_exit_code(&compliance.report)
                }
                auditor_core::audit::ProjectRun::Discovery(_) => 0,
            };
            Ok(exit_code)
        }
        HistoryCommands::List { project, limit } => {
            let store = History::open(database)?;
            let runs = store.list(project.as_deref(), limit)?;
            println!("{}", history::render_run_list(&runs));
            Ok(0)
        }
        HistoryCommands::Show { id } => {
            let store = History::open(database)?;
            let detail = store.get(id)?;
            println!("{}", history::render_run_detail(&detail));
            Ok(0)
        }
        HistoryCommands::Compare { before, after } => {
            let store = History::open(database)?;
            let comparison = store.compare(before, after)?;
            println!("{}", history::render_comparison(&comparison));
            Ok(0)
        }
    }
}

/// Texto estável usado na saída do terminal para cada tipo de aresta.
fn dependency_kind_label(kind: auditor_core::analysis::DependencyKind) -> &'static str {
    match kind {
        auditor_core::analysis::DependencyKind::Allowed => "permitida",
        auditor_core::analysis::DependencyKind::Forbidden => "proibida",
        auditor_core::analysis::DependencyKind::Unresolved => "não resolvida",
        auditor_core::analysis::DependencyKind::Observed => "observada",
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;
    use clap::Parser;
    use clap::error::ErrorKind;

    use super::Args;
    use super::Commands;
    use super::HistoryCommands;
    use super::OutputFormat;
    use super::Path;
    use super::audit_exit_code;
    use super::dependency_kind_label;
    use auditor_core::analysis::{AnalysisCoverage, DependencyKind};
    use auditor_core::audit::{ContractStatus, ExecutionMode};
    use auditor_core::report::ReportFormat;
    use auditor_core::report::{AuditReport, ReportSummary, SkipReasonSummary};

    #[test]
    fn command_name_identifies_the_cli() {
        assert_eq!(Args::command().get_name(), "vibe-coding-auditor-cli");
    }

    #[test]
    fn help_flag_is_recognized() {
        let error = Args::try_parse_from(["vibe-coding-auditor-cli", "--help"])
            .expect_err("--help must be handled by clap");
        assert_eq!(error.kind(), ErrorKind::DisplayHelp);
    }

    #[test]
    fn version_flag_is_recognized() {
        let error = Args::try_parse_from(["vibe-coding-auditor-cli", "--version"])
            .expect_err("--version must be handled by clap");
        assert_eq!(error.kind(), ErrorKind::DisplayVersion);
    }

    #[test]
    fn init_subcommand_is_recognized() {
        let args = Args::try_parse_from(["vibe-coding-auditor-cli", "init", "projeto"])
            .expect("init must parse");
        assert!(matches!(args.command, Some(Commands::Init { .. })));
    }

    #[test]
    fn init_template_uses_the_recommended_v3_schema() {
        let template = auditor_core::contract::EXAMPLE_CONTRACT;
        let contract = auditor_core::contract::parse_contract(template)
            .expect("o modelo gerado pelo init deve ser válido");

        assert_eq!(contract.schema_version, 3);
        assert_eq!(contract.architecture.domains.len(), 3);
        assert_eq!(contract.architecture.rules.len(), 1);
        assert_eq!(contract.architecture.exceptions.len(), 1);
    }

    #[test]
    fn scan_subcommand_requires_explicit_root() {
        let args = Args::try_parse_from(["vibe-coding-auditor-cli", "scan", "projeto"])
            .expect("scan must parse");
        assert!(
            matches!(args.command, Some(Commands::Scan { root }) if root.as_path() == Path::new("projeto"))
        );

        let error = Args::try_parse_from(["vibe-coding-auditor-cli", "scan"])
            .expect_err("scan must require a root");
        assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument);
    }

    #[test]
    fn analyze_subcommand_requires_explicit_root() {
        let args = Args::try_parse_from(["vibe-coding-auditor-cli", "analyze", "projeto"])
            .expect("analyze must parse");
        assert!(
            matches!(args.command, Some(Commands::Analyze { root }) if root.as_path() == Path::new("projeto"))
        );

        let error = Args::try_parse_from(["vibe-coding-auditor-cli", "analyze"])
            .expect_err("analyze must require a root");
        assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument);
    }

    #[test]
    fn discover_subcommand_parses_format_output_and_requires_root() {
        let args = Args::try_parse_from([
            "vibe-coding-auditor-cli",
            "discover",
            "projeto",
            "--format",
            "json",
            "--output",
            "descoberta.json",
        ])
        .expect("discover must parse");
        assert!(matches!(
            args.command,
            Some(Commands::Discover {
                root,
                format: OutputFormat::Json,
                output: Some(output),
                ..
            }) if root.as_path() == Path::new("projeto") && output.as_path() == Path::new("descoberta.json")
        ));

        let error = Args::try_parse_from(["vibe-coding-auditor-cli", "discover"])
            .expect_err("discover must require a root");
        assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument);
    }

    #[test]
    fn discover_subcommand_parses_documentation_limits() {
        let args = Args::try_parse_from([
            "vibe-coding-auditor-cli",
            "discover",
            "projeto",
            "--doc-path",
            "docs/extra.md",
            "--doc-path",
            "notas.txt",
            "--doc-max-files",
            "2",
            "--doc-max-file-bytes",
            "1000",
            "--doc-max-context-bytes",
            "2000",
        ])
        .expect("documentation options must parse");
        match args.command {
            Some(Commands::Discover {
                doc_path,
                doc_max_files,
                doc_max_file_bytes,
                doc_max_context_bytes,
                ..
            }) => {
                assert_eq!(doc_path, vec!["docs/extra.md", "notas.txt"]);
                assert_eq!(doc_max_files, 2);
                assert_eq!(doc_max_file_bytes, 1000);
                assert_eq!(doc_max_context_bytes, 2000);
            }
            _ => panic!("discover subcommand expected"),
        }
    }

    #[test]
    fn context_subcommand_parses_finding_and_checkup() {
        let args = Args::try_parse_from([
            "vibe-coding-auditor-cli",
            "context",
            "projeto",
            "--finding",
            "checkup.cycle:src/a.rs",
            "--checkup",
        ])
        .expect("context must parse");
        match args.command {
            Some(Commands::Context {
                root,
                finding,
                checkup,
            }) => {
                assert_eq!(root.as_path(), Path::new("projeto"));
                assert_eq!(finding.as_deref(), Some("checkup.cycle:src/a.rs"));
                assert!(checkup);
            }
            _ => panic!("context command must be selected"),
        }

        let error = Args::try_parse_from(["vibe-coding-auditor-cli", "context"])
            .expect_err("context must require a root");
        assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument);
    }

    #[test]
    fn audit_subcommand_parses_format_and_output() {
        let args = Args::try_parse_from([
            "vibe-coding-auditor-cli",
            "audit",
            "projeto",
            "--format",
            "json",
            "--output",
            "relatorio.json",
            "--diff",
            "alteracoes.patch",
        ])
        .expect("audit must parse");
        match args.command {
            Some(Commands::Audit {
                root,
                format,
                output,
                diff,
            }) => {
                assert_eq!(root.as_path(), Path::new("projeto"));
                assert_eq!(format, OutputFormat::Json);
                assert_eq!(output.as_deref(), Some(Path::new("relatorio.json")));
                assert_eq!(diff.as_deref(), Some(Path::new("alteracoes.patch")));
            }
            _ => panic!("audit command must be selected"),
        }

        let error = Args::try_parse_from(["vibe-coding-auditor-cli", "audit"])
            .expect_err("audit must require a root");
        assert_eq!(error.kind(), ErrorKind::MissingRequiredArgument);

        let error = Args::try_parse_from([
            "vibe-coding-auditor-cli",
            "audit",
            "projeto",
            "--format",
            "xml",
        ])
        .expect_err("unknown format must be rejected");
        assert_eq!(error.kind(), ErrorKind::InvalidValue);
    }

    #[test]
    fn history_subcommands_parse_database_and_arguments() {
        let args = Args::try_parse_from([
            "vibe-coding-auditor-cli",
            "history",
            "--database",
            "historico.db",
            "record",
            "projeto",
        ])
        .expect("history record must parse");
        match args.command {
            Some(Commands::History { database, action }) => {
                assert_eq!(database.as_path(), Path::new("historico.db"));
                assert!(
                    matches!(action, HistoryCommands::Record { root, checkup: false } if root.as_path() == Path::new("projeto"))
                );
            }
            _ => panic!("history command must be selected"),
        }

        let args = Args::try_parse_from([
            "vibe-coding-auditor-cli",
            "history",
            "compare",
            "1",
            "2",
            "--database",
            "outro.db",
        ])
        .expect("history compare must accept a global database option");
        match args.command {
            Some(Commands::History { database, action }) => {
                assert_eq!(database.as_path(), Path::new("outro.db"));
                assert!(
                    matches!(action, HistoryCommands::Compare { before, after } if before == 1 && after == 2)
                );
            }
            _ => panic!("history command must be selected"),
        }

        let error = Args::try_parse_from(["vibe-coding-auditor-cli", "history"])
            .expect_err("history must require an operation");
        assert_eq!(
            error.kind(),
            ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
        );
    }

    #[test]
    fn output_formats_map_to_the_core_model() {
        assert_eq!(ReportFormat::from(OutputFormat::Text), ReportFormat::Text);
        assert_eq!(ReportFormat::from(OutputFormat::Json), ReportFormat::Json);
        assert_eq!(
            ReportFormat::from(OutputFormat::Markdown),
            ReportFormat::Markdown
        );
    }

    /// Relatório em memória com a quantidade informada de achados.
    fn report_with_findings(findings: usize) -> AuditReport {
        AuditReport {
            project: "projeto".to_owned(),
            schema_version: 1,
            report_schema_version: 2,
            summary: ReportSummary {
                files_included: 0,
                files_skipped: 0,
                modules: 0,
                packages: 0,
                edges: 0,
                findings,
                errors: findings,
                warnings: 0,
                infos: 0,
                needs_review: 0,
            },
            skip_summary: SkipReasonSummary::default(),
            findings: Vec::new(),
            exceptions_applied: Vec::new(),
            limitations: Vec::new(),
            coverage: AnalysisCoverage::default(),
            external_packages: Vec::new(),
            mode: ExecutionMode::Compliance,
            contract: ContractStatus::Present { schema_version: 1 },
            checkup: None,
        }
    }

    #[test]
    fn audit_exit_codes_reflect_finding_presence() {
        assert_eq!(audit_exit_code(&report_with_findings(0)), 0);
        assert_eq!(audit_exit_code(&report_with_findings(1)), 1);
    }

    #[test]
    fn dependency_kind_labels_are_stable() {
        assert_eq!(dependency_kind_label(DependencyKind::Allowed), "permitida");
        assert_eq!(dependency_kind_label(DependencyKind::Forbidden), "proibida");
        assert_eq!(
            dependency_kind_label(DependencyKind::Unresolved),
            "não resolvida"
        );
        assert_eq!(dependency_kind_label(DependencyKind::Observed), "observada");
    }
}
