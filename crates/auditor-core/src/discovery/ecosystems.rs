//! Reconhecimento determinístico de ecossistemas, frameworks e papéis prováveis.
//!
//! Este módulo lê apenas manifests já descobertos, arquivos de configuração
//! nomeados e o texto dos arquivos do inventário. Ele não executa scripts, não
//! resolve dependências, não baixa pacotes e não aprova arquitetura. Cada sinal
//! é uma observação com evidência curta; um papel sugerido continua exigindo
//! confirmação humana.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::Serialize;
use serde_json::Value as JsonValue;

use super::components::{ComponentConfidence, ComponentRole, DeclaredPackage};
use super::manifests::{
    DependencyDestination, DependencyScope, ManifestEcosystem, ManifestObservation,
};

/// Racional usado quando nenhum reconhecedor encontra sinais suficientes.
pub const UNDETERMINED_ROLE_DETAIL: &str = "sem sinais suficientes em manifests, configurações e código; papel permanece unknown e rótulos especializados continuam opcionais";

const VITE_CONFIGS: &[&str] = &[
    "vite.config.ts",
    "vite.config.js",
    "vite.config.mts",
    "vite.config.mjs",
    "vite.config.cts",
    "vite.config.cjs",
];
const NEXT_CONFIGS: &[&str] = &["next.config.ts", "next.config.js", "next.config.mjs"];
const NEST_CONFIGS: &[&str] = &["nest-cli.json"];
const TYPESCRIPT_CONFIGS: &[&str] = &["tsconfig.json", "tsconfig.app.json", "tsconfig.node.json"];

/// Tipo do sinal reconhecido, sem implicar decisão arquitetural.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EcosystemSignalKind {
    /// Framework de aplicação reconhecido por dependência ou configuração.
    Framework,
    /// Biblioteca declarada, sem conclusão sobre o tipo de aplicação.
    Library,
    /// Ferramenta de build ou configuração associada.
    BuildTool,
    /// Runtime declarado pelo manifesto.
    Runtime,
    /// Configuração nomeada encontrada no componente.
    Configuration,
    /// Metadado do manifesto, como `bin`, `exports` ou `main`.
    PackageMetadata,
}

impl EcosystemSignalKind {
    /// Rótulo legível usado em texto e Markdown.
    pub fn label(self) -> &'static str {
        match self {
            Self::Framework => "framework",
            Self::Library => "biblioteca",
            Self::BuildTool => "ferramenta de build",
            Self::Runtime => "runtime",
            Self::Configuration => "configuração",
            Self::PackageMetadata => "metadado do pacote",
        }
    }
}

/// Origem verificável de um sinal de ecossistema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SignalOrigin {
    /// Dependência declarada em manifesto.
    DeclaredDependency,
    /// Arquivo de configuração nomeado.
    Configuration,
    /// Trecho encontrado em arquivo do inventário.
    Source,
    /// Metadado lido do pacote, sem execução.
    PackageMetadata,
}

/// Sinal de ecossistema observado em um componente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EcosystemSignal {
    /// Nome normalizado do sinal, como `react`, `fastify` ou `node`.
    pub name: String,
    /// Tipo do sinal.
    pub kind: EcosystemSignalKind,
    /// Origens que sustentam o sinal.
    pub origins: Vec<SignalOrigin>,
    /// Evidências curtas e verificáveis.
    pub evidence: Vec<String>,
    /// Ressalvas locais do sinal.
    pub limitations: Vec<String>,
}

/// Papel sugerido com confiança qualitativa e evidência verificável.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RoleEvidence {
    /// Papel sugerido, nunca aprovado automaticamente.
    pub role: ComponentRole,
    /// Confiança qualitativa deste papel específico.
    pub confidence: ComponentConfidence,
    /// Motivo determinístico da sugestão.
    pub detail: String,
    /// Evidências curtas que sustentam a sugestão.
    pub evidence: Vec<String>,
}

