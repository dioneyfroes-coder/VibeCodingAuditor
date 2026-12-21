//! Geração de relatórios consistentes a partir dos achados da auditoria.
//!
//! O núcleo controla os três formatos para que CLI, desktop e futura extensão
//! mostrem os mesmos dados. A escrita em arquivo é responsabilidade do chamador.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;

use serde::Serialize;

use crate::analysis::{Analysis, AnalysisCoverage, describe_unsupported_code_extensions};
use crate::audit::{ContractStatus, DiscoveryReport, ExecutionMode, execution_mode_label};
use crate::contract::Contract;
use crate::discovery::architecture_patterns::ArchitecturePatternObservation;
use crate::discovery::components::ComponentTopology;
use crate::discovery::documentation::{DocumentationInventory, DocumentationSkipReason};
use crate::discovery::integrations::{ComponentCoverage, IntegrationObservation};
use crate::discovery::{Inventory, SkipReason, SkippedEntry};
use crate::findings::{AppliedException, Finding, Severity};
use crate::resolution::ExternalPackageRelation;

/// Versão do formato do relatório produzido por este núcleo.
///
/// Relatórios sem `report_schema_version` são tratados como versão `1` pelas
/// interfaces. A versão `2` acrescenta explicações orientadas a pessoas.
pub const REPORT_SCHEMA_VERSION: u32 = 2;

/// Versão usada somente por relatórios do check-up rápido.
///
/// A seção `checkup` é aditiva: relatórios de conformidade e descoberta
/// continuam com a versão `2` e sem o campo.
pub const CHECKUP_REPORT_SCHEMA_VERSION: u32 = 3;

/// Resultado de uma verificação do check-up, sem transformar observação em erro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckupStatus {
    /// A verificação foi executada e não encontrou o sinal procurado.
    NoFindings,
    /// A verificação encontrou algo que exige decisão humana.
    NeedsReview,
    /// Não havia informação suficiente para executar a verificação.
    NotVerified,
}

impl CheckupStatus {
    /// Valor estável usado em JSON.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoFindings => "no_findings",
            Self::NeedsReview => "needs_review",
            Self::NotVerified => "not_verified",
        }
    }

    /// Rótulo curto para texto, Markdown e interfaces.
    pub fn label(self) -> &'static str {
        match self {
            Self::NoFindings => "não encontrou",
            Self::NeedsReview => "precisa de revisão",
            Self::NotVerified => "não conseguiu verificar",
        }
    }
}

/// Uma verificação independente de contrato executada no check-up.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CheckupCheck {
    /// Identificador estável da verificação.
    pub id: String,
    /// Nome curto da verificação.
    pub label: String,
    /// Resultado da verificação, na linguagem do relatório.
    pub status: CheckupStatus,
    /// O que foi verificado e o que ficou fora do alcance.
    pub detail: String,
    /// Quantidade de achados produzidos por esta verificação.
    pub finding_count: usize,
}

/// Seção aditiva presente somente em relatórios do check-up.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CheckupSection {
    /// Verificações executadas, em ordem fixa de leitura.
    pub checks: Vec<CheckupCheck>,
    /// Fronteiras específicas das verificações do check-up.
    pub limitations: Vec<String>,
    /// Observações factuais da descoberta, sem achado nem aprovação.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub observations: Vec<String>,
}

/// Formato de saída de um relatório.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportFormat {
    /// Texto legível no terminal.
    Text,
    /// JSON estruturado, estável para consumo por outras interfaces.
    Json,
    /// Markdown para revisão humana e versionamento.
    Markdown,
}

impl ReportFormat {
    /// Nome usado em argumentos de linha de comando e mensagens.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Json => "json",
            Self::Markdown => "markdown",
        }
    }

    /// Extensão recomendada quando o relatório é gravado em arquivo.
    pub fn extension(self) -> &'static str {
        match self {
            Self::Text => "txt",
            Self::Json => "json",
            Self::Markdown => "md",
        }
    }
}

impl fmt::Display for ReportFormat {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Falha ao converter um relatório para o formato solicitado.
#[derive(Debug)]
pub enum ReportError {
    /// A serialização JSON falhou.
    Json(serde_json::Error),
}

impl fmt::Display for ReportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(source) => write!(formatter, "falha ao gerar JSON: {source}"),
        }
    }
}

impl Error for ReportError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Json(source) => Some(source),
        }
    }
}

/// Quantidade máxima de caminhos de exemplo mostrados por motivo.
const SKIP_EXAMPLE_LIMIT: usize = 3;

/// Resumo estruturado das entradas que ficaram de fora do inventário.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SkipReasonSummary {
    /// Total de entradas não incluídas.
    pub total: usize,
    /// Entradas deixadas de fora por escolha explícita de escopo.
    pub intentional: usize,
    /// Entradas que impediram a varredura de cobrir o projeto por completo.
    pub coverage_gaps: usize,
    /// Contagens por motivo, em ordem estável de apresentação.
    pub reasons: Vec<SkipReasonCount>,
}

impl SkipReasonSummary {
    /// Resume entradas já ordenadas pela descoberta, limitando os exemplos.
    pub fn from_entries(entries: &[SkippedEntry]) -> Self {
        let mut reasons = Vec::new();

        for reason in SkipReason::ALL {
            let paths: Vec<&str> = entries
                .iter()
                .filter(|entry| entry.reason == reason)
                .map(|entry| entry.path.as_str())
                .collect();
            if paths.is_empty() {
                continue;
            }

            reasons.push(SkipReasonCount {
                reason,
                label: reason.label().to_owned(),
                count: paths.len(),
                examples: paths
                    .iter()
                    .take(SKIP_EXAMPLE_LIMIT)
                    .map(|path| (*path).to_owned())
                    .collect(),
                additional: paths.len().saturating_sub(SKIP_EXAMPLE_LIMIT),
                reduces_coverage: reason.reduces_coverage(),
            });
        }

        let (intentional, coverage_gaps) = reasons.iter().fold((0, 0), |(chosen, gaps), entry| {
            if entry.reduces_coverage {
                (chosen, gaps + entry.count)
            } else {
                (chosen + entry.count, gaps)
            }
        });

        Self {
            total: entries.len(),
            intentional,
            coverage_gaps,
            reasons,
        }
    }
}

/// Contagem e exemplos limitados de um motivo de exclusão.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SkipReasonCount {
    /// Identificador estável do motivo.
    pub reason: SkipReason,
    /// Rótulo legível produzido pelo núcleo.
    pub label: String,
    /// Quantidade de entradas com esse motivo.
    pub count: usize,
    /// Primeiros caminhos, em ordem determinística.
    pub examples: Vec<String>,
    /// Quantidade de caminhos omitidos dos exemplos.
    pub additional: usize,
    /// Indica se o motivo reduziu a cobertura da auditoria.
    pub reduces_coverage: bool,
}

/// Contagem determinística de um relatório.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ReportSummary {
    /// Arquivos incluídos na varredura.
    pub files_included: usize,
    /// Entradas não incluídas na varredura.
    pub files_skipped: usize,
    /// Módulos declarados no contrato.
    pub modules: usize,
    /// Pacotes Cargo encontrados no workspace.
    pub packages: usize,
    /// Arestas classificadas na análise.
    pub edges: usize,
    /// Total de achados.
    pub findings: usize,
    /// Achados de severidade `error`.
    pub errors: usize,
    /// Achados de severidade `warning`.
    pub warnings: usize,
    /// Achados de severidade `info`.
    pub infos: usize,
    /// Achados de severidade `needs_review`.
    pub needs_review: usize,
}

/// Relatório completo de uma execução de auditoria.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AuditReport {
    /// Nome do projeto, conforme o contrato.
    pub project: String,
    /// Versão do schema do contrato.
    pub schema_version: u32,
    /// Versão do formato do relatório, distinta da versão do contrato.
    pub report_schema_version: u32,
    /// Contagens derivadas dos dados da execução.
    pub summary: ReportSummary,
    /// Motivos pelos quais entradas ficaram de fora da varredura.
    pub skip_summary: SkipReasonSummary,
    /// Achados ordenados por identificador.
    pub findings: Vec<Finding>,
    /// Dispensas aplicadas, sempre visíveis mesmo quando o achado não é contado.
    pub exceptions_applied: Vec<AppliedException>,
    /// Limitações explícitas da análise, sem conclusões inventadas.
    pub limitations: Vec<String>,
    /// Cobertura efetiva da análise sobre o código incluído no inventário.
    pub coverage: AnalysisCoverage,
    /// Pacotes e workspaces observados, com estado, origem e evidência.
    pub external_packages: Vec<ExternalPackageRelation>,
    /// Modo explícito da execução, sempre `compliance` neste relatório.
    pub mode: ExecutionMode,
    /// Estado do contrato; em check-up, `missing` significa "não usado".
    pub contract: ContractStatus,
    /// Verificações do check-up rápido, ausentes nos outros modos.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub checkup: Option<CheckupSection>,
}

impl AuditReport {
    /// Monta o relatório a partir dos resultados já produzidos pelo núcleo.
    pub fn from_pipeline(
        contract: &Contract,
        inventory: &Inventory,
        analysis: &Analysis,
        findings: Vec<Finding>,
    ) -> Self {
        let (errors, warnings, infos, needs_review) = severity_counts(&findings);

        Self {
            project: contract.project.name.clone(),
            schema_version: contract.schema_version,
            report_schema_version: REPORT_SCHEMA_VERSION,
            summary: ReportSummary {
                files_included: inventory.files.len(),
                files_skipped: inventory.skipped.len(),
                modules: contract.architecture.modules.len(),
                packages: analysis
                    .workspace
                    .as_ref()
                    .map_or(0, |workspace| workspace.packages.len()),
                edges: analysis.edges.len(),
                findings: findings.len(),
                errors,
                warnings,
                infos,
                needs_review,
            },
            skip_summary: SkipReasonSummary::from_entries(&inventory.skipped),
            findings,
            exceptions_applied: Vec::new(),
            limitations: analysis.limitations.clone(),
            coverage: analysis.coverage.clone(),
            external_packages: analysis.external_packages.clone(),
            mode: ExecutionMode::Compliance,
            contract: ContractStatus::Present {
                schema_version: contract.schema_version,
            },
            checkup: None,
        }
    }

    /// Monta um relatório de check-up sem contrato e sem regras de conformidade.
    pub fn from_checkup_pipeline(
        root: &std::path::Path,
        inventory: &Inventory,
        analysis: &Analysis,
        findings: Vec<Finding>,
        checkup: CheckupSection,
    ) -> Self {
        let (errors, warnings, infos, needs_review) = severity_counts(&findings);
        let project = root
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("sem-contrato")
            .to_owned();
        let mut limitations = analysis.limitations.clone();
        limitations.extend(checkup.limitations.iter().cloned());
        limitations.sort();
        limitations.dedup();

        Self {
            project,
            schema_version: 0,
            report_schema_version: CHECKUP_REPORT_SCHEMA_VERSION,
            summary: ReportSummary {
                files_included: inventory.files.len(),
                files_skipped: inventory.skipped.len(),
                modules: 0,
                packages: analysis
                    .workspace
                    .as_ref()
                    .map_or(0, |workspace| workspace.packages.len()),
                edges: analysis.edges.len(),
                findings: findings.len(),
                errors,
                warnings,
                infos,
                needs_review,
            },
            skip_summary: SkipReasonSummary::from_entries(&inventory.skipped),
            findings,
            exceptions_applied: Vec::new(),
            limitations,
            coverage: analysis.coverage.clone(),
            external_packages: analysis.external_packages.clone(),
            mode: ExecutionMode::Checkup,
            contract: ContractStatus::Missing,
            checkup: Some(checkup),
        }
    }

