//! Topologia genérica de componentes do projeto.
//!
//! Este módulo não aprova arquitetura e não emite achados. Ele descreve partes
//! do repositório a partir de manifests declarados e, quando não há manifesto,
//! de agrupamentos de diretório explicitamente marcados como hipótese. Sinais
//! de frameworks e papéis prováveis são acrescentados por `discovery::ecosystems`,
//! sempre como observação. Nomes como `apps`, `crates` ou `extensions` não têm
//! significado especial aqui.
//!
//! Detectores especializados (Tauri, VS Code) são apenas rótulos opcionais
//! obtidos por assinatura no conteúdo dos arquivos. Eles ajudam a preservar
//! relatórios anteriores, mas nunca sustentam o modelo geral.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::Serialize;

use super::Inventory;
use super::candidates::{LanguageCoverage, analyzer_for, manifest_directory};
use super::ecosystems::{self, EcosystemRecognition, EcosystemSignal, RoleEvidence};
use super::manifests::ManifestObservation;
use super::responsibilities::{self, DirectoryResponsibility};
use crate::analysis::Analysis;

/// Rótulo especializado do frontend Tauri, derivado de conteúdo.
pub const DESKTOP_FRONTEND_LABEL: &str = "desktop-frontend";
/// Rótulo especializado do backend Tauri, derivado de conteúdo.
pub const DESKTOP_BACKEND_LABEL: &str = "desktop-backend";
/// Rótulo especializado da extensão VS Code, derivado de conteúdo.
pub const VSCODE_EXTENSION_LABEL: &str = "vscode-extension";

/// Origem da hipótese que criou um componente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentOrigin {
    /// Manifestos declarados no projeto sustentam o componente.
    DeclaredPackage,
    /// Apenas agrupamento de diretório; não é uma aplicação confirmada.
    InferredDirectory,
}

impl ComponentOrigin {
    /// Nome estável usado em JSON.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DeclaredPackage => "declared_package",
            Self::InferredDirectory => "inferred_directory",
        }
    }
}

/// Papel funcional sugerido para um componente.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentRole {
    /// Interface web.
    Frontend,
    /// Servidor ou serviço.
    Backend,
    /// API observada.
    Api,
    /// Interface e servidor no mesmo pacote.
    FullStack,
    /// Biblioteca reutilizável.
    Library,
    /// Executável de linha de comando.
    Cli,
    /// Aplicação desktop.
    DesktopApp,
    /// Processo de trabalho assíncrono.
    Worker,
    /// Código compartilhado.
    Shared,
    /// Sem evidência suficiente para sugerir papel.
    Unknown,
}

impl ComponentRole {
    /// Nome estável usado em JSON.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Frontend => "frontend",
            Self::Backend => "backend",
            Self::Api => "api",
            Self::FullStack => "full_stack",
            Self::Library => "library",
            Self::Cli => "cli",
            Self::DesktopApp => "desktop_app",
            Self::Worker => "worker",
            Self::Shared => "shared",
            Self::Unknown => "unknown",
        }
    }

    /// Rótulo legível, sem implicar decisão arquitetural aprovada.
    pub fn label(self) -> &'static str {
        match self {
            Self::Frontend => "frontend",
            Self::Backend => "backend",
            Self::Api => "API",
            Self::FullStack => "full-stack",
            Self::Library => "biblioteca",
            Self::Cli => "CLI",
            Self::DesktopApp => "aplicação desktop",
            Self::Worker => "worker",
            Self::Shared => "compartilhado",
            Self::Unknown => "não determinado",
        }
    }
}

/// Nível qualitativo da sugestão de papel, sem precisão estatística.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum ComponentConfidence {
    /// Sinais insuficientes, conflitantes ou não extraídos.
    #[serde(rename = "não determinada")]
    #[default]
    Undetermined,
    /// Apenas nome convencional ou dependência isolada.
    #[serde(rename = "baixa")]
    Baixa,
    /// Declaração sem confirmação no código, ou sinais de código convergentes.
    #[serde(rename = "média")]
    Media,
    /// Declaração explícita e sinal independente convergiram.
    #[serde(rename = "alta")]
    Alta,
}

