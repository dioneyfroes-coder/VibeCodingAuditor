//! Descoberta somente leitura de arquivos de um projeto.
//!
//! O inventorista nunca executa arquivos do projeto, nunca segue links
//! simbólicos e registra entradas ignoradas em vez de interromper a varredura.

use std::error::Error;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::contract::Contract;

/// Candidatos de módulos e classificação neutra das relações observadas.
pub mod candidates;

/// Topologia genérica de componentes, pacotes e papéis sugeridos.
pub mod components;

/// Reconhecimento determinístico de ecossistemas, frameworks e papéis prováveis.
pub mod ecosystems;

/// Hipóteses aditivas de padrões arquiteturais a partir de evidências locais.
pub mod architecture_patterns;

/// Inventário aditivo e local de documentação textual.
pub mod documentation;

/// Responsabilidades prováveis de diretórios, sem aprovação arquitetural.
pub mod responsibilities;

/// Leitura declarativa de `package.json`, `pyproject.toml` e `go.mod`.
pub mod manifests;

/// Observações aditivas de comunicação entre componentes e processos.
pub mod integrations;

/// Diretórios ignorados por padrão, em qualquer profundidade.
pub const DEFAULT_IGNORED_DIRS: &[&str] = &[
    ".git",
    "target",
    "node_modules",
    "dist",
    "build",
    ".venv",
    "venv",
    ".next",
    "out",
    "coverage",
    ".turbo",
    ".vscode-test",
    "e2e/artifacts",
];

/// Indica se um diretório relativo deve ser podado pelos defaults de descoberta.
///
/// Padrões sem `/` comparam apenas o último componente. Padrões com `/` exigem
/// o sufixo exato do caminho relativo, para não ignorar diretórios de mesmo
/// nome em qualquer outro lugar do projeto.
pub fn is_default_ignored_dir(relative_path: &str) -> bool {
    let normalized = relative_path.replace('\\', "/");
    let name = normalized.rsplit('/').next().unwrap_or("");
    DEFAULT_IGNORED_DIRS.iter().any(|pattern| {
        if pattern.contains('/') {
            normalized == *pattern || normalized.ends_with(&format!("/{pattern}"))
        } else {
            name == *pattern
        }
    })
}

/// Extensões incluídas por padrão quando não há `scan.include` do contrato.
///
/// A lista acompanha os analisadores disponíveis em `analysis` e não inclui
/// documentação nem arquivos de configuração.
pub const DEFAULT_DISCOVERY_INCLUDE: &[&str] = &[
    "**/*.rs", "**/*.ts", "**/*.tsx", "**/*.js", "**/*.jsx", "**/*.py",
];

/// Escopo de varredura, separado das regras arquiteturais do contrato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanOptions {
    /// Padrões que precisam corresponder para um arquivo entrar no inventário.
    pub include: Vec<String>,
    /// Padrões que excluem arquivos e diretórios do inventário.
    pub exclude: Vec<String>,
}

impl ScanOptions {
    /// Deriva o escopo de varredura de um contrato válido.
    pub fn from_contract(contract: &Contract) -> Self {
        Self {
            include: contract.scan.include.clone(),
            exclude: contract.scan.exclude.clone(),
        }
    }

    /// Escopo seguro usado quando o projeto não tem `auditor.toml`.
    pub fn without_contract() -> Self {
        Self {
            include: DEFAULT_DISCOVERY_INCLUDE
                .iter()
                .map(|pattern| (*pattern).to_owned())
                .collect(),
            exclude: Vec::new(),
        }
    }
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self::without_contract()
    }
}

/// Resultado de uma varredura.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Inventory {
    /// Raiz canonicalizada informada pelo usuário.
    pub root: PathBuf,
    /// Arquivos que passaram em `include` e não foram excluídos.
    pub files: Vec<DiscoveredFile>,
    /// Entradas que não entraram no inventário, com o motivo.
    pub skipped: Vec<SkippedEntry>,
}