    /// Registra dispensas aplicadas e suas linhas de limitação persistentes.
    pub fn with_exceptions(mut self, exceptions: Vec<AppliedException>) -> Self {
        for exception in &exceptions {
            let line = exception.limitation_line();
            if !self.limitations.contains(&line) {
                self.limitations.push(line);
            }
        }
        self.limitations.sort();
        self.exceptions_applied = exceptions;
        self
    }

    /// Cria um relatório com um subconjunto de achados e contagens coerentes.
    ///
    /// As contagens de escopo da execução são preservadas; a limitação informa
    /// que o relatório foi recortado.
    pub fn scoped_to(&self, findings: Vec<Finding>, limitation: String) -> Self {
        let (errors, warnings, infos, needs_review) = severity_counts(&findings);
        let mut limitations = self.limitations.clone();
        limitations.push(limitation);

        Self {
            project: self.project.clone(),
            schema_version: self.schema_version,
            report_schema_version: self.report_schema_version,
            summary: ReportSummary {
                files_included: self.summary.files_included,
                files_skipped: self.summary.files_skipped,
                modules: self.summary.modules,
                packages: self.summary.packages,
                edges: self.summary.edges,
                findings: findings.len(),
                errors,
                warnings,
                infos,
                needs_review,
            },
            skip_summary: self.skip_summary.clone(),
            findings,
            exceptions_applied: self.exceptions_applied.clone(),
            limitations,
            coverage: self.coverage.clone(),
            external_packages: self.external_packages.clone(),
            mode: self.mode,
            contract: self.contract.clone(),
            checkup: self.checkup.clone(),
        }
    }

    /// Indica se a execução produziu algum achado.
    pub fn has_findings(&self) -> bool {
        self.summary.findings > 0
    }

    /// Renderiza o relatório no formato solicitado.
    pub fn render(&self, format: ReportFormat) -> Result<String, ReportError> {
        match format {
            ReportFormat::Text => Ok(self.render_text()),
            ReportFormat::Json => self.render_json(),
            ReportFormat::Markdown => Ok(self.render_markdown()),
        }
    }

    /// Renderiza texto legível para o terminal.
    fn render_text(&self) -> String {
        let mut lines = vec![
            format!(
                "Auditoria: {} (schema v{})",
                self.project, self.schema_version
            ),
            format!("Formato do relatório: v{}", self.report_schema_version),
            execution_mode_label(self.mode, &self.contract),
            format!(
                "Arquivos: {} incluídos, {} não incluídos",
                self.summary.files_included, self.summary.files_skipped
            ),
            coverage_line(&self.coverage),
            format!(
                "Módulos: {} | Pacotes Cargo: {} | Arestas: {}",
                self.summary.modules, self.summary.packages, self.summary.edges
            ),
            format!(
                "Achados: {} ({} erros, {} avisos, {} informações, {} revisões)",
                self.summary.findings,
                self.summary.errors,
                self.summary.warnings,
                self.summary.infos,
                self.summary.needs_review
            ),
            String::new(),
        ];
        if let Some(notice) = coverage_scope_notice(&self.coverage) {
            let insertion = lines
                .iter()
                .position(|line| line.starts_with("Módulos:"))
                .unwrap_or(lines.len());
            lines.insert(insertion, notice);
        }

        if let Some(checkup) = &self.checkup {
            let mut checkup_lines = vec![String::new(), "Check-up rápido:".to_owned()];
            if !checkup.observations.is_empty() {
                checkup_lines.push("  O que foi identificado:".to_owned());
                for observation in &checkup.observations {
                    checkup_lines.push(format!("  - {observation}"));
                }
            }
            for check in &checkup.checks {
                checkup_lines.push(format!(
                    "  - [{}] {}: {} — {} achado(s)",
                    check.status.label(),
                    check.label,
                    check.detail,
                    check.finding_count
                ));
            }
            for limitation in &checkup.limitations {
                checkup_lines.push(format!("  - limite: {limitation}"));
            }
            checkup_lines.push(String::new());
            let insertion = lines.len() - 1;
            lines.splice(insertion..insertion, checkup_lines);
        }

        if self.skip_summary.total > 0 {
            let mut skip_lines = vec![skip_summary_headline(&self.skip_summary)];
            for reason in &self.skip_summary.reasons {
                skip_lines.push(format!("  - {}", skip_reason_description(reason)));
            }
            let insertion = lines.len() - 1;
            lines.splice(insertion..insertion, skip_lines);
        }

        if !self.findings.is_empty() {
            lines.push("Por onde começar:".to_owned());
            lines.push(
                "  Primeiros itens na ordem da classificação recebida do núcleo; não é nota de prioridade."
                    .to_owned(),
            );
            for (index, finding) in starting_findings(self, 3).iter().enumerate() {
                lines.push(format!(
                    "  {}. {} — {}",
                    index + 1,
                    finding.person_title(),
                    finding_opening_line(finding)
                ));
            }
            lines.push(String::new());
            lines.push(format!("Próximo passo: {}", next_step_line(self)));
            lines.push(String::new());
        }

        if self.findings.is_empty() {
            lines.push("Nenhum achado.".to_owned());
        } else {
            lines.push("Achados:".to_owned());
            for finding in &self.findings {
                let location = finding_location(finding);
                lines.push(format!(
                    "  [{}] {}",
                    finding.person_kind_label(),
                    finding.person_title()
                ));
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
                lines.push(format!("    id: {}", finding.id));
                lines.push(format!("    local: {location}"));
                lines.push(format!("    mensagem técnica: {}", finding.message));
                if let Some(evidence) = &finding.evidence {
                    lines.push(format!("    evidência: {evidence}"));
                }
                lines.push(format!("    esperado: {}", finding.expected));
                lines.push(format!("    sugestão: {}", finding.suggestion));
            }
        }

        if !self.exceptions_applied.is_empty() {
            lines.push(String::new());
            lines.push("Exceções aplicadas:".to_owned());
            for exception in &self.exceptions_applied {
                let path = exception.path.as_deref().unwrap_or("qualquer arquivo");
                let expires = exception.expires_on.as_deref().unwrap_or("sem data");
                lines.push(format!(
                    "  - [{}] {} -> {} em {}: {}",
                    exception.rule, exception.from, exception.to, path, exception.justification
                ));
                lines.push(format!(
                    "      achado dispensado: {} (regra {}, linha {})",
                    exception.finding_id,
                    exception.rule_id,
                    exception
                        .finding_line
                        .map(|line| line.to_string())
                        .unwrap_or_else(|| "?".to_owned())
                ));
                lines.push(format!("      revisão: {expires}"));
            }
        }

        if !self.external_packages.is_empty() {
            lines.push(String::new());
            lines.push("Pacotes observados:".to_owned());
            for relation in &self.external_packages {
                let position = external_position(relation);
                lines.push(format!(
                    "  - {} [{}]{}",
                    relation.specifier,
                    relation.state.as_str(),
                    position
                ));
                lines.push(format!("      origem: {}", relation.origin));
                lines.push(format!("      evidência: {}", relation.evidence));
            }
        }

        if !self.limitations.is_empty() {
            lines.push(String::new());
            lines.push("Limitações:".to_owned());
            for limitation in &self.limitations {
                lines.push(format!("  - {limitation}"));
            }
        }

        lines.join("\n")
    }

    /// Serializa o relatório em JSON formatado.
    fn render_json(&self) -> Result<String, ReportError> {
        serde_json::to_string_pretty(self).map_err(ReportError::Json)
    }

    /// Renderiza o relatório em Markdown com uma seção por achado.
    fn render_markdown(&self) -> String {
        let mut lines = vec![
            format!("# Auditoria: {}", self.project),
            String::new(),
            format!("- {}", execution_mode_label(self.mode, &self.contract)),
            format!("- Schema do contrato: v{}", self.schema_version),
            format!("- Formato do relatório: v{}", self.report_schema_version),
            format!("- Arquivos incluídos: {}", self.summary.files_included),
            format!("- Arquivos não incluídos: {}", self.summary.files_skipped),
            format!("- {}", coverage_line(&self.coverage)),
            format!("- Módulos: {}", self.summary.modules),
            format!("- Pacotes Cargo: {}", self.summary.packages),
            format!("- Arestas: {}", self.summary.edges),
            format!(
                "- Achados: {} ({} erros, {} avisos, {} informações, {} revisões)",
                self.summary.findings,
                self.summary.errors,
                self.summary.warnings,
                self.summary.infos,
                self.summary.needs_review
            ),
            String::new(),
            "## Achados".to_owned(),
        ];

        if let Some(notice) = coverage_scope_notice(&self.coverage) {
            let insertion = lines
                .iter()
                .position(|line| line.starts_with("- Módulos:"))
                .unwrap_or(lines.len());
            lines.insert(insertion, format!("- **{notice}**"));
        }

        if let Some(checkup) = &self.checkup {
            let mut checkup_lines = vec![String::new(), "## Check-up rápido".to_owned()];
            if !checkup.observations.is_empty() {
                checkup_lines.push(String::new());
                checkup_lines.push("### O que foi identificado".to_owned());
                for observation in &checkup.observations {
                    checkup_lines.push(format!("- {}", markdown_text(observation)));
                }
            }
            checkup_lines.push(String::new());
            checkup_lines.push("### Verificações".to_owned());
            for check in &checkup.checks {
                checkup_lines.push(format!(
                    "- **{}:** {} — {} — {} achado(s)",
                    markdown_text(check.status.label()),
                    markdown_text(&check.label),
                    markdown_text(&check.detail),
                    check.finding_count
                ));
            }
            for limitation in &checkup.limitations {
                checkup_lines.push(format!("- **Limite:** {}", markdown_text(limitation)));
            }
            let insertion = lines.len() - 2;
            lines.splice(insertion..insertion, checkup_lines);
        }

        if self.skip_summary.total > 0 {
            let mut skip_lines = vec![format!("- {}", skip_summary_headline(&self.skip_summary))];
            for reason in &self.skip_summary.reasons {
                skip_lines.push(format!(
                    "  - {}",
                    markdown_text(&skip_reason_description(reason))
                ));
            }
            let insertion = lines.len() - 2;
            lines.splice(insertion..insertion, skip_lines);
        }

        if !self.findings.is_empty() {
            let mut start_lines = vec![
                "## Por onde começar".to_owned(),
                String::new(),
                "Primeiros itens na ordem da classificação recebida do núcleo; não é nota de prioridade.".to_owned(),
                String::new(),
            ];
            for (index, finding) in starting_findings(self, 3).iter().enumerate() {
                start_lines.push(format!(
                    "{}. **{}** — {}",
                    index + 1,
                    markdown_text(finding.person_title()),
                    markdown_text(finding_opening_line(finding))
                ));
            }
            start_lines.push(String::new());
            start_lines.push(format!(
                "**Próximo passo:** {}",
                markdown_text(&next_step_line(self))
            ));
            start_lines.push(String::new());
            let heading = lines
                .iter()
                .position(|line| line == "## Achados")
                .unwrap_or(lines.len());
            lines.splice(heading..heading, start_lines);
        }

        if self.findings.is_empty() {
            lines.push(String::new());
            lines.push("Nenhum achado.".to_owned());
        }

        for finding in &self.findings {
            lines.push(String::new());
            lines.push(format!(
                "### [{}] {}",
                markdown_text(finding.person_kind_label()),
                markdown_text(finding.person_title())
            ));
            lines.push(String::new());
            if let Some(explanation) = &finding.explanation {
                for (label, value) in explanation.presentation_fields() {
                    lines.push(format!(
                        "- **{}:** {}",
                        markdown_text(label),
                        markdown_text(&value)
                    ));
                }
                lines.push(format!(
                    "- **Detalhes técnicos:** regra `{}`; título técnico: {}",
                    finding.rule_id,
                    markdown_text(&finding.title)
                ));
            }
            lines.push(format!(
                "- **Severidade:** {}",
                markdown_text(finding.severity.label())
            ));
            lines.push(format!("- **Regra:** `{}`", finding.rule_id));
            lines.push(format!("- **ID:** `{}`", finding.id));
            lines.push(format!("- **Local:** `{}`", finding_location(finding)));
            lines.push(format!(
                "- **Mensagem técnica:** {}",
                markdown_text(&finding.message)
            ));
            if let Some(evidence) = &finding.evidence {
                lines.push(format!("- **Evidência:** `{}`", markdown_text(evidence)));
            }
            lines.push(format!(
                "- **Esperado:** {}",
                markdown_text(&finding.expected)
            ));
            lines.push(format!(
                "- **Sugestão:** {}",
                markdown_text(&finding.suggestion)
            ));
        }

        if !self.exceptions_applied.is_empty() {
            lines.push(String::new());
            lines.push("## Exceções aplicadas".to_owned());
            for exception in &self.exceptions_applied {
                let path = exception.path.as_deref().unwrap_or("qualquer arquivo");
                let expires = exception.expires_on.as_deref().unwrap_or("sem data");
                lines.push(String::new());
                lines.push(format!(
                    "- **Regra:** `{}` — {} -> {} em `{}`",
                    exception.rule,
                    markdown_text(&exception.from),
                    markdown_text(&exception.to),
                    markdown_text(path)
                ));
                lines.push(format!(
                    "- **Motivo:** {}",
                    markdown_text(&exception.justification)
                ));
                lines.push(format!(
                    "- **Achado dispensado:** `{}` (regra `{}`)",
                    exception.finding_id, exception.rule_id
                ));
                lines.push(format!("- **Revisão:** {}", markdown_text(expires)));
            }
        }

        if !self.external_packages.is_empty() {
            lines.push(String::new());
            lines.push("## Pacotes observados".to_owned());
            for relation in &self.external_packages {
                lines.push(format!(
                    "- `{}` — {} {}",
                    markdown_text(&relation.specifier),
                    relation.state.as_str(),
                    external_position(relation)
                ));
                lines.push(format!("  - Origem: {}", markdown_text(&relation.origin)));
                lines.push(format!(
                    "  - Evidência: {}",
                    markdown_text(&relation.evidence)
                ));
            }
        }

        if !self.limitations.is_empty() {
            lines.push(String::new());
            lines.push("## Limitações".to_owned());
            for limitation in &self.limitations {
                lines.push(format!("- {}", markdown_text(limitation)));
            }
        }

        format!("{}\n", lines.join("\n"))
    }
}