/// Resultado aditivo do reconhecimento de um componente.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct EcosystemRecognition {
    /// Sinais de ecossistemas, frameworks e metadados.
    pub signals: Vec<EcosystemSignal>,
    /// Papéis sugeridos, ordenados por estabilidade.
    pub roles: Vec<RoleEvidence>,
    /// Maior confiança entre os papéis sugeridos.
    pub confidence: ComponentConfidence,
    /// Explicação da confiança e de papéis coexistentes.
    pub confidence_detail: String,
    /// Limitações locais do reconhecimento.
    pub limitations: Vec<String>,
}

/// Declarações lidas de um `package.json`, sem executar nenhum script.
#[derive(Debug, Default)]
struct PackageMetadata {
    has_bin: bool,
    has_entrypoints: bool,
    scripts: BTreeSet<String>,
}

/// Dependência declarada com escopos separados e evidências curtas.
#[derive(Debug, Default)]
struct DependencyInfo {
    scopes: Vec<DependencyScope>,
    evidence: BTreeSet<String>,
    limitations: BTreeSet<String>,
}

/// Reconhece sinais e papéis de um componente a partir de fontes locais.
pub fn recognize(
    root: &Path,
    key: &str,
    packages: &[DeclaredPackage],
    manifests: &[ManifestObservation],
    files: &[&str],
    texts: &BTreeMap<&str, String>,
) -> EcosystemRecognition {
    let npm_observations: Vec<&ManifestObservation> = packages
        .iter()
        .filter(|package| package.ecosystem == ManifestEcosystem::Npm.as_str())
        .filter_map(|package| {
            manifests.iter().find(|observation| {
                observation.path == package.manifest_path
                    && observation.ecosystem == ManifestEcosystem::Npm
            })
        })
        .collect();

    let mut signals = Vec::new();
    let mut limitations = BTreeSet::new();
    let dependencies = declared_dependencies(&npm_observations);
    let metadata = read_package_metadata(root, &npm_observations, &mut limitations);
    let prefix = if key == "." {
        String::new()
    } else {
        format!("{key}/")
    };
    let vite_configs = find_configs(root, &prefix, VITE_CONFIGS);
    let next_configs = find_configs(root, &prefix, NEXT_CONFIGS);
    let nest_configs = find_configs(root, &prefix, NEST_CONFIGS);
    let typescript_configs = find_configs(root, &prefix, TYPESCRIPT_CONFIGS);

    if !npm_observations.is_empty() {
        add_signal(
            &mut signals,
            EcosystemSignal {
                name: "node".to_owned(),
                kind: EcosystemSignalKind::Runtime,
                origins: vec![SignalOrigin::PackageMetadata],
                evidence: npm_observations
                    .iter()
                    .map(|observation| format!("manifesto: {}", observation.path))
                    .collect(),
                limitations: vec!["dependências Node não implicam aplicação backend".to_owned()],
            },
        );
    }
    add_dependency_signal(
        &dependencies,
        "react",
        EcosystemSignalKind::Library,
        &mut signals,
    );
    add_dependency_signal(
        &dependencies,
        "react-dom",
        EcosystemSignalKind::Framework,
        &mut signals,
    );
    add_dependency_signal(
        &dependencies,
        "vite",
        EcosystemSignalKind::BuildTool,
        &mut signals,
    );
    add_dependency_signal(
        &dependencies,
        "next",
        EcosystemSignalKind::Framework,
        &mut signals,
    );
    for framework in ["express", "fastify", "@nestjs/core"] {
        add_dependency_signal(
            &dependencies,
            framework,
            EcosystemSignalKind::Framework,
            &mut signals,
        );
    }
    for tool in ["commander", "yargs", "cac"] {
        add_dependency_signal(
            &dependencies,
            tool,
            EcosystemSignalKind::Library,
            &mut signals,
        );
    }
    add_config_signal(
        &vite_configs,
        "vite",
        EcosystemSignalKind::BuildTool,
        &mut signals,
    );
    add_config_signal(
        &next_configs,
        "next",
        EcosystemSignalKind::Framework,
        &mut signals,
    );
    add_config_signal(
        &nest_configs,
        "nestjs",
        EcosystemSignalKind::Configuration,
        &mut signals,
    );
    add_config_signal(
        &typescript_configs,
        "typescript",
        EcosystemSignalKind::Configuration,
        &mut signals,
    );
    if metadata.has_bin {
        add_signal(
            &mut signals,
            EcosystemSignal {
                name: "node-executavel".to_owned(),
                kind: EcosystemSignalKind::PackageMetadata,
                origins: vec![SignalOrigin::PackageMetadata],
                evidence: npm_observations
                    .iter()
                    .filter(|observation| package_has_bin(root, &observation.path))
                    .map(|observation| format!("campo bin: {}", observation.path))
                    .collect(),
                limitations: Vec::new(),
            },
        );
    }
    if metadata.has_entrypoints {
        add_signal(
            &mut signals,
            EcosystemSignal {
                name: "biblioteca-npm".to_owned(),
                kind: EcosystemSignalKind::PackageMetadata,
                origins: vec![SignalOrigin::PackageMetadata],
                evidence: npm_observations
                    .iter()
                    .filter(|observation| package_has_entrypoint(root, &observation.path))
                    .map(|observation| format!("metadados de publicação: {}", observation.path))
                    .collect(),
                limitations: Vec::new(),
            },
        );
    }
    if !metadata.scripts.is_empty() {
        limitations.insert(format!(
            "{} script(s) npm declarado(s) não foram executados",
            metadata.scripts.len()
        ));
    }

    let react_source = source_hits(
        texts,
        &[
            "react-dom/client",
            "createRoot(",
            "ReactDOM",
            "from 'react'",
            "from \"react\"",
        ],
    );
    if !react_source.is_empty() {
        add_source_signal(
            "react",
            EcosystemSignalKind::Library,
            &react_source,
            &mut signals,
        );
    }
    let next_source = source_hits(
        texts,
        &["from 'next/", "from \"next/", "next/navigation", "next/app"],
    );
    if !next_source.is_empty() {
        add_source_signal(
            "next",
            EcosystemSignalKind::Framework,
            &next_source,
            &mut signals,
        );
    }
    let backend_source = [
        ("express", vec!["express()", "app.get(", "router.get("]),
        ("fastify", vec!["fastify(", "fastify.get("]),
        (
            "@nestjs/core",
            vec!["@nestjs/common", "@Controller(", "@Get("],
        ),
    ];
    let mut backend_hits: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (framework, needles) in backend_source {
        let hits = source_hits(texts, &needles);
        if !hits.is_empty() {
            add_source_signal(
                framework,
                EcosystemSignalKind::Framework,
                &hits,
                &mut signals,
            );
            backend_hits.insert(framework, hits);
        }
    }
    let cli_source = source_hits(
        texts,
        &[
            "process.argv",
            "#!/usr/bin/env node",
            "new Command(",
            "from 'commander'",
            "from \"commander\"",
            "from 'yargs'",
            "from \"yargs\"",
        ],
    );
    if !cli_source.is_empty() {
        add_source_signal(
            "node-executavel",
            EcosystemSignalKind::PackageMetadata,
            &cli_source,
            &mut signals,
        );
    }

    let mut roles: BTreeMap<ComponentRole, RoleEvidence> = BTreeMap::new();
    recognize_frontend(
        &dependencies,
        &vite_configs,
        &react_source,
        files,
        &mut roles,
    );
    recognize_fullstack(
        &dependencies,
        &next_configs,
        &next_source,
        files,
        &mut roles,
    );
    recognize_backend(&dependencies, &backend_hits, &mut roles);
    recognize_cli(&dependencies, metadata.has_bin, &cli_source, &mut roles);
    let has_application_role = roles.keys().any(|role| {
        matches!(
            role,
            ComponentRole::Frontend
                | ComponentRole::Backend
                | ComponentRole::Api
                | ComponentRole::FullStack
                | ComponentRole::Cli
                | ComponentRole::DesktopApp
                | ComponentRole::Worker
        )
    });
    recognize_library(
        &dependencies,
        metadata.has_entrypoints,
        has_application_role,
        &mut roles,
    );

    for info in dependencies.values() {
        limitations.extend(info.limitations.iter().cloned());
    }
    for signal in &mut signals {
        sort_dedup(&mut signal.origins);
        sort_dedup(&mut signal.evidence);
        sort_dedup(&mut signal.limitations);
    }
    signals.sort_by(|left, right| (&left.name, left.kind).cmp(&(&right.name, right.kind)));

    let role_evidence: Vec<RoleEvidence> = roles.into_values().collect();
    let confidence = role_evidence
        .iter()
        .map(|evidence| evidence.confidence)
        .max()
        .unwrap_or_default();
    let confidence_detail = if role_evidence.is_empty() {
        UNDETERMINED_ROLE_DETAIL.to_owned()
    } else {
        let mut detail = role_evidence
            .iter()
            .map(|evidence| {
                format!(
                    "{} ({})",
                    evidence.role.label(),
                    evidence.confidence.as_str()
                )
            })
            .collect::<Vec<_>>()
            .join("; ");
        detail.insert_str(0, "sinais determinísticos: ");
        if role_evidence.len() > 1 {
            detail.push_str("; papéis coexistem no mesmo componente, sem divisão automática");
        }
        detail
    };

    EcosystemRecognition {
        signals,
        roles: role_evidence,
        confidence,
        confidence_detail,
        limitations: limitations.into_iter().collect(),
    }
}