/// Arquivo incluído no inventário.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DiscoveredFile {
    /// Caminho relativo à raiz, usando `/` como separador.
    pub path: String,
    /// Extensão do arquivo, quando existir.
    pub extension: Option<String>,
    /// Tamanho em bytes.
    pub size: u64,
}

/// Entrada não incluída no inventário.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SkippedEntry {
    /// Caminho relativo da entrada, usando `/` como separador.
    pub path: String,
    /// Motivo pelo qual a entrada ficou de fora.
    pub reason: SkipReason,
}

/// Motivo pelo qual uma entrada não entrou no inventário.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SkipReason {
    /// Diretório ignorado por padrão em qualquer profundidade.
    DefaultIgnored,
    /// Caminho excluído explicitamente por `scan.exclude`.
    Excluded,
    /// Arquivo fora de todos os padrões de `scan.include`.
    NotIncluded,
    /// Link simbólico nunca seguido.
    Symlink,
    /// Entrada que não pôde ser lida.
    Inaccessible,
    /// Tipo de entrada não tratado pela varredura.
    Unsupported,
}

impl SkipReason {
    /// Todos os motivos, em ordem estável de apresentação.
    pub const ALL: [Self; 6] = [
        Self::DefaultIgnored,
        Self::Excluded,
        Self::NotIncluded,
        Self::Symlink,
        Self::Inaccessible,
        Self::Unsupported,
    ];

    /// Rótulo legível usado em relatórios e na interface.
    pub fn label(self) -> &'static str {
        match self {
            Self::DefaultIgnored => "padrão ignorado",
            Self::Excluded => "excluído",
            Self::NotIncluded => "fora do include",
            Self::Symlink => "link simbólico",
            Self::Inaccessible => "inacessível",
            Self::Unsupported => "tipo não tratado",
        }
    }

    /// Indica se o motivo impediu a varredura de considerar uma entrada relevante.
    ///
    /// Diretórios ignorados, exclusões do contrato e arquivos fora de `include`
    /// são escolhas explícitas de escopo, não falhas de cobertura.
    pub fn reduces_coverage(self) -> bool {
        matches!(self, Self::Symlink | Self::Inaccessible | Self::Unsupported)
    }
}

/// Falha operacional que impede a varredura da raiz inteira.
#[derive(Debug)]
pub enum DiscoveryError {
    /// A raiz informada não pôde ser canonicalizada.
    Root {
        /// Caminho informado pelo usuário.
        path: PathBuf,
        /// Erro de E/S original.
        source: std::io::Error,
    },
}

impl fmt::Display for DiscoveryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Root { path, source } => {
                write!(formatter, "raiz inacessível {}: {source}", path.display())
            }
        }
    }
}

impl Error for DiscoveryError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Root { source, .. } => Some(source),
        }
    }
}

/// Percorre a raiz e produz um inventário ordenado usando o escopo do contrato.
pub fn discover(root: &Path, contract: &Contract) -> Result<Inventory, DiscoveryError> {
    discover_with_options(root, &ScanOptions::from_contract(contract))
}

/// Percorre a raiz sem contrato, usando apenas defaults seguros de descoberta.
pub fn discover_without_contract(root: &Path) -> Result<Inventory, DiscoveryError> {
    discover_with_options(root, &ScanOptions::default())
}

/// Percorre a raiz com opções de varredura já separadas das regras arquiteturais.
fn discover_with_options(root: &Path, options: &ScanOptions) -> Result<Inventory, DiscoveryError> {
    let canonical_root = fs::canonicalize(root).map_err(|source| DiscoveryError::Root {
        path: root.to_path_buf(),
        source,
    })?;

    let mut inventory = Inventory {
        root: canonical_root.clone(),
        files: Vec::new(),
        skipped: Vec::new(),
    };

    walk_tree(&canonical_root, &canonical_root, options, &mut inventory);

    inventory
        .files
        .sort_by(|left, right| left.path.cmp(&right.path));
    inventory
        .skipped
        .sort_by(|left, right| left.path.cmp(&right.path));
    Ok(inventory)
}