impl DiscoveryReport {
    /// Renderiza a descoberta nos mesmos formatos da auditoria de conformidade.
    pub fn render(&self, format: ReportFormat) -> Result<String, ReportError> {
        match format {
            ReportFormat::Text => Ok(self.render_text()),
            ReportFormat::Json => self.render_json(),
            ReportFormat::Markdown => Ok(self.render_markdown()),
        }
    }

    /// Serializa a descoberta em JSON formatado, com modo e estado do contrato.
    fn render_json(&self) -> Result<String, ReportError> {
        serde_json::to_string_pretty(self).map_err(ReportError::Json)
    }

    /// Texto legível que deixa claro que não houve conformidade avaliada.
    fn render_text(&self) -> String {
        let mut lines = vec![
            execution_mode_label(self.mode, &self.contract),
            format!("Formato do relatório: v{}", self.report_schema_version),
            format!("Raiz: {}", self.inventory.root.display()),
            format!(
                "Arquivos: {} incluídos, {} não incluídos",
                self.inventory.files.len(),
                self.inventory.skipped.len()
            ),
            coverage_line(&self.analysis.coverage),
            format!(
                "Módulos candidatos: {} (todos exigem confirmação)",
                self.candidates.candidate_modules.len()
            ),
            format!(
                "Relações observadas: {}",
                self.candidates.observed_dependencies.len()
            ),
            format!(
                "Componentes reconhecidos: {}",
                self.candidates.components.len()
            ),
            format!(
                "Padrões arquiteturais (hipóteses): {}",
                self.candidates.architecture_patterns.len()
            ),
            format!(
                "Documentos selecionados: {} ({} trecho(s), {} bytes)",
                self.candidates.documentation.files.len(),
                self.candidates.documentation.chunks.len(),
                self.candidates.documentation.summary.bytes_selected
            ),
            format!(
                "Integrações entre processos: {}",
                self.candidates.integrations.len()
            ),
            format!(
                "Manifests reconhecidos: {}",
                self.candidates.manifests.len()
            ),
            format!("Ambiguidades: {}", self.candidates.ambiguities.len()),
            "Achados: nenhum (descoberta não emite achados de conformidade).".to_owned(),
            "Linguagens:".to_owned(),
        ];
        if let Some(notice) = coverage_scope_notice(&self.analysis.coverage) {
            let insertion = lines
                .iter()
                .position(|line| line.starts_with("Módulos candidatos:"))
                .unwrap_or(lines.len());
            lines.insert(insertion, notice);
        }

        for language in &self.candidates.languages {
            let analyzer = language
                .analyzer
                .clone()
                .unwrap_or_else(|| "sem analisador".to_owned());
            lines.push(format!(
                "  - {}: {} arquivo(s), analisador: {analyzer}",
                language.extension, language.files
            ));
        }

        if self.skip_summary.total > 0 {
            lines.push(skip_summary_headline(&self.skip_summary));
            for reason in &self.skip_summary.reasons {
                lines.push(format!("  - {}", skip_reason_description(reason)));
            }
        }

        lines.push(String::new());
        lines.push("Módulos candidatos sugeridos:".to_owned());
        for candidate in &self.candidates.candidate_modules {
            lines.push(format!(
                "  - {} [{}] {}",
                candidate.name,
                candidate.category.as_str(),
                candidate.path
            ));
            for evidence in &candidate.evidence {
                lines.push(format!("      evidência: {evidence}"));
            }
        }

        if !self.candidates.manifests.is_empty() {
            lines.push(String::new());
            lines.push("Manifests observados:".to_owned());
            for manifest in &self.candidates.manifests {
                lines.push(format!(
                    "  - {} [{}] [{}]",
                    manifest.path,
                    manifest.ecosystem.as_str(),
                    manifest.status.as_str()
                ));
                for package in &manifest.local_packages {
                    let version = package.version.as_deref().unwrap_or("sem versão");
                    lines.push(format!(
                        "      pacote local: {} ({version}) em {}",
                        package.name, package.source_path
                    ));
                    for evidence in &package.evidence {
                        lines.push(format!("          evidência: {evidence}"));
                    }
                }
                for dependency in &manifest.dependencies {
                    let group = dependency.group.as_deref().unwrap_or("-");
                    let position = match dependency.line {
                        Some(line) => format!(" (linha {line})"),
                        None => String::new(),
                    };
                    lines.push(format!(
                        "      dependência: {} {} [{} / {} / grupo {}]{}",
                        dependency.name,
                        dependency.version,
                        dependency.scope.as_str(),
                        dependency.destination.as_str(),
                        group,
                        position
                    ));
                    lines.push(format!("          evidência: {}", dependency.evidence));
                }
                for limitation in &manifest.limitations {
                    lines.push(format!("      limitação: {limitation}"));
                }
            }
        }

        if !self.candidates.observed_dependencies.is_empty() {
            lines.push(String::new());
            lines.push("Relações observadas:".to_owned());
            for dependency in &self.candidates.observed_dependencies {
                let position = match dependency.line {
                    Some(line) => format!(" (linha {line})"),
                    None => String::new(),
                };
                lines.push(format!(
                    "  - {} -> {} [{}]{}",
                    dependency.source,
                    dependency.target,
                    dependency.resolution.as_str(),
                    position
                ));
                if let Some(evidence) = &dependency.evidence {
                    lines.push(format!("      evidência: {evidence}"));
                }
            }
        }

        lines.extend(component_text_lines(&self.candidates.components));
        lines.extend(topology_text_lines(&self.candidates.component_topology));
        lines.extend(pattern_text_lines(&self.candidates.architecture_patterns));
        lines.extend(documentation_text_lines(&self.candidates.documentation));
        lines.extend(integration_text_lines(&self.candidates.integrations));

        if !self.analysis.external_packages.is_empty() {
            lines.push(String::new());
            lines.push("Pacotes observados:".to_owned());
            for relation in &self.analysis.external_packages {
                lines.push(format!(
                    "  - {} [{}] {}",
                    relation.specifier,
                    relation.state.as_str(),
                    external_position(relation)
                ));
                lines.push(format!("      origem: {}", relation.origin));
                lines.push(format!("      evidência: {}", relation.evidence));
            }
        }

        if !self.candidates.ambiguities.is_empty() {
            lines.push(String::new());
            lines.push("Ambiguidades:".to_owned());
            for ambiguity in &self.candidates.ambiguities {
                lines.push(format!("  - {} — {}", ambiguity.subject, ambiguity.detail));
                lines.push(format!("      opções: {}", ambiguity.options.join(", ")));
            }
        }

        if !self.candidates.limitations.is_empty() {
            lines.push(String::new());
            lines.push("Limitações:".to_owned());
            for limitation in &self.candidates.limitations {
                lines.push(format!("  - {limitation}"));
            }
        }

        lines.join("\n")
    }

