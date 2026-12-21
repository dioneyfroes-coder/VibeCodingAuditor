//! Reconhecimento determinístico de responsabilidades prováveis por diretório.
//!
//! O módulo lê apenas nomes de diretórios e sinais locais já disponíveis no
//! inventário/análise textual. Ele não aprova arquitetura, não cria contrato,
//! não gera `rule_id` e não transforma observação em achado. Nomes de diretório
//! são pistas fracas quando isolados; evidências internas podem corroborar ou
//! enfraquecer a sugestão.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Serialize;

use super::components::ComponentConfidence;

/// Detalhe usado quando o nome sozinho não tem corroboração interna.
const NAME_ONLY_DETAIL: &str =
    "nome de diretório sugere responsabilidade, mas não houve corroboração interna suficiente";

/// Responsabilidade sugerida para um diretório observado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DirectoryResponsibility {
    /// Caminho relativo do diretório, a partir da raiz do projeto.
    pub path: String,
    /// Responsabilidades candidatas, em ordem estável.
    pub candidates: Vec<String>,
    /// Confiança qualitativa da sugestão.
    pub confidence: ComponentConfidence,
    /// Explicação determinística da confiança.
    pub confidence_detail: String,
    /// Evidências curtas e verificáveis.
    pub evidence: Vec<String>,
    /// Ressalvas locais.
    pub limitations: Vec<String>,
}

/// Resultado agregado para um componente.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ResponsibilityRecognition {
    /// Responsabilidades por diretório.
    pub directories: Vec<DirectoryResponsibility>,
    /// Limitações gerais do reconhecimento.
    pub limitations: Vec<String>,
}

#[derive(Clone, Copy)]
struct ResponsibilityRule {
    canonical: &'static str,
    aliases: &'static [&'static str],
    keywords: &'static [&'static str],
}

const RULES: &[ResponsibilityRule] = &[
    ResponsibilityRule {
        canonical: "domínio",
        aliases: &["domain", "core", "business"],
        keywords: &[
            "entity",
            "entities",
            "aggregate",
            "valueobject",
            "vo",
            "policy",
        ],
    },
    ResponsibilityRule {
        canonical: "aplicação",
        aliases: &["application", "usecases", "usecase", "services"],
        keywords: &["usecase", "service", "command", "query", "handler"],
    },
    ResponsibilityRule {
        canonical: "funcionalidades",
        aliases: &["features", "modules"],
        keywords: &["feature", "module"],
    },
    ResponsibilityRule {
        canonical: "modelos",
        aliases: &["models", "entities", "valueobjects", "dto", "schemas"],
        keywords: &["model", "entity", "schema", "dto"],
    },
    ResponsibilityRule {
        canonical: "tipos",
        aliases: &["types", "interfaces"],
        keywords: &["interface", "type", "enum", "struct"],
    },
    ResponsibilityRule {
        canonical: "infraestrutura",
        aliases: &[
            "infrastructure",
            "infra",
            "adapters",
            "ports",
            "repositories",
            "persistence",
            "database",
            "db",
            "integrations",
        ],
        keywords: &[
            "repository",
            "adapter",
            "database",
            "db",
            "client",
            "http",
            "sql",
        ],
    },
    ResponsibilityRule {
        canonical: "apresentação",
        aliases: &[
            "frontend",
            "web",
            "client",
            "ui",
            "components",
            "pages",
            "views",
            "layouts",
            "hooks",
            "styles",
            "assets",
        ],
        keywords: &[
            "component",
            "view",
            "page",
            "hook",
            "css",
            "style",
            "jsx",
            "tsx",
            "html",
        ],
    },
    ResponsibilityRule {
        canonical: "backend",
        aliases: &[
            "backend",
            "server",
            "api",
            "routes",
            "controllers",
            "handlers",
            "middleware",
        ],
        keywords: &[
            "controller",
            "route",
            "router",
            "handler",
            "middleware",
            "endpoint",
            "server",
        ],
    },
    ResponsibilityRule {
        canonical: "compartilhado",
        aliases: &[
            "shared",
            "common",
            "utils",
            "helpers",
            "config",
            "constants",
            "lib",
        ],
        keywords: &["util", "helper", "shared", "common", "config", "constant"],
    },
];

/// Reconhece responsabilidades prováveis em diretórios de um componente.
pub fn recognize(files: &[&str], texts: &BTreeMap<&str, String>) -> ResponsibilityRecognition {
    let mut directories: BTreeSet<String> = BTreeSet::new();
    for file in files {
        let path = Path::new(file);
        let mut current = String::new();
        let Some(parent) = path.parent() else {
            continue;
        };
        for component in parent.components() {
            let part = component.as_os_str().to_string_lossy();
            if part.is_empty() || part == "." {
                continue;
            }
            if current.is_empty() {
                current.push_str(&part);
            } else {
                current.push('/');
                current.push_str(&part);
            }
            directories.insert(current.clone());
        }
    }
    let mut observations = Vec::new();
    let mut limitations = BTreeSet::new();
    for directory in directories {
        let Some(observation) = observe_directory(&directory, files, texts, &mut limitations)
        else {
            continue;
        };
        observations.push(observation);
    }

    ResponsibilityRecognition {
        directories: observations,
        limitations: limitations.into_iter().collect(),
    }
}