/// Sugere frontend quando `react-dom` é declarado e confirmado por outro sinal.
fn recognize_frontend(
    dependencies: &BTreeMap<String, DependencyInfo>,
    vite_configs: &BTreeMap<String, String>,
    react_source: &[String],
    files: &[&str],
    roles: &mut BTreeMap<ComponentRole, RoleEvidence>,
) {
    let Some(react_dom) = dependencies.get("react-dom") else {
        return;
    };
    let mut evidence = dependency_evidence(react_dom);
    evidence.extend(config_evidence(vite_configs));
    evidence.extend(react_source.iter().cloned());
    if has_scope(react_dom, DependencyScope::Runtime)
        && (!vite_configs.is_empty() || !react_source.is_empty())
    {
        push_role(
            roles,
            ComponentRole::Frontend,
            ComponentConfidence::Alta,
            "react-dom declarado em runtime e confirmado por configuração ou código",
            evidence,
        );
        return;
    }
    if has_scope(react_dom, DependencyScope::Runtime) {
        push_role(
            roles,
            ComponentRole::Frontend,
            ComponentConfidence::Media,
            "react-dom declarado em runtime; uso em código ou configuração não confirmado",
            evidence,
        );
        return;
    }
    let react = dependencies.get("react");
    let jsx: Vec<String> = files
        .iter()
        .filter(|path| path.ends_with(".tsx") || path.ends_with(".jsx"))
        .take(3)
        .map(|path| format!("código: {path}: extensão JSX"))
        .collect();
    if react.is_some() && (!react_source.is_empty() || !jsx.is_empty()) {
        let mut evidence = react.map(dependency_evidence).unwrap_or_default();
        evidence.extend(react_source.iter().cloned());
        evidence.extend(jsx);
        push_role(
            roles,
            ComponentRole::Frontend,
            ComponentConfidence::Baixa,
            "React aparece em dependência e código, mas falta react-dom ou configuração de aplicação; também pode ser biblioteca",
            evidence,
        );
    }
}