/// Percorre um diretório, registrando arquivos incluídos e entradas ignoradas.
fn walk_tree(root: &Path, directory: &Path, options: &ScanOptions, inventory: &mut Inventory) {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(_) => {
            inventory.skipped.push(SkippedEntry {
                path: relative_path(root, directory),
                reason: SkipReason::Inaccessible,
            });
            return;
        }
    };

    let mut entries: Vec<_> = entries.collect();
    entries.sort_by_key(|entry| entry.as_ref().ok().map(|entry| entry.file_name()));

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => {
                inventory.skipped.push(SkippedEntry {
                    path: relative_path(root, directory),
                    reason: SkipReason::Inaccessible,
                });
                continue;
            }
        };

        let entry_path = entry.path();
        let path = relative_path(root, &entry_path);

        let metadata = match fs::symlink_metadata(&entry_path) {
            Ok(metadata) => metadata,
            Err(_) => {
                inventory.skipped.push(SkippedEntry {
                    path,
                    reason: SkipReason::Inaccessible,
                });
                continue;
            }
        };

        let file_type = metadata.file_type();

        if file_type.is_symlink() {
            inventory.skipped.push(SkippedEntry {
                path,
                reason: SkipReason::Symlink,
            });
            continue;
        }

        if file_type.is_dir() {
            if is_default_ignored_dir(&path) {
                inventory.skipped.push(SkippedEntry {
                    path,
                    reason: SkipReason::DefaultIgnored,
                });
                continue;
            }
            if is_excluded_by(&path, &options.exclude) {
                inventory.skipped.push(SkippedEntry {
                    path,
                    reason: SkipReason::Excluded,
                });
                continue;
            }
            walk_tree(root, &entry_path, options, inventory);
            continue;
        }

        if file_type.is_file() {
            if is_excluded_by(&path, &options.exclude) {
                inventory.skipped.push(SkippedEntry {
                    path,
                    reason: SkipReason::Excluded,
                });
                continue;
            }
            if !options
                .include
                .iter()
                .any(|pattern| matches_pattern(pattern, &path))
            {
                inventory.skipped.push(SkippedEntry {
                    path,
                    reason: SkipReason::NotIncluded,
                });
                continue;
            }

            inventory.files.push(DiscoveredFile {
                extension: entry_path
                    .extension()
                    .map(|extension| extension.to_string_lossy().into_owned()),
                size: metadata.len(),
                path,
            });
            continue;
        }

        inventory.skipped.push(SkippedEntry {
            path,
            reason: SkipReason::Unsupported,
        });
    }
}

/// Converte um caminho absoluto em relativo à raiz, com `/` como separador.
pub(super) fn relative_path(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<String>>()
        .join("/")
}

/// Indica se o caminho foi excluído por `scan.exclude` do contrato.
#[cfg(test)]
fn is_excluded_path(path: &str, contract: &Contract) -> bool {
    is_excluded_by(path, &contract.scan.exclude)
}

/// Indica se o caminho corresponde a algum padrão de exclusão informado.
fn is_excluded_by(path: &str, exclude: &[String]) -> bool {
    exclude.iter().any(|pattern| matches_pattern(pattern, path))
}

/// Corresponde ao subconjunto de glob usado pelo contrato: `**` como
/// componente inteiro e `*` dentro de um componente. Outros curingas são
/// tratados literalmente.
pub(crate) fn matches_pattern(pattern: &str, path: &str) -> bool {
    let pattern_parts: Vec<&str> = pattern.split('/').filter(|part| !part.is_empty()).collect();
    let path_parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    matches_path_parts(&pattern_parts, &path_parts)
}

