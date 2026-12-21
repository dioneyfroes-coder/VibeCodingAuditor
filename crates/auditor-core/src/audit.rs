//! Orquestração somente leitura da auditoria completa.
//!
//! Esta camada garante que CLI e futura interface desktop executem o mesmo
//! pipeline: contrato, descoberta, análise, regras e relatório. Ela não escolhe
//! regras nem interpreta resultados: apenas encadeia os módulos do núcleo.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt;
use std::path::Path;

use serde::Serialize;

use crate::analysis::{self, Analysis, AnalysisError};
use crate::checkup;
use crate::contract::{self, Contract, ContractError};
use crate::discovery::candidates::{self, DiscoveryCandidates};
use crate::discovery::components::{ComponentObservation, ComponentRole};
use crate::discovery::documentation::DocumentationOptions;
use crate::discovery::manifests::DependencyDestination;
use crate::discovery::{self, DiscoveryError, Inventory};
use crate::findings::{Finding, explain_findings};
use crate::report::{AuditReport, REPORT_SCHEMA_VERSION, SkipReasonSummary};
use crate::rules;

/// Falha operacional em uma etapa do pipeline de auditoria.
#[derive(Debug)]
pub enum AuditError {
    /// O contrato não pôde ser lido ou validado.
    Contract(ContractError),
    /// A varredura da raiz falhou.
    Discovery(DiscoveryError),
    /// A análise estática falhou.
    Analysis(AnalysisError),
}

impl From<ContractError> for AuditError {
    fn from(source: ContractError) -> Self {
        Self::Contract(source)
    }
}

impl From<DiscoveryError> for AuditError {
    fn from(source: DiscoveryError) -> Self {
        Self::Discovery(source)
    }
}

impl From<AnalysisError> for AuditError {
    fn from(source: AnalysisError) -> Self {
        Self::Analysis(source)
    }
}

/// Modo de execução, explícito em todos os resultados serializados.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionMode {
    /// Verificações rápidas observáveis sem usar um contrato.
    Checkup,
    /// Estrutura observada, sem contrato aprovado.
    Discovery,
    /// Comparação com um contrato válido.
    Compliance,
}

impl ExecutionMode {
    /// Valor estável gravado no histórico e serializado no JSON.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Checkup => "checkup",
            Self::Discovery => "discovery",
            Self::Compliance => "compliance",
        }
    }

    /// Interpreta o valor gravado no histórico, sem inferir modos desconhecidos.
    pub fn from_stored(value: &str) -> Option<Self> {
        match value {
            "checkup" => Some(Self::Checkup),
            "discovery" => Some(Self::Discovery),
            "compliance" => Some(Self::Compliance),
            _ => None,
        }
    }
}

/// Estado do contrato na raiz informada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum ContractStatus {
    /// Não há `auditor.toml` na raiz.
    Missing,
    /// Há um contrato válido, com a versão de schema lida.
    Present {
        /// Versão de schema do contrato aprovado.
        schema_version: u32,
    },
}

/// Limitação adicionada quando `--diff` é pedido sem contrato.
pub const DISCOVERY_DIFF_NOTE: &str =
    "--diff não filtrou achados: descoberta não produz achados de conformidade";

/// Rótulo estável do modo em texto, Markdown e saída do terminal.
pub fn execution_mode_label(mode: ExecutionMode, contract: &ContractStatus) -> String {
    match (mode, contract) {
        (ExecutionMode::Checkup, _) => "Modo: check-up rápido (sem usar contrato)".to_owned(),
        (ExecutionMode::Discovery, ContractStatus::Missing) => {
            "Modo: descoberta (sem contrato)".to_owned()
        }
        (ExecutionMode::Compliance, ContractStatus::Present { schema_version }) => {
            format!("Modo: conformidade (contrato v{schema_version})")
        }
        (ExecutionMode::Discovery, ContractStatus::Present { .. }) => {
            "Modo: descoberta (contrato presente)".to_owned()
        }
        (ExecutionMode::Compliance, ContractStatus::Missing) => {
            "Modo: conformidade (sem contrato)".to_owned()
        }
    }
}

/// Resultado da descoberta sem contrato.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiscoveryReport {
    /// Versão do formato do relatório, distinta da versão do contrato.
    pub report_schema_version: u32,
    /// Modo explícito da execução, sempre `discovery`.
    pub mode: ExecutionMode,
    /// Estado do contrato, sempre `missing` neste modo.
    pub contract: ContractStatus,
    /// Inventário produzido com os defaults seguros de descoberta.
    pub inventory: Inventory,
    /// Relações observadas, sem classificação arquitetural.
    pub analysis: Analysis,
    /// Material de descoberta: candidatos, relações classificadas e limites.
    pub candidates: DiscoveryCandidates,
    /// Motivos pelos quais entradas ficaram de fora da varredura.
    pub skip_summary: SkipReasonSummary,
    /// Achados de conformidade, sempre vazios em descoberta.
    pub findings: Vec<Finding>,
}

impl DiscoveryReport {
    /// Registra que um filtro de achados não pôde ser aplicado em descoberta.
    pub fn with_diff_note(mut self) -> Self {
        self.candidates
            .limitations
            .push(DISCOVERY_DIFF_NOTE.to_owned());
        self.candidates.limitations.sort();
        self.candidates.limitations.dedup();
        self
    }
}

/// Resultado do inventário com modo explícito.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ScanRun {
    /// Modo escolhido pela presença do contrato.
    pub mode: ExecutionMode,
    /// Estado do contrato na raiz informada.
    pub contract: ContractStatus,
    /// Inventário produzido no modo selecionado.
    pub inventory: Inventory,
}

/// Resultado da análise com modo explícito.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AnalyzeRun {
    /// Modo escolhido pela presença do contrato.
    pub mode: ExecutionMode,
    /// Estado do contrato na raiz informada.
    pub contract: ContractStatus,
    /// Grafo produzido no modo selecionado.
    pub analysis: Analysis,
    /// Candidatos e relações classificadas, presentes somente na descoberta.
    pub candidates: Option<DiscoveryCandidates>,
}

/// Resultado da conformidade com contrato válido.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ComplianceRun {
    /// Modo explícito da execução, sempre `compliance`.
    pub mode: ExecutionMode,
    /// Estado do contrato, sempre `present` neste modo.
    pub contract: ContractStatus,
    /// Relatório de conformidade inalterado.
    pub report: AuditReport,
}

/// Execução discriminada: descoberta ou conformidade.
///
/// Os dois ramos carregam inventário/cobertura completos. `ProjectRun` é um
/// valor de orquestração de curta duração, consumido antes da renderização;
/// caixas separadas adicionariam indireção sem benefício para CLI/desktop.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
// Cada ramo já serializa `mode`; uma tag externa repetiria a chave no JSON.
#[serde(untagged)]
pub enum ProjectRun {
    /// Nenhum contrato válido foi encontrado.
    Discovery(DiscoveryReport),
    /// Um contrato válido foi carregado e aplicado.
    Compliance(ComplianceRun),
}

impl ProjectRun {
    /// Modo explícito desta execução.
    pub fn mode(&self) -> ExecutionMode {
        match self {
            Self::Discovery(_) => ExecutionMode::Discovery,
            Self::Compliance(_) => ExecutionMode::Compliance,
        }
    }

    /// Estado do contrato observado na raiz.
    pub fn contract(&self) -> &ContractStatus {
        match self {
            Self::Discovery(report) => &report.contract,
            Self::Compliance(run) => &run.contract,
        }
    }
}

impl fmt::Display for AuditError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Contract(source) => write!(formatter, "contrato: {source}"),
            Self::Discovery(source) => write!(formatter, "descoberta: {source}"),
            Self::Analysis(source) => write!(formatter, "análise: {source}"),
        }
    }
}

impl Error for AuditError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Contract(source) => Some(source),
            Self::Discovery(source) => Some(source),
            Self::Analysis(source) => Some(source),
        }
    }
}

/// Executa o pipeline de conformidade na raiz informada e devolve o relatório.
pub fn audit_project(root: &Path) -> Result<AuditReport, AuditError> {
    let contract = contract::load_contract(&root.join("auditor.toml"))?;
    audit_with_contract(root, &contract)
}

/// Executa o pipeline de conformidade com um contrato já validado.
fn audit_with_contract(root: &Path, contract: &Contract) -> Result<AuditReport, AuditError> {
    let inventory = discovery::discover(root, contract)?;
    let analysis = analysis::analyze(root, contract, &inventory)?;
    let evaluation = rules::evaluate_detailed(contract, &inventory, &analysis);
    let mut report =
        AuditReport::from_pipeline(contract, &inventory, &analysis, evaluation.findings)
            .with_exceptions(evaluation.exceptions_applied);
    for limitation in evaluation.limitations {
        if !report.limitations.contains(&limitation) {
            report.limitations.push(limitation);
        }
    }
    report.limitations.sort();
    Ok(report)
}

/// Carrega o contrato e seu estado, sem confundir ausência com erro de TOML.
fn load_contract_status(root: &Path) -> Result<(Option<Contract>, ContractStatus), AuditError> {
    let contract_path = root.join("auditor.toml");
    match contract_path.try_exists() {
        Ok(true) => {
            let contract = contract::load_contract(&contract_path)?;
            let status = ContractStatus::Present {
                schema_version: contract.schema_version,
            };
            Ok((Some(contract), status))
        }
        Ok(false) => Ok((None, ContractStatus::Missing)),
        Err(source) => Err(AuditError::Contract(ContractError::Io {
            path: contract_path,
            source,
        })),
    }
}

/// Modo decorrente do estado do contrato.
fn mode_for(contract: &ContractStatus) -> ExecutionMode {
    match contract {
        ContractStatus::Missing => ExecutionMode::Discovery,
        ContractStatus::Present { .. } => ExecutionMode::Compliance,
    }
}

/// Inventaria e analisa a raiz sem contrato, com limites padrão de documentação.
pub fn discover_project(root: &Path) -> Result<DiscoveryReport, AuditError> {
    discover_project_with_options(root, &DocumentationOptions::default())
}