impl ComponentConfidence {
    /// Nome estável usado em JSON, texto e Markdown.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Alta => "alta",
            Self::Media => "média",
            Self::Baixa => "baixa",
            Self::Undetermined => "não determinada",
        }
    }
}

/// Pacote declarado em manifesto, distinto da unidade funcional inferida.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeclaredPackage {
    /// Nome lido no manifesto.
    pub name: String,
    /// Ecossistema que interpreta o manifesto.
    pub ecosystem: String,
    /// Manifesto de origem, relativo à raiz.
    pub manifest_path: String,
    /// Diretório associado ao pacote, relativo à raiz.
    pub source_path: String,
    /// Trechos curtos que permitem verificar a observação.
    pub evidence: Vec<String>,
}

/// Parte do projeto observada sem conclusão de arquitetura.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ComponentObservation {
    /// Identificador estável derivado de manifesto ou caminho.
    pub id: String,
    /// Nome legível, preferencialmente o nome declarado no manifesto.
    pub name: String,
    /// Origem da hipótese.
    pub origin: ComponentOrigin,
    /// Diretórios associados ao componente.
    pub paths: Vec<String>,
    /// Identificador do componente que contém este, quando houver.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<String>,
    /// Quantidade de arquivos inventariados no componente.
    pub files: usize,
    /// Extensões e analisadores disponíveis no componente.
    pub languages: Vec<LanguageCoverage>,
    /// Ecossistemas declarados no componente.
    pub ecosystems: Vec<String>,
    /// Sinais de frameworks, bibliotecas e configurações reconhecidos.
    #[serde(default)]
    pub ecosystem_signals: Vec<EcosystemSignal>,
    /// Pacotes declarados que originaram o componente.
    pub packages: Vec<DeclaredPackage>,
    /// Papéis sugeridos; `unknown` quando não há sinal suficiente.
    pub roles: Vec<ComponentRole>,
    /// Confiança qualitativa do papel sugerido, não da existência do componente.
    #[serde(default)]
    pub role_confidence: ComponentConfidence,
    /// Motivo determinístico da confiança atribuída ao papel.
    #[serde(default)]
    pub role_confidence_detail: String,
    /// Evidências por papel sugerido, com confiança individual.
    #[serde(default)]
    pub role_evidence: Vec<RoleEvidence>,
    /// Responsabilidades prováveis inferidas por diretórios internos.
    #[serde(default)]
    pub directory_responsibilities: Vec<DirectoryResponsibility>,
    /// Evidências curtas da observação.
    pub evidence: Vec<String>,
    /// Ressalvas locais do componente.
    pub limitations: Vec<String>,
    /// Rótulo legado de detector especializado, quando aplicável.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub specialized_label: Option<String>,
}

/// Resultado aditivo da reconstrução de topologia.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ComponentTopology {
    /// Componentes em ordem estável de identificador.
    pub components: Vec<ComponentObservation>,
    /// Pacotes declarados em ordem estável de nome e manifesto.
    pub declared_packages: Vec<DeclaredPackage>,
    /// Limitações gerais da reconstrução.
    pub limitations: Vec<String>,
}

/// Raiz interna usada para agrupar arquivos em componentes.
#[derive(Debug)]
struct ComponentRoot {
    key: String,
    origin: ComponentOrigin,
    packages: Vec<DeclaredPackage>,
    evidence: BTreeSet<String>,
    limitations: BTreeSet<String>,
}

impl ComponentRoot {
    fn new(key: String, origin: ComponentOrigin) -> Self {
        Self {
            key,
            origin,
            packages: Vec::new(),
            evidence: BTreeSet::new(),
            limitations: BTreeSet::new(),
        }
    }
}