/// Compara componentes de caminho, permitindo `**` como componente inteiro.
fn matches_path_parts(pattern: &[&str], path: &[&str]) -> bool {
    match pattern {
        [] => path.is_empty(),
        [only] if *only == "**" => true,
        [first, rest @ ..] if *first == "**" => {
            (0..=path.len()).any(|skip| matches_path_parts(rest, &path[skip..]))
        }
        [first, rest @ ..] => match path.first() {
            Some(value) => {
                matches_pattern_component(first, value) && matches_path_parts(rest, &path[1..])
            }
            None => false,
        },
    }
}

/// Compara um componente de padrão com um componente de caminho.
fn matches_pattern_component(pattern: &str, value: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let value: Vec<char> = value.chars().collect();

    /// Compara caracteres, permitindo `*` dentro do componente.
    fn matches_chars(pattern: &[char], value: &[char]) -> bool {
        match pattern {
            [] => value.is_empty(),
            ['*', rest @ ..] => (0..=value.len()).any(|skip| matches_chars(rest, &value[skip..])),
            [expected, rest @ ..] => {
                value.first() == Some(expected) && matches_chars(rest, &value[1..])
            }
        }
    }

    matches_chars(&pattern, &value)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::contract::{load_contract, parse_contract};

    /// Raiz da fixture de descoberta, relativa ao crate.
    fn project_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/projects/simple")
    }

    /// Contrato válido da fixture de descoberta.
    fn fixture_contract() -> Contract {
        load_contract(&project_root().join("auditor.toml")).expect("fixture contract must load")
    }

    /// Motivo registrado para um caminho específico, quando houver.
    fn reason_for_path(inventory: &Inventory, path: &str) -> Option<SkipReason> {
        inventory
            .skipped
            .iter()
            .find(|entry| entry.path == path)
            .map(|entry| entry.reason)
    }

    #[test]
    fn inventory_respects_include_exclude_and_default_ignores() {
        let inventory =
            discover(&project_root(), &fixture_contract()).expect("discovery must succeed");

        let files: Vec<&str> = inventory
            .files
            .iter()
            .map(|file| file.path.as_str())
            .collect();
        assert_eq!(
            files,
            [
                "crates/app/src/application/beta.rs",
                "crates/app/src/domain/alpha.rs",
                "crates/root.rs"
            ]
        );

        assert_eq!(
            reason_for_path(&inventory, "vendor"),
            Some(SkipReason::Excluded)
        );
        assert_eq!(
            reason_for_path(&inventory, "target"),
            Some(SkipReason::DefaultIgnored)
        );
        assert_eq!(
            reason_for_path(&inventory, "node_modules"),
            Some(SkipReason::DefaultIgnored)
        );
        assert_eq!(
            reason_for_path(&inventory, "dist"),
            Some(SkipReason::DefaultIgnored)
        );
        assert_eq!(
            reason_for_path(&inventory, "build"),
            Some(SkipReason::DefaultIgnored)
        );
        assert_eq!(
            reason_for_path(&inventory, ".venv"),
            Some(SkipReason::DefaultIgnored)
        );
        assert_eq!(
            reason_for_path(&inventory, "venv"),
            Some(SkipReason::DefaultIgnored)
        );
        for build_dir in [".next", "out", "coverage", ".turbo"] {
            assert_eq!(
                reason_for_path(&inventory, build_dir),
                Some(SkipReason::DefaultIgnored)
            );
        }
        assert_eq!(
            reason_for_path(&inventory, "notes.txt"),
            Some(SkipReason::NotIncluded)
        );
        assert_eq!(
            reason_for_path(&inventory, "crates/app/src/unmapped/gamma.txt"),
            Some(SkipReason::NotIncluded)
        );
    }

    #[test]
    fn extension_and_size_are_recorded() {
        let inventory =
            discover(&project_root(), &fixture_contract()).expect("discovery must succeed");
        let file = inventory
            .files
            .iter()
            .find(|file| file.path == "crates/root.rs")
            .expect("crates/root.rs must be included");

        assert_eq!(file.extension.as_deref(), Some("rs"));
        assert_eq!(
            file.size,
            fs::metadata(project_root().join("crates/root.rs"))
                .expect("fixture file must be readable")
                .len()
        );
    }

    #[test]
    fn contract_exclude_can_remove_an_included_directory() {
        let contract = parse_contract(
            r#"
schema_version = 1

[project]
name = "x"

[scan]
include = ["crates/**/*.rs"]
exclude = ["crates/app/src/application/**"]

[architecture]
style = "modular_monolith"
modules = []
"#,
        )
        .expect("contract must be valid");

        let inventory = discover(&project_root(), &contract).expect("discovery must succeed");

        assert!(
            inventory
                .files
                .iter()
                .all(|file| file.path != "crates/app/src/application/beta.rs")
        );
        assert_eq!(
            reason_for_path(&inventory, "crates/app/src/application"),
            Some(SkipReason::Excluded)
        );
    }

    #[test]
    fn missing_root_is_an_operational_error() {
        let missing = project_root().join("nao-existe");
        assert!(matches!(
            discover(&missing, &fixture_contract()),
            Err(DiscoveryError::Root { .. })
        ));
    }

    #[test]
    fn wildcard_supports_zero_or_more_components() {
        assert!(matches_pattern("crates/**/*.rs", "crates/root.rs"));
        assert!(matches_pattern(
            "crates/**/*.rs",
            "crates/app/src/domain/alpha.rs"
        ));
        assert!(!matches_pattern("crates/**/*.rs", "other/root.rs"));
        assert!(matches_pattern("*.rs", "root.rs"));
        assert!(!matches_pattern("*.rs", "dir/root.rs"));
    }

    #[test]
    fn relative_paths_use_forward_slashes() {
        let root = Path::new("projeto");
        assert_eq!(
            relative_path(root, &root.join("crates/app.rs")),
            "crates/app.rs"
        );
    }

    #[test]
    fn excluded_paths_follow_the_contract() {
        let contract = fixture_contract();
        assert!(is_excluded_path("vendor/x.rs", &contract));
        assert!(!is_excluded_path("crates/root.rs", &contract));
    }

    #[test]
    fn pattern_components_are_compared_literally_except_star() {
        assert!(matches_path_parts(
            &["crates", "**", "*.rs"],
            &["crates", "root.rs"]
        ));
        assert!(!matches_path_parts(
            &["crates", "*.rs"],
            &["other", "root.rs"]
        ));
        assert!(matches_pattern_component("*.rs", "root.rs"));
        assert!(matches_pattern_component("app*.rs", "application.rs"));
        assert!(!matches_pattern_component("*.rs", "dir"));
    }

    #[test]
    fn discovery_without_contract_uses_safe_defaults() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/projects/discovery_no_contract");
        let inventory = discover_without_contract(&root).expect("discovery must succeed");
        let files: Vec<&str> = inventory
            .files
            .iter()
            .map(|file| file.path.as_str())
            .collect();

        assert_eq!(
            files,
            vec![
                "script.py",
                "src/domain.rs",
                "src/lib.rs",
                "web/app.ts",
                "web/util.ts"
            ]
        );
        assert!(
            inventory.skipped.iter().any(|entry| {
                entry.path == "README.md" && entry.reason == SkipReason::NotIncluded
            })
        );
        assert!(
            inventory.skipped.iter().any(|entry| {
                entry.path == "target" && entry.reason == SkipReason::DefaultIgnored
            })
        );
    }

    #[test]
    fn scan_options_are_separate_from_architectural_rules() {
        let contract = fixture_contract();
        let options = ScanOptions::from_contract(&contract);

        assert_eq!(options.include, contract.scan.include);
        assert_eq!(options.exclude, contract.scan.exclude);
        assert!(
            ScanOptions::default()
                .include
                .iter()
                .any(|pattern| pattern == "**/*.rs")
        );
        assert!(
            ScanOptions::default()
                .include
                .iter()
                .any(|pattern| pattern == "**/*.py")
        );
    }
}