/// Sugere aplicação full-stack quando Next.js é declarado.
fn recognize_fullstack(
    dependencies: &BTreeMap<String, DependencyInfo>,
    next_configs: &BTreeMap<String, String>,
    next_source: &[String],
    files: &[&str],
    roles: &mut BTreeMap<ComponentRole, RoleEvidence>,
) {
    let Some(next) = dependencies.get("next") else {
        return;
    };
    let mut evidence = dependency_evidence(next);
    evidence.extend(config_evidence(next_configs));
    evidence.extend(next_source.iter().cloned());
    let app_pages: Vec<String> = files
        .iter()
        .filter(|path| path.split('/').any(|part| part == "app" || part == "pages"))
        .take(3)
        .map(|path| format!("estrutura: {path}"))
        .collect();
    evidence.extend(app_pages.iter().cloned());
    let corroborated = !next_configs.is_empty() || !next_source.is_empty() || !app_pages.is_empty();
    let declared_for_application = has_any_scope(
        next,
        &[DependencyScope::Runtime, DependencyScope::Development],
    );
    if declared_for_application && corroborated {
        push_role(
            roles,
            ComponentRole::FullStack,
            ComponentConfidence::Alta,
            "Next.js declarado e confirmado por configuração, código ou estrutura de rotas; cliente e servidor podem coexistir",
            evidence,
        );
    } else if declared_for_application {
        push_role(
            roles,
            ComponentRole::FullStack,
            ComponentConfidence::Media,
            "Next.js declarado; configuração, código de rotas e estrutura não confirmados",
            evidence,
        );
    }
}

