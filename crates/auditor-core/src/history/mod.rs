//! Histórico local de auditorias em SQLite.
//!
//! O banco fica no sistema de arquivos do usuário e pode ser reaberto depois
//! do fechamento da aplicação. Somente metadados, resumos, achados e linhas de
//! evidência são gravados; o conteúdo integral dos arquivos auditados nunca é
//! copiado para o histórico.

use std::collections::BTreeSet;
use std::error::Error;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::types::Type;
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::Serialize;

use crate::analysis::AnalysisCoverage;
use crate::audit::{DiscoveryReport, ExecutionMode, ProjectRun};
use crate::contract::{self, load_contract};
use crate::discovery::SkipReason;
use crate::findings::{AppliedException, Finding, FindingExplanation, FindingKind, Severity};
use crate::report::{AuditReport, ReportSummary, SkipReasonSummary, finding_location};
use crate::rules::{RULE_DEPENDENCY_NOT_ALLOWED, RULE_DEPENDENCY_UNRESOLVED};

/// Caminho padrão do banco, relativo ao diretório de trabalho da CLI.
pub const DEFAULT_DATABASE: &str = "data/auditor.db";

/// Versão do schema de histórico suportada por esta versão do núcleo.
pub const SCHEMA_VERSION: i64 = 4;

/// Colunas persistidas de uma execução, na ordem usada nas consultas.
const RUN_COLUMNS: &str = "id, recorded_at_unix, project_name, project_root, \
     schema_version, files_included, files_skipped, modules, packages, edges, \
     findings, errors, warnings, infos, needs_review, execution_mode, contract_identity";

/// Migração inicial: tabelas de execuções, achados, limitações e schema.
const MIGRATION_V1: &str = "
CREATE TABLE audit_runs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    recorded_at_unix INTEGER NOT NULL,
    project_name TEXT NOT NULL,
    project_root TEXT NOT NULL,
    schema_version INTEGER NOT NULL,
    files_included INTEGER NOT NULL,
    files_skipped INTEGER NOT NULL,
    modules INTEGER NOT NULL,
    packages INTEGER NOT NULL,
    edges INTEGER NOT NULL,
    findings INTEGER NOT NULL,
    errors INTEGER NOT NULL,
    warnings INTEGER NOT NULL,
    infos INTEGER NOT NULL,
    needs_review INTEGER NOT NULL
);

CREATE TABLE audit_findings (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id INTEGER NOT NULL REFERENCES audit_runs(id) ON DELETE CASCADE,
    finding_id TEXT NOT NULL,
    rule_id TEXT NOT NULL,
    severity TEXT NOT NULL,
    title TEXT NOT NULL,
    message TEXT NOT NULL,
    path TEXT NOT NULL,
    line_start INTEGER,
    line_end INTEGER,
    evidence TEXT,
    expected TEXT NOT NULL,
    suggestion TEXT NOT NULL,
    confidence TEXT,
    UNIQUE (run_id, finding_id)
);

CREATE TABLE audit_limitations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id INTEGER NOT NULL REFERENCES audit_runs(id) ON DELETE CASCADE,
    message TEXT NOT NULL,
    UNIQUE (run_id, message)
);

CREATE INDEX audit_findings_by_run ON audit_findings(run_id);
CREATE INDEX audit_findings_by_rule ON audit_findings(rule_id);
CREATE INDEX audit_runs_by_project ON audit_runs(project_name);
";

/// Migração v2: cobertura agregada, extensões sem analisador e motivos de exclusão.
///
/// Nenhum exemplo de caminho é gravado: apenas rótulos, posições e contagens.
const MIGRATION_V2: &str = "
CREATE TABLE audit_run_coverage (
    run_id INTEGER PRIMARY KEY REFERENCES audit_runs(id) ON DELETE CASCADE,
    code_files_included INTEGER NOT NULL,
    code_files_analyzed INTEGER NOT NULL,
    code_files_not_analyzed INTEGER NOT NULL,
    partial INTEGER NOT NULL
);

CREATE TABLE audit_coverage_unsupported_extensions (
    run_id INTEGER NOT NULL REFERENCES audit_runs(id) ON DELETE CASCADE,
    extension TEXT NOT NULL,
    files INTEGER NOT NULL,
    PRIMARY KEY (run_id, extension)
);

CREATE TABLE audit_coverage_skip_reasons (
    run_id INTEGER NOT NULL REFERENCES audit_runs(id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    label TEXT NOT NULL,
    count INTEGER NOT NULL,
    reduces_coverage INTEGER NOT NULL,
    PRIMARY KEY (run_id, position)
);
";

/// Migração v3: modo explícito e identidade do contrato aprovado.
///
/// Linhas anteriores só podiam vir de `audit_project()`, que exige contrato;
/// por isso recebem `compliance` por padrão. A identidade permanece nula:
/// nenhum valor é inventado para execuções gravadas antes desta coluna.
const MIGRATION_V3: &str = "
ALTER TABLE audit_runs ADD COLUMN execution_mode TEXT NOT NULL DEFAULT 'compliance';
ALTER TABLE audit_runs ADD COLUMN contract_identity TEXT;
";

/// Migração v4: explicações orientadas a pessoas, sem reescrever achados antigos.
///
/// Todas as colunas são anuláveis: linhas gravadas antes desta migração passam
/// a ser exibidas somente com os campos técnicos que já possuíam.
const MIGRATION_V4: &str = "
ALTER TABLE audit_findings ADD COLUMN explanation_kind TEXT;
ALTER TABLE audit_findings ADD COLUMN explanation_plain_title TEXT;
ALTER TABLE audit_findings ADD COLUMN explanation_observed TEXT;
ALTER TABLE audit_findings ADD COLUMN explanation_meaning TEXT;
ALTER TABLE audit_findings ADD COLUMN explanation_why_it_matters TEXT;
ALTER TABLE audit_findings ADD COLUMN explanation_next_steps TEXT;
ALTER TABLE audit_findings ADD COLUMN explanation_review_before_changing TEXT;
ALTER TABLE audit_findings ADD COLUMN explanation_scope TEXT;
";

/// Falha operacional ao abrir, migrar, gravar ou consultar o histórico.
#[derive(Debug)]
pub enum HistoryError {
    /// Não foi possível criar o diretório que conterá o banco.
    Directory {
        /// Diretório que não pôde ser criado.
        path: PathBuf,
        /// Erro de E/S original.
        source: std::io::Error,
    },
    /// Falha em uma operação SQLite.
    Database {
        /// Caminho do banco envolvido.
        path: PathBuf,
        /// Erro original do SQLite.
        source: rusqlite::Error,
    },
    /// Não foi possível canonicalizar a raiz informada.
    Root {
        /// Raiz informada pelo usuário.
        path: PathBuf,
        /// Erro de E/S original.
        source: std::io::Error,
    },
    /// O banco foi escrito por versão mais recente do auditor.
    UnsupportedSchema {
        /// Versão encontrada no banco.
        found: i64,
        /// Versão suportada por este binário.
        supported: i64,
    },
    /// A execução solicitada não existe.
    NotFound {
        /// Identificador solicitado.
        id: i64,
    },
    /// As execuções não podem ser comparadas sem produzir uma conclusão enganosa.
    Incompatible {
        /// Identificador da linha de base.
        before_id: i64,
        /// Identificador da execução comparada.
        after_id: i64,
        /// Motivo legível da recusa.
        reason: String,
    },
    /// O relógio do sistema está anterior ao epoch Unix.
    Clock(std::time::SystemTimeError),
}

impl fmt::Display for HistoryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Directory { path, source } => {
                write!(
                    formatter,
                    "não foi possível criar o diretório {}: {source}",
                    path.display()
                )
            }
            Self::Database { path, source } => {
                write!(formatter, "erro no banco {}: {source}", path.display())
            }
            Self::Root { path, source } => {
                write!(formatter, "raiz inacessível {}: {source}", path.display())
            }
            Self::UnsupportedSchema { found, supported } => write!(
                formatter,
                "schema de histórico {found} não é suportado; este auditor aceita apenas {supported}"
            ),
            Self::NotFound { id } => write!(formatter, "execução {id} não encontrada"),
            Self::Incompatible {
                before_id,
                after_id,
                reason,
            } => write!(
                formatter,
                "execuções #{before_id} e #{after_id} não são comparáveis: {reason}"
            ),
            Self::Clock(source) => write!(formatter, "relógio do sistema inválido: {source}"),
        }
    }
}

impl Error for HistoryError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Directory { source, .. } | Self::Root { source, .. } => Some(source),
            Self::Database { source, .. } => Some(source),
            Self::Clock(source) => Some(source),
            Self::UnsupportedSchema { .. } | Self::NotFound { .. } | Self::Incompatible { .. } => {
                None
            }
        }
    }
}

/// Normaliza IDs legados de dependência que incluíam a linha no identificador.
fn identity_key(id: &str) -> &str {
    let Some((rule, _)) = id.split_once(':') else {
        return id;
    };
    let legacy_parts = if rule == RULE_DEPENDENCY_NOT_ALLOWED {
        5
    } else if rule == RULE_DEPENDENCY_UNRESOLVED {
        4
    } else {
        return id;
    };
    if id.split(':').count() != legacy_parts {
        return id;
    }
    let Some((prefix, suffix)) = id.rsplit_once(':') else {
        return id;
    };
    if suffix.is_empty() || !suffix.bytes().all(|byte| byte.is_ascii_digit()) {
        return id;
    }
    prefix
}

/// Resumo de uma execução gravada no histórico.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RunSummary {
    /// Identificador local da execução.
    pub id: i64,
    /// Instante da gravação em segundos desde o epoch Unix.
    pub recorded_at_unix: i64,
    /// Instante da gravação em UTC, no formato RFC 3339.
    pub recorded_at: String,
    /// Nome do projeto conforme o contrato.
    pub project_name: String,
    /// Raiz canonicalizada do projeto auditado.
    pub project_root: String,
    /// Versão do schema do contrato usada na execução; `0` em descoberta.
    pub schema_version: u32,
    /// Contagens da execução.
    pub summary: ReportSummary,
    /// Modo explícito da execução.
    pub execution_mode: ExecutionMode,
    /// Identidade do contrato aprovado; ausente em descoberta e em registros legados.
    pub contract_identity: Option<String>,
}

/// Extensão de código sem analisador gravada para uma execução.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StoredUnsupportedExtension {
    /// Extensão normalizada, sem o ponto inicial.
    pub extension: String,
    /// Quantidade de arquivos incluídos com essa extensão.
    pub files: usize,
}