/// Inventaria e analisa a raiz sem contrato com opções explícitas de documentação.
pub fn discover_project_with_options(
    root: &Path,
    documentation_options: &DocumentationOptions,
) -> Result<DiscoveryReport, AuditError> {
    let inventory = discovery::discover_without_contract(root)?;
    let analysis = analysis::analyze_observations(root, &inventory)?;
    let candidates =
        candidates::build_candidates_with_options(&inventory, &analysis, documentation_options);
    let skip_summary = SkipReasonSummary::from_entries(&inventory.skipped);
    Ok(DiscoveryReport {
        report_schema_version: REPORT_SCHEMA_VERSION,
        mode: ExecutionMode::Discovery,
        contract: ContractStatus::Missing,
        inventory,
        analysis,
        candidates,
        skip_summary,
        findings: Vec::new(),
    })
}

/// Executa descoberta explícita, preservando o estado real do contrato.
///
/// O inventário continua sendo o seguro, sem `auditor.toml`: assim o modo
/// `discovery` não herda regras nem escopo de uma conformidade já aprovada.
pub fn discover_run(root: &Path) -> Result<DiscoveryReport, AuditError> {
    discover_run_with_options(root, &DocumentationOptions::default())
}

/// Executa descoberta explícita com opções de documentação já selecionadas.
pub fn discover_run_with_options(
    root: &Path,
    documentation_options: &DocumentationOptions,
) -> Result<DiscoveryReport, AuditError> {
    let (_, contract_status) = load_contract_status(root)?;
    let mut report = discover_project_with_options(root, documentation_options)?;
    report.contract = contract_status;
    Ok(report)
}

/// Executa o check-up rápido, sem ler regras de um contrato eventualmente presente.
///
/// O relatório é aditivo: usa `AuditReport` com `mode: checkup`, seção
/// `checkup` própria e as mesmas explicações dos achados de conformidade.
pub fn checkup_project(root: &Path) -> Result<AuditReport, AuditError> {
    let inventory = discovery::discover_without_contract(root)?;
    let analysis = analysis::analyze_observations(root, &inventory)?;
    let candidates = candidates::build_candidates(&inventory, &analysis);
    let (mut findings, mut section) = checkup::evaluate_project(
        root,
        &inventory,
        &candidates.observed_dependencies,
        &analysis.coverage,
        &candidates.component_topology,
    );
    section.observations = checkup_observations(&candidates);
    explain_findings(&mut findings);

    let checkup_limitations = section.limitations.clone();
    let mut report =
        AuditReport::from_checkup_pipeline(root, &inventory, &analysis, findings, section);
    for limitation in candidates
        .limitations
        .iter()
        .chain(checkup_limitations.iter())
    {
        if !report.limitations.contains(limitation) {
            report.limitations.push(limitation.clone());
        }
    }
    report.limitations.sort();
    Ok(report)
}