    /// Markdown com seções separadas para cada tipo de evidência coletada.
    fn render_markdown(&self) -> String {
        let mut lines = vec![
            format!("# Descoberta: {}", self.inventory.root.display()),
            String::new(),
            format!("- {}", execution_mode_label(self.mode, &self.contract)),
            format!("- Formato do relatório: v{}", self.report_schema_version),
            format!("- Arquivos incluídos: {}", self.inventory.files.len()),
            format!("- Arquivos não incluídos: {}", self.inventory.skipped.len()),
            format!("- {}", coverage_line(&self.analysis.coverage)),
            format!(
                "- Módulos candidatos: {} (todos exigem confirmação)",
                self.candidates.candidate_modules.len()
            ),
            format!(
                "- Relações observadas: {}",
                self.candidates.observed_dependencies.len()
            ),
            format!(
                "- Componentes reconhecidos: {}",
                self.candidates.components.len()
            ),
            format!(
                "- Padrões arquiteturais (hipóteses): {}",
                self.candidates.architecture_patterns.len()
            ),
            format!(
                "- Documentos selecionados: {} ({} trecho(s), {} bytes)",
                self.candidates.documentation.files.len(),
                self.candidates.documentation.chunks.len(),
                self.candidates.documentation.summary.bytes_selected
            ),
            format!(
                "- Integrações entre processos: {}",
                self.candidates.integrations.len()
            ),
            format!(
                "- Manifests reconhecidos: {}",
                self.candidates.manifests.len()
            ),
            format!("- Ambiguidades: {}", self.candidates.ambiguities.len()),
            "- Achados: nenhum (descoberta não emite achados de conformidade)".to_owned(),
            "- Linguagens:".to_owned(),
        ];
        if let Some(notice) = coverage_scope_notice(&self.analysis.coverage) {
            let insertion = lines
                .iter()
                .position(|line| line.starts_with("- Módulos candidatos:"))
                .unwrap_or(lines.len());
            lines.insert(insertion, format!("- **{notice}**"));
        }

        for language in &self.candidates.languages {
            let analyzer = language
                .analyzer
                .clone()
                .unwrap_or_else(|| "sem analisador".to_owned());
            lines.push(format!(
                "  - {}: {} arquivo(s), analisador: {analyzer}",
                language.extension, language.files
            ));
        }

        if self.skip_summary.total > 0 {
            lines.push(format!("- {}", skip_summary_headline(&self.skip_summary)));
            for reason in &self.skip_summary.reasons {
                lines.push(format!(
                    "  - {}",
                    markdown_text(&skip_reason_description(reason))
                ));
            }
        }

        lines.push(String::new());
        lines.push("## Módulos candidatos".to_owned());
        for candidate in &self.candidates.candidate_modules {
            lines.push(String::new());
            lines.push(format!(
                "### {} [{}]",
                markdown_text(&candidate.name),
                candidate.category.as_str()
            ));
            lines.push(format!("- **Path:** `{}`", markdown_text(&candidate.path)));
            lines.push("- **Confirmação:** necessária".to_owned());
            for evidence in &candidate.evidence {
                lines.push(format!("- **Evidência:** {}", markdown_text(evidence)));
            }
        }

        if !self.candidates.manifests.is_empty() {
            lines.push(String::new());
            lines.push("## Manifests observados".to_owned());
            for manifest in &self.candidates.manifests {
                lines.push(String::new());
                lines.push(format!(
                    "### `{}` [{}] [{}]",
                    markdown_text(&manifest.path),
                    manifest.ecosystem.as_str(),
                    manifest.status.as_str()
                ));
                for package in &manifest.local_packages {
                    let version = package.version.as_deref().unwrap_or("sem versão");
                    lines.push(format!(
                        "- **Pacote local:** {} ({version}) em `{}`",
                        markdown_text(&package.name),
                        markdown_text(&package.source_path)
                    ));
                    for evidence in &package.evidence {
                        lines.push(format!("- **Evidência:** {}", markdown_text(evidence)));
                    }
                }
                for dependency in &manifest.dependencies {
                    let group = dependency.group.as_deref().unwrap_or("-");
                    lines.push(format!(
                        "- **Dependência:** `{}` = `{}` [{} / {} / grupo {}]",
                        markdown_text(&dependency.name),
                        markdown_text(&dependency.version),
                        dependency.scope.as_str(),
                        dependency.destination.as_str(),
                        markdown_text(group)
                    ));
                    if let Some(line) = dependency.line {
                        lines.push(format!("  - **Linha:** {line}"));
                    }
                    lines.push(format!(
                        "  - **Evidência:** `{}`",
                        markdown_text(&dependency.evidence)
                    ));
                }
                for limitation in &manifest.limitations {
                    lines.push(format!("- **Limitação:** {}", markdown_text(limitation)));
                }
            }
        }

        lines.push(String::new());
        lines.push("## Relações observadas".to_owned());
        for dependency in &self.candidates.observed_dependencies {
            lines.push(String::new());
            lines.push(format!(
                "- **Origem:** `{}`",
                markdown_text(&dependency.source)
            ));
            lines.push(format!(
                "- **Destino:** `{}`",
                markdown_text(&dependency.target)
            ));
            lines.push(format!(
                "- **Classificação:** {}",
                dependency.resolution.as_str()
            ));
            if let Some(line) = dependency.line {
                lines.push(format!("- **Linha:** {line}"));
            }
            if let Some(evidence) = &dependency.evidence {
                lines.push(format!("- **Evidência:** `{}`", markdown_text(evidence)));
            }
        }

        lines.extend(component_markdown_lines(&self.candidates.components));
        lines.extend(topology_markdown_lines(&self.candidates.component_topology));
        lines.extend(pattern_markdown_lines(
            &self.candidates.architecture_patterns,
        ));
        lines.extend(documentation_markdown_lines(&self.candidates.documentation));
        lines.extend(integration_markdown_lines(&self.candidates.integrations));

        if !self.analysis.external_packages.is_empty() {
            lines.push(String::new());
            lines.push("## Pacotes observados".to_owned());
            for relation in &self.analysis.external_packages {
                lines.push(String::new());
                lines.push(format!(
                    "- **Pacote:** `{}`",
                    markdown_text(&relation.specifier)
                ));
                lines.push(format!("- **Estado:** {}", relation.state.as_str()));
                lines.push(format!("- **Local:** `{}`", external_position(relation)));
                lines.push(format!("- **Origem:** {}", markdown_text(&relation.origin)));
                lines.push(format!(
                    "- **Evidência:** `{}`",
                    markdown_text(&relation.evidence)
                ));
            }
        }

        if !self.candidates.ambiguities.is_empty() {
            lines.push(String::new());
            lines.push("## Ambiguidades".to_owned());
            for ambiguity in &self.candidates.ambiguities {
                lines.push(String::new());
                lines.push(format!("### {}", markdown_text(&ambiguity.subject)));
                lines.push(format!(
                    "- **Motivo:** {}",
                    markdown_text(&ambiguity.detail)
                ));
                lines.push(format!(
                    "- **Opções:** {}",
                    markdown_text(&ambiguity.options.join(", "))
                ));
            }
        }

        if !self.candidates.limitations.is_empty() {
            lines.push(String::new());
            lines.push(format!(
                "- Limitações: {}",
                self.candidates.limitations.len()
            ));
            lines.push(String::new());
            lines.push("## Limitações".to_owned());
            for limitation in &self.candidates.limitations {
                lines.push(format!("- {}", markdown_text(limitation)));
            }
        }

        format!("{}\n", lines.join("\n"))
    }
}

/// Linhas de texto que mostram componentes e suas linguagens.
fn component_text_lines(components: &[ComponentCoverage]) -> Vec<String> {
    if components.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![String::new(), "Componentes e linguagens:".to_owned()];
    for component in components {
        lines.push(format!(
            "  - {} [{} arquivo(s)]",
            component.component, component.files
        ));
        for language in &component.languages {
            let analyzer = language
                .analyzer
                .clone()
                .unwrap_or_else(|| "sem analisador".to_owned());
            lines.push(format!(
                "      {}: {} arquivo(s), analisador: {analyzer}",
                language.extension, language.files
            ));
        }
    }
    lines
}

/// Linhas de texto que descrevem a topologia genérica sem aprovar arquitetura.
fn topology_text_lines(topology: &ComponentTopology) -> Vec<String> {
    if topology.components.is_empty() && topology.declared_packages.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![String::new(), "Topologia e componentes:".to_owned()];
    for component in &topology.components {
        lines.push(format!(
            "  - {} [{}]",
            component.name,
            component.origin.as_str()
        ));
        lines.push(format!("      id: {}", component.id));
        if let Some(parent) = &component.parent {
            lines.push(format!("      componente superior: {parent}"));
        }
        let roles = component
            .roles
            .iter()
            .map(|role| role.label())
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!("      papéis sugeridos: {roles}"));
        lines.push(format!(
            "      confiança do papel: {}",
            component.role_confidence.as_str()
        ));
        if !component.role_confidence_detail.is_empty() {
            lines.push(format!(
                "      base da confiança: {}",
                component.role_confidence_detail
            ));
        }
        for signal in &component.ecosystem_signals {
            lines.push(format!(
                "      sinal: {} [{}]",
                signal.name,
                signal.kind.label()
            ));
            for evidence in signal.evidence.iter().take(2) {
                lines.push(format!("      evidência do sinal: {evidence}"));
            }
        }
        for evidence in &component.role_evidence {
            lines.push(format!(
                "      papel observado: {} ({}) — {}",
                evidence.role.label(),
                evidence.confidence.as_str(),
                evidence.detail
            ));
            for line in evidence.evidence.iter().take(2) {
                lines.push(format!("      evidência do papel: {line}"));
            }
        }
        for responsibility in &component.directory_responsibilities {
            lines.push(format!(
                "      responsabilidade de diretório: {} -> {} ({})",
                responsibility.path,
                responsibility.candidates.join(", "),
                responsibility.confidence.as_str()
            ));
            lines.push(format!(
                "      base da responsabilidade: {}",
                responsibility.confidence_detail
            ));
            for line in responsibility.evidence.iter().take(2) {
                lines.push(format!("      evidência da responsabilidade: {line}"));
            }
            for limitation in &responsibility.limitations {
                lines.push(format!("      ressalva da responsabilidade: {limitation}"));
            }
        }
        for package in &component.packages {
            lines.push(format!(
                "      pacote declarado: {} [{}]",
                package.name, package.ecosystem
            ));
        }
        for evidence in component.evidence.iter().take(3) {
            lines.push(format!("      evidência: {evidence}"));
        }
        for limitation in &component.limitations {
            lines.push(format!("      ressalva: {limitation}"));
        }
    }
    for limitation in &topology.limitations {
        lines.push(format!("  - ressalva: {limitation}"));
    }
    lines
}

/// Seção Markdown que descreve a topologia genérica sem aprovar arquitetura.
fn topology_markdown_lines(topology: &ComponentTopology) -> Vec<String> {
    if topology.components.is_empty() && topology.declared_packages.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![String::new(), "## Topologia e componentes".to_owned()];
    for component in &topology.components {
        lines.push(String::new());
        lines.push(format!(
            "### {} [{}]",
            markdown_text(&component.name),
            component.origin.as_str()
        ));
        lines.push(format!(
            "- **Identificador:** `{}`",
            markdown_text(&component.id)
        ));
        if let Some(parent) = &component.parent {
            lines.push(format!(
                "- **Componente superior:** `{}`",
                markdown_text(parent)
            ));
        }
        let roles = component
            .roles
            .iter()
            .map(|role| role.label())
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!("- **Papéis sugeridos:** {roles}"));
        lines.push(format!(
            "- **Confiança do papel:** {}",
            markdown_text(component.role_confidence.as_str())
        ));
        if !component.role_confidence_detail.is_empty() {
            lines.push(format!(
                "- **Base da confiança:** {}",
                markdown_text(&component.role_confidence_detail)
            ));
        }
        for signal in &component.ecosystem_signals {
            lines.push(format!(
                "- **Sinal:** `{}` [{}]",
                markdown_text(&signal.name),
                signal.kind.label()
            ));
            for evidence in signal.evidence.iter().take(2) {
                lines.push(format!(
                    "- **Evidência do sinal:** `{}`",
                    markdown_text(evidence)
                ));
            }
        }
        for evidence in &component.role_evidence {
            lines.push(format!(
                "- **Papel observado:** {} ({}) — {}",
                evidence.role.label(),
                evidence.confidence.as_str(),
                markdown_text(&evidence.detail)
            ));
            for line in evidence.evidence.iter().take(2) {
                lines.push(format!(
                    "- **Evidência do papel:** `{}`",
                    markdown_text(line)
                ));
            }
        }
        for responsibility in &component.directory_responsibilities {
            lines.push(format!(
                "- **Responsabilidade de diretório:** `{}` -> {} ({})",
                markdown_text(&responsibility.path),
                responsibility
                    .candidates
                    .iter()
                    .map(|c| markdown_text(c))
                    .collect::<Vec<_>>()
                    .join(", "),
                responsibility.confidence.as_str()
            ));
            lines.push(format!(
                "- **Base da responsabilidade:** {}",
                markdown_text(&responsibility.confidence_detail)
            ));
            for line in responsibility.evidence.iter().take(2) {
                lines.push(format!(
                    "- **Evidência da responsabilidade:** `{}`",
                    markdown_text(line)
                ));
            }
            for limitation in &responsibility.limitations {
                lines.push(format!(
                    "- **Ressalva da responsabilidade:** {}",
                    markdown_text(limitation)
                ));
            }
        }
        for package in &component.packages {
            lines.push(format!(
                "- **Pacote declarado:** `{}` [{}]",
                markdown_text(&package.name),
                package.ecosystem
            ));
        }
        for evidence in component.evidence.iter().take(3) {
            lines.push(format!("- **Evidência:** `{}`", markdown_text(evidence)));
        }
        for limitation in &component.limitations {
            lines.push(format!("- **Ressalva:** {}", markdown_text(limitation)));
        }
    }
    for limitation in &topology.limitations {
        lines.push(format!("- **Ressalva:** {}", markdown_text(limitation)));
    }
    lines
}