/// Constrói a topologia a partir do inventário, da análise e dos manifests lidos.
pub fn build_topology(
    project_root: &Path,
    inventory: &Inventory,
    analysis: &Analysis,
    manifests: &[ManifestObservation],
) -> ComponentTopology {
    let mut roots: BTreeMap<String, ComponentRoot> = BTreeMap::new();

    if let Some(workspace) = analysis.workspace.as_ref() {
        for package in &workspace.packages {
            add_declared_root(
                &mut roots,
                "cargo".to_owned(),
                &package.name,
                &package.manifest_path,
            );
        }
    }

    for observation in manifests {
        let ecosystem = observation.ecosystem.as_str().to_owned();
        for package in &observation.local_packages {
            add_declared_root(
                &mut roots,
                ecosystem.clone(),
                &package.name,
                &package.manifest_path,
            );
        }
    }

    let file_paths: BTreeSet<&str> = inventory
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    let mut limitations = Vec::new();
    for file in &file_paths {
        if roots.keys().any(|root| path_under(root, file)) {
            continue;
        }
        let key = first_segment(file);
        let root = roots
            .entry(key.clone())
            .or_insert_with(|| ComponentRoot::new(key, ComponentOrigin::InferredDirectory));
        root.evidence.insert(format!("arquivo: {file}"));
    }

    let mut files_by_root: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for file in &file_paths {
        let Some(root) = best_root(&roots, file) else {
            limitations.push(format!(
                "arquivo {file} não pôde ser associado a nenhum componente"
            ));
            continue;
        };
        files_by_root.entry(root.to_owned()).or_default().push(file);
    }

    let root_ids: BTreeMap<String, String> = roots
        .iter()
        .map(|(key, root)| (key.clone(), component_id(key, root)))
        .collect();

    let components = roots
        .iter()
        .map(|(key, root)| {
            let files = files_by_root.get(key).cloned().unwrap_or_default();
            build_component(
                project_root,
                root,
                &files,
                &roots,
                &root_ids,
                manifests,
                &mut limitations,
            )
        })
        .collect();

    let mut declared_packages: Vec<DeclaredPackage> = roots
        .values()
        .flat_map(|root| root.packages.iter().cloned())
        .collect();
    declared_packages.sort_by(|left, right| {
        (&left.manifest_path, &left.name, &left.ecosystem).cmp(&(
            &right.manifest_path,
            &right.name,
            &right.ecosystem,
        ))
    });
    declared_packages.dedup();

    limitations.sort();
    limitations.dedup();

    ComponentTopology {
        components,
        declared_packages,
        limitations,
    }
}

/// Adiciona ou mescla uma raiz apoiada em manifesto declarado.
fn add_declared_root(
    roots: &mut BTreeMap<String, ComponentRoot>,
    ecosystem: String,
    name: &str,
    manifest_path: &str,
) {
    let directory = manifest_directory(manifest_path);
    let key = if directory.is_empty() {
        ".".to_owned()
    } else {
        directory
    };
    let root = roots
        .entry(key.clone())
        .or_insert_with(|| ComponentRoot::new(key, ComponentOrigin::DeclaredPackage));
    root.packages.push(DeclaredPackage {
        name: name.to_owned(),
        ecosystem,
        manifest_path: manifest_path.to_owned(),
        source_path: root.key.clone(),
        evidence: vec![format!("manifesto: {manifest_path}")],
    });
    root.evidence.insert(format!("manifesto: {manifest_path}"));
}