/// Sugere backend para frameworks HTTP declarados em runtime.
fn recognize_backend(
    dependencies: &BTreeMap<String, DependencyInfo>,
    backend_hits: &BTreeMap<&str, Vec<String>>,
    roles: &mut BTreeMap<ComponentRole, RoleEvidence>,
) {
    for (framework, needles) in [
        ("express", &["express()", "app.get(", "router.get("][..]),
        ("fastify", &["fastify(", "fastify.get("][..]),
        ("@nestjs/core", &["@Controller(", "@Get("][..]),
    ] {
        let Some(info) = dependencies.get(framework) else {
            continue;
        };
        let hits = source_hits_for(needles, backend_hits.get(framework));
        let mut evidence = dependency_evidence(info);
        evidence.extend(hits.iter().cloned());
        if has_scope(info, DependencyScope::Runtime) && !hits.is_empty() {
            push_role(
                roles,
                ComponentRole::Backend,
                ComponentConfidence::Alta,
                &format!(
                    "{framework} declarado em runtime e rotas ou inicialização encontradas no código"
                ),
                evidence,
            );
        } else if has_scope(info, DependencyScope::Runtime) {
            push_role(
                roles,
                ComponentRole::Backend,
                ComponentConfidence::Media,
                &format!("{framework} declarado em runtime; uso em código não confirmado"),
                evidence,
            );
        } else {
            push_role(
                roles,
                ComponentRole::Backend,
                ComponentConfidence::Baixa,
                &format!("{framework} declarado fora de runtime; não prova aplicação em produção"),
                evidence,
            );
        }
    }
}

/// Sugere CLI somente com metadado `bin` ou sinais explícitos de execução.
fn recognize_cli(
    dependencies: &BTreeMap<String, DependencyInfo>,
    has_bin: bool,
    cli_source: &[String],
    roles: &mut BTreeMap<ComponentRole, RoleEvidence>,
) {
    let cli_dependency = ["commander", "yargs", "cac"]
        .iter()
        .find_map(|name| dependencies.get(*name));
    if has_bin && !cli_source.is_empty() {
        let mut evidence: Vec<String> = cli_source.to_vec();
        if let Some(info) = cli_dependency {
            evidence.extend(dependency_evidence(info));
        }
        push_role(
            roles,
            ComponentRole::Cli,
            ComponentConfidence::Alta,
            "campo bin declarado e código de execução encontrado",
            evidence,
        );
    } else if has_bin {
        push_role(
            roles,
            ComponentRole::Cli,
            ComponentConfidence::Media,
            "campo bin declarado; código de execução não confirmado",
            cli_dependency.map(dependency_evidence).unwrap_or_default(),
        );
    } else if cli_dependency.is_some() && !cli_source.is_empty() {
        let mut evidence = cli_dependency.map(dependency_evidence).unwrap_or_default();
        evidence.extend(cli_source.iter().cloned());
        push_role(
            roles,
            ComponentRole::Cli,
            ComponentConfidence::Baixa,
            "código de execução encontrado, mas campo bin não foi declarado",
            evidence,
        );
    }
}