fn observe_directory(
    directory: &str,
    files: &[&str],
    texts: &BTreeMap<&str, String>,
    limitations: &mut BTreeSet<String>,
) -> Option<DirectoryResponsibility> {
    let name = directory.rsplit('/').next().unwrap_or(directory);
    let normalized = normalize_name(name);
    let mut candidates: BTreeSet<&'static str> = BTreeSet::new();
    let mut evidence = Vec::new();

    for rule in RULES {
        if rule.aliases.iter().any(|alias| *alias == normalized) {
            candidates.insert(rule.canonical);
            evidence.push(format!("nome do diretório: {name}"));
        }
    }
    if candidates.is_empty() {
        return None;
    }

    let files_in_dir: Vec<&str> = files
        .iter()
        .copied()
        .filter(|file| path_under_dir(directory, file))
        .collect();
    if files_in_dir.is_empty() {
        return None;
    }

    let mut internal_signals: BTreeSet<String> = BTreeSet::new();
    let mut conflicting = BTreeSet::new();

    for file in &files_in_dir {
        let lower = file.to_ascii_lowercase();
        let ext = Path::new(file)
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("");
        if candidates.contains("tipos") {
            if matches!(ext, "d.ts" | "ts" | "tsx" | "rs" | "py") {
                internal_signals.insert(format!("arquivo de tipos/declarações: {file}"));
            }
            if ext == "ts" || ext == "tsx" || lower.ends_with(".d.ts") {
                internal_signals.insert(format!("extensão compatível com tipos: {file}"));
            }
            if has_model_like_content(texts.get(file)) {
                conflicting.insert(
                    "conflito: conteúdo sugere modelo/domínio, não apenas tipos".to_owned(),
                );
            }
        }
        if candidates.contains("modelos") {
            if has_model_like_content(texts.get(file)) {
                internal_signals.insert(format!("conteúdo compatível com modelos: {file}"));
            }
            if has_orm_like_content(texts.get(file)) {
                internal_signals.insert(format!("sinal de ORM/persistência: {file}"));
                conflicting.insert(
                    "conflito: modelos podem ser de persistência, não apenas domínio".to_owned(),
                );
            }
            if ext == "tsx" || ext == "jsx" {
                conflicting.insert(
                    "modelos em arquivo de UI podem ter responsabilidade diferente".to_owned(),
                );
            }
        }
        if candidates.contains("domínio") && has_model_like_content(texts.get(file)) {
            internal_signals.insert(format!("conteúdo compatível com domínio: {file}"));
        }
        if candidates.contains("apresentação")
            && matches!(ext, "tsx" | "jsx" | "css" | "scss" | "html")
        {
            internal_signals.insert(format!("extensão de apresentação: {file}"));
        }
        if candidates.contains("backend") && has_backend_like_content(texts.get(file)) {
            internal_signals.insert(format!("conteúdo compatível com backend: {file}"));
        }
        if candidates.contains("infraestrutura")
            && (has_orm_like_content(texts.get(file)) || has_backend_like_content(texts.get(file)))
        {
            internal_signals.insert(format!("conteúdo compatível com infraestrutura: {file}"));
        }
    }

    // corroboration by sibling files/import-like keywords in texts
    for (path, text) in texts {
        if !path_under_dir(directory, path) {
            continue;
        }
        let lower = text.to_ascii_lowercase();
        for rule in RULES {
            if !candidates.contains(rule.canonical) {
                continue;
            }
            if rule
                .keywords
                .iter()
                .any(|keyword| lower.contains(&keyword.to_ascii_lowercase()))
            {
                internal_signals.insert(format!("palavra-chave em {path}: {}", rule.canonical));
            }
        }
    }

    evidence.extend(internal_signals.iter().take(5).cloned());
    let has_internal = !internal_signals.is_empty();
    let has_conflict = !conflicting.is_empty();

    let (confidence, confidence_detail) = if has_conflict {
        limitations.insert(format!(
            "diretório {directory}: evidências conflitantes; responsabilidade mantida como sugestão ambígua"
        ));
        (
            ComponentConfidence::Baixa,
            "nome e conteúdo interno apontam responsabilidades conflitantes; revisão humana necessária"
                .to_owned(),
        )
    } else if has_internal {
        (
            ComponentConfidence::Media,
            "nome do diretório corroborado por sinais internos locais".to_owned(),
        )
    } else {
        (ComponentConfidence::Baixa, NAME_ONLY_DETAIL.to_owned())
    };

    let mut local_limitations: Vec<String> = conflicting.into_iter().collect();
    if !has_internal {
        local_limitations
            .push("nenhum sinal interno corroborou o nome; sugestão é fraca".to_owned());
    }
    local_limitations.sort();
    local_limitations.dedup();
    sort_dedup(&mut evidence);

    Some(DirectoryResponsibility {
        path: directory.to_owned(),
        candidates: candidates.into_iter().map(str::to_owned).collect(),
        confidence,
        confidence_detail,
        evidence,
        limitations: local_limitations,
    })
}