/// Constrói um componente a partir de uma raiz e dos arquivos associados.
fn build_component(
    project_root: &Path,
    root: &ComponentRoot,
    files: &[&str],
    roots: &BTreeMap<String, ComponentRoot>,
    root_ids: &BTreeMap<String, String>,
    manifests: &[ManifestObservation],
    limitations: &mut Vec<String>,
) -> ComponentObservation {
    let key = root.key.as_str();
    let mut packages = root.packages.clone();
    packages.sort_by(|left, right| {
        (&left.name, &left.manifest_path).cmp(&(&right.name, &right.manifest_path))
    });
    packages.dedup();

    let name = packages
        .first()
        .map(|package| package.name.clone())
        .unwrap_or_else(|| {
            if key == "." {
                "raiz".to_owned()
            } else {
                key.rsplit('/').next().unwrap_or(key).to_owned()
            }
        });

    let mut paths = vec![root.key.clone()];
    for package in &packages {
        paths.push(package.source_path.clone());
    }
    paths.sort();
    paths.dedup();

    let mut extensions: BTreeMap<String, usize> = BTreeMap::new();
    for file in files {
        let extension = file
            .rsplit_once('.')
            .map(|(_, extension)| extension.to_owned())
            .unwrap_or_else(|| "unknown".to_owned());
        *extensions.entry(extension).or_default() += 1;
    }
    let languages = extensions
        .into_iter()
        .map(|(extension, count)| LanguageCoverage {
            analyzer: analyzer_for(&extension).map(str::to_owned),
            extension,
            files: count,
        })
        .collect();

    let mut ecosystems: Vec<String> = packages
        .iter()
        .map(|package| package.ecosystem.clone())
        .collect();
    ecosystems.sort();
    ecosystems.dedup();

    let mut evidence: Vec<String> = root.evidence.iter().cloned().collect();
    evidence.extend(files.iter().take(3).map(|file| format!("arquivo: {file}")));
    evidence.sort();
    evidence.dedup();

    let mut local_limitations: Vec<String> = root.limitations.iter().cloned().collect();
    if root.origin == ComponentOrigin::InferredDirectory {
        local_limitations.push(format!(
            "{key} agrupa arquivos sem manifesto declarado; não é uma aplicação confirmada"
        ));
    }
    if packages.len() > 1 {
        local_limitations.push(format!(
            "{key} contém {} manifestos; pacotes e unidade funcional são registros distintos",
            packages.len()
        ));
    }

    let mut file_texts: BTreeMap<&str, String> = BTreeMap::new();
    for file in files {
        match fs::read_to_string(
            project_root.join(file.replace('/', std::path::MAIN_SEPARATOR_STR)),
        ) {
            Ok(text) => {
                file_texts.insert(file, text);
            }
            Err(error) => local_limitations.push(format!(
                "{file} não pôde ser lida para reconhecimento: {error}"
            )),
        }
    }

    let recognition: EcosystemRecognition =
        ecosystems::recognize(project_root, key, &packages, manifests, files, &file_texts);
    local_limitations.extend(recognition.limitations.iter().cloned());

    let responsibility = responsibilities::recognize(files, &file_texts);
    local_limitations.extend(responsibility.limitations.iter().cloned());
    local_limitations.sort();
    local_limitations.dedup();
    limitations.extend(local_limitations.iter().cloned());

    let parent = roots
        .keys()
        .filter(|candidate| {
            *candidate != key && path_under(candidate, key) && !path_under(key, candidate)
        })
        .max_by_key(|candidate| root_depth(candidate))
        .and_then(|candidate| root_ids.get(candidate).cloned());

    let specialized_label = dominant_specialized_label(&file_texts);
    let roles: Vec<ComponentRole> = if recognition.roles.is_empty() {
        vec![ComponentRole::Unknown]
    } else {
        recognition.roles.iter().map(|item| item.role).collect()
    };

    ComponentObservation {
        id: component_id(key, root),
        name,
        origin: root.origin,
        paths,
        parent,
        files: files.len(),
        languages,
        ecosystems,
        ecosystem_signals: recognition.signals,
        packages,
        roles,
        role_confidence: recognition.confidence,
        role_confidence_detail: recognition.confidence_detail,
        role_evidence: recognition.roles,
        directory_responsibilities: responsibility.directories,
        evidence,
        limitations: local_limitations,
        specialized_label,
    }
}

/// Identificador estável de um componente.
fn component_id(key: &str, root: &ComponentRoot) -> String {
    match root.packages.iter().min_by(|left, right| {
        (&left.name, &left.manifest_path).cmp(&(&right.name, &right.manifest_path))
    }) {
        Some(package) => format!("manifest:{}", package.manifest_path),
        None => format!("path:{key}"),
    }
}