/// Sugere biblioteca quando há metadados de publicação e nenhum papel de aplicação.
fn recognize_library(
    dependencies: &BTreeMap<String, DependencyInfo>,
    has_entrypoints: bool,
    has_application_role: bool,
    roles: &mut BTreeMap<ComponentRole, RoleEvidence>,
) {
    if has_application_role {
        return;
    }
    let peer_dependency = dependencies
        .values()
        .any(|info| info.scopes.contains(&DependencyScope::Peer));
    if has_entrypoints || peer_dependency {
        let mut evidence = Vec::new();
        if has_entrypoints {
            evidence.push("metadados module/types/exports declarados".to_owned());
        }
        for info in dependencies
            .values()
            .filter(|info| info.scopes.contains(&DependencyScope::Peer))
        {
            evidence.extend(info.evidence.iter().cloned());
        }
        push_role(
            roles,
            ComponentRole::Library,
            ComponentConfidence::Media,
            "metadados de biblioteca declarados sem sinal de aplicação; pacote pode ser utilitário",
            evidence,
        );
    }
}

/// Dependências externas declaradas, agrupadas por escopo e manifesto.
fn declared_dependencies(
    observations: &[&ManifestObservation],
) -> BTreeMap<String, DependencyInfo> {
    let mut dependencies: BTreeMap<String, DependencyInfo> = BTreeMap::new();
    for observation in observations {
        for dependency in &observation.dependencies {
            if dependency.destination != DependencyDestination::External {
                continue;
            }
            let name = normalize_dependency_name(&dependency.name);
            if name.is_empty() {
                continue;
            }
            let info = dependencies.entry(name.clone()).or_default();
            if !info.scopes.contains(&dependency.scope) {
                info.scopes.push(dependency.scope);
            }
            info.evidence.insert(format!(
                "dependência {} {}: {}@{}",
                dependency.scope.as_str(),
                dependency.source_manifest,
                dependency.name,
                dependency.version
            ));
            if dependency.scope != DependencyScope::Runtime {
                info.limitations.insert(format!(
                    "{name} declarado como {}; não sustenta papel de produção por si só",
                    dependency.scope.as_str()
                ));
            }
        }
    }
    for info in dependencies.values_mut() {
        info.scopes.sort_by_key(|scope| scope.as_str());
        info.scopes.dedup();
    }
    dependencies
}

/// Lê metadados selecionados de `package.json`, sem executar scripts.
fn read_package_metadata(
    root: &Path,
    observations: &[&ManifestObservation],
    limitations: &mut BTreeSet<String>,
) -> PackageMetadata {
    let mut metadata = PackageMetadata::default();
    for observation in observations {
        let Some(text) = read_regular_file(root, &observation.path) else {
            limitations.insert(format!(
                "manifesto {} não pôde ser relido para metadados",
                observation.path
            ));
            continue;
        };
        let Ok(value) = serde_json::from_str::<JsonValue>(&text) else {
            continue;
        };
        let Some(table) = value.as_object() else {
            continue;
        };
        metadata.has_bin |= table.get("bin").is_some_and(|value| match value {
            JsonValue::String(name) => !name.trim().is_empty(),
            JsonValue::Object(entries) => !entries.is_empty(),
            _ => false,
        });
        metadata.has_entrypoints |= ["module", "types", "typings", "exports"]
            .iter()
            .any(|field| table.get(*field).is_some_and(|value| !value.is_null()));
        if let Some(scripts) = table.get("scripts").and_then(JsonValue::as_object) {
            metadata.scripts.extend(scripts.keys().cloned());
        }
    }
    metadata
}