/// Linhas de texto que descrevem padrões como hipóteses, não como veredito.
fn pattern_text_lines(patterns: &[ArchitecturePatternObservation]) -> Vec<String> {
    if patterns.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![
        String::new(),
        "Padrões arquiteturais (hipóteses):".to_owned(),
    ];
    for pattern in patterns {
        lines.push(format!(
            "  - {} [{}] — {} (confiança {})",
            pattern.name,
            pattern.id,
            pattern.state.label(),
            pattern.confidence.as_str()
        ));
        for evidence in pattern.evidence.iter().take(6) {
            lines.push(format!(
                "      evidência: {} ({})",
                evidence.detail,
                pattern_location(evidence.path.as_str(), evidence.line)
            ));
        }
        if pattern.evidence.len() > 6 {
            lines.push(format!(
                "      +{} outras evidências",
                pattern.evidence.len() - 6
            ));
        }
        for contradiction in &pattern.contradictions {
            lines.push(format!("      sinal contrário: {contradiction}"));
        }
        for limitation in &pattern.limitations {
            lines.push(format!("      ressalva: {limitation}"));
        }
    }
    lines
}

/// Seção Markdown dos padrões, mantendo identificadores e limitações visíveis.
fn pattern_markdown_lines(patterns: &[ArchitecturePatternObservation]) -> Vec<String> {
    if patterns.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![
        String::new(),
        "## Padrões arquiteturais (hipóteses)".to_owned(),
    ];
    for pattern in patterns {
        lines.push(String::new());
        lines.push(format!("### {}", markdown_text(pattern.name)));
        lines.push(format!(
            "- **Identificador:** `{}`",
            markdown_text(pattern.id)
        ));
        lines.push(format!(
            "- **Estado:** {} — confiança {}",
            pattern.state.label(),
            markdown_text(pattern.confidence.as_str())
        ));
        lines.push(
            "- **Interpretação:** estrutura compatível com a hipótese; não é aprovação de arquitetura."
                .to_owned(),
        );
        for evidence in pattern.evidence.iter().take(6) {
            lines.push(format!(
                "- **Evidência:** {} (`{}`)",
                markdown_text(&evidence.detail),
                markdown_text(&pattern_location(evidence.path.as_str(), evidence.line))
            ));
        }
        if pattern.evidence.len() > 6 {
            lines.push(format!(
                "- **Outras evidências:** {} adicionais",
                pattern.evidence.len() - 6
            ));
        }
        for contradiction in &pattern.contradictions {
            lines.push(format!(
                "- **Sinal contrário:** {}",
                markdown_text(contradiction)
            ));
        }
        for limitation in &pattern.limitations {
            lines.push(format!("- **Ressalva:** {}", markdown_text(limitation)));
        }
    }
    lines
}

fn pattern_location(path: &str, line: Option<usize>) -> String {
    match line {
        Some(line) => format!("{path}:{line}"),
        None => path.to_owned(),
    }
}

/// Quantidade máxima de exclusões exemplificadas por motivo.
const DOCUMENTATION_SKIP_EXAMPLE_LIMIT: usize = 4;
/// Quantidade máxima de trechos detalhados por arquivo no texto.
const DOCUMENTATION_CHUNK_EXAMPLE_LIMIT: usize = 3;