/// Rótulo especializado predominante nos textos já lidos do componente.
fn dominant_specialized_label(texts: &BTreeMap<&str, String>) -> Option<String> {
    let mut counts: BTreeMap<&'static str, usize> = BTreeMap::new();
    for (file, text) in texts {
        if let Some(label) = specialized_label(file, text) {
            *counts.entry(label).or_default() += 1;
        }
    }
    let maximum = counts.values().copied().max()?;
    let mut winners: Vec<&str> = counts
        .iter()
        .filter(|(_, count)| **count == maximum)
        .map(|(label, _)| *label)
        .collect();
    winners.sort();
    winners.dedup();
    (winners.len() == 1).then(|| winners[0].to_owned())
}

/// Rótulo especializado obtido somente do conteúdo e da extensão do arquivo.
pub fn specialized_label(path: &str, text: &str) -> Option<&'static str> {
    let is_script = path.ends_with(".ts")
        || path.ends_with(".tsx")
        || path.ends_with(".js")
        || path.ends_with(".jsx");
    let uses_vscode_api = text.contains("vscode.")
        || text.contains("from 'vscode'")
        || text.contains("from \"vscode\"")
        || text.contains("require('vscode')")
        || text.contains("require(\"vscode\")");
    if is_script && uses_vscode_api {
        return Some(VSCODE_EXTENSION_LABEL);
    }
    if path.ends_with(".rs")
        && (text.contains("#[tauri::command]") || text.contains("tauri::generate_handler!"))
    {
        return Some(DESKTOP_BACKEND_LABEL);
    }
    if is_script && text.contains("@tauri-apps/api") {
        return Some(DESKTOP_FRONTEND_LABEL);
    }
    None
}

/// Componente genérico que contém o arquivo informado.
pub fn component_for_path<'a>(
    topology: &'a ComponentTopology,
    path: &str,
) -> Option<&'a ComponentObservation> {
    topology
        .components
        .iter()
        .filter(|component| component.paths.iter().any(|root| path_under(root, path)))
        .max_by_key(|component| {
            component
                .paths
                .iter()
                .filter(|root| path_under(root, path))
                .map(|root| root_depth(root))
                .max()
                .unwrap_or(0)
        })
}

/// Raiz mais específica que contém o arquivo informado.
fn best_root<'a>(roots: &'a BTreeMap<String, ComponentRoot>, path: &str) -> Option<&'a str> {
    roots
        .keys()
        .filter(|root| path_under(root, path))
        .max_by_key(|root| root_depth(root))
        .map(String::as_str)
}

/// Indica se um arquivo relativo pertence ao diretório informado.
fn path_under(root: &str, path: &str) -> bool {
    if root == "." {
        return true;
    }
    path == root || path.starts_with(&format!("{root}/"))
}

/// Profundidade de uma raiz, usada para escolher o melhor ancestral.
fn root_depth(root: &str) -> usize {
    if root == "." {
        0
    } else {
        root.split('/').filter(|part| !part.is_empty()).count()
    }
}