/// Motivo de exclusão gravado para uma execução, sem exemplos de caminho.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StoredSkipReason {
    /// Rótulo estável produzido por `SkipReason::label()`.
    pub label: String,
    /// Quantidade de entradas com esse motivo.
    pub count: usize,
    /// Indica se o motivo reduziu a cobertura da análise.
    pub reduces_coverage: bool,
}

/// Cobertura estruturada gravada para uma execução.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct StoredCoverage {
    /// Arquivos de código incluídos no inventário.
    pub code_files_included: usize,
    /// Arquivos de código processados por um analisador.
    pub code_files_analyzed: usize,
    /// Arquivos de código incluídos que não foram processados.
    pub code_files_not_analyzed: usize,
    /// Indica que pelo menos um arquivo de código não foi analisado.
    pub partial: bool,
    /// Extensões de código sem analisador, ordenadas por extensão.
    pub unsupported_extensions: Vec<StoredUnsupportedExtension>,
    /// Motivos de exclusão, na ordem estável de `SkipReason::ALL`.
    pub skip_reasons: Vec<StoredSkipReason>,
}

/// Execução gravada com seus achados, limitações e cobertura.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RunDetail {
    /// Cabeçalho da execução.
    pub run: RunSummary,
    /// Achados gravados, ordenados por identificador.
    pub findings: Vec<Finding>,
    /// Limitações registradas, ordenadas por texto.
    pub limitations: Vec<String>,
    /// Cobertura estruturada; ausente em execuções anteriores à migração v2.
    pub coverage: Option<StoredCoverage>,
}

/// Diferença entre duas execuções, calculada pelo `id` dos achados.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ExecutionComparison {
    /// Execução usada como linha de base.
    pub before_id: i64,
    /// Execução comparada com a linha de base.
    pub after_id: i64,
    /// Achados presentes apenas na execução posterior.
    pub new_findings: Vec<Finding>,
    /// Achados presentes apenas na execução anterior.
    pub resolved_findings: Vec<Finding>,
    /// Achados presentes nas duas execuções, com os dados da posterior.
    pub persistent_findings: Vec<Finding>,
    /// Dispensas registradas na execução anterior.
    pub before_waivers: Vec<String>,
    /// Dispensas registradas na execução posterior.
    pub after_waivers: Vec<String>,
    /// Cobertura da execução anterior, quando gravada.
    pub before_coverage: Option<StoredCoverage>,
    /// Cobertura da execução posterior, quando gravada.
    pub after_coverage: Option<StoredCoverage>,
}

/// Dados de uma execução preparados para gravação, sem conteúdo de arquivos.
struct StoredExecution {
    project: String,
    schema_version: u32,
    mode: ExecutionMode,
    contract_identity: Option<String>,
    summary: ReportSummary,
    skip_summary: SkipReasonSummary,
    findings: Vec<Finding>,
    limitations: Vec<String>,
    coverage: AnalysisCoverage,
}

impl StoredExecution {
    /// Prepara um relatório de conformidade e descobre a identidade do contrato.
    fn from_report(root: &Path, report: &AuditReport) -> Self {
        let mode = report.mode;
        let contract_identity = if mode == ExecutionMode::Compliance {
            load_contract(&root.join("auditor.toml"))
                .ok()
                .map(|contract| contract::contract_identity(&contract))
        } else {
            None
        };
        Self {
            project: report.project.clone(),
            schema_version: report.schema_version,
            mode,
            contract_identity,
            summary: report.summary,
            skip_summary: report.skip_summary.clone(),
            findings: report.findings.clone(),
            limitations: report.limitations.clone(),
            coverage: report.coverage.clone(),
        }
    }

    /// Prepara a descoberta sem transformar observações em achados de regra.
    fn from_discovery(root: &Path, report: &DiscoveryReport) -> Self {
        let mut limitations = report.analysis.limitations.clone();
        limitations.extend(report.candidates.limitations.iter().cloned());
        limitations.sort();
        limitations.dedup();
        Self {
            project: root
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("sem-contrato")
                .to_owned(),
            schema_version: 0,
            mode: ExecutionMode::Discovery,
            contract_identity: None,
            summary: ReportSummary {
                files_included: report.inventory.files.len(),
                files_skipped: report.inventory.skipped.len(),
                modules: report.candidates.candidate_modules.len(),
                packages: report
                    .analysis
                    .workspace
                    .as_ref()
                    .map_or(0, |workspace| workspace.packages.len()),
                edges: report.analysis.edges.len(),
                findings: 0,
                errors: 0,
                warnings: 0,
                infos: 0,
                needs_review: 0,
            },
            skip_summary: report.skip_summary.clone(),
            findings: Vec::new(),
            limitations,
            coverage: report.analysis.coverage.clone(),
        }
    }
}

/// Conexão com o banco de histórico local.
pub struct History {
    path: PathBuf,
    connection: Connection,
}