/// Configurações nomeadas presentes no diretório do componente.
fn find_configs(root: &Path, prefix: &str, names: &[&str]) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    for name in names {
        let relative = format!("{prefix}{name}");
        if let Some(text) = read_regular_file(root, &relative) {
            found.insert(relative, text);
        }
    }
    found
}

/// Lê um arquivo relativo sem seguir links simbólicos em nenhum nível.
fn read_regular_file(root: &Path, relative: &str) -> Option<String> {
    let parts: Vec<&str> = relative
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    if parts.is_empty() || parts.iter().any(|part| *part == "." || *part == "..") {
        return None;
    }
    let mut current = root.to_path_buf();
    for (index, part) in parts.iter().enumerate() {
        current.push(part);
        let metadata = fs::symlink_metadata(&current).ok()?;
        let file_type = metadata.file_type();
        if file_type.is_symlink() {
            return None;
        }
        let is_last = index + 1 == parts.len();
        if if is_last {
            !file_type.is_file()
        } else {
            !file_type.is_dir()
        } {
            return None;
        }
    }
    fs::read_to_string(current).ok()
}

/// Evidências curtas de um manifesto com campo `bin`.
fn package_has_bin(root: &Path, manifest_path: &str) -> bool {
    let Some(text) = read_regular_file(root, manifest_path) else {
        return false;
    };
    let Ok(value) = serde_json::from_str::<JsonValue>(&text) else {
        return false;
    };
    value.get("bin").is_some_and(|value| match value {
        JsonValue::String(name) => !name.trim().is_empty(),
        JsonValue::Object(entries) => !entries.is_empty(),
        _ => false,
    })
}

/// Evidências curtas de um manifesto com metadados de publicação.
fn package_has_entrypoint(root: &Path, manifest_path: &str) -> bool {
    let Some(text) = read_regular_file(root, manifest_path) else {
        return false;
    };
    let Ok(value) = serde_json::from_str::<JsonValue>(&text) else {
        return false;
    };
    ["module", "types", "typings", "exports"]
        .iter()
        .any(|field| value.get(*field).is_some_and(|value| !value.is_null()))
}

/// Textos que contêm pelo menos um dos trechos procurados.
fn source_hits(texts: &BTreeMap<&str, String>, needles: &[&str]) -> Vec<String> {
    let mut hits = Vec::new();
    for (path, text) in texts {
        if let Some(needle) = needles.iter().find(|needle| text.contains(**needle)) {
            hits.push(format!("código: {path}: {needle}"));
        }
    }
    hits
}

/// Seleciona evidências de código já extraídas para um framework.
fn source_hits_for(needles: &[&str], hits: Option<&Vec<String>>) -> Vec<String> {
    let Some(hits) = hits else {
        return Vec::new();
    };
    hits.iter()
        .filter(|line| needles.iter().any(|needle| line.contains(*needle)))
        .cloned()
        .collect()
}

/// Evidências de uma dependência declarada.
fn dependency_evidence(info: &DependencyInfo) -> Vec<String> {
    info.evidence.iter().cloned().collect()
}

/// Evidências de configurações nomeadas.
fn config_evidence(configs: &BTreeMap<String, String>) -> Vec<String> {
    configs
        .keys()
        .map(|path| format!("configuração: {path}"))
        .collect()
}

/// Nome normalizado de dependência, preservando escopo npm.
fn normalize_dependency_name(name: &str) -> String {
    name.trim().to_ascii_lowercase()
}

/// Indica se a dependência foi declarada em um dos escopos informados.
fn has_scope(info: &DependencyInfo, scope: DependencyScope) -> bool {
    info.scopes.contains(&scope)
}

/// Indica se a dependência foi declarada em qualquer escopo informado.
fn has_any_scope(info: &DependencyInfo, scopes: &[DependencyScope]) -> bool {
    scopes.iter().any(|scope| has_scope(info, *scope))
}