/// Responsabilidade canônica sugerida apenas pelo nome, sem ler conteúdo.
///
/// Usado pelo reconhecedor de padrões para ligar um destino de importação a
/// uma responsabilidade já observada. A decisão continua sendo uma sugestão:
/// nenhum nome isolado sustenta confiança alta.
pub fn canonical_for_name(name: &str) -> Option<&'static str> {
    let normalized = normalize_name(name);
    RULES
        .iter()
        .find(|rule| rule.aliases.iter().any(|alias| *alias == normalized))
        .map(|rule| rule.canonical)
}

fn normalize_name(name: &str) -> String {
    name.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

fn path_under_dir(directory: &str, file: &str) -> bool {
    file == directory
        || file
            .strip_prefix(directory)
            .is_some_and(|rest| rest.starts_with('/'))
}

fn has_model_like_content(text: Option<&String>) -> bool {
    let Some(text) = text else {
        return false;
    };
    let lower = text.to_ascii_lowercase();
    [
        "struct ",
        "class ",
        "interface ",
        "type ",
        "enum ",
        "dataclass",
        "model",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn has_orm_like_content(text: Option<&String>) -> bool {
    let Some(text) = text else {
        return false;
    };
    let lower = text.to_ascii_lowercase();
    [
        "sequelize",
        "typeorm",
        "prisma",
        "sqlalchemy",
        "entity(",
        "@entity",
        "table(",
        "mongoose",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn has_backend_like_content(text: Option<&String>) -> bool {
    let Some(text) = text else {
        return false;
    };
    let lower = text.to_ascii_lowercase();
    [
        "router",
        "controller",
        "app.get(",
        "app.post(",
        "fastify",
        "express",
        "request",
        "response",
        "middleware",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

fn sort_dedup(values: &mut Vec<String>) {
    values.sort();
    values.dedup();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_texts<'a>(entries: &'a [(&'a str, &'a str)]) -> BTreeMap<&'a str, String> {
        entries
            .iter()
            .map(|(path, text)| (*path, (*text).to_owned()))
            .collect()
    }

    #[test]
    fn normalizes_common_name_variants() {
        assert_eq!(normalize_name("Value-Objects"), "valueobjects");
        assert_eq!(normalize_name("use_cases"), "usecases");
    }

    #[test]
    fn directory_name_alone_has_low_confidence() {
        let files = ["src/domain/user.rs"];
        let texts = BTreeMap::new();
        let result = recognize(&files, &texts);
        let domain = result
            .directories
            .iter()
            .find(|item| item.path == "src/domain")
            .expect("domain directory should be observed");
        assert_eq!(domain.confidence, ComponentConfidence::Baixa);
        assert!(domain.candidates.iter().any(|c| c == "domínio"));
        assert!(domain.confidence_detail.contains("nome de diretório"));
    }

    #[test]
    fn canonical_name_mapping_reuses_the_same_vocabulary() {
        assert_eq!(canonical_for_name("domain"), Some("domínio"));
        assert_eq!(canonical_for_name("use_cases"), Some("aplicação"));
        assert_eq!(canonical_for_name("adapters"), Some("infraestrutura"));
        assert_eq!(canonical_for_name("unrelated"), None);
    }

    #[test]
    fn internal_content_can_corroborate_responsibility() {
        let files = ["src/domain/user.rs"];
        let texts = sample_texts(&[("src/domain/user.rs", "pub struct User { id: String }")]);
        let result = recognize(&files, &texts);
        let domain = result
            .directories
            .iter()
            .find(|item| item.path == "src/domain")
            .expect("domain directory should be observed");
        assert_eq!(domain.confidence, ComponentConfidence::Media);
        assert!(domain.evidence.iter().any(|e| e.contains("user.rs")));
    }

    #[test]
    fn conflicting_evidence_stays_ambiguous() {
        let files = ["src/models/user.ts"];
        let texts = sample_texts(&[(
            "src/models/user.ts",
            "import { Entity } from 'typeorm'; export class User { }",
        )]);
        let result = recognize(&files, &texts);
        let models = result
            .directories
            .iter()
            .find(|item| item.path == "src/models")
            .expect("models directory should be observed");
        assert_eq!(models.confidence, ComponentConfidence::Baixa);
        assert!(
            models
                .limitations
                .iter()
                .any(|line| line.contains("conflit"))
        );
    }
}