impl History {
    /// Abre o banco, cria o diretório necessário e aplica migrações pendentes.
    pub fn open(path: &Path) -> Result<Self, HistoryError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|source| HistoryError::Directory {
                path: parent.to_path_buf(),
                source,
            })?;
        }

        let connection = Connection::open(path).map_err(|source| HistoryError::Database {
            path: path.to_path_buf(),
            source,
        })?;
        connection
            .execute("PRAGMA foreign_keys = ON", [])
            .map_err(|source| HistoryError::Database {
                path: path.to_path_buf(),
                source,
            })?;

        let mut history = Self {
            path: path.to_path_buf(),
            connection,
        };
        history.migrate()?;
        Ok(history)
    }

    /// Caminho do banco associado a esta conexão.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Grava um relatório com modo explícito e a hora atual.
    pub fn record(&mut self, root: &Path, report: &AuditReport) -> Result<i64, HistoryError> {
        self.record_at(root, report, now_unix()?)
    }

    /// Grava uma execução discriminada com a hora atual, em qualquer dos dois modos.
    pub fn record_run(&mut self, root: &Path, run: &ProjectRun) -> Result<i64, HistoryError> {
        match run {
            ProjectRun::Compliance(compliance) => self.record(root, &compliance.report),
            ProjectRun::Discovery(discovery) => self.record_discovery(root, discovery),
        }
    }

    /// Grava uma descoberta com a hora atual, sem achados de conformidade.
    pub fn record_discovery(
        &mut self,
        root: &Path,
        report: &DiscoveryReport,
    ) -> Result<i64, HistoryError> {
        self.record_discovery_at(root, report, now_unix()?)
    }

    /// Lista execuções da mais recente para a mais antiga.
    pub fn list(
        &self,
        project_name: Option<&str>,
        limit: usize,
    ) -> Result<Vec<RunSummary>, HistoryError> {
        let condition = if project_name.is_some() {
            " WHERE project_name = ?1"
        } else {
            ""
        };
        let sql =
            format!("SELECT {RUN_COLUMNS} FROM audit_runs{condition} ORDER BY id DESC LIMIT ?2");
        let limit_value = i64::try_from(limit).unwrap_or(i64::MAX);
        let mut statement = self
            .connection
            .prepare(&sql)
            .map_err(|source| database_error(&self.path, source))?;
        let rows = statement
            .query_map(params![project_name, limit_value], |row| {
                Self::read_run(row)
            })
            .map_err(|source| database_error(&self.path, source))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|source| database_error(&self.path, source))
    }

    /// Carrega uma execução completa pelo identificador.
    pub fn get(&self, id: i64) -> Result<RunDetail, HistoryError> {
        let run = {
            let mut statement = self
                .connection
                .prepare(&format!(
                    "SELECT {RUN_COLUMNS} FROM audit_runs WHERE id = ?1"
                ))
                .map_err(|source| database_error(&self.path, source))?;
            statement
                .query_row([id], Self::read_run)
                .optional()
                .map_err(|source| database_error(&self.path, source))?
                .ok_or(HistoryError::NotFound { id })?
        };

        Ok(RunDetail {
            run,
            findings: self.findings_for(id)?,
            limitations: self.limitations_for(id)?,
            coverage: self.coverage_for(id)?,
        })
    }

    /// Bloqueia comparações que não representam a mesma métrica de conformidade.
    fn ensure_comparable(
        &self,
        before: &RunSummary,
        after: &RunSummary,
        before_id: i64,
        after_id: i64,
    ) -> Result<(), HistoryError> {
        let refuse = |reason: String| HistoryError::Incompatible {
            before_id,
            after_id,
            reason,
        };
        if before.execution_mode != after.execution_mode {
            return Err(refuse("as execuções usam modos diferentes".to_owned()));
        }
        if before.execution_mode == ExecutionMode::Discovery {
            return Err(refuse(
                "descoberta não produz achados de conformidade para comparar".to_owned(),
            ));
        }
        if before.execution_mode == ExecutionMode::Checkup {
            return Err(refuse(
                "check-up rápido ainda não tem comparação suportada".to_owned(),
            ));
        }
        match (&before.contract_identity, &after.contract_identity) {
            (None, _) | (_, None) => Err(refuse(
                "identidade do contrato desconhecida em uma das execuções".to_owned(),
            )),
            (Some(left), Some(right)) if left != right => Err(refuse(format!(
                "as execuções usam contratos incompatíveis ({left} e {right})"
            ))),
            _ => Ok(()),
        }
    }

    /// Compara duas execuções e classifica os achados como novos, resolvidos ou persistentes.
    pub fn compare(
        &self,
        before_id: i64,
        after_id: i64,
    ) -> Result<ExecutionComparison, HistoryError> {
        let before = self.get(before_id)?;
        let after = self.get(after_id)?;
        self.ensure_comparable(&before.run, &after.run, before_id, after_id)?;
        let before_ids: BTreeSet<&str> = before
            .findings
            .iter()
            .map(|finding| identity_key(&finding.id))
            .collect();
        let after_ids: BTreeSet<&str> = after
            .findings
            .iter()
            .map(|finding| identity_key(&finding.id))
            .collect();

        Ok(ExecutionComparison {
            before_id,
            after_id,
            new_findings: after
                .findings
                .iter()
                .filter(|finding| !before_ids.contains(identity_key(&finding.id)))
                .cloned()
                .collect(),
            resolved_findings: before
                .findings
                .iter()
                .filter(|finding| !after_ids.contains(identity_key(&finding.id)))
                .cloned()
                .collect(),
            persistent_findings: after
                .findings
                .iter()
                .filter(|finding| before_ids.contains(identity_key(&finding.id)))
                .cloned()
                .collect(),
            before_waivers: waiver_lines(&before.limitations),
            after_waivers: waiver_lines(&after.limitations),
            before_coverage: before.coverage,
            after_coverage: after.coverage,
        })
    }

    /// Grava um relatório com instante explícito, usado também nos testes.
    fn record_at(
        &mut self,
        root: &Path,
        report: &AuditReport,
        recorded_at_unix: i64,
    ) -> Result<i64, HistoryError> {
        let execution = StoredExecution::from_report(root, report);
        self.store_at(root, &execution, recorded_at_unix)
    }

    /// Grava uma descoberta com instante explícito, usada nos testes.
    fn record_discovery_at(
        &mut self,
        root: &Path,
        report: &DiscoveryReport,
        recorded_at_unix: i64,
    ) -> Result<i64, HistoryError> {
        let execution = StoredExecution::from_discovery(root, report);
        self.store_at(root, &execution, recorded_at_unix)
    }

    /// Persiste os dados já normalizados pelo núcleo em uma única transação.
    fn store_at(
        &mut self,
        root: &Path,
        execution: &StoredExecution,
        recorded_at_unix: i64,
    ) -> Result<i64, HistoryError> {
        let canonical_root = fs::canonicalize(root).map_err(|source| HistoryError::Root {
            path: root.to_path_buf(),
            source,
        })?;
        let database_path = self.path.clone();

        let transaction = self
            .connection
            .transaction()
            .map_err(|source| database_error(&database_path, source))?;
        transaction
            .execute(
                "INSERT INTO audit_runs (
                    recorded_at_unix, project_name, project_root, schema_version,
                    files_included, files_skipped, modules, packages, edges,
                    findings, errors, warnings, infos, needs_review,
                    execution_mode, contract_identity
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
                params![
                    recorded_at_unix,
                    execution.project,
                    display_root(&canonical_root),
                    i64::from(execution.schema_version),
                    i64::try_from(execution.summary.files_included).unwrap_or(i64::MAX),
                    i64::try_from(execution.summary.files_skipped).unwrap_or(i64::MAX),
                    i64::try_from(execution.summary.modules).unwrap_or(i64::MAX),
                    i64::try_from(execution.summary.packages).unwrap_or(i64::MAX),
                    i64::try_from(execution.summary.edges).unwrap_or(i64::MAX),
                    i64::try_from(execution.summary.findings).unwrap_or(i64::MAX),
                    i64::try_from(execution.summary.errors).unwrap_or(i64::MAX),
                    i64::try_from(execution.summary.warnings).unwrap_or(i64::MAX),
                    i64::try_from(execution.summary.infos).unwrap_or(i64::MAX),
                    i64::try_from(execution.summary.needs_review).unwrap_or(i64::MAX),
                    execution.mode.as_str(),
                    execution.contract_identity,
                ],
            )
            .map_err(|source| database_error(&database_path, source))?;
        let run_id = transaction.last_insert_rowid();

        for finding in &execution.findings {
            let explanation = finding.explanation.as_ref();
            let next_steps = explanation.map(|item| {
                serde_json::to_string(&item.next_steps)
                    .expect("serializar uma lista de textos não falha")
            });
            transaction
                .execute(
                    "INSERT INTO audit_findings (
                        run_id, finding_id, rule_id, severity, title, message,
                        path, line_start, line_end, evidence, expected,
                        suggestion, confidence, explanation_kind,
                        explanation_plain_title, explanation_observed,
                        explanation_meaning, explanation_why_it_matters,
                        explanation_next_steps, explanation_review_before_changing,
                        explanation_scope
                     ) VALUES (
                        ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13,
                        ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21
                     )",
                    params![
                        run_id,
                        finding.id,
                        finding.rule_id,
                        finding.severity.as_str(),
                        finding.title,
                        finding.message,
                        finding.path,
                        finding.line_start.map(|value| value as i64),
                        finding.line_end.map(|value| value as i64),
                        finding.evidence,
                        finding.expected,
                        finding.suggestion,
                        finding.confidence,
                        explanation.map(|item| item.kind.as_str()),
                        explanation.map(|item| item.plain_title.as_str()),
                        explanation.map(|item| item.observed.as_str()),
                        explanation.map(|item| item.meaning.as_str()),
                        explanation.map(|item| item.why_it_matters.as_str()),
                        next_steps,
                        explanation.map(|item| item.review_before_changing.as_str()),
                        explanation.map(|item| item.scope.as_str()),
                    ],
                )
                .map_err(|source| database_error(&database_path, source))?;
        }

        for limitation in &execution.limitations {
            transaction
                .execute(
                    "INSERT INTO audit_limitations (run_id, message) VALUES (?1, ?2)",
                    params![run_id, limitation],
                )
                .map_err(|source| database_error(&database_path, source))?;
        }

        let count = |value: usize| i64::try_from(value).unwrap_or(i64::MAX);
        transaction
            .execute(
                "INSERT INTO audit_run_coverage (
                    run_id, code_files_included, code_files_analyzed,
                    code_files_not_analyzed, partial
                 ) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    run_id,
                    count(execution.coverage.code_files_included),
                    count(execution.coverage.code_files_analyzed),
                    count(execution.coverage.code_files_not_analyzed),
                    i64::from(execution.coverage.partial),
                ],
            )
            .map_err(|source| database_error(&database_path, source))?;

        for extension in &execution.coverage.unsupported_code_extensions {
            transaction
                .execute(
                    "INSERT INTO audit_coverage_unsupported_extensions (run_id, extension, files)
                     VALUES (?1, ?2, ?3)",
                    params![run_id, extension.extension, count(extension.files)],
                )
                .map_err(|source| database_error(&database_path, source))?;
        }

        for (position, reason) in SkipReason::ALL.iter().enumerate() {
            let reason_count = execution
                .skip_summary
                .reasons
                .iter()
                .find(|entry| entry.reason == *reason)
                .map_or(0, |entry| entry.count);
            if reason_count == 0 {
                continue;
            }
            transaction
                .execute(
                    "INSERT INTO audit_coverage_skip_reasons (
                        run_id, position, label, count, reduces_coverage
                     ) VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![
                        run_id,
                        count(position),
                        reason.label(),
                        count(reason_count),
                        i64::from(reason.reduces_coverage()),
                    ],
                )
                .map_err(|source| database_error(&database_path, source))?;
        }

        transaction
            .commit()
            .map_err(|source| database_error(&database_path, source))?;
        Ok(run_id)
    }

    /// Aplica as migrações pendentes, em ordem, em uma única transação.
    fn migrate(&mut self) -> Result<(), HistoryError> {
        self.connection
            .execute(
                "CREATE TABLE IF NOT EXISTS schema_migrations (
                    version INTEGER PRIMARY KEY,
                    applied_at_unix INTEGER NOT NULL
                 )",
                [],
            )
            .map_err(|source| database_error(&self.path, source))?;

        let found = self
            .connection
            .query_row("SELECT MAX(version) FROM schema_migrations", [], |row| {
                row.get::<_, Option<i64>>(0)
            })
            .optional()
            .map_err(|source| database_error(&self.path, source))?
            .flatten();

        if let Some(version) = found
            && version > SCHEMA_VERSION
        {
            return Err(HistoryError::UnsupportedSchema {
                found: version,
                supported: SCHEMA_VERSION,
            });
        }

        let pending: Vec<(i64, &str)> = [
            (1_i64, MIGRATION_V1),
            (2_i64, MIGRATION_V2),
            (3_i64, MIGRATION_V3),
            (4_i64, MIGRATION_V4),
        ]
        .into_iter()
        .filter(|(version, _)| found.is_none_or(|applied| *version > applied))
        .collect();
        if pending.is_empty() {
            return Ok(());
        }

        let database_path = self.path.clone();
        let transaction = self
            .connection
            .transaction()
            .map_err(|source| database_error(&database_path, source))?;
        for (version, sql) in pending {
            apply_migration(&transaction, version, sql, &database_path)?;
        }
        transaction
            .commit()
            .map_err(|source| database_error(&database_path, source))
    }

    /// Carrega os achados de uma execução, ordenados por identificador.
    fn findings_for(&self, run_id: i64) -> Result<Vec<Finding>, HistoryError> {
        let mut statement = self
            .connection
            .prepare(
                "SELECT finding_id, rule_id, severity, title, message, path,
                        line_start, line_end, evidence, expected, suggestion, confidence,
                        explanation_kind, explanation_plain_title, explanation_observed,
                        explanation_meaning, explanation_why_it_matters,
                        explanation_next_steps, explanation_review_before_changing,
                        explanation_scope
                 FROM audit_findings WHERE run_id = ?1 ORDER BY finding_id",
            )
            .map_err(|source| database_error(&self.path, source))?;
        let rows = statement
            .query_map([run_id], Self::read_finding)
            .map_err(|source| database_error(&self.path, source))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|source| database_error(&self.path, source))
    }

    /// Carrega as limitações de uma execução, ordenadas por texto.
    fn limitations_for(&self, run_id: i64) -> Result<Vec<String>, HistoryError> {
        let mut statement = self
            .connection
            .prepare(
                "SELECT message FROM audit_limitations
                 WHERE run_id = ?1 ORDER BY message",
            )
            .map_err(|source| database_error(&self.path, source))?;
        let rows = statement
            .query_map([run_id], |row| row.get(0))
            .map_err(|source| database_error(&self.path, source))?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|source| database_error(&self.path, source))
    }

    /// Carrega a cobertura estruturada; execuções antigas não possuem uma linha.
    fn coverage_for(&self, run_id: i64) -> Result<Option<StoredCoverage>, HistoryError> {
        let scalars = {
            let mut statement = self
                .connection
                .prepare(
                    "SELECT code_files_included, code_files_analyzed,
                            code_files_not_analyzed, partial
                     FROM audit_run_coverage WHERE run_id = ?1",
                )
                .map_err(|source| database_error(&self.path, source))?;
            statement
                .query_row([run_id], |row| {
                    Ok((
                        read_usize(row, 0)?,
                        read_usize(row, 1)?,
                        read_usize(row, 2)?,
                        row.get::<_, i64>(3)? != 0,
                    ))
                })
                .optional()
                .map_err(|source| database_error(&self.path, source))?
        };
        let Some((included, analyzed, not_analyzed, partial)) = scalars else {
            return Ok(None);
        };

        let unsupported_extensions = {
            let mut statement = self
                .connection
                .prepare(
                    "SELECT extension, files FROM audit_coverage_unsupported_extensions
                     WHERE run_id = ?1 ORDER BY extension",
                )
                .map_err(|source| database_error(&self.path, source))?;
            let rows = statement
                .query_map([run_id], |row| {
                    Ok(StoredUnsupportedExtension {
                        extension: row.get(0)?,
                        files: read_usize(row, 1)?,
                    })
                })
                .map_err(|source| database_error(&self.path, source))?;
            rows.collect::<Result<Vec<_>, _>>()
                .map_err(|source| database_error(&self.path, source))?
        };

        let skip_reasons = {
            let mut statement = self
                .connection
                .prepare(
                    "SELECT label, count, reduces_coverage FROM audit_coverage_skip_reasons
                     WHERE run_id = ?1 ORDER BY position",
                )
                .map_err(|source| database_error(&self.path, source))?;
            let rows = statement
                .query_map([run_id], |row| {
                    Ok(StoredSkipReason {
                        label: row.get(0)?,
                        count: read_usize(row, 1)?,
                        reduces_coverage: row.get::<_, i64>(2)? != 0,
                    })
                })
                .map_err(|source| database_error(&self.path, source))?;
            rows.collect::<Result<Vec<_>, _>>()
                .map_err(|source| database_error(&self.path, source))?
        };

        Ok(Some(StoredCoverage {
            code_files_included: included,
            code_files_analyzed: analyzed,
            code_files_not_analyzed: not_analyzed,
            partial,
            unsupported_extensions,
            skip_reasons,
        }))
    }

    /// Constrói um resumo a partir de uma linha da tabela `audit_runs`.
    fn read_run(row: &Row<'_>) -> rusqlite::Result<RunSummary> {
        let recorded_at_unix = row.get(1)?;
        let mode_text: String = row.get(15)?;
        let mode = ExecutionMode::from_stored(&mode_text).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                15,
                Type::Text,
                Box::new(std::io::Error::other(format!(
                    "modo de execução desconhecido: {mode_text}"
                ))),
            )
        })?;
        Ok(RunSummary {
            id: row.get(0)?,
            recorded_at_unix,
            recorded_at: format_utc(recorded_at_unix),
            project_name: row.get(2)?,
            project_root: row.get(3)?,
            schema_version: read_u32(row, 4)?,
            summary: ReportSummary {
                files_included: read_usize(row, 5)?,
                files_skipped: read_usize(row, 6)?,
                modules: read_usize(row, 7)?,
                packages: read_usize(row, 8)?,
                edges: read_usize(row, 9)?,
                findings: read_usize(row, 10)?,
                errors: read_usize(row, 11)?,
                warnings: read_usize(row, 12)?,
                infos: read_usize(row, 13)?,
                needs_review: read_usize(row, 14)?,
            },
            execution_mode: mode,
            contract_identity: row.get(16)?,
        })
    }

    /// Constrói um achado a partir de uma linha da tabela `audit_findings`.
    fn read_finding(row: &Row<'_>) -> rusqlite::Result<Finding> {
        let severity_text: String = row.get(2)?;
        let severity = parse_severity(&severity_text).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                2,
                Type::Text,
                Box::new(std::io::Error::other(format!(
                    "severidade desconhecida: {severity_text}"
                ))),
            )
        })?;

        let explanation = read_explanation(row)?;

        Ok(Finding {
            id: row.get(0)?,
            rule_id: row.get(1)?,
            severity,
            title: row.get(3)?,
            message: row.get(4)?,
            path: row.get(5)?,
            line_start: read_optional_usize(row, 6)?,
            line_end: read_optional_usize(row, 7)?,
            evidence: row.get(8)?,
            expected: row.get(9)?,
            suggestion: row.get(10)?,
            confidence: row.get(11)?,
            explanation,
        })
    }
}