/// Resume observações factuais da descoberta para o check-up, sem achado nem regra.
fn checkup_observations(candidates: &DiscoveryCandidates) -> Vec<String> {
    let mut observations = Vec::new();
    observations.extend(component_observations(candidates));
    let mut roles: BTreeSet<String> = BTreeSet::new();
    for component in &candidates.component_topology.components {
        for role in &component.roles {
            roles.insert(role.as_str().to_owned());
        }
    }
    if !roles.is_empty() {
        observations.push(format!(
            "Papéis prováveis observados: {}. Confirmação humana necessária.",
            roles.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    let matched = candidates
        .integrations
        .iter()
        .filter(|obs| obs.state.as_str() == "matched")
        .count();
    let review = candidates
        .integrations
        .iter()
        .filter(|obs| {
            matches!(
                obs.state.as_str(),
                "ambiguous" | "needs_review" | "unresolved"
            )
        })
        .count();
    if matched > 0 || review > 0 {
        observations.push(format!(
            "Relações HTTP observadas: {matched} com correspondência local, {review} exigem revisão ou não foram confirmadas."
        ));
    }
    observations.extend(technology_observations(candidates));
    observations.extend(responsibility_observations(candidates));
    observations.extend(boundary_observations(candidates));
    observations.extend(declared_boundary_observations(candidates));
    observations
}

/// Nomeia os componentes identificados e informa quantos pacotes foram declarados.
///
/// O resumo evita repetir a árvore completa da descoberta, mas conserva nome,
/// caminho e ecossistema para que o resultado seja verificável. Componentes sem
/// manifesto aparecem apenas por nome e caminho.
fn component_observations(candidates: &DiscoveryCandidates) -> Vec<String> {
    const LIMIT: usize = 6;

    let components = &candidates.component_topology.components;
    if components.is_empty() {
        return Vec::new();
    }
    let total = components.len();
    let mut items: Vec<String> = components
        .iter()
        .take(LIMIT)
        .map(describe_component)
        .collect();
    if total > LIMIT {
        items.push(format!("… e mais {}", total - LIMIT));
    }
    let packages = candidates.component_topology.declared_packages.len();
    let package_note = match packages {
        0 => String::new(),
        1 => " 1 pacote declarado em manifesto.".to_owned(),
        packages => format!(" {packages} pacotes declarados em manifestos."),
    };
    vec![format!(
        "Componentes identificados: {total} — {}.{package_note} Com base em manifestos e estrutura observada.",
        items.join(", ")
    )]
}

/// Descreve um componente de forma curta e determinística.
fn describe_component(component: &ComponentObservation) -> String {
    let name = if component.name.is_empty() {
        &component.id
    } else {
        &component.name
    };
    let ecosystems: BTreeSet<&str> = component.ecosystems.iter().map(String::as_str).collect();
    let mut description = name.to_owned();
    if !component.paths.is_empty() {
        let paths: Vec<&str> = component
            .paths
            .iter()
            .map(|path| if path == "." { "raiz" } else { path.as_str() })
            .collect();
        description.push_str(&format!(" em {}", paths.join(", ")));
    }
    if !ecosystems.is_empty() {
        description.push_str(&format!(
            " ({})",
            ecosystems.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    description
}

/// Resume tecnologias reconhecidas, sem afirmar uso em execução.
///
/// Os nomes vêm de sinais já produzidos pela descoberta, com origem em
/// manifestos, configurações e código inventariado. A mensagem é apenas um
/// resumo factual; detalhes e evidências permanecem em `component_topology`.
fn technology_observations(candidates: &DiscoveryCandidates) -> Vec<String> {
    const LIMIT: usize = 8;

    let mut signals: BTreeMap<String, &'static str> = BTreeMap::new();
    for component in &candidates.component_topology.components {
        for signal in &component.ecosystem_signals {
            signals
                .entry(signal.name.clone())
                .or_insert_with(|| signal.kind.label());
        }
    }
    if signals.is_empty() {
        return Vec::new();
    }
    let total = signals.len();
    let mut items: Vec<String> = signals
        .iter()
        .take(LIMIT)
        .map(|(name, kind)| format!("{name} ({kind})"))
        .collect();
    if total > LIMIT {
        items.push(format!("… e mais {}", total - LIMIT));
    }
    vec![format!(
        "Tecnologias reconhecidas: {}. Sinais vêm de manifestos, configurações e código já inventariado; não provam uso em execução.",
        items.join(", ")
    )]
}

/// Resume responsabilidades sugeridas por diretório com a confiança observada.
///
/// A sugestão nunca é promovida a fato arquitetural: o caminho e o nível de
/// confiança acompanham cada item para que a revisão humana seja possível.
fn responsibility_observations(candidates: &DiscoveryCandidates) -> Vec<String> {
    const LIMIT: usize = 6;

    let mut suggestions: BTreeSet<(String, String, String)> = BTreeSet::new();
    for component in &candidates.component_topology.components {
        for directory in &component.directory_responsibilities {
            for candidate in &directory.candidates {
                suggestions.insert((
                    directory.path.clone(),
                    candidate.clone(),
                    directory.confidence.as_str().to_owned(),
                ));
            }
        }
    }
    if suggestions.is_empty() {
        return Vec::new();
    }
    let total = suggestions.len();
    let mut items: Vec<String> = suggestions
        .iter()
        .take(LIMIT)
        .map(|(path, candidate, confidence)| format!("{candidate} em {path} ({confidence})"))
        .collect();
    if total > LIMIT {
        items.push(format!("… e mais {}", total - LIMIT));
    }
    vec![format!(
        "Responsabilidades sugeridas por diretório: {}. São indícios por nome e conteúdo; não comprovam camadas nem arquitetura.",
        items.join(", ")
    )]
}

/// Localiza o componente cujo caminho contém `path`, preferindo o mais específico.
fn component_for_path<'a>(
    components: &'a [ComponentObservation],
    path: &str,
) -> Option<&'a ComponentObservation> {
    components
        .iter()
        .filter(|component| {
            component
                .paths
                .iter()
                .any(|root| root == "." || path == root || path.starts_with(&format!("{root}/")))
        })
        .max_by_key(|component| {
            component
                .paths
                .iter()
                .map(|root| if root == "." { 0 } else { root.len() })
                .max()
                .unwrap_or(0)
        })
}

/// Papel provável de interface, sem converter sugestão em decisão.
fn is_frontend(role: ComponentRole) -> bool {
    matches!(role, ComponentRole::Frontend)
}

/// Papel provável de servidor ou API, sem converter sugestão em decisão.
fn is_backend(role: ComponentRole) -> bool {
    matches!(role, ComponentRole::Backend | ComponentRole::Api)
}

/// Observa imports internos que cruzam componentes com papéis prováveis distintos.
///
/// É um sinal factual para revisão humana, não achado nem violação: sem contrato
/// aprovado, não há fronteira declarada sendo contrariada. Apenas dependências
/// resolvidas e papéis não ambíguos geram observação; evidência é limitada.
fn boundary_observations(candidates: &DiscoveryCandidates) -> Vec<String> {
    let components = &candidates.component_topology.components;
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    let mut examples: Vec<String> = Vec::new();
    for dep in &candidates.observed_dependencies {
        if dep.resolution != crate::discovery::candidates::ObservedResolution::Resolved {
            continue;
        }
        let Some(target) = dep.resolved_path.as_deref() else {
            continue;
        };
        let (Some(source_component), Some(target_component)) = (
            component_for_path(components, &dep.source),
            component_for_path(components, target),
        ) else {
            continue;
        };
        if source_component.id == target_component.id {
            continue;
        }
        let source_front = source_component.roles.iter().copied().any(is_frontend);
        let source_back = source_component.roles.iter().copied().any(is_backend);
        let target_front = target_component.roles.iter().copied().any(is_frontend);
        let target_back = target_component.roles.iter().copied().any(is_backend);
        let crosses = (source_front && !source_back && target_back && !target_front)
            || (source_back && !source_front && target_front && !target_back);
        if !crosses {
            continue;
        }
        let key = (dep.source.clone(), target.to_owned());
        if !seen.insert(key) {
            continue;
        }
        let direction = if source_front {
            "frontend → backend/api"
        } else {
            "backend/api → frontend"
        };
        examples.push(format!(
            "{} importa {} ({direction}; evidência: {})",
            dep.source,
            target,
            dep.evidence.as_deref().unwrap_or(dep.target.as_str())
        ));
        if examples.len() == 3 {
            break;
        }
    }
    if examples.is_empty() {
        return Vec::new();
    }
    let mut observations = vec![format!(
        "Pontos para revisão: {} importação(ões) interna(s) cruzam componentes com papéis prováveis diferentes. Isso não é violação; confirme se a fronteira é pretendida.",
        seen.len()
    )];
    for example in examples {
        observations.push(format!("Exemplo: {example}"));
    }
    if seen.len() > 3 {
        observations.push(format!("… e mais {} ocorrência(s).", seen.len() - 3));
    }
    observations
}

/// Sinal conservador de acoplamento declarado entre componentes com papéis diferentes.
///
/// Considera apenas relações `workspace:` ou `replace` locais já resolvidas pelo
/// leitor de manifests e ligadas a pacotes declarados. A declaração é tratada
/// como acoplamento observado, nunca como violação, achado ou regra.
fn declared_boundary_observations(candidates: &DiscoveryCandidates) -> Vec<String> {
    fn target_component<'a>(
        components: &'a [ComponentObservation],
        name: &str,
    ) -> Option<&'a ComponentObservation> {
        let mut matches = components.iter().filter(|component| {
            component
                .packages
                .iter()
                .any(|package| package.name == name)
        });
        let first = matches.next()?;
        if matches.next().is_some() {
            return None;
        }
        Some(first)
    }

    let components = &candidates.component_topology.components;
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    let mut examples: Vec<String> = Vec::new();
    for observation in &candidates.manifests {
        let Some((directory, _)) = observation.path.rsplit_once('/') else {
            continue;
        };
        let Some(source) = component_for_path(components, directory) else {
            continue;
        };
        let source_front = source.roles.iter().copied().any(is_frontend);
        let source_back = source.roles.iter().copied().any(is_backend);
        if source_front == source_back {
            continue;
        }
        for dependency in &observation.dependencies {
            if dependency.destination != DependencyDestination::LocalWorkspace {
                continue;
            }
            let Some(target) = target_component(components, &dependency.name) else {
                continue;
            };
            if source.id == target.id {
                continue;
            }
            let target_front = target.roles.iter().copied().any(is_frontend);
            let target_back = target.roles.iter().copied().any(is_backend);
            let crosses = (source_front && target_back && !target_front)
                || (source_back && target_front && !target_back);
            if !crosses {
                continue;
            }
            let key = (source.id.clone(), target.id.clone());
            if !seen.insert(key) {
                continue;
            }
            let direction = if source_front {
                "frontend → backend/api"
            } else {
                "backend/api → frontend"
            };
            examples.push(format!(
                "{} declara {} ({direction}; evidência: {})",
                source.name, dependency.name, dependency.evidence
            ));
            if examples.len() == 3 {
                break;
            }
        }
        if examples.len() == 3 {
            break;
        }
    }
    if examples.is_empty() {
        return Vec::new();
    }
    let mut observations = vec![format!(
        "Pontos para revisão: {} dependência(s) declarada(s) em manifesto ligam componentes com papéis prováveis diferentes. Isso é acoplamento observado, não violação; confirme se a fronteira é pretendida.",
        seen.len()
    )];
    for example in examples {
        observations.push(format!("Exemplo: {example}"));
    }
    if seen.len() > 3 {
        observations.push(format!("… e mais {} ocorrência(s).", seen.len() - 3));
    }
    observations
}

/// Escolhe o modo pela presença do contrato, sem fallback silencioso.
pub fn project_run(root: &Path) -> Result<ProjectRun, AuditError> {
    let (contract, contract_status) = load_contract_status(root)?;
    match contract {
        Some(contract) => Ok(ProjectRun::Compliance(ComplianceRun {
            mode: ExecutionMode::Compliance,
            contract: contract_status,
            report: audit_with_contract(root, &contract)?,
        })),
        None => Ok(ProjectRun::Discovery(discover_project(root)?)),
    }
}

/// Executa o inventário no modo selecionado pela presença do contrato.
pub fn scan_run(root: &Path) -> Result<ScanRun, AuditError> {
    let (contract, contract_status) = load_contract_status(root)?;
    let inventory = match contract {
        Some(contract) => discovery::discover(root, &contract)?,
        None => discovery::discover_without_contract(root)?,
    };
    Ok(ScanRun {
        mode: mode_for(&contract_status),
        contract: contract_status,
        inventory,
    })
}

/// Executa a análise no modo selecionado pela presença do contrato.
pub fn analyze_run(root: &Path) -> Result<AnalyzeRun, AuditError> {
    let (contract, contract_status) = load_contract_status(root)?;
    let inventory = match &contract {
        Some(contract) => discovery::discover(root, contract)?,
        None => discovery::discover_without_contract(root)?,
    };
    let analysis = match &contract {
        Some(contract) => analysis::analyze(root, contract, &inventory)?,
        None => analysis::analyze_observations(root, &inventory)?,
    };
    let candidates = match contract {
        Some(_) => None,
        None => Some(candidates::build_candidates(&inventory, &analysis)),
    };
    Ok(AnalyzeRun {
        mode: mode_for(&contract_status),
        contract: contract_status,
        analysis,
        candidates,
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::discovery::{SkipReason, SkippedEntry};
    use crate::findings::Severity;
    use crate::report::ReportFormat;
    use crate::resolution::ExternalPackageState;
    use crate::rules::{
        RULE_DEPENDENCY_CYCLE, RULE_DEPENDENCY_NOT_ALLOWED, RULE_DEPENDENCY_UNRESOLVED,
        RULE_FILE_AMBIGUOUS_MODULE, RULE_FILE_UNMAPPED, RULE_LAYER_NOT_ALLOWED,
        RULE_MODULE_WITHOUT_FILES,
    };

    /// Raiz de uma fixture de projeto, relativa ao crate.
    fn project_fixture(name: &str) -> std::path::PathBuf {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/projects")
            .join(name)
    }

    /// Raiz da fixture de dependências, relativa ao crate.
    fn project_root() -> std::path::PathBuf {
        project_fixture("dependencies")
    }

    #[test]
    fn fixture_report_is_complete_and_deterministic() {
        let root = project_root();
        let first = audit_project(&root).expect("audit must succeed");
        let second = audit_project(&root).expect("audit must succeed");

        assert_eq!(first, second);
        assert_eq!(first.project, "projeto-dependencias");
        assert_eq!(first.schema_version, 1);
        assert!(first.has_findings());
        assert_eq!(first.summary.findings, first.findings.len());
        assert_eq!(first.summary.errors, 2);
        assert_eq!(first.summary.warnings, 1);
        assert_eq!(first.summary.needs_review, 2);
        assert_eq!(first.limitations.len(), 1);
    }

    #[test]
    fn fixture_report_traces_rule_ids() {
        let report = audit_project(&project_root()).expect("audit must succeed");
        let rule_ids: Vec<&str> = report
            .findings
            .iter()
            .map(|finding| finding.rule_id.as_str())
            .collect();

        assert!(rule_ids.contains(&RULE_DEPENDENCY_NOT_ALLOWED));
        assert!(rule_ids.contains(&RULE_DEPENDENCY_CYCLE));
    }

    #[test]
    fn v2_fixture_report_traces_layer_finding() {
        let root = project_fixture("layer_boundaries");
        let report = audit_project(&root).expect("v2 audit must succeed");
        let has_id = |id: &str| report.findings.iter().any(|finding| finding.id == id);

        assert_eq!(report.schema_version, 2);
        assert_eq!(report.summary.errors, 2);
        assert_eq!(report.summary.needs_review, 1);
        assert!(has_id(
            "dep.layer_not_allowed:application:infrastructure:src/application/rules.rs"
        ));
        assert!(has_id("dep.not_allowed:web:infrastructure:src/web/lib.rs"));
        assert!(has_id("dep.unresolved:externo:src/web/lib.rs"));

        let layer = report
            .findings
            .iter()
            .find(|finding| finding.rule_id == RULE_LAYER_NOT_ALLOWED)
            .expect("layer finding must exist");
        assert_eq!(layer.severity, crate::findings::Severity::Error);
        assert_eq!(layer.line_start, Some(2));
        assert_eq!(layer.expected, "domain");
    }

    #[test]
    fn v2_fixture_outputs_are_deterministic_and_consistent() {
        let root = project_fixture("layer_boundaries");
        let first = audit_project(&root).expect("v2 audit must succeed");
        let second = audit_project(&root).expect("v2 audit must succeed");
        let id = "dep.layer_not_allowed:application:infrastructure:src/application/rules.rs";

        assert_eq!(first, second);
        for format in [
            ReportFormat::Text,
            ReportFormat::Json,
            ReportFormat::Markdown,
        ] {
            let rendered = first.render(format).expect("render must succeed");
            assert!(
                rendered.contains(id),
                "{format:?} must contain the layer id"
            );
            assert!(
                rendered.contains("application -> infrastructure"),
                "{format:?} must contain the layer title"
            );
        }
    }

    /// Audita uma raiz com um contrato equivalente lido de outro caminho.
    fn audit_with_contract(root: &Path, contract_path: &Path) -> AuditReport {
        let loaded = contract::load_contract(contract_path).expect("contract must load");
        let inventory = discovery::discover(root, &loaded).expect("discovery must succeed");
        let analysis = analysis::analyze(root, &loaded, &inventory).expect("analysis must succeed");
        let findings = rules::evaluate(&loaded, &inventory, &analysis);
        AuditReport::from_pipeline(&loaded, &inventory, &analysis, findings)
    }

    /// Raiz do repositório, relativa ao crate do núcleo.
    fn repository_root() -> std::path::PathBuf {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// Contrato v2 equivalente não altera o resultado da autoauditoria.
    #[test]
    fn v2_equivalent_self_audit_preserves_findings() {
        let root = repository_root();
        let current = audit_project(&root).expect("self audit must succeed");
        let equivalent = audit_with_contract(
            &root,
            &root.join("docs/validation/etapa-3/self-audit-v2.toml"),
        );

        assert_eq!(equivalent.schema_version, 2);
        assert_eq!(current.project, equivalent.project);
        assert_eq!(current.summary, equivalent.summary);
        assert_eq!(current.findings, equivalent.findings);
        assert_eq!(current.limitations, equivalent.limitations);
        assert_eq!(current.coverage, equivalent.coverage);
    }

    /// Contrato v2 equivalente não altera o resultado do alvo sintético.
    #[test]
    fn v2_equivalent_synthetic_target_preserves_findings() {
        let root = repository_root().join("validation/targets/fake-order-service");
        let current = audit_project(&root).expect("synthetic audit must succeed");
        let equivalent = audit_with_contract(
            &root,
            &repository_root().join("docs/validation/etapa-3/fake-order-service-v2.toml"),
        );

        assert_eq!(equivalent.schema_version, 2);
        assert_eq!(current.project, equivalent.project);
        assert_eq!(current.summary, equivalent.summary);
        assert_eq!(current.findings, equivalent.findings);
        assert_eq!(current.limitations, equivalent.limitations);
        assert_eq!(current.coverage, equivalent.coverage);
    }

    /// Projeto sem violações, sem revisões pendentes e sem limitações.
    #[test]
    fn clean_fixture_has_no_findings_or_limitations() {
        let root = project_fixture("clean");
        let report = audit_project(&root).expect("audit must succeed");

        assert_eq!(report, audit_project(&root).expect("audit must succeed"));
        assert_eq!(report.project, "projeto-correto");
        assert_eq!(report.schema_version, 1);
        assert_eq!(report.summary.modules, 3);
        assert_eq!(report.summary.packages, 3);
        assert_eq!(report.summary.edges, 3);
        assert_eq!(report.summary.findings, 0);
        assert!(!report.has_findings());
        assert!(report.limitations.is_empty());
        assert_eq!(report.coverage.code_files_included, 3);
        assert_eq!(report.coverage.code_files_analyzed, 3);
        assert_eq!(report.coverage.code_files_not_analyzed, 0);
        assert!(!report.coverage.partial);
        assert!(report.coverage.unsupported_code_extensions.is_empty());
    }

    /// Estrutura parcialmente desconhecida gera revisões, nunca conclusões inventadas.
    #[test]
    fn partial_fixture_reports_unknown_structure_without_inventing_conclusions() {
        let root = project_fixture("partial");
        let report = audit_project(&root).expect("audit must succeed");

        assert_eq!(report, audit_project(&root).expect("audit must succeed"));
        assert_eq!(report.project, "projeto-parcial");
        assert_eq!(report.summary.findings, 5);
        assert_eq!(report.summary.errors, 0);
        assert_eq!(report.summary.warnings, 1);
        assert_eq!(report.summary.needs_review, 4);

        let rule_ids: Vec<&str> = report
            .findings
            .iter()
            .map(|finding| finding.rule_id.as_str())
            .collect();
        assert!(rule_ids.contains(&RULE_DEPENDENCY_UNRESOLVED));
        assert!(rule_ids.contains(&RULE_FILE_AMBIGUOUS_MODULE));
        assert!(rule_ids.contains(&RULE_FILE_UNMAPPED));
        assert!(rule_ids.contains(&RULE_MODULE_WITHOUT_FILES));
        assert!(rule_ids.contains(&"module.unreferenced"));

        let has_id = |id: &str| report.findings.iter().any(|finding| finding.id == id);
        assert!(has_id("dep.unresolved:external_sdk:src/application/lib.rs"));
        assert!(has_id("file.ambiguous_module:src/domain/overlap.rs"));
        assert!(has_id("file.unmapped:src/stray.rs"));
        assert!(has_id("module.no_files:infrastructure"));

        let unresolved = report
            .findings
            .iter()
            .find(|finding| finding.rule_id == RULE_DEPENDENCY_UNRESOLVED)
            .expect("unresolved dependency must be reported");
        assert_eq!(unresolved.severity, Severity::NeedsReview);
        assert_eq!(
            unresolved.evidence.as_deref(),
            Some("use external_sdk::Client;")
        );

        assert_eq!(report.limitations.len(), 1);
        assert!(report.limitations[0].contains("src/domain/broken.rs"));
        assert_eq!(report.coverage.code_files_included, 5);
        assert_eq!(report.coverage.code_files_analyzed, 4);
        assert_eq!(report.coverage.code_files_not_analyzed, 1);
        assert!(report.coverage.partial);
        assert!(report.coverage.unsupported_code_extensions.is_empty());
    }

    /// A fixture de descoberta tem três motivos de exclusão e muitos exemplos repetidos.
    #[test]
    fn skip_reasons_are_visible_in_every_report_format() {
        let report = audit_project(&project_fixture("simple")).expect("audit must succeed");
        assert_eq!(report.summary.files_skipped, 14);

        let text = report
            .render(ReportFormat::Text)
            .expect("text rendering cannot fail");
        assert!(text.contains("Motivos dos não incluídos: 14"));
        assert!(text.contains("padrão ignorado: 10"));
        assert!(text.contains("excluído: 1"));
        assert!(text.contains("fora do include: 3"));
        assert!(text.contains("+7 outros"));
        assert!(!text.contains("node_modules"));

        let json = report
            .render(ReportFormat::Json)
            .expect("JSON rendering must succeed");
        let value: serde_json::Value = serde_json::from_str(&json).expect("JSON must be valid");
        assert_eq!(value["skip_summary"]["total"], 14);
        assert_eq!(
            value["skip_summary"]["reasons"][0]["reason"],
            "default_ignored"
        );
        assert_eq!(value["skip_summary"]["reasons"][0]["count"], 10);
        assert_eq!(
            value["skip_summary"]["reasons"][0]["examples"]
                .as_array()
                .map(Vec::len),
            Some(3)
        );
        assert_eq!(value["skip_summary"]["reasons"][0]["additional"], 7);

        let markdown = report
            .render(ReportFormat::Markdown)
            .expect("Markdown rendering cannot fail");
        assert!(markdown.contains("- Motivos dos não incluídos: 14"));
        assert!(markdown.contains("padrão ignorado"));
        assert!(markdown.contains("excluído"));
        assert!(markdown.contains("fora do include"));
    }

    /// Todos os motivos, inclusive os que reduzem cobertura, chegam às três saídas.
    ///
    /// O inventário é montado em memória porque symlinks, permissões e FIFOs não
    /// são reproduzíveis de forma igual no Windows. O relatório, porém, é o
    /// mesmo construído pelo pipeline real.
    #[test]
    fn all_skip_reasons_reach_text_json_and_markdown() {
        let root = project_fixture("clean");
        let contract =
            contract::load_contract(&root.join("auditor.toml")).expect("contrato válido");
        let mut inventory = discovery::discover(&root, &contract).expect("descoberta deve passar");
        let analysis =
            analysis::analyze(&root, &contract, &inventory).expect("análise deve passar");

        inventory.skipped = vec![
            SkippedEntry {
                path: ".next".to_owned(),
                reason: SkipReason::DefaultIgnored,
            },
            SkippedEntry {
                path: ".turbo".to_owned(),
                reason: SkipReason::DefaultIgnored,
            },
            SkippedEntry {
                path: ".venv".to_owned(),
                reason: SkipReason::DefaultIgnored,
            },
            SkippedEntry {
                path: "build/artefato.txt".to_owned(),
                reason: SkipReason::DefaultIgnored,
            },
            SkippedEntry {
                path: "vendor".to_owned(),
                reason: SkipReason::Excluded,
            },
            SkippedEntry {
                path: "notes.txt".to_owned(),
                reason: SkipReason::NotIncluded,
            },
            SkippedEntry {
                path: "atalho.rs".to_owned(),
                reason: SkipReason::Symlink,
            },
            SkippedEntry {
                path: "bloqueado.rs".to_owned(),
                reason: SkipReason::Inaccessible,
            },
            SkippedEntry {
                path: "fifo".to_owned(),
                reason: SkipReason::Unsupported,
            },
        ];

        let report = AuditReport::from_pipeline(&contract, &inventory, &analysis, Vec::new());
        assert_eq!(report.summary.files_skipped, 9);
        assert_eq!(report.skip_summary.reasons.len(), 6);

        let text = report
            .render(ReportFormat::Text)
            .expect("renderização em texto deve passar");
        assert!(
            text.contains("Motivos dos não incluídos: 9 (6 intencionais, 3 reduzem cobertura)")
        );
        assert!(text.contains(
            "padrão ignorado: 4 (intencional); exemplos: .next, .turbo, .venv; +1 outros"
        ));
        assert!(text.contains("link simbólico: 1 (reduz cobertura)"));
        assert!(text.contains("inacessível: 1 (reduz cobertura)"));
        assert!(text.contains("tipo não tratado: 1 (reduz cobertura)"));
        assert!(!text.contains("build/artefato.txt"));

        let json = report
            .render(ReportFormat::Json)
            .expect("renderização em JSON deve passar");
        let value: serde_json::Value = serde_json::from_str(&json).expect("JSON deve ser válido");
        assert_eq!(value["skip_summary"]["total"], 9);
        assert_eq!(value["skip_summary"]["intentional"], 6);
        assert_eq!(value["skip_summary"]["coverage_gaps"], 3);

        let expected = [
            ("default_ignored", 4, false),
            ("excluded", 1, false),
            ("not_included", 1, false),
            ("symlink", 1, true),
            ("inaccessible", 1, true),
            ("unsupported", 1, true),
        ];
        for (index, (reason, count, reduces_coverage)) in expected.iter().enumerate() {
            let entry = &value["skip_summary"]["reasons"][index];
            assert_eq!(entry["reason"], *reason);
            assert_eq!(entry["count"], *count);
            assert_eq!(entry["reduces_coverage"], *reduces_coverage);
            assert!(
                entry["examples"]
                    .as_array()
                    .is_some_and(|items| items.len() <= 3)
            );
        }
        assert_eq!(value["skip_summary"]["reasons"][0]["additional"], 1);

        let markdown = report
            .render(ReportFormat::Markdown)
            .expect("renderização em Markdown deve passar");
        assert!(
            markdown
                .contains("- Motivos dos não incluídos: 9 (6 intencionais, 3 reduzem cobertura)")
        );
        for label in [
            "padrão ignorado",
            "excluído",
            "fora do include",
            "link simbólico",
            "inacessível",
            "tipo não tratado",
        ] {
            assert!(text.contains(label), "texto deve conter {label}");
            assert!(markdown.contains(label), "Markdown deve conter {label}");
        }
        assert!(!markdown.contains("build/artefato.txt"));
    }

    /// Projeto TypeScript/JavaScript com arestas permitidas, proibidas e ambíguas.
    #[test]
    fn typescript_fixture_reports_resolved_edges_without_inventing_aliases() {
        let root = project_fixture("typescript");
        let report = audit_project(&root).expect("audit must succeed");

        assert_eq!(report, audit_project(&root).expect("audit must succeed"));
        assert_eq!(report.project, "projeto-typescript");
        assert_eq!(report.summary.modules, 3);
        assert_eq!(report.summary.edges, 8);
        assert_eq!(report.summary.findings, 4);
        assert_eq!(report.summary.errors, 2);
        assert_eq!(report.summary.warnings, 0);
        assert_eq!(report.summary.needs_review, 2);
        assert_eq!(report.limitations.len(), 1);
        assert!(report.limitations[0].contains("pacotes npm"));

        let forbidden: Vec<_> = report
            .findings
            .iter()
            .filter(|finding| finding.rule_id == RULE_DEPENDENCY_NOT_ALLOWED)
            .collect();
        assert_eq!(forbidden.len(), 2);
        assert!(forbidden.iter().any(|finding| {
            finding.path == "src/application/use-case.ts" && finding.line_start == Some(2)
        }));
        assert!(forbidden.iter().any(|finding| {
            finding.path == "src/application/legacy.js" && finding.line_start == Some(1)
        }));
        assert!(forbidden.iter().all(|finding| {
            finding
                .evidence
                .as_deref()
                .is_some_and(|evidence| evidence.contains("infrastructure"))
        }));

        let unresolved = report
            .findings
            .iter()
            .find(|finding| {
                finding.rule_id == RULE_DEPENDENCY_UNRESOLVED
                    && finding.path == "src/application/ambiguous.ts"
            })
            .expect("bare specifier must be a review");
        assert_eq!(unresolved.severity, Severity::NeedsReview);
        assert_eq!(unresolved.line_start, Some(2));
        assert_eq!(unresolved.evidence.as_deref(), Some("import \"domain\";"));
    }

    /// Comentários e strings não podem virar dependências inventadas.
    #[test]
    fn typescript_comments_and_strings_do_not_create_findings() {
        let root = project_fixture("typescript");
        let report = audit_project(&root).expect("audit must succeed");

        assert!(
            report
                .findings
                .iter()
                .all(|finding| finding.path != "src/application/comments.ts")
        );
    }

    /// Alias local e pacotes externos ficam em canais separados na conformidade.
    #[test]
    fn typescript_resolution_keeps_external_packages_out_of_module_edges() {
        let root = project_fixture("resolution_typescript");
        let run = analyze_run(&root).expect("analyze must succeed");
        let report = audit_project(&root).expect("audit must succeed");

        assert!(run.analysis.edges.iter().any(|edge| {
            edge.from == "application"
                && edge.to == "domain"
                && edge.kind == crate::analysis::DependencyKind::Allowed
                && edge
                    .evidence
                    .as_deref()
                    .is_some_and(|evidence| evidence.contains("@domain/entity"))
        }));
        assert!(run.analysis.edges.iter().all(|edge| {
            !edge.to.starts_with("node:")
                && edge.to != "react"
                && edge.to != "desconhecido/nested"
                && edge.to != "@demo/api"
        }));

        let state = |specifier: &str| {
            report
                .external_packages
                .iter()
                .find(|relation| relation.specifier == specifier)
                .map(|relation| relation.state)
                .unwrap_or_else(|| panic!("pacote observado ausente: {specifier}"))
        };
        assert_eq!(state("node:fs"), ExternalPackageState::Builtin);
        assert_eq!(state("react"), ExternalPackageState::Declared);
        assert_eq!(
            state("desconhecido/nested"),
            ExternalPackageState::Unconfirmed
        );
        assert_eq!(state("@demo/api"), ExternalPackageState::WorkspaceLocal);
        assert!(
            report
                .findings
                .iter()
                .all(|finding| finding.rule_id != RULE_DEPENDENCY_NOT_ALLOWED)
        );
        assert!(
            report
                .external_packages
                .iter()
                .all(|relation| !relation.origin.is_empty() && !relation.evidence.is_empty())
        );
    }

    /// Equivalência Python é usada só quando o mapeamento é determinístico.
    #[test]
    fn python_resolution_distinguishes_declared_unconfirmed_and_builtin() {
        let root = project_fixture("resolution_python");
        let report = audit_project(&root).expect("audit must succeed");

        assert_eq!(report.summary.findings, 0);
        let relation = |specifier: &str| {
            report
                .external_packages
                .iter()
                .find(|item| item.specifier == specifier)
                .unwrap_or_else(|| panic!("pacote observado ausente: {specifier}"))
        };
        assert_eq!(relation("httpx").state, ExternalPackageState::Declared);
        assert_eq!(
            relation("PIL.Image").state,
            ExternalPackageState::Unconfirmed
        );
        assert_eq!(relation("sys").state, ExternalPackageState::Builtin);
        assert!(
            relation("httpx")
                .origin
                .contains("distribuição `httpx` declarada")
        );
        assert!(
            relation("PIL.Image")
                .origin
                .contains("sem mapeamento determinístico")
        );
        assert!(
            report
                .limitations
                .iter()
                .any(|item| item.contains("sem equivalência determinística"))
        );
    }

    /// Projeto Python com imports permitidos, proibidos, relativos e ruído.
    #[test]
    fn python_fixture_reports_resolved_edges_without_inventing_aliases() {
        let root = project_fixture("python");
        let report = audit_project(&root).expect("audit must succeed");

        assert_eq!(report, audit_project(&root).expect("audit must succeed"));
        assert_eq!(report.project, "projeto-python");
        assert_eq!(report.summary.modules, 3);
        assert_eq!(report.summary.edges, 4);
        assert_eq!(report.summary.findings, 3);
        assert_eq!(report.summary.errors, 2);
        assert_eq!(report.summary.warnings, 0);
        assert_eq!(report.summary.needs_review, 1);
        assert_eq!(report.limitations.len(), 1);
        assert!(
            report
                .limitations
                .iter()
                .any(|item| item.contains("pacotes Python são lidos"))
        );

        let forbidden: Vec<_> = report
            .findings
            .iter()
            .filter(|finding| finding.rule_id == RULE_DEPENDENCY_NOT_ALLOWED)
            .collect();
        assert_eq!(forbidden.len(), 2);
        assert!(
            forbidden
                .iter()
                .any(|finding| finding.path == "src/application/use_case.py")
        );
        assert!(
            forbidden
                .iter()
                .any(|finding| finding.path == "src/application/legacy.py")
        );

        assert!(
            report
                .findings
                .iter()
                .all(|finding| finding.path != "src/application/noise.py")
        );
        assert!(
            report
                .findings
                .iter()
                .any(|finding| finding.path == "src/unmapped.py")
        );
    }

    /// Ambiguidade não pode virar conclusão definitiva nem depender da ordem do contrato.
    #[test]
    fn ambiguous_mapping_report_is_independent_from_contract_order() {
        let first = audit_project(&project_fixture("ambiguous_mapping_a"))
            .expect("first contract order must audit");
        let second = audit_project(&project_fixture("ambiguous_mapping_b"))
            .expect("second contract order must audit");

        assert_eq!(first, second);
        assert_eq!(first.summary.errors, 0);
        assert!(
            !first
                .findings
                .iter()
                .any(|finding| finding.rule_id == RULE_DEPENDENCY_NOT_ALLOWED)
        );

        let ambiguous = first
            .findings
            .iter()
            .find(|finding| {
                finding.rule_id == RULE_FILE_AMBIGUOUS_MODULE
                    && finding.path == "src/domain/overlap.rs"
            })
            .expect("ambiguous source must require review");
        assert_eq!(ambiguous.severity, Severity::NeedsReview);
        assert_eq!(
            ambiguous.evidence.as_deref(),
            Some("o arquivo corresponde a mais de um módulo do contrato: domain, overlap")
        );

        let unresolved = first
            .findings
            .iter()
            .find(|finding| {
                finding.rule_id == RULE_DEPENDENCY_UNRESOLVED
                    && finding.path == "src/application/service.py"
            })
            .expect("ambiguous Python target must require review");
        assert_eq!(unresolved.severity, Severity::NeedsReview);
        assert_eq!(
            unresolved.evidence.as_deref(),
            Some("from domain.entity import Entity")
        );

        assert!(!first.findings.iter().any(|finding| {
            finding.path == "src/domain/overlap.rs"
                && finding.rule_id == RULE_DEPENDENCY_NOT_ALLOWED
        }));
        assert!(!first.findings.iter().any(|finding| {
            finding.path == "src/application/service.py"
                && finding.rule_id == RULE_DEPENDENCY_NOT_ALLOWED
        }));
    }

    /// Concentração de dependências é revisão, não violação comprovada.
    #[test]
    fn concentration_fixture_flags_hub_as_needs_review() {
        let root = project_fixture("concentration");
        let report = audit_project(&root).expect("audit must succeed");

        assert_eq!(report, audit_project(&root).expect("audit must succeed"));
        assert_eq!(report.project, "projeto-concentracao");
        assert_eq!(report.summary.modules, 4);
        assert_eq!(report.summary.edges, 3);
        assert_eq!(report.summary.findings, 1);
        assert_eq!(report.summary.errors, 0);
        assert_eq!(report.summary.warnings, 0);
        assert_eq!(report.summary.needs_review, 1);
        assert!(report.limitations.is_empty());

        let finding = report
            .findings
            .first()
            .expect("concentration finding must exist");
        assert_eq!(finding.id, "module.concentration:application");
        assert_eq!(finding.rule_id, "module.concentration");
        assert_eq!(finding.severity, Severity::NeedsReview);
        assert_eq!(finding.path, "crates/application/**");
        assert_eq!(
            finding.evidence.as_deref(),
            Some("destinos (3): domain, infrastructure, presentation")
        );
        assert!(finding.confidence.is_none());
    }

    /// Linha idêntica em dois arquivos gera revisão, não erro.
    #[test]
    fn duplication_fixture_flags_repeated_line_without_inventing_semantics() {
        let root = project_fixture("duplication");
        let report = audit_project(&root).expect("audit must succeed");

        assert_eq!(report, audit_project(&root).expect("audit must succeed"));
        assert_eq!(report.project, "projeto-duplicacao");
        assert_eq!(report.summary.edges, 1);
        assert_eq!(report.summary.findings, 1);
        assert_eq!(report.summary.errors, 0);
        assert_eq!(report.summary.warnings, 0);
        assert_eq!(report.summary.needs_review, 1);
        assert!(report.limitations.is_empty());

        let finding = report
            .findings
            .first()
            .expect("duplication finding must exist");
        assert_eq!(finding.rule_id, "code.duplicated");
        assert_eq!(finding.severity, Severity::NeedsReview);
        assert_eq!(finding.path, "crates/application/src/lib.rs");
        assert!(
            finding
                .evidence
                .as_deref()
                .is_some_and(|evidence| evidence.contains("crates/domain/src/lib.rs")
                    && evidence.contains("calcular_total_com_desconto_e_imposto"))
        );
        assert!(finding.confidence.is_none());
    }

    /// Módulo com arquivos, mas fora do grafo, vira revisão explícita.
    #[test]
    fn unreferenced_fixture_flags_isolated_module_without_removing_it() {
        let root = project_fixture("unreferenced");
        let report = audit_project(&root).expect("audit must succeed");

        assert_eq!(report, audit_project(&root).expect("audit must succeed"));
        assert_eq!(report.project, "projeto-sem-referencias");
        assert_eq!(report.summary.modules, 3);
        assert_eq!(report.summary.edges, 1);
        assert_eq!(report.summary.findings, 1);
        assert_eq!(report.summary.errors, 0);
        assert_eq!(report.summary.warnings, 0);
        assert_eq!(report.summary.needs_review, 1);
        assert!(report.limitations.is_empty());

        let finding = report
            .findings
            .first()
            .expect("unreferenced finding must exist");
        assert_eq!(finding.id, "module.unreferenced:orphan");
        assert_eq!(finding.rule_id, "module.unreferenced");
        assert_eq!(finding.severity, Severity::NeedsReview);
        assert_eq!(finding.path, "crates/orphan/**");
        assert_eq!(
            finding.evidence.as_deref(),
            Some("0 arestas resolvidas incidentes")
        );
        assert!(finding.confidence.is_none());
    }

    /// Código incluído sem analisador torna explícita a cobertura parcial.
    #[test]
    fn partial_coverage_fixture_exposes_unanalyzed_code_without_inventing_findings() {
        let root = project_fixture("partial_coverage");
        let report = audit_project(&root).expect("audit must succeed");

        assert_eq!(report, audit_project(&root).expect("audit must succeed"));
        assert_eq!(report.project, "projeto-cobertura-parcial");
        assert_eq!(report.summary.files_included, 5);
        assert_eq!(report.summary.edges, 1);
        assert_eq!(report.summary.findings, 0);
        assert!(!report.has_findings());

        let coverage = &report.coverage;
        assert_eq!(coverage.code_files_included, 4);
        assert_eq!(coverage.code_files_analyzed, 2);
        assert_eq!(coverage.code_files_not_analyzed, 2);
        assert!(coverage.partial);
        assert_eq!(coverage.unsupported_code_extensions.len(), 2);
        assert_eq!(coverage.unsupported_code_extensions[0].extension, "go");
        assert_eq!(coverage.unsupported_code_extensions[0].files, 1);
        assert_eq!(coverage.unsupported_code_extensions[1].extension, "rb");
        assert_eq!(coverage.unsupported_code_extensions[1].files, 1);

        assert_eq!(report.limitations.len(), 1);
        let limitation = &report.limitations[0];
        assert!(limitation.contains("cobertura parcial"));
        assert!(limitation.contains("sem analisador"));
        assert!(limitation.contains(".go (1)"));
        assert!(limitation.contains(".rb (1)"));
    }

    #[test]
    fn missing_root_is_an_audit_error() {
        let missing = project_root().join("nao-existe");
        let error = audit_project(&missing).expect_err("missing root must fail");

        assert!(matches!(
            error,
            AuditError::Contract(ContractError::Io { .. })
        ));
        assert!(error.to_string().contains("contrato"));
        assert!(Error::source(&error).is_some());
    }

    /// Crates declaradas no Cargo não viram achado; relativos entre fronteiras viram.
    #[test]
    fn rust_dependencies_fixture_classifies_external_and_relative_imports() {
        let root = project_fixture("rust_dependencies");
        let report = audit_project(&root).expect("audit must succeed");

        assert_eq!(report, audit_project(&root).expect("audit must succeed"));
        assert_eq!(report.project, "projeto-dependencias-rust");
        assert_eq!(report.summary.errors, 1);

        for external in [
            "serde",
            "json_alias",
            "alias_api",
            "dev_helper",
            "build_tool",
            "unix_only",
        ] {
            assert!(
                report
                    .findings
                    .iter()
                    .all(|finding| !finding.id.contains(external)),
                "{external} must not produce a finding"
            );
        }

        let forbidden = report
            .findings
            .iter()
            .find(|finding| {
                finding.rule_id == RULE_DEPENDENCY_NOT_ALLOWED
                    && finding.path == "src/domain/mod.rs"
            })
            .expect("super crossing into application must be reported");
        assert_eq!(forbidden.severity, Severity::Error);
        assert_eq!(forbidden.line_start, Some(3));
        assert_eq!(
            forbidden.evidence.as_deref(),
            Some("use super::application::Service;")
        );

        let relative_review = report
            .findings
            .iter()
            .find(|finding| {
                finding.rule_id == RULE_DEPENDENCY_UNRESOLVED
                    && finding.path == "src/application/mod.rs"
                    && finding.line_start == Some(4)
            })
            .expect("unresolvable relative path must be reported");
        assert_eq!(relative_review.severity, Severity::NeedsReview);
        assert!(relative_review.message.contains("missing_module"));

        let unknown_symbol = report
            .findings
            .iter()
            .find(|finding| {
                finding.rule_id == RULE_DEPENDENCY_UNRESOLVED
                    && finding.path == "src/domain/mod.rs"
                    && finding.line_start == Some(4)
            })
            .expect("undeclared symbol must remain a review");
        assert_eq!(unknown_symbol.severity, Severity::NeedsReview);
    }

    /// Glob suportado produz relatório determinístico com os membros reais.
    #[test]
    fn workspace_glob_fixture_report_is_deterministic() {
        let root = project_fixture("workspace_glob");
        let report = audit_project(&root).expect("audit must succeed");

        assert_eq!(report, audit_project(&root).expect("audit must succeed"));
        assert_eq!(report.project, "projeto-workspace-glob");
        assert_eq!(report.summary.packages, 3);
        assert_eq!(report.summary.errors, 0);
        assert!(report.limitations.is_empty());
    }

    /// Glob não suportado vira limitação acionável, não erro de leitura.
    #[test]
    fn unsupported_workspace_glob_is_reported_as_limitation() {
        let root = project_fixture("workspace_glob_unsupported");
        let report = audit_project(&root).expect("audit must succeed");

        assert_eq!(report, audit_project(&root).expect("audit must succeed"));
        assert_eq!(report.summary.packages, 0);
        assert!(report.limitations.iter().any(|limitation| {
            limitation.contains("crates/**") && limitation.contains("não é suportado")
        }));
        assert!(report.limitations.iter().any(|limitation| {
            limitation.contains("empty/*") && limitation.contains("Cargo.toml")
        }));
    }

    /// Scanner em documento contínuo: multilinha funciona, ruído não vira aresta.
    #[test]
    fn typescript_scanner_fixture_avoids_false_edges_and_reports_dynamic_limits() {
        let root = project_fixture("typescript_scanner");
        let report = audit_project(&root).expect("audit must succeed");

        assert_eq!(report, audit_project(&root).expect("audit must succeed"));
        assert_eq!(report.project, "projeto-scanner-typescript");
        assert_eq!(report.summary.modules, 2);
        assert_eq!(report.summary.edges, 1);
        assert_eq!(report.summary.findings, 0);
        assert_eq!(report.limitations.len(), 3);
        assert!(
            report
                .limitations
                .iter()
                .any(|limitation| limitation.contains("pacotes npm"))
        );
        assert!(report.limitations.iter().any(|limitation| {
            limitation.contains("dynamic_expression.ts") && limitation.contains("não é resolvida")
        }));
        assert!(report.limitations.iter().any(|limitation| {
            limitation.contains("template_specifier.ts") && limitation.contains("template literal")
        }));
        assert!(
            report
                .findings
                .iter()
                .all(|finding| finding.path != "src/application/meta.ts"
                    && finding.path != "src/application/regex.ts"
                    && finding.path != "src/application/template.ts")
        );
    }

    #[test]
    fn discover_run_keeps_discovery_mode_with_contract_present() {
        let report = discover_run(&project_root()).expect("discover run must succeed");

        assert_eq!(report.mode, ExecutionMode::Discovery);
        assert_eq!(
            report.contract,
            ContractStatus::Present { schema_version: 1 }
        );
        assert!(report.findings.is_empty());
    }

    #[test]
    fn project_run_uses_discovery_without_contract() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/projects/discovery_no_contract");
        let run = project_run(&root).expect("discovery run must succeed");

        assert_eq!(run.mode(), ExecutionMode::Discovery);
        match run {
            ProjectRun::Discovery(report) => {
                assert_eq!(report.contract, ContractStatus::Missing);
                assert_eq!(report.analysis.coverage.code_files_analyzed, 5);
                assert!(
                    report
                        .analysis
                        .edges
                        .iter()
                        .all(|edge| { edge.kind == crate::analysis::DependencyKind::Observed })
                );
            }
            ProjectRun::Compliance(_) => panic!("missing contract must not produce compliance"),
        }
    }

    #[test]
    fn project_run_preserves_compliance_with_valid_contract() {
        let root = project_fixture("clean");
        let run = project_run(&root).expect("compliance run must succeed");

        assert_eq!(run.mode(), ExecutionMode::Compliance);
        match run {
            ProjectRun::Compliance(run) => {
                assert_eq!(run.report.project, "projeto-correto");
                assert!(matches!(
                    run.contract,
                    ContractStatus::Present { schema_version: 1 }
                ));
            }
            ProjectRun::Discovery(_) => panic!("valid contract must not produce discovery"),
        }
    }

    #[test]
    fn project_run_preserves_v2_compliance_with_layer_findings() {
        let root = project_fixture("layer_boundaries");
        let run = project_run(&root).expect("v2 compliance run must succeed");

        assert_eq!(run.mode(), ExecutionMode::Compliance);
        let ProjectRun::Compliance(run) = run else {
            panic!("valid v2 contract must not produce discovery");
        };
        assert_eq!(run.report.schema_version, 2);
        assert!(matches!(
            run.contract,
            ContractStatus::Present { schema_version: 2 }
        ));
        assert!(
            run.report
                .findings
                .iter()
                .any(|finding| finding.rule_id == RULE_LAYER_NOT_ALLOWED)
        );
    }

    #[test]
    fn project_run_rejects_invalid_contract_instead_of_discovering() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/projects/discovery_invalid_contract");
        let error = project_run(&root).expect_err("invalid contract must fail explicitly");

        assert!(matches!(
            error,
            AuditError::Contract(ContractError::UnsupportedSchemaVersion { found: 99 })
        ));
    }

    #[test]
    fn project_run_serializes_mode_and_contract_status() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/projects/discovery_no_contract");
        let discovery = project_run(&root).expect("discovery run must succeed");
        let value = serde_json::to_value(&discovery).expect("discovery must serialize");
        assert_eq!(value["mode"], "discovery");
        assert_eq!(value["contract"]["status"], "missing");
        let raw = serde_json::to_string(&discovery).expect("discovery must serialize to text");
        assert_eq!(
            raw.matches("\"mode\"").count(),
            1,
            "o JSON não deve repetir a chave de modo"
        );

        let compliance =
            project_run(&project_fixture("clean")).expect("compliance run must succeed");
        let value = serde_json::to_value(&compliance).expect("compliance must serialize");
        assert_eq!(value["mode"], "compliance");
        assert_eq!(value["contract"]["status"], "present");
        assert_eq!(value["contract"]["schema_version"], 1);
    }

    #[test]
    fn discovery_report_exposes_candidates_and_analyzer_limits() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/projects/discovery_candidates");
        let run = project_run(&root).expect("discovery run must succeed");
        let ProjectRun::Discovery(report) = run else {
            panic!("project without contract must not produce compliance");
        };
        let value = serde_json::to_value(&report).expect("report must serialize");

        assert_eq!(
            value["candidates"]["candidate_modules"][0]["name"],
            "application"
        );
        assert_eq!(
            value["candidates"]["candidate_modules"][0]["category"],
            "direct"
        );
        assert_eq!(
            value["candidates"]["candidate_modules"][0]["needs_confirmation"],
            true
        );
        assert_eq!(
            value["candidates"]["observed_dependencies"][1]["resolution"],
            "external"
        );
        assert_eq!(value["candidates"]["languages"][0]["analyzer"], "rust");
        assert_eq!(
            value["candidates"]["languages"][1]["analyzer"],
            "typescript_javascript"
        );
        assert!(
            report
                .candidates
                .limitations
                .iter()
                .any(|limitation| limitation.contains("scan.include"))
        );
    }

    /// A fixture positiva produz uma revisão rastreável, sem contrato aprovado.
    #[test]
    fn checkup_positive_fixture_reports_one_review_finding() {
        let root = project_fixture("checkup_cycle");
        let report = checkup_project(&root).expect("check-up must succeed");

        assert_eq!(
            report,
            checkup_project(&root).expect("check-up must succeed")
        );
        assert_eq!(report.mode, ExecutionMode::Checkup);
        assert_eq!(report.contract, ContractStatus::Missing);
        assert_eq!(
            report.report_schema_version,
            crate::report::CHECKUP_REPORT_SCHEMA_VERSION
        );
        assert_eq!(report.summary.needs_review, 1);
        assert_eq!(report.summary.errors, 0);
        assert_eq!(report.summary.warnings, 0);
        assert_eq!(report.findings.len(), 1);
        let finding = &report.findings[0];
        assert_eq!(finding.rule_id, crate::checkup::RULE_CHECKUP_CYCLE);
        assert_eq!(finding.severity, Severity::NeedsReview);
        assert_eq!(finding.id, "checkup.cycle:src/a.ts->src/b.ts");
        assert!(
            finding
                .evidence
                .as_deref()
                .unwrap_or("")
                .contains("src/a.ts:1 -> src/b.ts")
        );
        assert!(finding.explanation.is_some());

        let section = report
            .checkup
            .as_ref()
            .expect("check-up section must exist");
        assert_eq!(
            section.checks[0].status,
            crate::report::CheckupStatus::NeedsReview
        );
        assert_eq!(section.checks[0].finding_count, 1);
    }

    /// A fixture negativa distingue "não encontrou" de "não conseguiu verificar".
    #[test]
    fn checkup_negative_fixture_reports_no_finding_without_inventing_a_conclusion() {
        let root = project_fixture("checkup_no_cycle");
        let report = checkup_project(&root).expect("check-up must succeed");

        assert!(report.findings.is_empty());
        assert_eq!(report.summary.needs_review, 0);
        let section = report
            .checkup
            .as_ref()
            .expect("check-up section must exist");
        assert_eq!(
            section.checks[0].status,
            crate::report::CheckupStatus::NoFindings
        );
        assert_eq!(section.checks[0].finding_count, 0);
        assert!(!section.limitations.is_empty());
    }

    /// Importação interna resolvida cruzando fronteira frontend->backend/api
    /// gera observação conservadora de revisão, nunca achado.
    #[test]
    fn checkup_cross_boundary_import_is_reported_as_observation_not_finding() {
        let root = project_fixture("checkup_boundary_cross");
        let report = checkup_project(&root).expect("check-up must succeed");

        assert_eq!(report.mode, ExecutionMode::Checkup);
        assert_eq!(report.contract, ContractStatus::Missing);
        assert!(report.findings.is_empty());
        let section = report
            .checkup
            .as_ref()
            .expect("check-up section must exist");
        assert!(section.observations.iter().any(|item| {
            item.contains("Pontos para revis") && item.contains("cruzam componentes")
        }));
        assert!(section.observations.iter().any(|item| {
            item.contains("frontend/src/app.ts") && item.contains("backend/src/service.ts")
        }));
    }

    /// Dependência local declarada em manifesto ligando frontend e backend/api
    /// também é observação conservadora de acoplamento, nunca achado.
    #[test]
    fn checkup_declared_cross_component_dependency_is_observation_not_finding() {
        let root = project_fixture("checkup_declared_boundary_cross");
        let report = checkup_project(&root).expect("check-up must succeed");

        assert_eq!(report.mode, ExecutionMode::Checkup);
        assert_eq!(report.contract, ContractStatus::Missing);
        assert!(report.findings.is_empty());
        let section = report
            .checkup
            .as_ref()
            .expect("check-up section must exist");
        assert!(section.observations.iter().any(|item| {
            item.contains("dependência(s) declarada(s)")
                && item.contains("papéis prováveis diferentes")
        }));
        assert!(section.observations.iter().any(|item| {
            item.contains("@demo/web")
                && item.contains("@demo/api")
                && item.contains("frontend → backend/api")
        }));
    }

    /// Fronteira direta com confiança alta vira revisão rastreável, sem violação.
    #[test]
    fn checkup_component_boundary_fixture_reports_one_direct_review() {
        let root = project_fixture("checkup_component_boundary");
        let report = checkup_project(&root).expect("check-up must succeed");

        assert_eq!(report.mode, ExecutionMode::Checkup);
        assert_eq!(report.findings.len(), 1);
        assert_eq!(
            report.findings[0].rule_id,
            crate::checkup::RULE_CHECKUP_COMPONENT_BOUNDARY
        );
        assert_eq!(report.findings[0].severity, Severity::NeedsReview);
        assert_eq!(report.findings[0].path, "frontend/src/app.ts");
        assert_eq!(report.findings[0].line_start, Some(1));
        assert!(
            report.findings[0]
                .evidence
                .as_deref()
                .unwrap_or("")
                .contains("backend/src/db.ts")
        );
        let section = report
            .checkup
            .as_ref()
            .expect("check-up section must exist");
        let boundary = section
            .checks
            .iter()
            .find(|check| check.id == crate::checkup::RULE_CHECKUP_COMPONENT_BOUNDARY)
            .expect("boundary check must exist");
        assert_eq!(boundary.status, crate::report::CheckupStatus::NeedsReview);
        assert_eq!(boundary.finding_count, 1);
    }

    /// Importação via componente compartilhado não vira fronteira direta.
    #[test]
    fn checkup_component_boundary_shared_fixture_is_not_reported() {
        let root = project_fixture("checkup_component_boundary_shared");
        let report = checkup_project(&root).expect("check-up must succeed");

        assert!(
            report.findings.is_empty(),
            "shared component must not trigger checkup.component_boundary"
        );
        let section = report
            .checkup
            .as_ref()
            .expect("check-up section must exist");
        let boundary = section
            .checks
            .iter()
            .find(|check| check.id == crate::checkup::RULE_CHECKUP_COMPONENT_BOUNDARY)
            .expect("boundary check must exist");
        assert_eq!(boundary.status, crate::report::CheckupStatus::NoFindings);
    }

    /// Papéis apenas inferidos por pasta não bastam para o sinal de fronteira.
    #[test]
    fn checkup_component_boundary_ambiguous_fixture_is_not_reported() {
        let root = project_fixture("checkup_component_boundary_ambiguous");
        let report = checkup_project(&root).expect("check-up must succeed");

        assert!(
            report.findings.is_empty(),
            "ambiguous or unknown roles must not trigger checkup.component_boundary"
        );
        let section = report
            .checkup
            .as_ref()
            .expect("check-up section must exist");
        let boundary = section
            .checks
            .iter()
            .find(|check| check.id == crate::checkup::RULE_CHECKUP_COMPONENT_BOUNDARY)
            .expect("boundary check must exist");
        assert_eq!(boundary.status, crate::report::CheckupStatus::NoFindings);
    }

    /// Componentes e tecnologias reconhecidos aparecem como resumo factual.
    #[test]
    fn checkup_reports_identified_components_and_technologies_as_observation() {
        let root = project_fixture("discovery_matrix_02_react_express_split");
        let report = checkup_project(&root).expect("check-up must succeed");

        assert!(report.findings.is_empty());
        let section = report
            .checkup
            .as_ref()
            .expect("check-up section must exist");
        assert!(section.observations.iter().any(|item| {
            item.contains("Componentes identificados: 2")
                && item.contains("matrix-split-api em backend (npm)")
                && item.contains("matrix-split-web em frontend (npm)")
                && item.contains("2 pacotes declarados em manifestos")
        }));
        assert!(section.observations.iter().any(|item| {
            item.contains("Tecnologias reconhecidas:")
                && item.contains("react (biblioteca)")
                && item.contains("express (framework)")
                && item.contains("não provam uso em execução")
        }));
    }

    /// Responsabilidades por diretório mantêm caminho e confiança na observação.
    #[test]
    fn checkup_reports_directory_responsibilities_with_confidence() {
        let root = project_fixture("discovery_matrix_07_conventional_dirs");
        let report = checkup_project(&root).expect("check-up must succeed");

        assert!(report.findings.is_empty());
        let section = report
            .checkup
            .as_ref()
            .expect("check-up section must exist");
        assert!(section.observations.iter().any(|item| {
            item.contains("Responsabilidades sugeridas por diretório:")
                && item.contains("domínio em src/domain (média)")
                && item.contains("modelos em src/models (média)")
                && item.contains("não comprovam camadas nem arquitetura")
        }));
    }

    /// Um contrato presente não vira regra no check-up.
    #[test]
    fn checkup_does_not_use_a_contract_present_in_the_root() {
        let root = project_fixture("clean");
        let report = checkup_project(&root).expect("check-up must succeed");

        assert_eq!(report.mode, ExecutionMode::Checkup);
        assert_eq!(report.contract, ContractStatus::Missing);
        assert_eq!(report.schema_version, 0);
    }

    /// Bloco repetido vira revisão com evidência e limitações no relatório.
    #[test]
    fn checkup_duplicated_block_fixture_reports_review_and_maintenance_limits() {
        let root = project_fixture("checkup_duplicated_block");
        let report = checkup_project(&root).expect("check-up must succeed");

        assert_eq!(report.mode, ExecutionMode::Checkup);
        assert_eq!(report.findings.len(), 1);
        assert_eq!(
            report.findings[0].rule_id,
            crate::checkup::RULE_CHECKUP_DUPLICATED_BLOCK
        );
        assert_eq!(report.findings[0].severity, Severity::NeedsReview);
        assert!(
            report.findings[0]
                .evidence
                .as_deref()
                .unwrap_or("")
                .contains("src/a.ts:2-5")
        );
        let section = report
            .checkup
            .as_ref()
            .expect("check-up section must exist");
        assert_eq!(section.checks.len(), 5);
        assert_eq!(section.checks[0].id, crate::checkup::RULE_CHECKUP_CYCLE);
        assert_eq!(
            section.checks[1].id,
            crate::checkup::RULE_CHECKUP_DUPLICATED_BLOCK
        );
        assert_eq!(
            section.checks[2].id,
            crate::checkup::RULE_CHECKUP_CONCENTRATION
        );
        assert_eq!(
            section.checks[3].id,
            crate::checkup::RULE_CHECKUP_UNRESOLVED_LOCAL_IMPORT
        );
        assert_eq!(
            section.checks[4].id,
            crate::checkup::RULE_CHECKUP_COMPONENT_BOUNDARY
        );
        assert!(
            section
                .limitations
                .iter()
                .any(|item| item.contains("testes"))
        );
        assert!(
            report
                .limitations
                .iter()
                .any(|item| item.contains("formatação"))
        );
    }

    /// Concentração vira revisão sem transformar o hub em violação.
    #[test]
    fn checkup_concentration_fixture_reports_one_hub_review() {
        let root = project_fixture("checkup_concentration");
        let report = checkup_project(&root).expect("check-up must succeed");

        assert_eq!(report.mode, ExecutionMode::Checkup);
        assert_eq!(report.findings.len(), 1);
        assert_eq!(
            report.findings[0].rule_id,
            crate::checkup::RULE_CHECKUP_CONCENTRATION
        );
        assert_eq!(report.findings[0].path, "src/hub.ts");
        assert_eq!(report.findings[0].severity, Severity::NeedsReview);
        assert_eq!(report.summary.errors, 0);
        assert_eq!(report.summary.warnings, 0);
        assert_eq!(report.summary.needs_review, 1);
        let section = report
            .checkup
            .as_ref()
            .expect("check-up section must exist");
        assert_eq!(section.checks[2].finding_count, 1);
        assert_eq!(
            section.checks[2].status,
            crate::report::CheckupStatus::NeedsReview
        );
    }

    /// Busca uma observação de padrão pelo identificador estável na fixture.
    fn pattern_in(
        fixture: &str,
        id: &'static str,
    ) -> crate::discovery::architecture_patterns::ArchitecturePatternObservation {
        let root = project_fixture(fixture);
        let report = discover_project(&root).expect("discovery must succeed");
        report
            .candidates
            .architecture_patterns
            .into_iter()
            .find(|pattern| pattern.id == id)
            .unwrap_or_else(|| panic!("pattern {id} must be present"))
    }

    #[test]
    fn architecture_pattern_positive_fixture_keeps_patterns_as_hypotheses() {
        let layered = pattern_in(
            "discovery_architecture_positive",
            "pattern.layered_monolith",
        );
        assert_eq!(
            layered.state,
            crate::discovery::architecture_patterns::ArchitecturePatternState::Observed
        );
        assert_eq!(
            layered.confidence,
            crate::discovery::components::ComponentConfidence::Media
        );
        assert!(
            layered
                .evidence
                .iter()
                .any(|item| item.detail.contains("aresta observada"))
        );

        let clean = pattern_in("discovery_architecture_positive", "pattern.clean_hexagonal");
        assert_eq!(
            clean.state,
            crate::discovery::architecture_patterns::ArchitecturePatternState::Observed
        );
        assert_eq!(
            clean.confidence,
            crate::discovery::components::ComponentConfidence::Media
        );
        assert!(
            clean
                .limitations
                .iter()
                .any(|item| item.contains("não aprovação de arquitetura"))
        );

        let modular = pattern_in(
            "discovery_architecture_positive",
            "pattern.modular_monolith",
        );
        assert_eq!(
            modular.state,
            crate::discovery::architecture_patterns::ArchitecturePatternState::NotEnoughEvidence
        );
    }

    #[test]
    fn architecture_pattern_negative_fixture_is_not_classified() {
        for id in [
            "pattern.layered_monolith",
            "pattern.clean_hexagonal",
            "pattern.modular_monolith",
        ] {
            let pattern = pattern_in("discovery_architecture_negative", id);
            assert_eq!(
                pattern.state,
                crate::discovery::architecture_patterns::ArchitecturePatternState::NotEnoughEvidence
            );
            assert_eq!(
                pattern.confidence,
                crate::discovery::components::ComponentConfidence::Undetermined
            );
            assert!(pattern.evidence.is_empty());
        }
    }

    #[test]
    fn architecture_pattern_ambiguous_fixture_stays_weak() {
        let clean = pattern_in(
            "discovery_architecture_ambiguous",
            "pattern.clean_hexagonal",
        );
        assert_eq!(
            clean.state,
            crate::discovery::architecture_patterns::ArchitecturePatternState::Possible
        );
        assert_eq!(
            clean.confidence,
            crate::discovery::components::ComponentConfidence::Baixa
        );
        assert!(clean.evidence.iter().any(|item| item.path == "src/domain"));
        assert!(
            !clean
                .evidence
                .iter()
                .any(|item| item.detail.contains("aresta observada"))
        );
    }

    #[test]
    fn documentation_fixture_is_selected_locally_with_visible_limits() {
        let root = project_fixture("discovery_documentation");
        let first = discover_run(&root).expect("discovery must succeed");
        let second = discover_run(&root).expect("discovery must be reproducible");
        assert_eq!(first, second);

        let documentation = &first.candidates.documentation;
        assert_eq!(documentation.summary.files_selected, 8);
        assert!(documentation.summary.chunks_selected >= 8);
        assert_eq!(documentation.summary.skipped, 3);
        assert!(
            documentation
                .files
                .iter()
                .any(|file| file.path == "ARCHITECTURE.md"
                    && file.category
                        == crate::discovery::documentation::DocumentationCategory::Architecture)
        );
        assert!(
            documentation
                .chunks
                .iter()
                .any(|chunk| chunk.text.contains("password = [valor oculto]"))
        );
        assert!(
            documentation
                .chunks
                .iter()
                .all(|chunk| !chunk.text.contains("abc123"))
        );
        assert!(
            documentation
                .skipped
                .iter()
                .any(|entry| entry.path == "docs/credentials.md"
                    && entry.reason
                        == crate::discovery::documentation::DocumentationSkipReason::SensitivePath)
        );
        assert!(
            documentation
                .skipped
                .iter()
                .any(|entry| entry.path == "docs/notas.txt"
                    && entry.reason
                        == crate::discovery::documentation::DocumentationSkipReason::NotAllowed)
        );
        assert!(
            documentation
                .limitations
                .iter()
                .any(|item| item.contains("nenhum conteúdo é enviado"))
        );

        let text = first
            .render(crate::report::ReportFormat::Text)
            .expect("text rendering must succeed");
        let markdown = first
            .render(crate::report::ReportFormat::Markdown)
            .expect("markdown rendering must succeed");
        assert!(text.contains("Documentação selecionada (somente leitura, sem envio):"));
        assert!(markdown.contains("## Documentação selecionada (somente leitura, sem envio)"));
    }
}