/// Adiciona ou mescla um sinal de ecossistema.
fn add_signal(signals: &mut Vec<EcosystemSignal>, signal: EcosystemSignal) {
    if let Some(existing) = signals
        .iter_mut()
        .find(|item| item.name == signal.name && item.kind == signal.kind)
    {
        existing.origins.extend(signal.origins);
        existing.evidence.extend(signal.evidence);
        existing.limitations.extend(signal.limitations);
        return;
    }
    signals.push(signal);
}

/// Registra uma dependência conhecida como sinal.
fn add_dependency_signal(
    dependencies: &BTreeMap<String, DependencyInfo>,
    name: &str,
    kind: EcosystemSignalKind,
    signals: &mut Vec<EcosystemSignal>,
) {
    let Some(info) = dependencies.get(name) else {
        return;
    };
    add_signal(
        signals,
        EcosystemSignal {
            name: name.to_owned(),
            kind,
            origins: vec![SignalOrigin::DeclaredDependency],
            evidence: dependency_evidence(info),
            limitations: info.limitations.iter().cloned().collect(),
        },
    );
}

/// Registra configurações nomeadas como sinal.
fn add_config_signal(
    configs: &BTreeMap<String, String>,
    name: &str,
    kind: EcosystemSignalKind,
    signals: &mut Vec<EcosystemSignal>,
) {
    if configs.is_empty() {
        return;
    }
    add_signal(
        signals,
        EcosystemSignal {
            name: name.to_owned(),
            kind,
            origins: vec![SignalOrigin::Configuration],
            evidence: config_evidence(configs),
            limitations: Vec::new(),
        },
    );
}

/// Registra trechos de código como sinal de ecossistema.
fn add_source_signal(
    name: &str,
    kind: EcosystemSignalKind,
    hits: &[String],
    signals: &mut Vec<EcosystemSignal>,
) {
    add_signal(
        signals,
        EcosystemSignal {
            name: name.to_owned(),
            kind,
            origins: vec![SignalOrigin::Source],
            evidence: hits.to_vec(),
            limitations: Vec::new(),
        },
    );
}

/// Insere ou atualiza um papel sugerido, preservando a maior confiança.
fn push_role(
    roles: &mut BTreeMap<ComponentRole, RoleEvidence>,
    role: ComponentRole,
    confidence: ComponentConfidence,
    detail: &str,
    evidence: Vec<String>,
) {
    let mut evidence = evidence;
    sort_dedup(&mut evidence);
    if let Some(existing) = roles.get_mut(&role) {
        if existing.confidence < confidence {
            existing.confidence = confidence;
            existing.detail = detail.to_owned();
        }
        existing.evidence.extend(evidence);
        sort_dedup(&mut existing.evidence);
        return;
    }
    roles.insert(
        role,
        RoleEvidence {
            role,
            confidence,
            detail: detail.to_owned(),
            evidence,
        },
    );
}

/// Ordena e remove duplicatas mantendo a saída determinística.
fn sort_dedup<T: Ord>(values: &mut Vec<T>) {
    values.sort();
    values.dedup();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dependency_names_are_normalized_without_removing_scope() {
        assert_eq!(normalize_dependency_name("  React "), "react");
        assert_eq!(normalize_dependency_name("@NestJS/Core"), "@nestjs/core");
    }

    #[test]
    fn missing_configurations_do_not_create_signals() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let configs = find_configs(root, "fixture-inexistente/", VITE_CONFIGS);
        assert!(configs.is_empty());
    }

    #[test]
    fn nested_configurations_are_read_and_parent_traversal_is_rejected() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/projects/discovery_ecosystem_signals");
        let config = read_regular_file(&root, "packages/web/vite.config.ts")
            .expect("configuração aninhada deve ser lida");
        assert!(config.contains("defineConfig"));
        assert!(read_regular_file(&root, "packages/web/ausente.ts").is_none());
        assert!(read_regular_file(&root, "../package.json").is_none());
        assert!(read_regular_file(&root, "packages/./web/vite.config.ts").is_none());
    }
}