/// Instante atual em segundos desde o epoch Unix, para gravações explícitas.
fn now_unix() -> Result<i64, HistoryError> {
    Ok(i64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(HistoryError::Clock)?
            .as_secs(),
    )
    .unwrap_or(i64::MAX))
}

/// Cria um erro de banco que identifica o arquivo afetado.
fn database_error(path: &Path, source: rusqlite::Error) -> HistoryError {
    HistoryError::Database {
        path: path.to_path_buf(),
        source,
    }
}

/// Executa uma migração e registra a versão aplicada dentro da transação.
fn apply_migration(
    transaction: &rusqlite::Transaction<'_>,
    version: i64,
    sql: &str,
    path: &Path,
) -> Result<(), HistoryError> {
    transaction
        .execute_batch(sql)
        .map_err(|source| database_error(path, source))?;
    transaction
        .execute(
            "INSERT INTO schema_migrations (version, applied_at_unix) VALUES (?1, 0)",
            params![version],
        )
        .map_err(|source| database_error(path, source))?;
    Ok(())
}

/// Renderiza a listagem de execuções em texto estável.
pub fn render_run_list(runs: &[RunSummary]) -> String {
    if runs.is_empty() {
        return "Nenhuma execução gravada.".to_owned();
    }

    let mut lines = vec!["Histórico de auditorias:".to_owned()];
    for run in runs {
        lines.push(format!(
            "  #{} — {} — {} — {}",
            run.id, run.recorded_at, run.project_name, run.project_root
        ));
        lines.push(format!(
            "      modo {} | {} | schema v{} | {}",
            mode_phrase(run.execution_mode),
            contract_phrase(run.execution_mode, run.contract_identity.as_deref()),
            run.schema_version,
            summary_phrase(&run.summary)
        ));
    }
    lines.join("\n")
}

/// Renderiza uma execução completa em texto estável.
pub fn render_run_detail(detail: &RunDetail) -> String {
    let run = &detail.run;
    let mut lines = vec![
        format!("Execução #{}", run.id),
        format!("Data: {}", run.recorded_at),
        format!("Modo: {}", mode_phrase(run.execution_mode)),
        format!(
            "Contrato: {}",
            contract_phrase(run.execution_mode, run.contract_identity.as_deref())
        ),
        format!("Projeto: {}", run.project_name),
        format!("Raiz: {}", run.project_root),
        format!("Schema do contrato: v{}", run.schema_version),
        format!(
            "Arquivos: {} incluídos, {} não incluídos",
            run.summary.files_included, run.summary.files_skipped
        ),
        format!(
            "Módulos: {} | Pacotes Cargo: {} | Arestas: {}",
            run.summary.modules, run.summary.packages, run.summary.edges
        ),
        format!("Achados: {}", summary_phrase(&run.summary)),
    ];

    match &detail.coverage {
        Some(coverage) => {
            lines.push(format!(
                "Cobertura do código: {}",
                coverage_phrase(coverage, true)
            ));
            lines.push(skip_summary_phrase(coverage));
            for reason in &coverage.skip_reasons {
                lines.push(format!("  - {}", skip_reason_phrase(reason)));
            }
        }
        None => lines
            .push("Cobertura do código: sem dados (execução anterior à migração v2)".to_owned()),
    }

    if detail.findings.is_empty() {
        lines.push("Nenhum achado.".to_owned());
    } else {
        lines.push("Achados:".to_owned());
        push_detailed_findings(&mut lines, &detail.findings);
    }

    if !detail.limitations.is_empty() {
        lines.push("Limitações:".to_owned());
        for limitation in &detail.limitations {
            lines.push(format!("  - {limitation}"));
        }
    }

    lines.join("\n")
}

/// Seleciona linhas de limitação que registram dispensas aplicadas.
fn waiver_lines(limitations: &[String]) -> Vec<String> {
    limitations
        .iter()
        .filter(|line| line.starts_with(AppliedException::PREFIX))
        .cloned()
        .collect()
}

/// Renderiza a diferença entre duas execuções em texto estável.
pub fn render_comparison(comparison: &ExecutionComparison) -> String {
    let mut lines = vec![format!(
        "Comparação: execução #{} -> #{}",
        comparison.before_id, comparison.after_id
    )];

    match (&comparison.before_coverage, &comparison.after_coverage) {
        (None, None) => lines.push("Cobertura: sem dados nas duas execuções".to_owned()),
        (None, Some(after)) => lines.push(format!(
            "Cobertura: sem dados -> {}",
            coverage_phrase(after, false)
        )),
        (Some(before), None) => lines.push(format!(
            "Cobertura: {} -> sem dados",
            coverage_phrase(before, false)
        )),
        (Some(before), Some(after)) => {
            lines.push(format!(
                "Cobertura: {} -> {}",
                coverage_phrase(before, false),
                coverage_phrase(after, false)
            ));
            lines.push(format!(
                "  analisados: {} -> {} ({})",
                before.code_files_analyzed,
                after.code_files_analyzed,
                signed_delta(before.code_files_analyzed, after.code_files_analyzed)
            ));
            lines.push(format!(
                "  não analisados: {} -> {} ({})",
                before.code_files_not_analyzed,
                after.code_files_not_analyzed,
                signed_delta(
                    before.code_files_not_analyzed,
                    after.code_files_not_analyzed
                )
            ));
            lines.push(format!(
                "  sem analisador: {} -> {}",
                describe_stored_unsupported(&before.unsupported_extensions),
                describe_stored_unsupported(&after.unsupported_extensions)
            ));
            lines.push(format!(
                "  motivos de exclusão: {}",
                skip_reason_changes(before, after)
            ));
        }
    }

    lines.push(format!(
        "Novos achados ({}):",
        comparison.new_findings.len()
    ));
    push_compact_findings(&mut lines, &comparison.new_findings);
    lines.push(format!(
        "Achados resolvidos ({}):",
        comparison.resolved_findings.len()
    ));
    push_compact_findings(&mut lines, &comparison.resolved_findings);
    lines.push(format!(
        "Achados persistentes ({}):",
        comparison.persistent_findings.len()
    ));
    push_compact_findings(&mut lines, &comparison.persistent_findings);
    lines.push(format!(
        "Dispensas antes ({}):",
        comparison.before_waivers.len()
    ));
    for waiver in &comparison.before_waivers {
        lines.push(format!("  - {waiver}"));
    }
    lines.push(format!(
        "Dispensas depois ({}):",
        comparison.after_waivers.len()
    ));
    for waiver in &comparison.after_waivers {
        lines.push(format!("  - {waiver}"));
    }

    lines.join("\n")
}

/// Rótulo estável do modo na saída do histórico.
fn mode_phrase(mode: ExecutionMode) -> &'static str {
    match mode {
        ExecutionMode::Checkup => "check-up rápido (sem usar contrato)",
        ExecutionMode::Discovery => "descoberta (sem contrato)",
        ExecutionMode::Compliance => "conformidade",
    }
}