/// Primeiro segmento de um caminho relativo, ou a raiz para arquivos soltos.
fn first_segment(path: &str) -> String {
    let normalized = path.replace('\\', "/");
    match normalized.split_once('/') {
        Some((segment, _)) if !segment.is_empty() => segment.to_owned(),
        _ => ".".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::ecosystems::{SignalOrigin, UNDETERMINED_ROLE_DETAIL};
    use super::*;
    use crate::analysis::analyze_observations;
    use crate::discovery::discover_without_contract;
    use crate::discovery::manifests::read_manifests;

    #[test]
    fn confidence_ordering_ranks_high_above_medium() {
        assert!(ComponentConfidence::Alta > ComponentConfidence::Media);
        assert!(ComponentConfidence::Media > ComponentConfidence::Baixa);
        assert!(ComponentConfidence::Baixa > ComponentConfidence::Undetermined);
    }

    fn fixture(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/projects")
            .join(name)
    }

    fn topology_for(name: &str) -> ComponentTopology {
        let root = fixture(name);
        let inventory = discover_without_contract(&root).expect("fixture inventory must succeed");
        let analysis =
            analyze_observations(&root, &inventory).expect("observation analysis must succeed");
        let files: BTreeSet<&str> = inventory
            .files
            .iter()
            .map(|file| file.path.as_str())
            .collect();
        let manifests = read_manifests(&root, &files);
        build_topology(&root, &inventory, &analysis, &manifests.observations)
    }

    #[test]
    fn specialized_labels_depend_on_content_not_paths() {
        assert_eq!(
            specialized_label(
                "outro/lugar/arquivo.ts",
                "import { invoke } from '@tauri-apps/api/core';"
            ),
            Some(DESKTOP_FRONTEND_LABEL)
        );
        assert_eq!(
            specialized_label("qualquer/coisa/modulo.rs", "#[tauri::command]\nfn run() {}"),
            Some(DESKTOP_BACKEND_LABEL)
        );
        assert_eq!(
            specialized_label(
                "nao/vscode/arquivo.ts",
                "vscode.workspace.getConfiguration('x')"
            ),
            Some(VSCODE_EXTENSION_LABEL)
        );
        assert_eq!(
            specialized_label("apps/desktop/src/App.tsx", "const x = 1;"),
            None
        );
        assert_eq!(
            specialized_label("documentacao/tauri.md", "#[tauri::command]"),
            None
        );
        assert_eq!(
            specialized_label("documentacao/vscode.md", "vscode.workspace"),
            None
        );
    }

    #[test]
    fn role_confidence_is_explicitly_undetermined() {
        assert_eq!(
            ComponentConfidence::default(),
            ComponentConfidence::Undetermined
        );
        assert_eq!(ComponentConfidence::Alta.as_str(), "alta");
        assert_eq!(ComponentConfidence::Media.as_str(), "média");
        assert_eq!(ComponentConfidence::Baixa.as_str(), "baixa");
        assert_eq!(
            ComponentConfidence::Undetermined.as_str(),
            "não determinada"
        );

        let topology = topology_for("discovery_no_contract");
        assert!(topology.components.iter().all(|component| {
            component.role_confidence == ComponentConfidence::Undetermined
                && component.role_confidence_detail == UNDETERMINED_ROLE_DETAIL
                && component.roles == vec![ComponentRole::Unknown]
        }));
    }

    #[test]
    fn a_react_dependency_alone_does_not_prove_a_frontend_application() {
        let topology = topology_for("discovery_generic_topology");
        let vitrine = topology
            .components
            .iter()
            .find(|component| component.name == "@loja/vitrine")
            .expect("vitrine component must exist");
        assert_eq!(vitrine.roles, vec![ComponentRole::Unknown]);
        assert_eq!(vitrine.role_confidence, ComponentConfidence::Undetermined);
        assert!(
            vitrine
                .ecosystem_signals
                .iter()
                .any(|signal| signal.name == "react"
                    && signal.origins.contains(&SignalOrigin::DeclaredDependency))
        );
    }

    #[test]
    fn development_dependency_does_not_prove_a_backend() {
        let topology = topology_for("discovery_manifest_npm_workspace");
        let component = |name: &str| {
            topology
                .components
                .iter()
                .find(|item| item.name == name)
                .unwrap_or_else(|| panic!("componente {name} deve existir"))
        };
        let api = component("@demo/api");
        assert_eq!(api.roles, vec![ComponentRole::Backend]);
        assert_eq!(api.role_confidence, ComponentConfidence::Media);
        assert!(api.role_evidence.iter().any(|evidence| {
            evidence.role == ComponentRole::Backend && evidence.detail.contains("não confirmado")
        }));
        let web = component("@demo/web");
        assert_eq!(web.roles, vec![ComponentRole::Unknown]);
        assert_eq!(web.role_confidence, ComponentConfidence::Undetermined);
    }

    #[test]
    fn directory_responsibilities_are_suggested_with_evidence_and_ambiguity() {
        let topology = topology_for("discovery_responsibility_dirs");
        let component = topology
            .components
            .iter()
            .find(|item| item.paths.iter().any(|path| path == "src"))
            .or_else(|| topology.components.first())
            .expect("component should exist");

        let responsibility = |path: &str| {
            component
                .directory_responsibilities
                .iter()
                .find(|item| item.path == path)
                .unwrap_or_else(|| panic!("responsabilidade para {path} deve existir"))
        };

        let domain = responsibility("src/domain");
        assert!(
            domain
                .candidates
                .iter()
                .any(|candidate| candidate == "domínio")
        );
        assert_eq!(domain.confidence, ComponentConfidence::Media);

        let models = responsibility("src/models");
        assert_eq!(models.confidence, ComponentConfidence::Baixa);
        assert!(
            models
                .limitations
                .iter()
                .any(|line| line.to_ascii_lowercase().contains("conflito"))
        );

        let types = responsibility("src/types");
        assert!(
            types
                .candidates
                .iter()
                .any(|candidate| candidate == "tipos")
        );
    }

    #[test]
    fn recognizers_combine_manifest_config_and_source_evidence() {
        let topology = topology_for("discovery_ecosystem_signals");
        let component = |name: &str| {
            topology
                .components
                .iter()
                .find(|item| item.name == name)
                .unwrap_or_else(|| panic!("componente {name} deve existir"))
        };
        let web = component("@demo/site");
        assert!(web.roles.contains(&ComponentRole::Frontend));
        assert_eq!(web.role_confidence, ComponentConfidence::Alta);
        assert!(web.role_evidence.iter().any(|evidence| {
            evidence.role == ComponentRole::Frontend
                && evidence.confidence == ComponentConfidence::Alta
        }));
        assert!(web.ecosystem_signals.iter().any(|signal| {
            signal.name == "vite" && signal.origins.contains(&SignalOrigin::Configuration)
        }));

        let full = component("@demo/painel");
        assert!(full.roles.contains(&ComponentRole::FullStack));
        assert_eq!(full.role_confidence, ComponentConfidence::Alta);

        let api = component("@demo/servidor");
        assert!(api.roles.contains(&ComponentRole::Backend));
        assert_eq!(api.role_confidence, ComponentConfidence::Alta);

        let library = component("@demo/utilitarios");
        assert!(library.roles.contains(&ComponentRole::Library));
        assert_eq!(library.role_confidence, ComponentConfidence::Media);

        let cli = component("@demo/ferramenta");
        assert!(cli.roles.contains(&ComponentRole::Cli));
        assert_eq!(cli.role_confidence, ComponentConfidence::Alta);
        assert!(cli.ecosystem_signals.iter().any(|signal| {
            signal.name == "node-executavel"
                && signal.origins.contains(&SignalOrigin::PackageMetadata)
        }));
        assert!(topology.components.iter().all(|item| {
            item.roles
                .iter()
                .all(|role| *role != ComponentRole::Unknown)
                || item.role_confidence == ComponentConfidence::Undetermined
        }));
    }

    #[test]
    fn topology_uses_declared_names_and_nesting() {
        let topology = topology_for("discovery_manifest_npm_workspace");
        let packages: Vec<&str> = topology
            .declared_packages
            .iter()
            .map(|package| package.name.as_str())
            .collect();
        assert!(packages.contains(&"demo-root"));
        assert!(packages.contains(&"@demo/web"));
        assert!(packages.contains(&"@demo/api"));

        let web = topology
            .components
            .iter()
            .find(|component| component.name == "@demo/web")
            .expect("web package component must exist");
        let root = topology
            .components
            .iter()
            .find(|component| component.name == "demo-root")
            .expect("root package component must exist");
        assert_eq!(web.parent.as_deref(), Some(root.id.as_str()));
        assert_eq!(web.roles, vec![ComponentRole::Unknown]);
        assert!(
            topology
                .components
                .iter()
                .all(|component| !component.name.starts_with("packages/"))
        );
    }

    #[test]
    fn components_without_manifests_are_inferred_and_unknown() {
        let topology = topology_for("discovery_no_contract");
        assert!(topology.components.iter().all(|component| {
            component.origin == ComponentOrigin::InferredDirectory
                && component.roles == vec![ComponentRole::Unknown]
        }));
        assert!(topology.components.iter().all(|component| {
            component
                .limitations
                .iter()
                .any(|line| line.contains("sem manifesto declarado"))
        }));
    }

    #[test]
    fn topology_uses_arbitrary_names_and_nested_workspaces() {
        let topology = topology_for("discovery_generic_topology");
        let names: Vec<&str> = topology
            .declared_packages
            .iter()
            .map(|package| package.name.as_str())
            .collect();
        assert!(names.contains(&"@loja/vitrine"));
        assert!(names.contains(&"@loja/servicos"));
        assert!(names.contains(&"@loja/faturamento"));
        let manifests: BTreeSet<&str> = topology
            .declared_packages
            .iter()
            .map(|package| package.manifest_path.as_str())
            .collect();
        assert_eq!(manifests.len(), topology.declared_packages.len());

        let component = |name: &str| {
            topology
                .components
                .iter()
                .find(|item| item.name == name)
                .unwrap_or_else(|| panic!("componente {name} deve existir"))
        };
        let services = component("@loja/servicos");
        let billing = component("@loja/faturamento");
        let drafts = component("rascunhos");

        assert_eq!(billing.parent.as_deref(), Some(services.id.as_str()));
        assert_eq!(services.parent, None);
        assert_eq!(drafts.parent, None);
        assert_eq!(drafts.origin, ComponentOrigin::InferredDirectory);
        assert_eq!(drafts.roles, vec![ComponentRole::Unknown]);
        assert_eq!(
            specialized_label("modulos/loja/src/tela.ts", "invoke via @tauri-apps/api"),
            Some(DESKTOP_FRONTEND_LABEL)
        );
        assert_eq!(
            component("@loja/vitrine").specialized_label.as_deref(),
            Some(DESKTOP_FRONTEND_LABEL)
        );

        let nested = component_for_path(&topology, "modulos/servicos/faturamento/src/nota.ts")
            .expect("nested file must belong to a generic component");
        assert_eq!(nested.name, "@loja/faturamento");
        assert!(
            topology
                .components
                .iter()
                .all(|item| !item.name.starts_with("modulos/"))
        );
    }

    #[test]
    fn auditor_self_discovery_keeps_declared_packages_and_specialized_detectors() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let report = crate::audit::discover_project(&root).expect("self discovery must succeed");
        let topology = &report.candidates.component_topology;
        let names: Vec<&str> = topology
            .declared_packages
            .iter()
            .map(|package| package.name.as_str())
            .collect();

        assert!(names.contains(&"auditor-core"));
        assert!(names.contains(&"auditor-cli"));
        assert!(names.contains(&"auditor-desktop"));
        assert!(topology.components.iter().any(|component| {
            component.specialized_label.as_deref() == Some(DESKTOP_FRONTEND_LABEL)
        }));
        assert!(topology.components.iter().any(|component| {
            component.specialized_label.as_deref() == Some(DESKTOP_BACKEND_LABEL)
        }));
        assert!(topology.components.iter().any(|component| {
            component.specialized_label.as_deref() == Some(VSCODE_EXTENSION_LABEL)
        }));
        assert!(topology.components.iter().any(|component| {
            component.roles.contains(&ComponentRole::Frontend)
                && component.role_confidence >= ComponentConfidence::Media
        }));
        assert!(topology.components.iter().all(|component| {
            component
                .roles
                .iter()
                .all(|role| *role != ComponentRole::Unknown)
                || component.role_confidence == ComponentConfidence::Undetermined
        }));
        assert!(topology.components.iter().any(|component| {
            component
                .limitations
                .iter()
                .any(|line| line.contains("sem manifesto declarado"))
        }));
    }
}