/// Linhas de texto que mostram documentos, limites e exclusões sem enviar conteúdo.
fn documentation_text_lines(documentation: &DocumentationInventory) -> Vec<String> {
    let mut lines = vec![
        String::new(),
        "Documentação selecionada (somente leitura, sem envio):".to_owned(),
        format!(
            "  Limites: {} arquivo(s), {} bytes por arquivo, {} bytes de contexto",
            documentation.limits.max_files,
            documentation.limits.max_file_bytes,
            documentation.limits.max_context_bytes
        ),
        format!(
            "  Arquivos: {}; trechos: {}; bytes: {}; excluídos: {}",
            documentation.summary.files_selected,
            documentation.summary.chunks_selected,
            documentation.summary.bytes_selected,
            documentation.summary.skipped
        ),
    ];

    let mut chunks_by_file: BTreeMap<
        &str,
        Vec<&crate::discovery::documentation::DocumentationChunk>,
    > = BTreeMap::new();
    for chunk in &documentation.chunks {
        chunks_by_file
            .entry(chunk.path.as_str())
            .or_default()
            .push(chunk);
    }
    for file in &documentation.files {
        lines.push(format!(
            "  - {} [{}] {} ({} trecho(s), {} bytes)",
            file.path,
            file.category.label(),
            file.title,
            file.chunk_count,
            file.size
        ));
        let chunks = chunks_by_file
            .get(file.path.as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        for chunk in chunks.iter().take(DOCUMENTATION_CHUNK_EXAMPLE_LIMIT) {
            lines.push(format!(
                "      linhas {}-{} [{}] hash {}",
                chunk.line_start,
                chunk.line_end,
                chunk.section,
                abbreviated_hash(&chunk.hash)
            ));
        }
        if chunks.len() > DOCUMENTATION_CHUNK_EXAMPLE_LIMIT {
            lines.push(format!(
                "      +{} outros trechos",
                chunks.len() - DOCUMENTATION_CHUNK_EXAMPLE_LIMIT
            ));
        }
    }

    for reason in DocumentationSkipReason::ALL {
        let entries: Vec<&crate::discovery::documentation::DocumentationSkip> = documentation
            .skipped
            .iter()
            .filter(|entry| entry.reason == reason)
            .collect();
        if entries.is_empty() {
            continue;
        }
        lines.push(format!(
            "  Excluídos por {}: {}",
            reason.label(),
            entries.len()
        ));
        for entry in entries.iter().take(DOCUMENTATION_SKIP_EXAMPLE_LIMIT) {
            lines.push(format!("      - {}: {}", entry.path, entry.detail));
        }
        if entries.len() > DOCUMENTATION_SKIP_EXAMPLE_LIMIT {
            lines.push(format!(
                "      +{} outras exclusões",
                entries.len() - DOCUMENTATION_SKIP_EXAMPLE_LIMIT
            ));
        }
    }
    for limitation in &documentation.limitations {
        lines.push(format!("  ressalva: {limitation}"));
    }
    lines
}

/// Seção Markdown dos documentos selecionados e de suas exclusões.
fn documentation_markdown_lines(documentation: &DocumentationInventory) -> Vec<String> {
    let mut lines = vec![
        String::new(),
        "## Documentação selecionada (somente leitura, sem envio)".to_owned(),
        format!(
            "- **Limites:** {} arquivo(s), {} bytes por arquivo, {} bytes de contexto",
            documentation.limits.max_files,
            documentation.limits.max_file_bytes,
            documentation.limits.max_context_bytes
        ),
        format!(
            "- **Seleção:** {} arquivo(s), {} trecho(s), {} bytes; {} exclusão(ões)",
            documentation.summary.files_selected,
            documentation.summary.chunks_selected,
            documentation.summary.bytes_selected,
            documentation.summary.skipped
        ),
        "- **Uso futuro:** qualquer envio a provedor exige revisão humana separada; nesta fase não há rede."
            .to_owned(),
    ];

    for file in &documentation.files {
        lines.push(String::new());
        lines.push(format!("### `{}`", markdown_text(&file.path)));
        lines.push(format!(
            "- **Categoria:** {}; **título:** {}; **tamanho:** {} bytes; **trechos:** {}",
            file.category.label(),
            markdown_text(&file.title),
            file.size,
            file.chunk_count
        ));
    }
    for chunk in &documentation.chunks {
        lines.push(format!(
            "- **Trecho:** `{}` linhas {}-{} — {}; {} bytes; hash `{}`",
            markdown_text(&chunk.path),
            chunk.line_start,
            chunk.line_end,
            markdown_text(&chunk.section),
            chunk.byte_size,
            markdown_text(&chunk.hash)
        ));
    }
    for reason in DocumentationSkipReason::ALL {
        let entries: Vec<&crate::discovery::documentation::DocumentationSkip> = documentation
            .skipped
            .iter()
            .filter(|entry| entry.reason == reason)
            .collect();
        if entries.is_empty() {
            continue;
        }
        lines.push(format!(
            "- **Excluídos por {}:** {}",
            reason.label(),
            entries.len()
        ));
        for entry in entries.iter().take(DOCUMENTATION_SKIP_EXAMPLE_LIMIT) {
            lines.push(format!(
                "  - `{}`: {}",
                markdown_text(&entry.path),
                markdown_text(&entry.detail)
            ));
        }
    }
    for limitation in &documentation.limitations {
        lines.push(format!("- **Ressalva:** {}", markdown_text(limitation)));
    }
    lines
}

/// Hash curto usado apenas na apresentação; o JSON mantém o valor completo.
fn abbreviated_hash(hash: &str) -> &str {
    &hash[..hash.len().min(12)]
}

/// Linhas de texto que mostram relações entre processos, sem emitir achados.
fn integration_text_lines(observations: &[IntegrationObservation]) -> Vec<String> {
    if observations.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![String::new(), "Integrações entre processos:".to_owned()];
    for observation in observations {
        lines.push(format!(
            "  - {} [{}] {} -> {} [{}]",
            observation.component,
            observation.kind.label(),
            observation.source,
            observation.target,
            observation.state.as_str()
        ));
        if let Some(line) = observation.line {
            lines.push(format!("      linha: {line}"));
        }
        lines.push(format!("      evidência: {}", observation.evidence));
        lines.push(format!("      detalhe: {}", observation.detail));
    }
    lines
}

/// Seção Markdown de componentes e linguagens.
fn component_markdown_lines(components: &[ComponentCoverage]) -> Vec<String> {
    if components.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![String::new(), "## Componentes e linguagens".to_owned()];
    for component in components {
        lines.push(String::new());
        lines.push(format!(
            "### {} [{} arquivo(s)]",
            markdown_text(&component.component),
            component.files
        ));
        for language in &component.languages {
            let analyzer = language
                .analyzer
                .clone()
                .unwrap_or_else(|| "sem analisador".to_owned());
            lines.push(format!(
                "- **Linguagem:** {} — {} arquivo(s), analisador: {analyzer}",
                markdown_text(&language.extension),
                language.files
            ));
        }
    }
    lines
}

/// Seção Markdown de relações entre processos, sem emitir achados.
fn integration_markdown_lines(observations: &[IntegrationObservation]) -> Vec<String> {
    if observations.is_empty() {
        return Vec::new();
    }
    let mut lines = vec![String::new(), "## Integrações entre processos".to_owned()];
    for observation in observations {
        lines.push(String::new());
        lines.push(format!("### {}", markdown_text(observation.kind.label())));
        lines.push(format!(
            "- **Componente:** {}",
            markdown_text(&observation.component)
        ));
        lines.push(format!(
            "- **Origem:** `{}`",
            markdown_text(&observation.source)
        ));
        lines.push(format!(
            "- **Destino:** `{}`",
            markdown_text(&observation.target)
        ));
        lines.push(format!(
            "- **Estado:** {}",
            markdown_text(observation.state.as_str())
        ));
        if let Some(line) = observation.line {
            lines.push(format!("- **Linha:** {line}"));
        }
        lines.push(format!(
            "- **Evidência:** `{}`",
            markdown_text(&observation.evidence)
        ));
        lines.push(format!(
            "- **Detalhe:** {}",
            markdown_text(&observation.detail)
        ));
    }
    lines
}

/// Aviso curto quando a análise não cobriu todo o código incluído.
///
/// Não é um achado nem uma nota: apenas impede que ausência de achados seja
/// lida como exame completo do projeto.
pub fn coverage_scope_notice(coverage: &AnalysisCoverage) -> Option<String> {
    if coverage.partial || coverage.code_files_not_analyzed > 0 {
        Some(
            "Cobertura parcial: nem todo o código foi analisado. \"Nenhum problema encontrado\" vale somente para os arquivos analisados."
                .to_owned(),
        )
    } else {
        None
    }
}

/// Ordem de leitura dos primeiros achados, derivada só da classificação do núcleo.
///
/// Não é prioridade de negócio nem nota: usa a severidade já serializada e
/// mantém a ordem original do relatório como critério de desempate.
fn starting_findings(report: &AuditReport, limit: usize) -> Vec<&Finding> {
    fn rank(severity: Severity) -> u8 {
        match severity {
            Severity::Error => 0,
            Severity::Warning => 1,
            Severity::NeedsReview => 2,
            Severity::Info => 3,
        }
    }

    let mut ordered: Vec<(u8, usize, &Finding)> = report
        .findings
        .iter()
        .enumerate()
        .map(|(index, finding)| (rank(finding.severity), index, finding))
        .collect();
    ordered.sort_by_key(|(severity, index, _)| (*severity, *index));
    ordered
        .into_iter()
        .take(limit)
        .map(|(_, _, finding)| finding)
        .collect()
}

/// Frase curta do achado para a lista inicial, sem reavaliar a explicação.
fn finding_opening_line(finding: &Finding) -> &str {
    finding
        .explanation
        .as_ref()
        .map_or(finding.message.as_str(), |explanation| {
            explanation.meaning.as_str()
        })
}

/// Próxima ação textual, escolhida apenas pelo modo e pelos dados presentes.
fn next_step_line(report: &AuditReport) -> String {
    let has_gaps = report.coverage.code_files_not_analyzed > 0 || !report.limitations.is_empty();
    let base = match report.mode {
        ExecutionMode::Checkup if report.has_findings() => {
            "Abra um item, leia o que ele significa e decida se o ciclo precisa mudar."
        }
        ExecutionMode::Checkup => {
            "Nenhum ciclo foi encontrado nas relações analisadas; isto não prova que o projeto não tem outros problemas."
        }
        ExecutionMode::Discovery => {
            "Faça o check-up sem contrato; depois decida se quer definir a arquitetura."
        }
        ExecutionMode::Compliance if report.has_findings() => {
            "Abra um item, leia o que ele significa e só depois veja os detalhes técnicos."
        }
        ExecutionMode::Compliance => {
            "Não há achados para abrir. Registre a execução para comparar mais tarde."
        }
    };
    if has_gaps {
        format!("{base} Verifique também o que não pôde ser analisado.")
    } else {
        base.to_owned()
    }
}

/// Resume a cobertura da análise sem inventar uma nota geral de qualidade.
fn coverage_line(coverage: &AnalysisCoverage) -> String {
    let mut line = format!(
        "Cobertura do código: {} de {} arquivo(s) analisados",
        coverage.code_files_analyzed, coverage.code_files_included
    );
    if coverage.partial {
        line.push_str(" (parcial)");
    }
    if !coverage.unsupported_code_extensions.is_empty() {
        line.push_str(&format!(
            "; sem analisador: {}",
            describe_unsupported_code_extensions(&coverage.unsupported_code_extensions)
        ));
    }
    line
}

/// Local curto e estável de uma relação com pacote observada.
fn external_position(relation: &ExternalPackageRelation) -> String {
    match relation.line {
        Some(line) => format!("({}:{})", relation.path, line),
        None => format!("({})", relation.path),
    }
}

/// Cabeçalho comum das saídas legíveis para o resumo de entradas ignoradas.
fn skip_summary_headline(summary: &SkipReasonSummary) -> String {
    format!(
        "Motivos dos não incluídos: {} ({} {}, {} {})",
        summary.total,
        summary.intentional,
        if summary.intentional == 1 {
            "intencional"
        } else {
            "intencionais"
        },
        summary.coverage_gaps,
        if summary.coverage_gaps == 1 {
            "reduz cobertura"
        } else {
            "reduzem cobertura"
        }
    )
}

/// Descreve um motivo sem listar todas as entradas correspondentes.
fn skip_reason_description(reason: &SkipReasonCount) -> String {
    let mut line = format!(
        "{}: {} ({})",
        reason.label,
        reason.count,
        if reason.reduces_coverage {
            "reduz cobertura"
        } else {
            "intencional"
        }
    );
    if !reason.examples.is_empty() {
        line.push_str(&format!("; exemplos: {}", reason.examples.join(", ")));
    }
    if reason.additional > 0 {
        line.push_str(&format!("; +{} outros", reason.additional));
    }
    line
}

/// Conta achados por severidade, usada em relatórios completos e recortados.
fn severity_counts(findings: &[Finding]) -> (usize, usize, usize, usize) {
    let errors = findings
        .iter()
        .filter(|finding| finding.severity == Severity::Error)
        .count();
    let warnings = findings
        .iter()
        .filter(|finding| finding.severity == Severity::Warning)
        .count();
    let infos = findings
        .iter()
        .filter(|finding| finding.severity == Severity::Info)
        .count();
    let needs_review = findings
        .iter()
        .filter(|finding| finding.severity == Severity::NeedsReview)
        .count();
    (errors, warnings, infos, needs_review)
}

/// Formata o caminho e as linhas de um achado para saída legível.
pub fn finding_location(finding: &Finding) -> String {
    match (finding.line_start, finding.line_end) {
        (Some(start), Some(end)) if start == end => format!("{}:{}", finding.path, start),
        (Some(start), Some(end)) => format!("{}:{}-{}", finding.path, start, end),
        (Some(start), None) => format!("{}:{}", finding.path, start),
        (None, Some(end)) => format!("{}:~{}", finding.path, end),
        (None, None) => finding.path.clone(),
    }
}

/// Escapa caracteres que alterariam a formatação Markdown.
fn markdown_text(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('|', "\\|")
        .replace('\n', "<br>")
        .replace('\r', "")
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::analysis::{AnalysisCoverage, UnsupportedCodeExtension};
    use crate::discovery::{SkipReason, SkippedEntry};
    use crate::findings::{Severity, explain_findings};

    /// Achado mínimo usado para testar a renderização.
    fn sample_finding() -> Finding {
        let mut finding = Finding {
            id: "dep.not_allowed:domain:application:src/lib.rs:3".to_owned(),
            rule_id: "dep.not_allowed".to_owned(),
            severity: Severity::Error,
            title: "Dependência não permitida: domain -> application".to_owned(),
            message: "O uso não está no contrato.".to_owned(),
            path: "src/lib.rs".to_owned(),
            line_start: Some(3),
            line_end: Some(3),
            evidence: Some("use application::Service;".to_owned()),
            expected: "nenhuma dependência permitida".to_owned(),
            suggestion: "Revise o uso ou o contrato.".to_owned(),
            confidence: None,
            explanation: None,
        };
        explain_findings(std::slice::from_mut(&mut finding));
        finding
    }

    /// Relatório em memória com um achado e uma limitação.
    fn sample_report() -> AuditReport {
        AuditReport {
            project: "projeto-teste".to_owned(),
            schema_version: 1,
            report_schema_version: REPORT_SCHEMA_VERSION,
            summary: ReportSummary {
                files_included: 4,
                files_skipped: 3,
                modules: 3,
                packages: 2,
                edges: 5,
                findings: 1,
                errors: 1,
                warnings: 0,
                infos: 0,
                needs_review: 0,
            },
            skip_summary: SkipReasonSummary::from_entries(&[
                SkippedEntry {
                    path: "build/artifact.rs".to_owned(),
                    reason: SkipReason::DefaultIgnored,
                },
                SkippedEntry {
                    path: "src/link.rs".to_owned(),
                    reason: SkipReason::Symlink,
                },
                SkippedEntry {
                    path: "src/locked.rs".to_owned(),
                    reason: SkipReason::Inaccessible,
                },
            ]),
            findings: vec![sample_finding()],
            exceptions_applied: Vec::new(),
            limitations: vec!["arquivo.rs não pôde ser analisado".to_owned()],
            coverage: AnalysisCoverage {
                code_files_included: 4,
                code_files_analyzed: 2,
                code_files_not_analyzed: 2,
                unsupported_code_extensions: vec![
                    UnsupportedCodeExtension {
                        extension: "go".to_owned(),
                        files: 1,
                    },
                    UnsupportedCodeExtension {
                        extension: "rb".to_owned(),
                        files: 1,
                    },
                ],
                partial: true,
            },
            external_packages: Vec::new(),
            mode: ExecutionMode::Compliance,
            contract: ContractStatus::Present { schema_version: 1 },
            checkup: None,
        }
    }

    #[test]
    fn formats_have_stable_names_and_extensions() {
        assert_eq!(ReportFormat::Text.as_str(), "text");
        assert_eq!(ReportFormat::Json.as_str(), "json");
        assert_eq!(ReportFormat::Markdown.as_str(), "markdown");
        assert_eq!(ReportFormat::Text.extension(), "txt");
        assert_eq!(ReportFormat::Json.extension(), "json");
        assert_eq!(ReportFormat::Markdown.extension(), "md");
        assert_eq!(ReportFormat::Markdown.to_string(), "markdown");
    }

    #[test]
    fn text_report_contains_actionable_fields() {
        let output = sample_report()
            .render(ReportFormat::Text)
            .expect("text rendering cannot fail");

        assert!(output.contains("Auditoria: projeto-teste (schema v1)"));
        assert!(output.contains(
            "Cobertura do código: 2 de 4 arquivo(s) analisados (parcial); sem analisador: .go (1), .rb (1)"
        ));
        assert!(output.contains("[problema comprovado] Uma parte do projeto depende"));
        assert!(output.contains("detalhes técnicos: [dep.not_allowed]"));
        assert!(output.contains("id: dep.not_allowed:domain:application:src/lib.rs:3"));
        assert!(output.contains("local: src/lib.rs:3"));
        assert!(output.contains("evidência: use application::Service;"));
        assert!(output.contains("Limitações:"));
    }

    #[test]
    fn partial_coverage_notice_is_visible_in_text_and_markdown_only() {
        let report = sample_report();
        let expected = "Cobertura parcial: nem todo o código foi analisado. \"Nenhum problema encontrado\" vale somente para os arquivos analisados.";
        let text = report
            .render(ReportFormat::Text)
            .expect("text rendering cannot fail");
        let markdown = report
            .render(ReportFormat::Markdown)
            .expect("Markdown rendering cannot fail");
        let json = report
            .render(ReportFormat::Json)
            .expect("JSON rendering must succeed");

        assert!(text.contains(expected));
        assert!(markdown.contains(&format!("- **{expected}**")));
        assert!(!json.contains(expected));
        assert!(
            text.find(expected).expect("notice in text")
                < text.find("Módulos:").expect("summary marker")
        );
        assert!(
            markdown.find(expected).expect("notice in Markdown")
                < markdown.find("- Módulos:").expect("summary marker")
        );
    }

    #[test]
    fn full_coverage_does_not_emit_a_scope_notice() {
        let mut report = sample_report();
        report.coverage = AnalysisCoverage {
            code_files_included: 2,
            code_files_analyzed: 2,
            code_files_not_analyzed: 0,
            unsupported_code_extensions: Vec::new(),
            partial: false,
        };
        let text = report
            .render(ReportFormat::Text)
            .expect("text rendering cannot fail");
        let markdown = report
            .render(ReportFormat::Markdown)
            .expect("Markdown rendering cannot fail");

        assert!(!text.contains("Cobertura parcial:"));
        assert!(!markdown.contains("Cobertura parcial:"));
    }

    #[test]
    fn json_report_exposes_the_full_finding_model() {
        let output = sample_report()
            .render(ReportFormat::Json)
            .expect("JSON rendering must succeed");
        let value: serde_json::Value = serde_json::from_str(&output).expect("JSON must be valid");

        assert_eq!(value["project"], "projeto-teste");
        assert_eq!(value["summary"]["findings"], 1);
        assert_eq!(value["coverage"]["code_files_included"], 4);
        assert_eq!(value["coverage"]["code_files_analyzed"], 2);
        assert_eq!(value["coverage"]["code_files_not_analyzed"], 2);
        assert_eq!(value["coverage"]["partial"], true);
        assert_eq!(
            value["coverage"]["unsupported_code_extensions"][0]["extension"],
            "go"
        );
        assert_eq!(
            value["coverage"]["unsupported_code_extensions"][1]["files"],
            1
        );
        assert_eq!(value["findings"][0]["severity"], "error");
        assert_eq!(value["findings"][0]["line_start"], 3);
        assert_eq!(
            value["findings"][0]["evidence"],
            "use application::Service;"
        );
        assert!(value["findings"][0]["confidence"].is_null());
    }

    #[test]
    fn markdown_report_escapes_pipes_and_newlines() {
        let mut report = sample_report();
        report.findings[0].title = "canal | linha\nnova".to_owned();
        let output = report
            .render(ReportFormat::Markdown)
            .expect("Markdown rendering cannot fail");

        assert!(output.contains("# Auditoria: projeto-teste"));
        assert!(output.contains(
            "- Cobertura do código: 2 de 4 arquivo(s) analisados (parcial); sem analisador: .go (1), .rb (1)"
        ));
        assert!(output.contains("canal \\| linha<br>nova"));
        assert!(output.contains("**Evidência:** `use application::Service;`"));
        assert!(output.contains("## Limitações"));
    }

    #[test]
    fn skip_summary_separates_intentional_exclusions_from_coverage_gaps() {
        let report = sample_report();

        assert_eq!(report.skip_summary.total, 3);
        assert_eq!(report.skip_summary.intentional, 1);
        assert_eq!(report.skip_summary.coverage_gaps, 2);
        assert_eq!(
            report.skip_summary.reasons[0].reason,
            SkipReason::DefaultIgnored
        );
        assert_eq!(report.skip_summary.reasons[1].reason, SkipReason::Symlink);
        assert_eq!(
            report.skip_summary.reasons[2].reason,
            SkipReason::Inaccessible
        );

        let text = report
            .render(ReportFormat::Text)
            .expect("text rendering cannot fail");
        assert!(text.contains("Motivos dos não incluídos: 3 (1 intencional, 2 reduzem cobertura)"));
        assert!(text.contains("padrão ignorado: 1 (intencional)"));
        assert!(text.contains("link simbólico: 1 (reduz cobertura)"));
        assert!(text.contains("inacessível: 1 (reduz cobertura)"));

        let markdown = report
            .render(ReportFormat::Markdown)
            .expect("Markdown rendering cannot fail");
        assert!(
            markdown
                .contains("- Motivos dos não incluídos: 3 (1 intencional, 2 reduzem cobertura)")
        );
        assert!(markdown.contains("link simbólico: 1 (reduz cobertura)"));
    }

    #[test]
    fn json_report_exposes_bounded_skip_examples() {
        let entry = SkipReasonSummary::from_entries(
            &(0..20)
                .map(|index| SkippedEntry {
                    path: format!("build/artefato-{index:02}.rs"),
                    reason: SkipReason::DefaultIgnored,
                })
                .collect::<Vec<_>>(),
        );
        let mut report = sample_report();
        report.skip_summary = entry;
        let output = report
            .render(ReportFormat::Json)
            .expect("JSON rendering must succeed");
        let value: serde_json::Value = serde_json::from_str(&output).expect("JSON must be valid");

        assert_eq!(value["skip_summary"]["total"], 20);
        assert_eq!(value["skip_summary"]["intentional"], 20);
        assert_eq!(value["skip_summary"]["coverage_gaps"], 0);
        assert_eq!(
            value["skip_summary"]["reasons"][0]["label"],
            "padrão ignorado"
        );
        assert_eq!(
            value["skip_summary"]["reasons"][0]["examples"]
                .as_array()
                .map(Vec::len),
            Some(3)
        );
        assert_eq!(value["skip_summary"]["reasons"][0]["additional"], 17);
        assert_eq!(
            value["skip_summary"]["reasons"][0]["reduces_coverage"],
            false
        );
    }

    #[test]
    fn empty_report_is_explicit() {
        let mut report = sample_report();
        report.findings.clear();
        report.summary.findings = 0;
        report.summary.errors = 0;

        assert!(!report.has_findings());
        let text = report
            .render(ReportFormat::Text)
            .expect("text rendering cannot fail");
        assert!(text.contains("Nenhum achado."));
    }

    #[test]
    fn complete_coverage_does_not_claim_a_partial_audit() {
        let mut report = sample_report();
        report.coverage = AnalysisCoverage {
            code_files_included: 4,
            code_files_analyzed: 4,
            code_files_not_analyzed: 0,
            unsupported_code_extensions: Vec::new(),
            partial: false,
        };

        let text = report
            .render(ReportFormat::Text)
            .expect("text rendering cannot fail");
        let markdown = report
            .render(ReportFormat::Markdown)
            .expect("Markdown rendering cannot fail");

        assert!(text.contains("Cobertura do código: 4 de 4 arquivo(s) analisados"));
        assert!(markdown.contains("Cobertura do código: 4 de 4 arquivo(s) analisados"));
        assert!(!text.contains("parcial"));
        assert!(!markdown.contains("parcial"));
    }

    #[test]
    fn finding_location_handles_missing_and_ranged_lines() {
        let mut finding = sample_finding();
        finding.line_end = Some(5);
        assert_eq!(finding_location(&finding), "src/lib.rs:3-5");

        finding.line_start = None;
        finding.line_end = None;
        assert_eq!(finding_location(&finding), "src/lib.rs");
    }

    /// Raiz de uma fixture de projeto, relativa ao crate.
    fn project_fixture(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/projects")
            .join(name)
    }

    #[test]
    fn compliance_json_keeps_existing_fields_and_adds_mode() {
        let report = crate::audit::audit_project(&project_fixture("clean"))
            .expect("compliance audit must succeed");
        let output = report
            .render(ReportFormat::Json)
            .expect("JSON rendering must succeed");
        let value: serde_json::Value = serde_json::from_str(&output).expect("JSON must be valid");

        assert_eq!(value["mode"], "compliance");
        assert_eq!(value["contract"]["status"], "present");
        assert_eq!(value["contract"]["schema_version"], 1);
        assert!(value["project"].is_string());
        assert!(value["schema_version"].is_number());
        assert!(value["summary"].is_object());
        assert!(value["skip_summary"].is_object());
        assert!(value["findings"].is_array());
        assert!(value["exceptions_applied"].is_array());
        assert!(value["limitations"].is_array());
        assert!(value["coverage"].is_object());
        assert_eq!(value["report_schema_version"], REPORT_SCHEMA_VERSION);
    }

    #[test]
    fn report_schema_version_is_distinct_from_contract_schema() {
        let report = crate::audit::audit_project(&project_fixture("clean"))
            .expect("compliance audit must succeed");
        let output = report
            .render(ReportFormat::Json)
            .expect("JSON rendering must succeed");
        let value: serde_json::Value = serde_json::from_str(&output).expect("JSON must be valid");
        let text = report
            .render(ReportFormat::Text)
            .expect("text rendering cannot fail");
        let markdown = report
            .render(ReportFormat::Markdown)
            .expect("Markdown rendering cannot fail");

        assert_eq!(report.schema_version, 1);
        assert_eq!(report.report_schema_version, 2);
        assert_eq!(value["schema_version"], 1);
        assert_eq!(value["report_schema_version"], 2);
        assert!(text.contains("Formato do relatório: v2"));
        assert!(markdown.contains("Formato do relatório: v2"));
    }

    #[test]
    fn explanation_is_rendered_before_technical_details() {
        let report = sample_report();
        let text = report
            .render(ReportFormat::Text)
            .expect("text rendering cannot fail");
        let markdown = report
            .render(ReportFormat::Markdown)
            .expect("Markdown rendering cannot fail");

        for label in [
            "classificação: problema comprovado",
            "título simples: Uma parte do projeto depende de outra que o contrato não permite",
            "o que encontramos:",
            "o que isso significa:",
            "por que merece atenção:",
            "o que fazer agora:",
            "quando revisar antes de mudar:",
            "o que foi verificado:",
            "detalhes técnicos:",
            "mensagem técnica:",
        ] {
            assert!(text.contains(label), "texto deve conter {label}");
        }
        for label in [
            "classificação",
            "título simples",
            "o que encontramos",
            "o que isso significa",
            "por que merece atenção",
            "o que fazer agora",
            "quando revisar antes de mudar",
            "o que foi verificado",
            "Detalhes técnicos",
            "Mensagem técnica",
        ] {
            assert!(
                markdown.contains(&format!("**{label}:**")),
                "Markdown deve conter {label}"
            );
        }
        assert!(text.find("título simples:").unwrap() < text.find("detalhes técnicos:").unwrap());
        assert!(
            markdown.find("**título simples:**").unwrap()
                < markdown.find("**Detalhes técnicos:**").unwrap()
        );
    }

    #[test]
    fn legacy_style_finding_omits_explanation_but_keeps_technical_fields() {
        let mut report = sample_report();
        report.findings[0].explanation = None;
        let output = report
            .render(ReportFormat::Json)
            .expect("JSON rendering must succeed");
        let value: serde_json::Value = serde_json::from_str(&output).expect("JSON must be valid");
        let finding = &value["findings"][0];

        assert!(finding.get("explanation").is_none());
        assert_eq!(finding["rule_id"], "dep.not_allowed");
        assert_eq!(finding["severity"], "error");
        assert!(finding["id"].is_string());
        assert!(finding["evidence"].is_string());
    }

    #[test]
    fn v3_report_exposes_applied_exceptions_in_all_formats() {
        let report = crate::audit::audit_project(&project_fixture("contract_v3"))
            .expect("v3 audit must succeed");
        assert_eq!(report.schema_version, 3);
        assert_eq!(report.exceptions_applied.len(), 2);
        assert!(
            report
                .findings
                .iter()
                .all(|finding| finding.rule_id != "dep.domain_not_allowed")
        );
        assert!(
            report
                .findings
                .iter()
                .all(|finding| finding.rule_id != "dep.custom_not_allowed")
        );
        assert!(
            report
                .limitations
                .iter()
                .any(|line| line.starts_with("exceção aplicada:"))
        );

        let text = report
            .render(ReportFormat::Text)
            .expect("text rendering cannot fail");
        let markdown = report
            .render(ReportFormat::Markdown)
            .expect("Markdown rendering cannot fail");
        let output = report
            .render(ReportFormat::Json)
            .expect("JSON rendering must succeed");
        let value: serde_json::Value = serde_json::from_str(&output).expect("JSON must be valid");

        assert!(text.contains("Exceções aplicadas:"));
        assert!(text.contains("Integração temporária revisada pelo time"));
        assert!(markdown.contains("## Exceções aplicadas"));
        assert!(markdown.contains("Leitura transitória durante a migração"));
        assert_eq!(
            value["exceptions_applied"].as_array().map(Vec::len),
            Some(2)
        );
        assert!(
            value["exceptions_applied"]
                .as_array()
                .expect("exceptions must be an array")
                .iter()
                .any(|item| item["rule"] == "dep.domain_not_allowed")
        );
    }

    #[test]
    fn compliance_text_and_markdown_state_the_mode() {
        let report = crate::audit::audit_project(&project_fixture("clean"))
            .expect("compliance audit must succeed");
        let text = report
            .render(ReportFormat::Text)
            .expect("text rendering cannot fail");
        let markdown = report
            .render(ReportFormat::Markdown)
            .expect("Markdown rendering cannot fail");

        assert!(text.contains("Modo: conformidade (contrato v1)"));
        assert!(markdown.contains("Modo: conformidade (contrato v1)"));
        assert!(!text.contains("descoberta"));
        assert!(!markdown.contains("descoberta"));
    }

    #[test]
    fn discovery_report_states_mode_and_evidence_in_all_formats() {
        let report = crate::audit::discover_project(&project_fixture("discovery_candidates"))
            .expect("discovery must succeed");
        let text = report
            .render(ReportFormat::Text)
            .expect("text rendering cannot fail");
        let markdown = report
            .render(ReportFormat::Markdown)
            .expect("Markdown rendering cannot fail");
        let output = report
            .render(ReportFormat::Json)
            .expect("JSON rendering must succeed");
        let value: serde_json::Value = serde_json::from_str(&output).expect("JSON must be valid");

        assert!(text.contains("Modo: descoberta (sem contrato)"));
        assert!(markdown.contains("Modo: descoberta (sem contrato)"));
        assert_eq!(value["mode"], "discovery");
        assert_eq!(value["contract"]["status"], "missing");
        assert_eq!(value["findings"], serde_json::json!([]));
        assert_eq!(value["report_schema_version"], REPORT_SCHEMA_VERSION);
        assert!(text.contains("Formato do relatório: v2"));
        assert!(markdown.contains("Formato do relatório: v2"));
        for label in [
            "Módulos candidatos:",
            "Relações observadas:",
            "Componentes reconhecidos:",
            "Integrações entre processos:",
            "Manifests reconhecidos:",
            "Ambiguidades:",
            "Linguagens:",
            "Limitações:",
        ] {
            assert!(text.contains(label), "texto deve conter {label}");
            assert!(markdown.contains(label), "Markdown deve conter {label}");
        }
        assert!(text.contains("Padrões arquiteturais (hipóteses):"));
        assert!(markdown.contains("## Padrões arquiteturais (hipóteses)"));
        assert_eq!(
            value["candidates"]["architecture_patterns"]
                .as_array()
                .map(Vec::len),
            Some(3)
        );
        assert!(text.contains("Documentação selecionada (somente leitura, sem envio):"));
        assert!(markdown.contains("## Documentação selecionada (somente leitura, sem envio)"));
        assert!(value["candidates"]["documentation"]["limits"]["max_files"].is_number());
        assert!(text.contains("evidência insuficiente"));
        assert!(!text.contains("o projeto usa"));
        assert!(text.contains("direct"));
        assert!(text.contains("typescript_javascript"));
    }

    #[test]
    fn discovery_report_marks_partial_coverage_before_the_summary() {
        let mut report = crate::audit::discover_project(&project_fixture("discovery_candidates"))
            .expect("discovery must succeed");
        report.analysis.coverage = AnalysisCoverage {
            code_files_included: 4,
            code_files_analyzed: 3,
            code_files_not_analyzed: 1,
            unsupported_code_extensions: vec![UnsupportedCodeExtension {
                extension: "go".to_owned(),
                files: 1,
            }],
            partial: true,
        };
        let expected = "Cobertura parcial: nem todo o código foi analisado. \"Nenhum problema encontrado\" vale somente para os arquivos analisados.";
        let text = report
            .render(ReportFormat::Text)
            .expect("text rendering cannot fail");
        let markdown = report
            .render(ReportFormat::Markdown)
            .expect("Markdown rendering cannot fail");
        let json = report
            .render(ReportFormat::Json)
            .expect("JSON rendering must succeed");

        assert!(text.contains(expected));
        assert!(markdown.contains(&format!("- **{expected}**")));
        assert!(!json.contains(expected));
        assert!(
            text.find(expected).expect("notice in text")
                < text.find("Módulos candidatos:").expect("summary marker")
        );
        assert!(
            markdown.find(expected).expect("notice in Markdown")
                < markdown
                    .find("- Módulos candidatos:")
                    .expect("summary marker")
        );
    }

    #[test]
    fn discovery_report_separates_components_and_process_integrations() {
        let report = crate::audit::discover_project(&project_fixture("integration_observations"))
            .expect("discovery must succeed");
        let text = report
            .render(ReportFormat::Text)
            .expect("text rendering cannot fail");
        let markdown = report
            .render(ReportFormat::Markdown)
            .expect("Markdown rendering cannot fail");
        let output = report
            .render(ReportFormat::Json)
            .expect("JSON rendering must succeed");
        let value: serde_json::Value = serde_json::from_str(&output).expect("JSON must be valid");

        for label in [
            "Componentes e linguagens",
            "Topologia e componentes",
            "Integrações entre processos",
            "frontend Tauri → backend Tauri",
            "extensão VS Code → CLI",
        ] {
            assert!(text.contains(label), "texto deve conter {label}");
            assert!(markdown.contains(label), "Markdown deve conter {label}");
        }
        assert!(
            value["candidates"]["components"]
                .as_array()
                .expect("components must be an array")
                .iter()
                .any(|item| item["component"] == "vscode-extension")
        );
        assert!(
            value["candidates"]["component_topology"]["components"]
                .as_array()
                .expect("component topology must be an array")
                .iter()
                .any(|item| item["roles"][0] == "unknown")
        );
        assert!(
            value["candidates"]["component_topology"]["components"]
                .as_array()
                .expect("component topology must be an array")
                .iter()
                .all(|item| item["role_confidence"] == "não determinada")
        );
        assert!(
            text.contains("confiança do papel: não determinada"),
            "texto deve explicar a confiança do papel"
        );
        assert!(
            markdown.contains("**Confiança do papel:** não determinada"),
            "Markdown deve explicar a confiança do papel"
        );
        assert!(
            value["candidates"]["integrations"]
                .as_array()
                .expect("integrations must be an array")
                .iter()
                .any(|item| item["kind"] == "tauri_invoke" && item["state"] == "matched")
        );
    }

    #[test]
    fn discovery_report_shows_ecosystem_signals_and_role_evidence() {
        let report =
            crate::audit::discover_project(&project_fixture("discovery_ecosystem_signals"))
                .expect("discovery must succeed");
        let text = report
            .render(ReportFormat::Text)
            .expect("text rendering cannot fail");
        let markdown = report
            .render(ReportFormat::Markdown)
            .expect("Markdown rendering cannot fail");
        let output = report
            .render(ReportFormat::Json)
            .expect("JSON rendering must succeed");
        let value: serde_json::Value = serde_json::from_str(&output).expect("JSON must be valid");

        assert_eq!(value["report_schema_version"], 2);
        assert_eq!(
            value["findings"].as_array().map(|items| items.len()),
            Some(0),
            "descoberta não gera achados"
        );
        for label in [
            "sinal: react",
            "papel observado: frontend (alta)",
            "papel observado: backend (alta)",
            "papel observado: full-stack (alta)",
            "papel observado: biblioteca (média)",
            "papel observado: CLI (alta)",
        ] {
            assert!(text.contains(label), "texto deve conter {label}");
        }
        for label in [
            "- **Sinal:** `react`",
            "- **Papel observado:** frontend (alta)",
            "- **Papel observado:** backend (alta)",
            "- **Papel observado:** full-stack (alta)",
            "- **Papel observado:** biblioteca (média)",
            "- **Papel observado:** CLI (alta)",
        ] {
            assert!(markdown.contains(label), "Markdown deve conter {label}");
        }

        let components = value["candidates"]["component_topology"]["components"]
            .as_array()
            .expect("component topology must be an array");
        let find = |name: &str| {
            components
                .iter()
                .find(|item| item["name"].as_str() == Some(name))
                .unwrap_or_else(|| panic!("componente {name} deve existir"))
        };
        let web = find("@demo/site");
        assert!(
            web["ecosystem_signals"]
                .as_array()
                .expect("signals must be an array")
                .iter()
                .any(|item| item["name"].as_str() == Some("vite"))
        );
        assert!(
            web["role_evidence"]
                .as_array()
                .expect("role evidence must be an array")
                .iter()
                .any(|item| {
                    item["role"].as_str() == Some("frontend")
                        && item["confidence"].as_str() == Some("alta")
                })
        );
        for (name, role) in [
            ("@demo/servidor", "backend"),
            ("@demo/painel", "full_stack"),
            ("@demo/utilitarios", "library"),
            ("@demo/ferramenta", "cli"),
        ] {
            let component = find(name);
            assert!(
                component["roles"]
                    .as_array()
                    .expect("roles must be an array")
                    .iter()
                    .any(|item| item.as_str() == Some(role))
            );
            assert_ne!(
                component["role_confidence"].as_str(),
                Some("não determinada")
            );
        }
    }

    #[test]
    fn discovery_diff_note_is_explicit_in_all_formats() {
        let report = crate::audit::discover_project(&project_fixture("discovery_no_contract"))
            .expect("discovery must succeed")
            .with_diff_note();
        let text = report
            .render(ReportFormat::Text)
            .expect("text rendering cannot fail");
        let markdown = report
            .render(ReportFormat::Markdown)
            .expect("Markdown rendering cannot fail");
        let output = report
            .render(ReportFormat::Json)
            .expect("JSON rendering must succeed");
        let value: serde_json::Value = serde_json::from_str(&output).expect("JSON must be valid");
        let note = crate::audit::DISCOVERY_DIFF_NOTE;

        assert!(text.contains(note));
        assert!(markdown.contains(note));
        assert!(
            value["candidates"]["limitations"]
                .as_array()
                .expect("limitations must be an array")
                .iter()
                .any(|item| item.as_str() == Some(note))
        );
    }

    #[test]
    fn human_formats_put_reading_order_before_the_finding_list() {
        let report = sample_report();
        let text = report
            .render(ReportFormat::Text)
            .expect("text rendering cannot fail");
        let markdown = report
            .render(ReportFormat::Markdown)
            .expect("Markdown rendering cannot fail");
        let json = report
            .render(ReportFormat::Json)
            .expect("JSON rendering must succeed");

        assert!(text.contains("Por onde começar:"));
        assert!(text.contains("Próximo passo:"));
        assert!(text.find("Por onde começar:").unwrap() < text.find("Achados:\n").unwrap());
        assert!(text.contains("Verifique também o que não pôde ser analisado."));

        assert!(markdown.contains("## Por onde começar"));
        assert!(markdown.contains("**Próximo passo:**"));
        assert!(
            markdown.find("## Por onde começar").unwrap() < markdown.find("## Achados").unwrap()
        );

        assert!(!json.contains("Por onde começar"));
        assert!(!json.contains("Próximo passo"));
    }

    #[test]
    fn starting_order_uses_the_core_classification_without_scores() {
        let mut info = sample_finding();
        info.id = "info".to_owned();
        info.severity = Severity::Info;
        info.explanation.as_mut().expect("explanation").meaning =
            "significado informativo".to_owned();

        let mut review = sample_finding();
        review.id = "revisao".to_owned();
        review.severity = Severity::NeedsReview;
        review.explanation.as_mut().expect("explanation").meaning =
            "significado da revisão".to_owned();

        let mut error = sample_finding();
        error.id = "erro".to_owned();
        error.severity = Severity::Error;
        error.explanation = None;

        let mut warning = sample_finding();
        warning.id = "aviso".to_owned();
        warning.severity = Severity::Warning;
        warning.explanation.as_mut().expect("explanation").meaning =
            "significado do aviso".to_owned();

        let mut report = sample_report();
        report.findings = vec![info, review, error, warning];
        let start = starting_findings(&report, 3);

        assert_eq!(
            start
                .iter()
                .map(|finding| finding.id.as_str())
                .collect::<Vec<_>>(),
            vec!["erro", "aviso", "revisao"]
        );
        assert_eq!(
            finding_opening_line(start[0]),
            "O uso não está no contrato."
        );
        assert_eq!(finding_opening_line(start[1]), "significado do aviso");
    }

    #[test]
    fn next_step_reflects_mode_and_missing_coverage_without_new_rules() {
        let mut report = sample_report();
        report.coverage.code_files_not_analyzed = 0;
        report.coverage.partial = false;
        report.limitations.clear();

        report.mode = ExecutionMode::Checkup;
        assert!(next_step_line(&report).contains("ciclo precisa mudar"));
        report.findings.clear();
        report.summary.findings = 0;
        report.summary.errors = 0;
        assert!(next_step_line(&report).contains("Nenhum ciclo foi encontrado"));

        report.mode = ExecutionMode::Compliance;
        report.findings = vec![sample_finding()];
        report.summary.findings = 1;
        report.summary.errors = 1;
        assert!(next_step_line(&report).contains("Abra um item"));
        report.limitations.push("uma limitação".to_owned());
        assert!(next_step_line(&report).contains("Verifique também"));
    }
}