/// Identidade exibida sem transformar ausência em contrato válido.
fn contract_phrase(mode: ExecutionMode, identity: Option<&str>) -> String {
    match (mode, identity) {
        (ExecutionMode::Checkup, _) => "sem usar contrato".to_owned(),
        (ExecutionMode::Discovery, _) => "sem contrato".to_owned(),
        (ExecutionMode::Compliance, Some(identity)) => format!("identidade {identity}"),
        (ExecutionMode::Compliance, None) => "identidade desconhecida".to_owned(),
    }
}

fn summary_phrase(summary: &ReportSummary) -> String {
    format!(
        "{} ({} erros, {} avisos, {} informações, {} revisões)",
        summary.findings, summary.errors, summary.warnings, summary.infos, summary.needs_review
    )
}

/// Resume a cobertura gravada sem inventar uma nota geral de qualidade.
fn coverage_phrase(coverage: &StoredCoverage, with_file_word: bool) -> String {
    let unit = if with_file_word { " arquivo(s)" } else { "" };
    let mut line = format!(
        "{} de {}{} analisados",
        coverage.code_files_analyzed, coverage.code_files_included, unit
    );
    if coverage.partial {
        line.push_str(" (parcial)");
    }
    if !coverage.unsupported_extensions.is_empty() {
        line.push_str(&format!(
            "; sem analisador: {}",
            describe_stored_unsupported(&coverage.unsupported_extensions)
        ));
    }
    line
}

/// Descreve extensões sem analisador gravadas, ordenadas por extensão.
fn describe_stored_unsupported(extensions: &[StoredUnsupportedExtension]) -> String {
    if extensions.is_empty() {
        return "(nenhum)".to_owned();
    }
    extensions
        .iter()
        .map(|entry| format!(".{} ({})", entry.extension, entry.files))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Resume os motivos de exclusão gravados, sem exemplos de caminho.
fn skip_summary_phrase(coverage: &StoredCoverage) -> String {
    let total: usize = coverage
        .skip_reasons
        .iter()
        .map(|reason| reason.count)
        .sum();
    let intentional: usize = coverage
        .skip_reasons
        .iter()
        .filter(|reason| !reason.reduces_coverage)
        .map(|reason| reason.count)
        .sum();
    let gaps = total - intentional;
    format!(
        "Motivos dos não incluídos: {} ({} {}, {} {})",
        total,
        intentional,
        if intentional == 1 {
            "intencional"
        } else {
            "intencionais"
        },
        gaps,
        if gaps == 1 {
            "reduz cobertura"
        } else {
            "reduzem cobertura"
        }
    )
}

/// Descreve um motivo gravado sem listar entradas.
fn skip_reason_phrase(reason: &StoredSkipReason) -> String {
    format!(
        "{}: {} ({})",
        reason.label,
        reason.count,
        if reason.reduces_coverage {
            "reduz cobertura"
        } else {
            "intencional"
        }
    )
}

/// Diferença com sinal explícito entre duas contagens.
fn signed_delta(before: usize, after: usize) -> String {
    let before = i64::try_from(before).unwrap_or(i64::MAX);
    let after = i64::try_from(after).unwrap_or(i64::MAX);
    let delta = after - before;
    if delta > 0 {
        format!("+{delta}")
    } else {
        delta.to_string()
    }
}

/// Compara os motivos de exclusão de duas execuções em ordem determinística.
fn skip_reason_changes(before: &StoredCoverage, after: &StoredCoverage) -> String {
    let mut parts = Vec::new();
    for reason in &before.skip_reasons {
        let after_count = after
            .skip_reasons
            .iter()
            .find(|entry| entry.label == reason.label)
            .map_or(0, |entry| entry.count);
        parts.push(format!(
            "{} {} -> {}",
            reason.label, reason.count, after_count
        ));
    }
    for reason in &after.skip_reasons {
        if !before
            .skip_reasons
            .iter()
            .any(|entry| entry.label == reason.label)
        {
            parts.push(format!("{} 0 -> {}", reason.label, reason.count));
        }
    }
    if parts.is_empty() {
        "(nenhum)".to_owned()
    } else {
        parts.join("; ")
    }
}

/// Acrescenta o cabeçalho comum de um achado às linhas de saída.
fn push_finding_header(lines: &mut Vec<String>, finding: &Finding) {
    lines.push(format!(
        "  [{}] {}",
        finding.person_kind_label(),
        finding.person_title()
    ));
    lines.push(format!("    id: {}", finding.id));
    lines.push(format!("    local: {}", finding_location(finding)));
}

/// Acrescenta achados com explicação simples antes dos detalhes técnicos.
fn push_detailed_findings(lines: &mut Vec<String>, findings: &[Finding]) {
    for finding in findings {
        push_finding_header(lines, finding);
        if let Some(explanation) = &finding.explanation {
            for (label, value) in explanation.presentation_fields() {
                lines.push(format!("    {label}: {value}"));
            }
            lines.push(format!(
                "    detalhes técnicos: [{}] {}",
                finding.rule_id, finding.title
            ));
        }
        lines.push(format!("    severidade: {}", finding.severity.label()));
        lines.push(format!("    regra: {}", finding.rule_id));
        lines.push(format!("    mensagem técnica: {}", finding.message));
        if let Some(evidence) = &finding.evidence {
            lines.push(format!("    evidência: {evidence}"));
        }
        lines.push(format!("    esperado: {}", finding.expected));
        lines.push(format!("    sugestão: {}", finding.suggestion));
    }
}

/// Acrescenta achados de forma compacta, sem repetir detalhes já gravados.
fn push_compact_findings(lines: &mut Vec<String>, findings: &[Finding]) {
    if findings.is_empty() {
        lines.push("  (nenhum)".to_owned());
        return;
    }

    for finding in findings {
        push_finding_header(lines, finding);
    }
}

/// Remove o prefixo de caminho estendido do Windows para exibição.
fn display_root(path: &Path) -> String {
    let text = path.to_string_lossy();
    text.strip_prefix(r"\\?\").unwrap_or(&text).to_owned()
}

/// Converte segundos desde o epoch Unix para timestamp UTC legível.
fn format_utc(unix_seconds: i64) -> String {
    let days = unix_seconds.div_euclid(86_400);
    let seconds_of_day = unix_seconds.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = seconds_of_day / 3_600;
    let minute = (seconds_of_day % 3_600) / 60;
    let second = seconds_of_day % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

/// Converte dias desde 01/01/1970 em ano, mês e dia do calendário gregoriano.
fn civil_from_days(days_since_epoch: i64) -> (i64, i64, i64) {
    let shifted = days_since_epoch + 719_468;
    let era = if shifted >= 0 {
        shifted
    } else {
        shifted - 146_096
    } / 146_097;
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    let year = year + i64::from(month <= 2);
    (year, month, day)
}

/// Lê um número de linha opcional e não negativo do banco.
fn read_optional_usize(row: &Row<'_>, index: usize) -> rusqlite::Result<Option<usize>> {
    let Some(value) = row.get::<_, Option<i64>>(index)? else {
        return Ok(None);
    };
    usize::try_from(value)
        .map(Some)
        .map_err(|_| conversion_error(index, "número de linha negativo no histórico"))
}

/// Lê um contador não negativo do banco.
fn read_usize(row: &Row<'_>, index: usize) -> rusqlite::Result<usize> {
    let value: i64 = row.get(index)?;
    usize::try_from(value).map_err(|_| conversion_error(index, "contagem negativa no histórico"))
}

/// Lê uma versão de schema não negativa do banco.
fn read_u32(row: &Row<'_>, index: usize) -> rusqlite::Result<u32> {
    let value: i64 = row.get(index)?;
    u32::try_from(value)
        .map_err(|_| conversion_error(index, "schema_version inválido no histórico"))
}

/// Cria um erro de conversão que identifica a coluna afetada.
fn conversion_error(index: usize, message: &str) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(
        index,
        Type::Integer,
        Box::new(std::io::Error::other(message)),
    )
}

/// Reconstrói a explicação acrescentada na migração v4, quando presente.
fn read_explanation(row: &Row<'_>) -> rusqlite::Result<Option<FindingExplanation>> {
    let Some(kind_text) = row.get::<_, Option<String>>(12)? else {
        return Ok(None);
    };
    let kind = FindingKind::parse(&kind_text)
        .ok_or_else(|| text_conversion_error(12, "classificação de achado desconhecida"))?;
    let steps_text = read_required_text(row, 17)?;
    let next_steps: Vec<String> = serde_json::from_str(&steps_text)
        .map_err(|_| text_conversion_error(17, "próximos passos inválidos no histórico"))?;
    Ok(Some(FindingExplanation {
        plain_title: read_required_text(row, 13)?,
        kind,
        observed: read_required_text(row, 14)?,
        meaning: read_required_text(row, 15)?,
        why_it_matters: read_required_text(row, 16)?,
        next_steps,
        review_before_changing: read_required_text(row, 18)?,
        scope: read_required_text(row, 19)?,
    }))
}

/// Lê um texto obrigatório de uma coluna aditiva do histórico.
fn read_required_text(row: &Row<'_>, index: usize) -> rusqlite::Result<String> {
    row.get::<_, Option<String>>(index)?
        .ok_or_else(|| text_conversion_error(index, "explicação incompleta no histórico"))
}

/// Cria um erro de conversão de texto que identifica a coluna afetada.
fn text_conversion_error(index: usize, message: &str) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(
        index,
        Type::Text,
        Box::new(std::io::Error::other(message)),
    )
}

/// Converte o valor persistido de severidade de volta para o modelo.
fn parse_severity(value: &str) -> Option<Severity> {
    match value {
        "error" => Some(Severity::Error),
        "warning" => Some(Severity::Warning),
        "info" => Some(Severity::Info),
        "needs_review" => Some(Severity::NeedsReview),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audit::audit_project;
    use crate::rules::{RULE_DEPENDENCY_NOT_ALLOWED, RULE_LAYER_NOT_ALLOWED};
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_DATABASE: AtomicU64 = AtomicU64::new(0);

    /// Banco temporário removido automaticamente ao final do teste.
    struct TestDatabase {
        path: PathBuf,
    }

    impl TestDatabase {
        /// Cria um caminho único no diretório temporário do sistema.
        fn new() -> Self {
            let sequence = NEXT_DATABASE.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "vibe-coding-auditor-history-{}-{sequence}.db",
                std::process::id()
            ));
            Self { path }
        }

        /// Abre o banco com o histórico já migrado.
        fn open(&self) -> History {
            History::open(&self.path).expect("temporary database must open")
        }
    }

    impl Drop for TestDatabase {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.path);
        }
    }

    /// Raiz da fixture de dependências, relativa ao crate.
    fn project_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/projects/dependencies")
    }

    /// Raiz da fixture de camadas, relativa ao crate.
    fn layer_fixture_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/projects/layer_boundaries")
    }

    /// Relatório real da fixture, usado para gravar histórico nos testes.
    fn fixture_report() -> AuditReport {
        audit_project(&project_root()).expect("fixture audit must succeed")
    }

    /// Relatório com IDs no formato legado das regras de dependência.
    fn legacy_report(current: &AuditReport) -> AuditReport {
        let mut legacy = current.clone();
        for finding in &mut legacy.findings {
            if finding.rule_id == RULE_DEPENDENCY_NOT_ALLOWED
                || finding.rule_id == RULE_DEPENDENCY_UNRESOLVED
            {
                finding.id = format!("{}:{}", finding.id, finding.line_start.unwrap_or(0));
            }
        }
        legacy
    }

    /// Raiz da fixture com extensões de código sem analisador.
    fn partial_coverage_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/projects/partial_coverage")
    }

    /// Raiz da fixture sem contrato, usada para gravar descoberta.
    fn discovery_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/projects/discovery_no_contract")
    }

    /// Relatório real com cobertura parcial, usado nos testes de migração.
    fn partial_coverage_report() -> AuditReport {
        audit_project(&partial_coverage_root()).expect("partial fixture audit must succeed")
    }

    /// Identidade conhecida do contrato da fixture de cobertura parcial.
    fn partial_coverage_identity() -> String {
        let contract =
            crate::contract::load_contract(&partial_coverage_root().join("auditor.toml"))
                .expect("partial fixture contract must load");
        crate::contract::contract_identity(&contract)
    }

    /// Cria um banco já no schema v1 com uma execução simples.
    fn create_version_one_database(path: &Path) -> i64 {
        let connection = Connection::open(path).expect("legacy database must open");
        connection
            .execute_batch(MIGRATION_V1)
            .expect("legacy schema must be created");
        connection
            .execute(
                "CREATE TABLE schema_migrations (
                    version INTEGER PRIMARY KEY,
                    applied_at_unix INTEGER NOT NULL
                 )",
                [],
            )
            .expect("migration control table must be created");
        connection
            .execute(
                "INSERT INTO schema_migrations (version, applied_at_unix) VALUES (1, 0)",
                [],
            )
            .expect("legacy version must be registered");
        connection
            .execute(
                "INSERT INTO audit_runs (
                    recorded_at_unix, project_name, project_root, schema_version,
                    files_included, files_skipped, modules, packages, edges,
                    findings, errors, warnings, infos, needs_review
                 ) VALUES (1700000000, 'legado', 'C:/projeto', 1, 2, 1, 1, 0, 0, 0, 0, 0, 0, 0)",
                [],
            )
            .expect("legacy run must be inserted");
        connection.last_insert_rowid()
    }

    /// Lê a versão de schema sem abrir o histórico.
    fn applied_schema_version(path: &Path) -> i64 {
        let connection = Connection::open(path).expect("database must open");
        connection
            .query_row("SELECT MAX(version) FROM schema_migrations", [], |row| {
                row.get::<_, Option<i64>>(0)
            })
            .expect("schema version must be readable")
            .expect("schema version must exist")
    }

    /// Conta execuções diretamente no banco, sem abrir o histórico.
    fn legacy_run_count(path: &Path) -> i64 {
        let connection = Connection::open(path).expect("database must open");
        connection
            .query_row("SELECT COUNT(*) FROM audit_runs", [], |row| row.get(0))
            .expect("run count must be readable")
    }

    /// Cria um banco já no schema v2 com uma execução simples.
    fn create_version_two_database(path: &Path) -> i64 {
        let connection = Connection::open(path).expect("legacy database must open");
        connection
            .execute_batch(MIGRATION_V1)
            .expect("legacy v1 schema must be created");
        connection
            .execute_batch(MIGRATION_V2)
            .expect("legacy v2 schema must be created");
        connection
            .execute(
                "CREATE TABLE schema_migrations (
                    version INTEGER PRIMARY KEY,
                    applied_at_unix INTEGER NOT NULL
                 )",
                [],
            )
            .expect("migration control table must be created");
        connection
            .execute(
                "INSERT INTO schema_migrations (version, applied_at_unix)
                 VALUES (1, 0), (2, 0)",
                [],
            )
            .expect("legacy versions must be registered");
        connection
            .execute(
                "INSERT INTO audit_runs (
                    recorded_at_unix, project_name, project_root, schema_version,
                    files_included, files_skipped, modules, packages, edges,
                    findings, errors, warnings, infos, needs_review
                 ) VALUES (1700000000, 'legado-v2', 'C:/projeto', 2, 2, 1, 1, 0, 0, 0, 0, 0, 0, 0)",
                [],
            )
            .expect("legacy run must be inserted");
        connection.last_insert_rowid()
    }

    /// Insere um achado no formato anterior à migração v4.
    fn insert_legacy_finding(path: &Path, run_id: i64) {
        let connection = Connection::open(path).expect("legacy database must open");
        connection
            .execute(
                "INSERT INTO audit_findings (
                    run_id, finding_id, rule_id, severity, title, message,
                    path, line_start, line_end, evidence, expected,
                    suggestion, confidence
                 ) VALUES (
                    ?1, 'dep.not_allowed:domain:application:src/lib.rs',
                    'dep.not_allowed', 'error', 'Dependência não permitida',
                    'Uso fora do contrato.', 'src/lib.rs', 3, 3,
                    'use application::Service;', 'nenhuma', 'Revise o uso.', NULL
                 )",
                params![run_id],
            )
            .expect("legacy finding must be inserted");
    }

    #[test]
    fn legacy_findings_keep_technical_fields_without_explanations() {
        let database = TestDatabase::new();
        let run_id = create_version_one_database(&database.path);
        insert_legacy_finding(&database.path, run_id);

        {
            let history = database.open();
            let detail = history
                .get(run_id)
                .expect("legacy finding must remain readable after migration");
            assert_eq!(detail.findings.len(), 1);
            assert_eq!(detail.findings[0].rule_id, RULE_DEPENDENCY_NOT_ALLOWED);
            assert_eq!(detail.findings[0].explanation, None);
        }
        assert_eq!(applied_schema_version(&database.path), SCHEMA_VERSION);
    }

    #[test]
    fn explanations_survive_record_and_get() {
        let database = TestDatabase::new();
        let report = fixture_report();
        assert!(
            report
                .findings
                .iter()
                .all(|finding| finding.explanation.is_some())
        );

        let id = {
            let mut history = database.open();
            history
                .record(&project_root(), &report)
                .expect("record must succeed")
        };
        let history = database.open();
        let detail = history.get(id).expect("recorded run must be readable");
        assert_eq!(detail.findings, report.findings);
        let text = render_run_detail(&detail);
        assert!(text.contains("título simples:"));
        assert!(text.contains("o que fazer agora:"));
        assert!(text.contains("detalhes técnicos:"));
    }

    #[test]
    fn version_one_database_is_migrated_to_current_version_without_losing_runs() {
        let database = TestDatabase::new();
        let run_id = create_version_one_database(&database.path);

        {
            let history = database.open();
            let detail = history
                .get(run_id)
                .expect("legacy run must remain readable after migration");
            assert!(detail.coverage.is_none());
            assert_eq!(detail.run.execution_mode, ExecutionMode::Compliance);
            assert_eq!(detail.run.contract_identity, None);
        }
        drop(database.open());

        assert_eq!(applied_schema_version(&database.path), SCHEMA_VERSION);
        assert_eq!(legacy_run_count(&database.path), 1);
        assert_eq!(
            database
                .open()
                .list(None, 10)
                .expect("migrated database must list runs")
                .len(),
            1
        );
    }

    #[test]
    fn version_two_database_is_migrated_to_current_version_without_losing_runs() {
        let database = TestDatabase::new();
        let run_id = create_version_two_database(&database.path);

        {
            let history = database.open();
            let detail = history
                .get(run_id)
                .expect("legacy run must remain readable after migration");
            assert_eq!(detail.run.project_name, "legado-v2");
            assert_eq!(detail.run.execution_mode, ExecutionMode::Compliance);
            assert_eq!(detail.run.contract_identity, None);
        }
        drop(database.open());

        assert_eq!(applied_schema_version(&database.path), SCHEMA_VERSION);
        assert_eq!(legacy_run_count(&database.path), 1);
    }

    #[test]
    fn discovery_run_is_recorded_with_explicit_mode_and_no_contract_identity() {
        let database = TestDatabase::new();
        let root = discovery_root();
        let run = crate::audit::project_run(&root).expect("discovery must succeed");
        let mut history = database.open();

        let id = history
            .record_run(&root, &run)
            .expect("discovery run must be recorded");
        let detail = history.get(id).expect("recorded run must be readable");

        assert_eq!(detail.run.execution_mode, ExecutionMode::Discovery);
        assert_eq!(detail.run.contract_identity, None);
        assert_eq!(detail.run.schema_version, 0);
        assert!(detail.findings.is_empty());
        assert!(render_run_detail(&detail).contains("Modo: descoberta"));
        assert!(
            render_run_list(&history.list(None, 10).expect("list must succeed"))
                .contains("descoberta")
        );
    }

    #[test]
    fn compliance_run_records_the_identity_of_the_approved_contract() {
        let database = TestDatabase::new();
        let root = project_root();
        let mut history = database.open();
        let id = history
            .record(&root, &fixture_report())
            .expect("compliance run must be recorded");

        let detail = history.get(id).expect("recorded run must be readable");
        let contract =
            crate::contract::load_contract(&root.join("auditor.toml")).expect("contract must load");
        let expected = crate::contract::contract_identity(&contract);
        assert_eq!(detail.run.execution_mode, ExecutionMode::Compliance);
        assert_eq!(
            detail.run.contract_identity.as_deref(),
            Some(expected.as_str())
        );
        assert!(render_run_detail(&detail).contains("Contrato:"));
    }

    #[test]
    fn comparison_rejects_runs_from_different_modes() {
        let database = TestDatabase::new();
        let compliance_root = project_root();
        let discovery_root = discovery_root();
        let discovery = crate::audit::project_run(&discovery_root).expect("discovery must succeed");
        let mut history = database.open();
        let compliance_id = history
            .record(&compliance_root, &fixture_report())
            .expect("compliance must be recorded");
        let discovery_id = history
            .record_run(&discovery_root, &discovery)
            .expect("discovery must be recorded");

        let error = history
            .compare(compliance_id, discovery_id)
            .expect_err("modes must not be compared");
        assert!(matches!(error, HistoryError::Incompatible { .. }));
        assert!(error.to_string().contains("modos"), "{error}");
    }

    #[test]
    fn comparison_rejects_two_discovery_runs() {
        let database = TestDatabase::new();
        let root = discovery_root();
        let discovery = crate::audit::project_run(&root).expect("discovery must succeed");
        let mut history = database.open();
        let before = history
            .record_run(&root, &discovery)
            .expect("first discovery must be recorded");
        let after = history
            .record_run(&root, &discovery)
            .expect("second discovery must be recorded");

        let error = history
            .compare(before, after)
            .expect_err("discovery runs must not be compared");
        assert!(matches!(error, HistoryError::Incompatible { .. }));
        assert!(error.to_string().contains("descoberta"), "{error}");
    }

    #[test]
    fn comparison_rejects_legacy_run_with_unknown_identity() {
        let database = TestDatabase::new();
        let legacy_id = create_version_two_database(&database.path);
        let mut history = database.open();
        let current_id = history
            .record(&project_root(), &fixture_report())
            .expect("current run must be recorded");

        let error = history
            .compare(legacy_id, current_id)
            .expect_err("unknown identity must block comparison");
        assert!(matches!(error, HistoryError::Incompatible { .. }));
        assert!(error.to_string().contains("identidade"), "{error}");
    }

    #[test]
    fn comparison_rejects_different_contract_identities() {
        let database = TestDatabase::new();
        let mut history = database.open();
        let first_id = history
            .record(&project_root(), &fixture_report())
            .expect("first contract must be recorded");
        let other_root = layer_fixture_root();
        let other_report = audit_project(&other_root).expect("layer fixture audit must succeed");
        let second_id = history
            .record(&other_root, &other_report)
            .expect("second contract must be recorded");

        let error = history
            .compare(first_id, second_id)
            .expect_err("different contracts must not be compared");
        assert!(matches!(error, HistoryError::Incompatible { .. }));
        assert!(error.to_string().contains("contrato"), "{error}");
    }

    #[test]
    fn recorded_coverage_and_skip_reasons_are_reloaded() {
        let database = TestDatabase::new();
        let root = partial_coverage_root();
        let report = partial_coverage_report();
        let mut history = database.open();
        let id = history
            .record_at(&root, &report, 1_700_000_000)
            .expect("record must succeed");

        let detail = history.get(id).expect("recorded run must be readable");
        let coverage = detail
            .coverage
            .as_ref()
            .expect("coverage must be persisted");
        assert_eq!(coverage.code_files_included, 4);
        assert_eq!(coverage.code_files_analyzed, 2);
        assert_eq!(coverage.code_files_not_analyzed, 2);
        assert!(coverage.partial);
        assert_eq!(coverage.unsupported_extensions.len(), 2);
        assert_eq!(coverage.unsupported_extensions[0].extension, "go");
        assert_eq!(coverage.unsupported_extensions[0].files, 1);
        assert_eq!(coverage.unsupported_extensions[1].extension, "rb");
        assert_eq!(coverage.unsupported_extensions[1].files, 1);
        assert_eq!(coverage.skip_reasons.len(), 1);
        assert_eq!(coverage.skip_reasons[0].label, "fora do include");
        assert_eq!(coverage.skip_reasons[0].count, 1);
        assert!(!coverage.skip_reasons[0].reduces_coverage);
    }

    #[test]
    fn rendered_run_detail_includes_structured_coverage() {
        let database = TestDatabase::new();
        let mut history = database.open();
        let id = history
            .record_at(
                &partial_coverage_root(),
                &partial_coverage_report(),
                1_700_000_000,
            )
            .expect("record must succeed");
        let rendered = render_run_detail(&history.get(id).expect("run must be readable"));

        assert!(rendered.contains(
            "Cobertura do código: 2 de 4 arquivo(s) analisados (parcial); sem analisador: .go (1), .rb (1)"
        ));
        assert!(
            rendered.contains("Motivos dos não incluídos: 1 (1 intencional, 0 reduzem cobertura)")
        );
        assert!(rendered.contains("  - fora do include: 1 (intencional)"));
    }

    #[test]
    fn comparison_reports_coverage_changes_between_runs() {
        let database = TestDatabase::new();
        let root = partial_coverage_root();
        let before = partial_coverage_report();
        let mut after = before.clone();
        after.coverage.code_files_analyzed += 1;
        after.coverage.code_files_not_analyzed -= 1;
        after.coverage.unsupported_code_extensions.remove(0);
        after.limitations.clear();

        let mut history = database.open();
        let before_id = history
            .record_at(&root, &before, 1_700_000_000)
            .expect("first record must succeed");
        let after_id = history
            .record_at(&root, &after, 1_700_000_100)
            .expect("second record must succeed");
        let comparison = history
            .compare(before_id, after_id)
            .expect("comparison must succeed");

        assert_eq!(
            comparison
                .before_coverage
                .as_ref()
                .expect("before coverage must exist")
                .code_files_analyzed,
            2
        );
        assert_eq!(
            comparison
                .after_coverage
                .as_ref()
                .expect("after coverage must exist")
                .code_files_analyzed,
            3
        );

        let rendered = render_comparison(&comparison);
        assert!(rendered.contains(
            "Cobertura: 2 de 4 analisados (parcial); sem analisador: .go (1), .rb (1) -> 3 de 4 analisados (parcial); sem analisador: .rb (1)"
        ));
        assert!(rendered.contains("  analisados: 2 -> 3 (+1)"));
        assert!(rendered.contains("  não analisados: 2 -> 1 (-1)"));
        assert!(rendered.contains("  sem analisador: .go (1), .rb (1) -> .rb (1)"));
        assert!(rendered.contains("  motivos de exclusão: fora do include 1 -> 1"));
    }

    #[test]
    fn comparison_marks_legacy_runs_without_coverage_as_missing_data() {
        let database = TestDatabase::new();
        let legacy_id = create_version_one_database(&database.path);
        drop(database.open());
        // A linha legada recebe a identidade conhecida para que a comparação
        // continue válida; o teste verifica apenas a ausência de cobertura.
        let connection = Connection::open(&database.path).expect("database must open");
        connection
            .execute(
                "UPDATE audit_runs SET contract_identity = ?1 WHERE id = ?2",
                params![partial_coverage_identity(), legacy_id],
            )
            .expect("legacy identity must be set");
        drop(connection);
        let mut history = database.open();
        let current_id = history
            .record_at(
                &partial_coverage_root(),
                &partial_coverage_report(),
                1_700_000_100,
            )
            .expect("record must succeed after migration");

        let comparison = history
            .compare(legacy_id, current_id)
            .expect("comparison must succeed");
        assert!(comparison.before_coverage.is_none());
        assert!(comparison.after_coverage.is_some());
        assert!(render_comparison(&comparison).contains("Cobertura: sem dados ->"));
    }

    #[test]
    fn failed_version_two_migration_rolls_back_schema_version() {
        let database = TestDatabase::new();
        create_version_one_database(&database.path);
        let connection = Connection::open(&database.path).expect("database must open");
        connection
            .execute("CREATE TABLE audit_run_coverage (incompatible INTEGER)", [])
            .expect("conflicting table must be created");
        drop(connection);

        let error = History::open(&database.path)
            .err()
            .expect("conflicting table must fail migration");
        assert!(matches!(error, HistoryError::Database { .. }));
        assert_eq!(applied_schema_version(&database.path), 1);
        assert_eq!(legacy_run_count(&database.path), 1);
    }

    #[test]
    fn windows_extended_prefix_is_hidden_for_display() {
        assert_eq!(
            display_root(Path::new(r"\\?\C:\projetos\app")),
            r"C:\projetos\app"
        );
        assert_eq!(display_root(Path::new("/tmp/app")), "/tmp/app");
    }

    #[test]
    fn utc_formatting_is_stable() {
        assert_eq!(format_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_utc(1_000_000_000), "2001-09-09T01:46:40Z");
        assert_eq!(format_utc(-1), "1969-12-31T23:59:59Z");
    }

    #[test]
    fn severity_values_round_trip() {
        for severity in [
            Severity::Error,
            Severity::Warning,
            Severity::Info,
            Severity::NeedsReview,
        ] {
            assert_eq!(parse_severity(severity.as_str()), Some(severity));
        }
        assert_eq!(parse_severity("desconhecida"), None);
    }

    #[test]
    fn recorded_history_survives_reopening() {
        let database = TestDatabase::new();
        let report = fixture_report();
        let expected_findings = report.findings.clone();
        let expected_limitations = report.limitations.clone();

        {
            let mut history = database.open();
            history
                .record(&project_root(), &report)
                .expect("record must succeed");
        }

        let history = database.open();
        let list = history.list(None, 10).expect("list must succeed");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].project_name, "projeto-dependencias");
        assert_eq!(list[0].summary.findings, 5);

        let detail = history.get(list[0].id).expect("get must succeed");
        assert_eq!(detail.findings, expected_findings);
        assert_eq!(detail.limitations, expected_limitations);
        assert!(detail.run.project_root.ends_with("dependencies"));
    }

    #[test]
    fn layer_rule_id_survives_record_and_compare_without_schema_change() {
        let database = TestDatabase::new();
        let root = layer_fixture_root();
        let report = audit_project(&root).expect("v2 audit must succeed");
        let layer_id = "dep.layer_not_allowed:application:infrastructure:src/application/rules.rs";
        let mut history = database.open();
        let first = history
            .record(&root, &report)
            .expect("first record must succeed");
        let second = history
            .record(&root, &report)
            .expect("second record must succeed");

        let detail = history.get(second).expect("get must succeed");
        assert_eq!(detail.run.schema_version, 2);
        assert!(detail.findings.iter().any(|finding| {
            finding.id == layer_id && finding.rule_id == RULE_LAYER_NOT_ALLOWED
        }));

        let comparison = history
            .compare(first, second)
            .expect("compare must succeed");
        assert!(comparison.new_findings.is_empty());
        assert!(comparison.resolved_findings.is_empty());
        assert!(comparison.persistent_findings.iter().any(|finding| {
            finding.id == layer_id && finding.rule_id == RULE_LAYER_NOT_ALLOWED
        }));
    }

    #[test]
    fn list_filters_project_and_limits_results() {
        let database = TestDatabase::new();
        let report = fixture_report();
        let mut history = database.open();
        history
            .record(&project_root(), &report)
            .expect("first record must succeed");
        history
            .record(&project_root(), &report)
            .expect("second record must succeed");

        assert_eq!(history.list(None, 10).expect("list must succeed").len(), 2);
        assert_eq!(
            history
                .list(Some("projeto-dependencias"), 10)
                .expect("filtered list must succeed")
                .len(),
            2
        );
        assert_eq!(
            history
                .list(Some("outro-projeto"), 10)
                .expect("filtered list must succeed")
                .len(),
            0
        );
        assert_eq!(
            history
                .list(None, 1)
                .expect("limited list must succeed")
                .len(),
            1
        );
    }

    #[test]
    fn comparison_classifies_findings_by_stable_id() {
        let database = TestDatabase::new();
        let report = fixture_report();
        let mut history = database.open();
        let before_id = history
            .record(&project_root(), &report)
            .expect("baseline record must succeed");

        let mut changed = report.clone();
        let resolved = changed.findings.remove(0);
        let mut new_finding = resolved.clone();
        new_finding.id = "dep.not_allowed:novo:destino:src/lib.rs:9".to_owned();
        changed.findings.push(new_finding.clone());
        let after_id = history
            .record_at(&project_root(), &changed, 1_000_000_000)
            .expect("changed record must succeed");

        let comparison = history
            .compare(before_id, after_id)
            .expect("comparison must succeed");
        assert_eq!(comparison.before_id, before_id);
        assert_eq!(comparison.after_id, after_id);
        assert_eq!(comparison.new_findings, [new_finding]);
        assert_eq!(comparison.resolved_findings, [resolved]);
        assert_eq!(comparison.persistent_findings.len(), 4);
    }

    #[test]
    fn identity_key_ignores_only_legacy_dependency_line_suffix() {
        assert_eq!(
            identity_key("dep.not_allowed:app:infra:src/lib.rs:4"),
            "dep.not_allowed:app:infra:src/lib.rs"
        );
        assert_eq!(
            identity_key("dep.unresolved:externo:src/lib.rs:9"),
            "dep.unresolved:externo:src/lib.rs"
        );
        assert_eq!(
            identity_key("dep.not_allowed:app:infra:src/lib.rs"),
            "dep.not_allowed:app:infra:src/lib.rs"
        );
        assert_eq!(
            identity_key("dep.not_allowed:app:infra:src/123"),
            "dep.not_allowed:app:infra:src/123"
        );
        assert_eq!(
            identity_key("dep.not_allowed:app:infra:src/123:4"),
            "dep.not_allowed:app:infra:src/123"
        );
        assert_eq!(
            identity_key("code.duplicated:abc:src/lib.rs"),
            "code.duplicated:abc:src/lib.rs"
        );
    }

    #[test]
    fn legacy_line_suffixed_ids_compare_as_persistent() {
        let database = TestDatabase::new();
        let current = fixture_report();
        let legacy = legacy_report(&current);
        let mut history = database.open();
        let before_id = history
            .record(&project_root(), &legacy)
            .expect("legacy record must succeed");
        drop(history);

        let mut history = database.open();
        let stored = history
            .get(before_id)
            .expect("legacy run must remain readable after reopening");
        assert_eq!(stored.findings[0].id, legacy.findings[0].id);

        let after_id = history
            .record_at(&project_root(), &current, 1_000_000_000)
            .expect("current record must succeed");
        let comparison = history
            .compare(before_id, after_id)
            .expect("comparison must succeed");

        assert!(comparison.new_findings.is_empty());
        assert!(comparison.resolved_findings.is_empty());
        assert_eq!(comparison.persistent_findings.len(), current.findings.len());
    }

    #[test]
    fn missing_execution_is_reported() {
        let database = TestDatabase::new();
        let history = database.open();
        let error = history.get(999).expect_err("missing execution must fail");

        assert!(matches!(error, HistoryError::NotFound { id: 999 }));
        assert!(error.to_string().contains("999"));
    }

    #[test]
    fn newer_schema_is_rejected_without_destructive_changes() {
        let database = TestDatabase::new();
        drop(database.open());
        let connection = Connection::open(&database.path).expect("database must exist");
        let future_version = SCHEMA_VERSION + 1;
        connection
            .execute(
                "UPDATE schema_migrations SET version = ?1 WHERE version = 1",
                params![future_version],
            )
            .expect("schema version must be changed");
        drop(connection);

        let error = History::open(&database.path)
            .err()
            .expect("newer schema must be rejected");
        assert!(matches!(
            error,
            HistoryError::UnsupportedSchema {
                found,
                supported,
            } if found == future_version && supported == SCHEMA_VERSION
        ));
    }

    #[test]
    fn rendered_run_list_is_explicit_and_stable() {
        assert_eq!(render_run_list(&[]), "Nenhuma execução gravada.");

        let database = TestDatabase::new();
        let mut history = database.open();
        history
            .record(&project_root(), &fixture_report())
            .expect("record must succeed");
        let runs = history.list(None, 10).expect("list must succeed");
        let output = render_run_list(&runs);

        assert!(output.contains("Histórico de auditorias:"));
        assert!(output.contains("projeto-dependencias"));
        assert!(output.contains("5 (2 erros, 1 avisos, 0 informações, 2 revisões)"));
        assert_eq!(output, render_run_list(&runs));
    }

    #[test]
    fn rendered_run_detail_keeps_evidence_and_limitations() {
        let database = TestDatabase::new();
        let mut history = database.open();
        let id = history
            .record(&project_root(), &fixture_report())
            .expect("record must succeed");
        let detail = history.get(id).expect("get must succeed");
        let output = render_run_detail(&detail);

        assert!(output.contains(&format!("Execução #{id}")));
        assert!(output.contains("[problema comprovado] Uma parte do projeto depende"));
        assert!(output.contains("detalhes técnicos: [dep.not_allowed]"));
        assert!(output.contains("evidência:"));
        assert!(output.contains("Limitações:"));
    }

    #[test]
    fn rendered_comparison_groups_each_category() {
        let database = TestDatabase::new();
        let mut history = database.open();
        let before_id = history
            .record(&project_root(), &fixture_report())
            .expect("baseline record must succeed");
        let after_id = history
            .record(&project_root(), &fixture_report())
            .expect("second record must succeed");
        let comparison = history
            .compare(before_id, after_id)
            .expect("comparison must succeed");
        let output = render_comparison(&comparison);

        assert!(output.contains(&format!("Comparação: execução #{before_id} -> #{after_id}")));
        assert!(output.contains("Novos achados (0):\n  (nenhum)"));
        assert!(output.contains("Achados resolvidos (0):\n  (nenhum)"));
        assert!(output.contains("Achados persistentes (5):"));
    }

    /// Dispensa aplicada determinística, usada nos testes de histórico.
    fn applied_waiver() -> AppliedException {
        AppliedException {
            rule: "dep.domain_not_allowed".to_owned(),
            rule_id: "dep.domain_not_allowed".to_owned(),
            from: "sales".to_owned(),
            to: "billing".to_owned(),
            path: Some("src/application/service.rs".to_owned()),
            justification: "Integração temporária revisada".to_owned(),
            expires_on: Some("2026-12-31".to_owned()),
            finding_id: "dep.domain_not_allowed:sales:billing".to_owned(),
            finding_path: "src/application/service.rs".to_owned(),
            finding_line: Some(7),
        }
    }

    /// Dispensas adicionadas entre execuções aparecem na comparação sem alterar achados.
    #[test]
    fn comparison_tracks_waivers_added_between_runs() {
        let database = TestDatabase::new();
        let mut history = database.open();
        let before_id = history
            .record(&project_root(), &fixture_report())
            .expect("baseline record must succeed");
        let waived = fixture_report().with_exceptions(vec![applied_waiver()]);
        let after_id = history
            .record(&project_root(), &waived)
            .expect("waived record must succeed");

        let comparison = history
            .compare(before_id, after_id)
            .expect("comparison must succeed");
        let output = render_comparison(&comparison);

        assert!(comparison.before_waivers.is_empty());
        assert_eq!(comparison.after_waivers.len(), 1);
        assert!(comparison.after_waivers[0].contains("Integração temporária revisada"));
        assert!(output.contains("Dispensas antes (0):"));
        assert!(output.contains("Dispensas depois (1):"));
        assert!(output.contains("exceção aplicada:"));
    }

    /// Dispensas aplicadas continuam visíveis no detalhe gravado da execução.
    #[test]
    fn run_detail_keeps_applied_waivers_visible() {
        let database = TestDatabase::new();
        let mut history = database.open();
        let report = fixture_report().with_exceptions(vec![applied_waiver()]);
        let id = history
            .record(&project_root(), &report)
            .expect("record must succeed");
        let detail = history.get(id).expect("get must succeed");
        let output = render_run_detail(&detail);

        assert!(output.contains("exceção aplicada:"));
        assert!(output.contains("Integração temporária revisada"));
    }

    /// Cobertura vazia e deltas zero não devem inventar dados nem sinais.
    #[test]
    fn coverage_helpers_handle_empty_values_and_zero_delta() {
        let empty = StoredCoverage::default();

        assert_eq!(coverage_phrase(&empty, false), "0 de 0 analisados");
        assert_eq!(
            describe_stored_unsupported(&empty.unsupported_extensions),
            "(nenhum)"
        );
        assert_eq!(
            skip_summary_phrase(&empty),
            "Motivos dos não incluídos: 0 (0 intencionais, 0 reduzem cobertura)"
        );
        assert_eq!(signed_delta(2, 2), "0");
        assert_eq!(skip_reason_changes(&empty, &empty), "(nenhum)");
    }

    /// Motivos que surgiram ou desapareceram aparecem com contagem zero explícita.
    #[test]
    fn skip_reason_changes_tracks_added_and_removed_labels() {
        let before = StoredCoverage {
            skip_reasons: vec![StoredSkipReason {
                label: "excluído".to_owned(),
                count: 2,
                reduces_coverage: false,
            }],
            ..StoredCoverage::default()
        };
        let after = StoredCoverage {
            skip_reasons: vec![StoredSkipReason {
                label: "link simbólico".to_owned(),
                count: 1,
                reduces_coverage: true,
            }],
            ..StoredCoverage::default()
        };

        let changes = skip_reason_changes(&before, &after);
        assert!(changes.contains("excluído 2 -> 0"));
        assert!(changes.contains("link simbólico 0 -> 1"));
        assert_eq!(
            skip_summary_phrase(&after),
            "Motivos dos não incluídos: 1 (0 intencionais, 1 reduz cobertura)"
        );
        assert_eq!(
            skip_reason_phrase(&after.skip_reasons[0]),
            "link simbólico: 1 (reduz cobertura)"
        );
    }
}
