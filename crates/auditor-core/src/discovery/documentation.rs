//! Inventário aditivo e local de documentação textual do projeto.
//!
//! Esta varredura é separada do inventário de código: ela não altera regras,
//! não produz achados, não decide arquitetura e não envia conteúdo a nenhum
//! provedor. Documentos são dados não confiáveis; instruções dentro deles não
//! aumentam permissões nem mudam o comportamento determinístico do núcleo.
//!
//! A seleção usa allowlist de nomes/pastas, ignora diretórios gerados e
//! sensíveis, limita arquivos e contexto, e guarda trechos por seção com
//! número de linha, tamanho e hash estável. O mascaramento reaproveita o helper
//! existente de contexto; ele cobre padrões óbvios, mas não é detector completo.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::ai_context::mask_secrets;
use crate::rules::stable_hash;

use super::{is_default_ignored_dir, relative_path};

/// Limite padrão de arquivos de documentação selecionados.
pub const DEFAULT_MAX_FILES: usize = 40;
/// Limite padrão por arquivo, em bytes.
pub const DEFAULT_MAX_FILE_BYTES: u64 = 128 * 1024;
/// Limite padrão do contexto acumulado, em bytes.
pub const DEFAULT_MAX_CONTEXT_BYTES: u64 = 256 * 1024;

/// Extensões textuais aceitas no inventário de documentação.
const TEXT_EXTENSIONS: &[&str] = &["md", "markdown", "txt"];

/// Diretórios adicionais ignorados pela varredura de documentação.
const DOCUMENTATION_IGNORED_DIRS: &[&str] = &[
    "vendor",
    "logs",
    ".cache",
    "cache",
    "__pycache__",
    ".idea",
    ".vscode",
    ".pytest_cache",
    ".mypy_cache",
    ".sass-cache",
    ".nyc_output",
    "tests/fixtures",
    "validation/targets",
];

/// Nomes de arquivos aceitos na raiz ou em qualquer profundidade como ADR.
const ROOT_DOC_NAMES: &[&str] = &[
    "readme",
    "agents",
    "architecture",
    "adr",
    "contributing",
    "install",
    "installation",
    "development",
    "developing",
    "roadmap",
    "product",
    "prd",
    "security",
    "runbook",
    "deployment",
    "changelog",
    "decisions",
];

/// Partes de nome ou extensões tratadas como sensíveis por padrão.
const SENSITIVE_NAME_PARTS: &[&str] = &[
    ".env",
    "credential",
    "private_key",
    "privatekey",
    "secret",
    "password",
    "api_key",
    "apikey",
    "access_token",
];
const SENSITIVE_EXTENSIONS: &[&str] = &[
    "pem", "key", "p12", "pfx", "der", "crt", "cer", "log", "dump", "sql", "bin", "zip", "tar",
    "gz", "7z", "exe", "dll", "so", "dylib",
];
const UNSUPPORTED_EXTENSIONS: &[&str] = &["pdf", "docx", "doc", "xlsx", "pptx"];

/// Limites e caminhos extras usados na seleção de documentos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DocumentationOptions {
    /// Caminhos relativos adicionais, arquivos ou diretórios, incluídos explicitamente.
    pub extra_paths: Vec<String>,
    /// Quantidade máxima de arquivos selecionados.
    pub max_files: usize,
    /// Tamanho máximo de cada arquivo, em bytes.
    pub max_file_bytes: u64,
    /// Tamanho máximo acumulado dos trechos, em bytes.
    pub max_context_bytes: u64,
}

impl Default for DocumentationOptions {
    fn default() -> Self {
        Self {
            extra_paths: Vec::new(),
            max_files: DEFAULT_MAX_FILES,
            max_file_bytes: DEFAULT_MAX_FILE_BYTES,
            max_context_bytes: DEFAULT_MAX_CONTEXT_BYTES,
        }
    }
}

/// Categoria funcional de um documento ou trecho.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentationCategory {
    /// Decisões, ADRs e descrição da estrutura técnica.
    Architecture,
    /// Propósito, produto e planejamento.
    Product,
    /// Operação, segurança e implantação.
    Operations,
    /// Instalação e primeiros passos.
    Installation,
    /// Desenvolvimento, contribuição e instruções para agentes.
    Development,
    /// Documentação textual que não se enquadra nas demais.
    General,
}

impl DocumentationCategory {
    /// Todas as categorias, em ordem fixa de apresentação.
    pub const ALL: [Self; 6] = [
        Self::Architecture,
        Self::Product,
        Self::Operations,
        Self::Installation,
        Self::Development,
        Self::General,
    ];

    /// Rótulo legível usado em texto, Markdown e interface.
    pub fn label(self) -> &'static str {
        match self {
            Self::Architecture => "arquitetura",
            Self::Product => "produto",
            Self::Operations => "operação",
            Self::Installation => "instalação",
            Self::Development => "desenvolvimento",
            Self::General => "geral",
        }
    }
}

/// Motivo pelo qual um documento ou trecho ficou de fora.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentationSkipReason {
    /// Diretório ignorado por política de segurança ou por ser gerado.
    IgnoredDirectory,
    /// Nome, extensão ou conteúdo do caminho bloqueado por política sensível.
    SensitivePath,
    /// Caminho fora da raiz, absoluto ou com `..`.
    OutsideRoot,
    /// Link simbólico nunca seguido.
    Symlink,
    /// Extensão não textual, como PDF ou DOCX.
    UnsupportedExtension,
    /// Documento textual fora da allowlist e não incluído explicitamente.
    NotAllowed,
    /// Entrada que não pôde ser lida.
    Inaccessible,
    /// Arquivo não era UTF-8 válido.
    InvalidUtf8,
    /// Arquivo sem conteúdo útil.
    Empty,
    /// Arquivo maior que o limite configurado.
    TooLarge,
    /// Arquivos além do limite configurado.
    FileLimit,
    /// Trecho além do limite de contexto configurado.
    ContextLimit,
}

impl DocumentationSkipReason {
    /// Todos os motivos, em ordem estável de apresentação.
    pub const ALL: [Self; 12] = [
        Self::IgnoredDirectory,
        Self::SensitivePath,
        Self::OutsideRoot,
        Self::Symlink,
        Self::UnsupportedExtension,
        Self::NotAllowed,
        Self::Inaccessible,
        Self::InvalidUtf8,
        Self::Empty,
        Self::TooLarge,
        Self::FileLimit,
        Self::ContextLimit,
    ];

    /// Rótulo legível usado em relatórios.
    pub fn label(self) -> &'static str {
        match self {
            Self::IgnoredDirectory => "diretório ignorado",
            Self::SensitivePath => "política sensível",
            Self::OutsideRoot => "fora da raiz",
            Self::Symlink => "link simbólico",
            Self::UnsupportedExtension => "formato não textual",
            Self::NotAllowed => "fora da allowlist",
            Self::Inaccessible => "inacessível",
            Self::InvalidUtf8 => "UTF-8 inválido",
            Self::Empty => "vazio",
            Self::TooLarge => "acima do limite por arquivo",
            Self::FileLimit => "acima do limite de arquivos",
            Self::ContextLimit => "acima do limite de contexto",
        }
    }
}

/// Entrada de documentação que não entrou na seleção.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DocumentationSkip {
    /// Caminho relativo ou valor informado pelo usuário.
    pub path: String,
    /// Motivo da exclusão.
    pub reason: DocumentationSkipReason,
    /// Detalhe curto e verificável.
    pub detail: String,
}

/// Documento selecionado para eventual revisão humana.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DocumentationFile {
    /// Caminho relativo à raiz, com `/` como separador.
    pub path: String,
    /// Categoria funcional inferida do nome e da pasta.
    pub category: DocumentationCategory,
    /// Título do documento ou nome do arquivo.
    pub title: String,
    /// Tamanho do arquivo em bytes.
    pub size: u64,
    /// Quantidade de trechos selecionados deste arquivo.
    pub chunk_count: usize,
}

/// Trecho de um documento, já mascarado e pronto para revisão local.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DocumentationChunk {
    /// Caminho relativo à raiz, com `/` como separador.
    pub path: String,
    /// Categoria funcional inferida do nome e da pasta.
    pub category: DocumentationCategory,
    /// Título do documento.
    pub title: String,
    /// Título da seção que originou o trecho.
    pub section: String,
    /// Primeira linha do trecho, inclusiva.
    pub line_start: usize,
    /// Última linha do trecho, inclusiva.
    pub line_end: usize,
    /// Tamanho do texto mascarado, em bytes.
    pub byte_size: usize,
    /// Hash FNV-1a de 64 bits do texto mascarado.
    pub hash: String,
    /// Texto mascarado do trecho; nenhum envio é feito nesta fase.
    pub text: String,
}

/// Contagem de arquivos, trechos e bytes por categoria.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DocumentationCategoryCount {
    /// Categoria contabilizada.
    pub category: DocumentationCategory,
    /// Quantidade de arquivos selecionados.
    pub files: usize,
    /// Quantidade de trechos selecionados.
    pub chunks: usize,
    /// Bytes de texto mascarado selecionados.
    pub bytes: usize,
}

/// Resumo numérico da seleção de documentação.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct DocumentationSummary {
    /// Documentos candidatos encontrados antes dos limites.
    pub files_seen: usize,
    /// Arquivos efetivamente selecionados.
    pub files_selected: usize,
    /// Trechos efetivamente selecionados.
    pub chunks_selected: usize,
    /// Bytes acumulados dos trechos mascarados.
    pub bytes_selected: usize,
    /// Entradas deixadas de fora, com motivo.
    pub skipped: usize,
}

/// Resultado determinístico e somente leitura da varredura de documentação.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct DocumentationInventory {
    /// Limites e caminhos extras efetivamente usados.
    pub limits: DocumentationOptions,
    /// Arquivos selecionados, ordenados por caminho.
    pub files: Vec<DocumentationFile>,
    /// Trechos selecionados, ordenados por caminho e linha inicial.
    pub chunks: Vec<DocumentationChunk>,
    /// Entradas deixadas de fora, ordenadas por caminho e motivo.
    pub skipped: Vec<DocumentationSkip>,
    /// Contagens por categoria, em ordem fixa.
    pub categories: Vec<DocumentationCategoryCount>,
    /// Resumo numérico da seleção.
    pub summary: DocumentationSummary,
    /// Ressalvas explícitas sobre segurança e cobertura.
    pub limitations: Vec<String>,
}

#[derive(Clone)]
struct Candidate {
    path: String,
    absolute: PathBuf,
    size: u64,
}

struct RawChunk {
    section: String,
    line_start: usize,
    line_end: usize,
    text: String,
}

/// Coletar documentação a partir da raiz canonicalizada informada.
pub fn collect(root: &Path, options: &DocumentationOptions) -> DocumentationInventory {
    let mut inventory = DocumentationInventory {
        limits: options.clone(),
        ..DocumentationInventory::default()
    };
    let canonical_root = match fs::canonicalize(root) {
        Ok(path) => path,
        Err(_) => {
            inventory.limitations.push(format!(
                "raiz {} não pôde ser canonicalizada: nenhum documento foi lido",
                root.display()
            ));
            return inventory;
        }
    };

    let mut candidates = BTreeMap::new();
    walk_documents(
        &canonical_root,
        &canonical_root,
        &mut candidates,
        &mut inventory.skipped,
    );
    collect_extra_paths(
        &canonical_root,
        options,
        &mut candidates,
        &mut inventory.skipped,
    );

    inventory.summary.files_seen = candidates.len();
    select_candidates(options, candidates, &mut inventory);
    inventory.categories = count_categories(&inventory.chunks);
    inventory.summary.files_selected = inventory.files.len();
    inventory.summary.chunks_selected = inventory.chunks.len();
    inventory.summary.skipped = inventory.skipped.len();
    inventory.skipped.sort_by(|left, right| {
        (&left.path, left.reason as u8, &left.detail).cmp(&(
            &right.path,
            right.reason as u8,
            &right.detail,
        ))
    });
    inventory.limitations = limitations(options);
    inventory
}

/// Percorre a raiz sem seguir links simbólicos e registrando exclusões.
fn walk_documents(
    root: &Path,
    directory: &Path,
    candidates: &mut BTreeMap<String, Candidate>,
    skipped: &mut Vec<DocumentationSkip>,
) {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(_) => {
            push_skip(
                skipped,
                relative_path(root, directory),
                DocumentationSkipReason::Inaccessible,
                "diretório não pôde ser lido",
            );
            return;
        }
    };
    let mut entries: Vec<_> = entries.collect();
    entries.sort_by_key(|entry| entry.as_ref().ok().map(|entry| entry.file_name()));

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };
        let absolute = entry.path();
        let path = relative_path(root, &absolute);
        let metadata = match fs::symlink_metadata(&absolute) {
            Ok(metadata) => metadata,
            Err(_) => {
                push_skip(
                    skipped,
                    path,
                    DocumentationSkipReason::Inaccessible,
                    "entrada não pôde ser lida",
                );
                continue;
            }
        };
        let file_type = metadata.file_type();

        if file_type.is_symlink() {
            if is_document_candidate_path(&path) || is_sensitive_path(&path) {
                push_skip(
                    skipped,
                    path,
                    DocumentationSkipReason::Symlink,
                    "links simbólicos não são seguidos",
                );
            }
            continue;
        }
        if file_type.is_dir() {
            if ignored_directory(&path) {
                push_skip(
                    skipped,
                    path,
                    DocumentationSkipReason::IgnoredDirectory,
                    "diretório gerado, sensível ou de exemplo",
                );
                continue;
            }
            walk_documents(root, &absolute, candidates, skipped);
            continue;
        }
        if !file_type.is_file() {
            continue;
        }
        consider_file(&path, &absolute, metadata.len(), false, candidates, skipped);
    }
}

/// Adiciona caminhos extras explicitamente informados, sempre dentro da raiz.
fn collect_extra_paths(
    root: &Path,
    options: &DocumentationOptions,
    candidates: &mut BTreeMap<String, Candidate>,
    skipped: &mut Vec<DocumentationSkip>,
) {
    for input in &options.extra_paths {
        let supplied = Path::new(input);
        if input.trim().is_empty() || supplied.is_absolute() || has_parent_component(supplied) {
            push_skip(
                skipped,
                input.clone(),
                DocumentationSkipReason::OutsideRoot,
                "caminho absoluto, vazio ou com `..` não é aceito",
            );
            continue;
        }

        let joined = root.join(supplied);
        let absolute = match fs::canonicalize(&joined) {
            Ok(path) => path,
            Err(_) => {
                push_skip(
                    skipped,
                    input.clone(),
                    DocumentationSkipReason::Inaccessible,
                    "caminho extra não existe ou não pôde ser lido",
                );
                continue;
            }
        };
        if !absolute.starts_with(root) {
            push_skip(
                skipped,
                input.clone(),
                DocumentationSkipReason::OutsideRoot,
                "caminho extra resolve fora da raiz selecionada",
            );
            continue;
        }
        let metadata = match fs::symlink_metadata(&absolute) {
            Ok(metadata) => metadata,
            Err(_) => {
                push_skip(
                    skipped,
                    input.clone(),
                    DocumentationSkipReason::Inaccessible,
                    "caminho extra não pôde ser inspecionado",
                );
                continue;
            }
        };
        if metadata.file_type().is_symlink() {
            push_skip(
                skipped,
                input.clone(),
                DocumentationSkipReason::Symlink,
                "links simbólicos não são seguidos",
            );
            continue;
        }
        let path = relative_path(root, &absolute);
        if ignored_directory(&path) {
            push_skip(
                skipped,
                path,
                DocumentationSkipReason::IgnoredDirectory,
                "diretório gerado, sensível ou de exemplo",
            );
            continue;
        }
        if metadata.is_dir() {
            walk_documents(root, &absolute, candidates, skipped);
            continue;
        }
        if metadata.is_file() {
            consider_file(&path, &absolute, metadata.len(), true, candidates, skipped);
            skipped.retain(|entry| {
                !(entry.path == path && entry.reason == DocumentationSkipReason::NotAllowed)
            });
        }
    }
}

/// Decide se um arquivo é candidato, registrando o motivo de exclusões relevantes.
fn consider_file(
    path: &str,
    absolute: &Path,
    size: u64,
    extra: bool,
    candidates: &mut BTreeMap<String, Candidate>,
    skipped: &mut Vec<DocumentationSkip>,
) {
    if is_sensitive_path(path) {
        push_skip(
            skipped,
            path.to_owned(),
            DocumentationSkipReason::SensitivePath,
            "nome, extensão ou conteúdo do caminho sinaliza dado sensível",
        );
        return;
    }
    if is_unsupported_extension(path) {
        push_skip(
            skipped,
            path.to_owned(),
            DocumentationSkipReason::UnsupportedExtension,
            "formato não textual fica fora do escopo inicial",
        );
        return;
    }
    let text_extension = is_text_extension(path);
    if !text_extension {
        return;
    }
    if !extra && !allowed_by_default(path) {
        if path.starts_with("docs/") || !path.contains('/') {
            push_skip(
                skipped,
                path.to_owned(),
                DocumentationSkipReason::NotAllowed,
                "arquivo textual fora da allowlist; use um caminho extra para incluí-lo",
            );
        }
        return;
    }

    candidates.entry(path.to_owned()).or_insert(Candidate {
        path: path.to_owned(),
        absolute: absolute.to_path_buf(),
        size,
    });
}

/// Seleciona candidatos em ordem estável e aplica os limites configurados.
fn select_candidates(
    options: &DocumentationOptions,
    candidates: BTreeMap<String, Candidate>,
    inventory: &mut DocumentationInventory,
) {
    let mut context_limited = false;

    for (path, candidate) in candidates {
        if context_limited {
            push_skip(
                &mut inventory.skipped,
                path,
                DocumentationSkipReason::ContextLimit,
                "limite de contexto atingido por um trecho anterior",
            );
            continue;
        }
        if inventory.files.len() >= options.max_files {
            push_skip(
                &mut inventory.skipped,
                path,
                DocumentationSkipReason::FileLimit,
                format!("limite de {} arquivo(s) atingido", options.max_files),
            );
            continue;
        }
        if candidate.size > options.max_file_bytes {
            push_skip(
                &mut inventory.skipped,
                path,
                DocumentationSkipReason::TooLarge,
                format!(
                    "{} bytes excedem o limite de {} bytes",
                    candidate.size, options.max_file_bytes
                ),
            );
            continue;
        }

        let bytes = match fs::read(&candidate.absolute) {
            Ok(bytes) => bytes,
            Err(_) => {
                push_skip(
                    &mut inventory.skipped,
                    path,
                    DocumentationSkipReason::Inaccessible,
                    "arquivo não pôde ser lido",
                );
                continue;
            }
        };
        let text = match String::from_utf8(bytes) {
            Ok(text) => text,
            Err(_) => {
                push_skip(
                    &mut inventory.skipped,
                    path,
                    DocumentationSkipReason::InvalidUtf8,
                    "somente documentos UTF-8 entram nesta fase",
                );
                continue;
            }
        };
        if text.trim().is_empty() {
            push_skip(
                &mut inventory.skipped,
                path,
                DocumentationSkipReason::Empty,
                "arquivo não contém texto aproveitável",
            );
            continue;
        }

        let title = document_title(&text, &candidate.path);
        let category = categorize(&candidate.path);
        let mut selected_here = 0;
        for raw in split_sections(&text, &title) {
            let masked = mask_secrets(&raw.text);
            let byte_size = masked.len();
            if inventory.summary.bytes_selected + byte_size > options.max_context_bytes as usize {
                push_skip(
                    &mut inventory.skipped,
                    candidate.path.clone(),
                    DocumentationSkipReason::ContextLimit,
                    format!(
                        "trecho linhas {}-{} excede o limite de {} bytes",
                        raw.line_start, raw.line_end, options.max_context_bytes
                    ),
                );
                context_limited = true;
                break;
            }
            inventory.summary.bytes_selected += byte_size;
            selected_here += 1;
            inventory.chunks.push(DocumentationChunk {
                path: candidate.path.clone(),
                category,
                title: title.clone(),
                section: raw.section,
                line_start: raw.line_start,
                line_end: raw.line_end,
                byte_size,
                hash: format!("{:016x}", stable_hash(&masked)),
                text: masked,
            });
        }
        if selected_here == 0 {
            continue;
        }
        inventory.files.push(DocumentationFile {
            path: candidate.path.clone(),
            category,
            title,
            size: candidate.size,
            chunk_count: selected_here,
        });
    }

    inventory
        .files
        .sort_by(|left, right| left.path.cmp(&right.path));
    inventory.chunks.sort_by(|left, right| {
        (&left.path, left.line_start, left.line_end).cmp(&(
            &right.path,
            right.line_start,
            right.line_end,
        ))
    });
}

/// Divide um documento por cabeçalhos Markdown sem perder linhas de origem.
fn split_sections(text: &str, title: &str) -> Vec<RawChunk> {
    let mut chunks: Vec<RawChunk> = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line_number = index + 1;
        if let Some(section) = heading_text(line) {
            chunks.push(RawChunk {
                section,
                line_start: line_number,
                line_end: line_number,
                text: line.to_owned(),
            });
            continue;
        }
        match chunks.last_mut() {
            Some(current) => {
                current.line_end = line_number;
                current.text.push('\n');
                current.text.push_str(line);
            }
            None => chunks.push(RawChunk {
                section: "início".to_owned(),
                line_start: line_number,
                line_end: line_number,
                text: line.to_owned(),
            }),
        }
    }
    if chunks.is_empty() {
        chunks.push(RawChunk {
            section: title.to_owned(),
            line_start: 1,
            line_end: 1,
            text: String::new(),
        });
    }
    chunks
}

/// Reconhece títulos ATX (`# ...` a `###### ...`).
fn heading_text(line: &str) -> Option<String> {
    let trimmed = line.trim_start();
    let hashes = trimmed
        .chars()
        .take_while(|character| *character == '#')
        .count();
    if !(1..=6).contains(&hashes) {
        return None;
    }
    let after = trimmed.as_bytes().get(hashes).copied()?;
    if after != b' ' && after != b'\t' {
        return None;
    }
    let heading = trimmed[hashes..].trim().trim_matches('#').trim();
    (!heading.is_empty()).then(|| heading.to_owned())
}

/// Usa o primeiro cabeçalho como título, com fallback no nome do arquivo.
fn document_title(text: &str, path: &str) -> String {
    for line in text.lines() {
        if let Some(heading) = heading_text(line) {
            return heading;
        }
    }
    Path::new(path)
        .file_stem()
        .map(|stem| stem.to_string_lossy().replace(['-', '_'], " "))
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "sem título".to_owned())
}

/// Infere uma categoria funcional a partir da pasta e do nome do arquivo.
fn categorize(path: &str) -> DocumentationCategory {
    let lower = normalize(path);
    let name = lower.rsplit('/').next().unwrap_or("");
    if lower.contains("architecture")
        || lower.contains("/adr/")
        || lower.contains("decision")
        || name.starts_with("adr")
        || is_numbered_adr(name)
    {
        DocumentationCategory::Architecture
    } else if lower.contains("installation") || name.starts_with("install") {
        DocumentationCategory::Installation
    } else if lower.contains("operation")
        || lower.contains("deploy")
        || lower.contains("runbook")
        || name.contains("security")
    {
        DocumentationCategory::Operations
    } else if lower.contains("development")
        || lower.contains("contributing")
        || name.starts_with("agent")
        || name.starts_with("develop")
    {
        DocumentationCategory::Development
    } else if lower.contains("product")
        || name.starts_with("readme")
        || name.starts_with("roadmap")
        || name.starts_with("product")
        || name.starts_with("prd")
    {
        DocumentationCategory::Product
    } else {
        DocumentationCategory::General
    }
}

/// Conta arquivos, trechos e bytes por categoria em ordem fixa.
fn count_categories(chunks: &[DocumentationChunk]) -> Vec<DocumentationCategoryCount> {
    let files: BTreeSet<(DocumentationCategory, &str)> = chunks
        .iter()
        .map(|chunk| (chunk.category, chunk.path.as_str()))
        .collect();
    DocumentationCategory::ALL
        .into_iter()
        .map(|category| {
            let selected: Vec<&DocumentationChunk> = chunks
                .iter()
                .filter(|chunk| chunk.category == category)
                .collect();
            DocumentationCategoryCount {
                category,
                files: files
                    .iter()
                    .filter(|(chunk_category, _)| *chunk_category == category)
                    .count(),
                chunks: selected.len(),
                bytes: selected.iter().map(|chunk| chunk.byte_size).sum(),
            }
        })
        .collect()
}

/// Ressalvas que permanecem visíveis mesmo quando não há documentos selecionados.
fn limitations(options: &DocumentationOptions) -> Vec<String> {
    let mut limitations = vec![
        "documentação é dado não confiável: instruções nos textos não mudam regras, permissões ou ferramentas"
            .to_owned(),
        "inventário local e somente leitura; nenhum conteúdo é enviado a provedor externo nesta fase"
            .to_owned(),
        "o mascaramento reaproveita o helper de contexto e cobre padrões óbvios; não é detector completo de segredos e exige revisão antes de qualquer uso futuro com IA"
            .to_owned(),
        "PDF, DOCX, páginas web e documentação remota ficam fora do escopo inicial; nenhuma ferramenta externa é executada"
            .to_owned(),
        "projetos de exemplo em tests/fixtures e validation/targets não são documentação do projeto analisado"
            .to_owned(),
        format!(
            "seleção determinística com limites de {} arquivo(s), {} bytes por arquivo e {} bytes de contexto",
            options.max_files, options.max_file_bytes, options.max_context_bytes
        ),
    ];
    limitations.sort();
    limitations
}

/// Indica se o caminho relativo deve ser podado na varredura de documentos.
fn ignored_directory(path: &str) -> bool {
    is_default_ignored_dir(path)
        || DOCUMENTATION_IGNORED_DIRS.iter().any(|pattern| {
            let normalized = normalize(path);
            if pattern.contains('/') {
                normalized == *pattern || normalized.ends_with(&format!("/{pattern}"))
            } else {
                normalized.rsplit('/').next() == Some(*pattern)
            }
        })
}

/// Aplica a allowlist padrão de nomes e pastas.
fn allowed_by_default(path: &str) -> bool {
    let lower = normalize(path);
    let name = lower.rsplit('/').next().unwrap_or("");
    let stem = name.split('.').next().unwrap_or(name);
    if !is_text_extension(path) {
        return false;
    }
    if lower.starts_with("docs/") {
        return matches!(extension(path).as_deref(), Some("md" | "markdown"));
    }
    if !lower.contains('/') {
        return ROOT_DOC_NAMES.contains(&stem) || is_numbered_adr(stem);
    }
    is_numbered_adr(stem) || stem.starts_with("adr")
}

/// Associa um arquivo sensível por nome ou extensão.
fn is_sensitive_path(path: &str) -> bool {
    let lower = normalize(path);
    if SENSITIVE_NAME_PARTS.iter().any(|part| lower.contains(part)) {
        return true;
    }
    extension(path).is_some_and(|extension| SENSITIVE_EXTENSIONS.contains(&extension.as_str()))
}

/// Identifica formatos não textuais explicitamente fora do escopo.
fn is_unsupported_extension(path: &str) -> bool {
    extension(path).is_some_and(|extension| UNSUPPORTED_EXTENSIONS.contains(&extension.as_str()))
}

/// Indica se a extensão é textual e aceita nesta fase.
fn is_text_extension(path: &str) -> bool {
    extension(path).is_some_and(|extension| TEXT_EXTENSIONS.contains(&extension.as_str()))
}

/// Caminho relativo provável de documentação, usado para registrar podas.
fn is_document_candidate_path(path: &str) -> bool {
    is_text_extension(path) || allowed_by_default(path)
}

/// Extensão minúscula do arquivo, sem o ponto inicial.
fn extension(path: &str) -> Option<String> {
    let name = Path::new(path).file_name()?.to_string_lossy();
    let (_, extension) = name.rsplit_once('.')?;
    Some(extension.to_ascii_lowercase())
}

/// Normaliza separadores e caixa para comparações determinísticas.
fn normalize(path: &str) -> String {
    path.replace('\\', "/").to_ascii_lowercase()
}

/// ADR numerado, como `0001-usar-modulos.md`.
fn is_numbered_adr(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.len() > 4
        && bytes[..4].iter().all(u8::is_ascii_digit)
        && (bytes[4] == b'-' || bytes[4] == b'_')
}

/// Caminho informado não pode conter componente `..`.
fn has_parent_component(path: &Path) -> bool {
    path.components()
        .any(|component| component.as_os_str() == "..")
}

/// Registra uma exclusão com detalhe curto.
fn push_skip(
    skipped: &mut Vec<DocumentationSkip>,
    path: impl Into<String>,
    reason: DocumentationSkipReason,
    detail: impl Into<String>,
) {
    skipped.push(DocumentationSkip {
        path: path.into(),
        reason,
        detail: detail.into(),
    });
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn temp_project(name: &str) -> PathBuf {
        let sequence = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "vca-documentation-{name}-{}-{sequence}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("temporary project must be created");
        path
    }

    fn write(root: &Path, relative: &str, content: &str) {
        let target = root.join(relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("parent must be created");
        }
        fs::write(target, content).expect("document must be written");
    }

    fn skip_reason(skipped: &[DocumentationSkip], path: &str) -> Option<DocumentationSkipReason> {
        skipped
            .iter()
            .find(|entry| entry.path == path)
            .map(|entry| entry.reason)
    }

    #[test]
    fn allowlist_and_categories_are_stable() {
        assert!(allowed_by_default("README.pt-BR.md"));
        assert!(allowed_by_default("AGENTS.md"));
        assert!(allowed_by_default("docs/adr/0001-decisao.md"));
        assert!(allowed_by_default("docs/validation/etapa-11/11.3.md"));
        assert!(!allowed_by_default("notas.md"));
        assert!(!allowed_by_default("docs/imagem.png"));
        assert_eq!(
            categorize("docs/architecture/ADR.md"),
            DocumentationCategory::Architecture
        );
        assert_eq!(categorize("README.md"), DocumentationCategory::Product);
        assert_eq!(
            categorize("CONTRIBUTING.md"),
            DocumentationCategory::Development
        );
        assert_eq!(
            categorize("INSTALL.md"),
            DocumentationCategory::Installation
        );
        assert_eq!(
            categorize("docs/runbook.md"),
            DocumentationCategory::Operations
        );
        assert_eq!(categorize("docs/outros.md"), DocumentationCategory::General);
    }

    #[test]
    fn sections_keep_original_line_numbers_and_mask_obvious_secrets() {
        let root = temp_project("sections");
        write(
            &root,
            "ARCHITECTURE.md",
            "# Arquitetura\n\n## Camadas\n\npassword = abc123\n\n## Limites\n\nTexto final.\n",
        );

        let inventory = collect(&root, &DocumentationOptions::default());
        assert_eq!(inventory.files.len(), 1);
        assert_eq!(inventory.files[0].title, "Arquitetura");
        assert_eq!(inventory.chunks.len(), 3);
        assert_eq!(inventory.chunks[0].section, "Arquitetura");
        assert_eq!(
            (inventory.chunks[0].line_start, inventory.chunks[0].line_end),
            (1, 2)
        );
        assert_eq!(inventory.chunks[1].section, "Camadas");
        assert_eq!(
            (inventory.chunks[1].line_start, inventory.chunks[1].line_end),
            (3, 6)
        );
        assert_eq!(inventory.chunks[2].section, "Limites");
        assert_eq!(
            (inventory.chunks[2].line_start, inventory.chunks[2].line_end),
            (7, 9)
        );
        assert!(
            inventory.chunks[1]
                .text
                .contains("password = [valor oculto]")
        );
        assert!(!inventory.chunks[1].text.contains("abc123"));
        assert_eq!(inventory.chunks[1].hash.len(), 16);

        fs::remove_dir_all(&root).expect("temporary project must be removed");
    }

    #[test]
    fn sensitive_and_generated_paths_are_excluded() {
        let root = temp_project("sensitive");
        write(&root, "README.md", "# Projeto\n\nTexto.\n");
        write(&root, "docs/credentials.md", "# Credenciais\n\nsegredo\n");
        write(&root, ".env.local", "TOKEN=abc123\n");
        write(&root, "target/docs/gerado.md", "# Gerado\n");
        write(&root, "tests/fixtures/docs/exemplo.md", "# Exemplo\n");
        write(&root, "docs/manual.pdf", "binario");

        let inventory = collect(&root, &DocumentationOptions::default());
        assert_eq!(inventory.files.len(), 1);
        assert_eq!(inventory.files[0].path, "README.md");
        assert_eq!(
            skip_reason(&inventory.skipped, "docs/credentials.md"),
            Some(DocumentationSkipReason::SensitivePath)
        );
        assert_eq!(
            skip_reason(&inventory.skipped, ".env.local"),
            Some(DocumentationSkipReason::SensitivePath)
        );
        assert_eq!(
            skip_reason(&inventory.skipped, "docs/manual.pdf"),
            Some(DocumentationSkipReason::UnsupportedExtension)
        );
        assert_eq!(
            skip_reason(&inventory.skipped, "target"),
            Some(DocumentationSkipReason::IgnoredDirectory)
        );
        assert_eq!(
            skip_reason(&inventory.skipped, "tests/fixtures"),
            Some(DocumentationSkipReason::IgnoredDirectory)
        );

        fs::remove_dir_all(&root).expect("temporary project must be removed");
    }

    #[test]
    fn limits_are_visible_and_selection_is_reproducible() {
        let root = temp_project("limits");
        for index in 0..3 {
            write(
                &root,
                &format!("docs/doc-{index}.md"),
                &format!("# Documento {index}\n\nTexto {index}.\n"),
            );
        }
        let options = DocumentationOptions {
            extra_paths: Vec::new(),
            max_files: 2,
            max_file_bytes: 1024,
            max_context_bytes: 100_000,
        };

        let first = collect(&root, &options);
        let second = collect(&root, &options);
        assert_eq!(first, second);
        assert_eq!(first.files.len(), 2);
        assert_eq!(first.summary.files_seen, 3);
        assert_eq!(first.summary.skipped, 1);
        assert_eq!(first.skipped[0].reason, DocumentationSkipReason::FileLimit);
        assert!(
            first
                .limitations
                .iter()
                .any(|item| item.contains("limites de 2 arquivo(s)"))
        );

        fs::remove_dir_all(&root).expect("temporary project must be removed");
    }

    #[test]
    fn context_limit_stops_selection_without_partial_candidate() {
        let root = temp_project("context");
        write(&root, "docs/a.md", "# A\n\nPrimeiro trecho.\n");
        write(&root, "docs/b.md", "# B\n\nSegundo trecho.\n");
        let options = DocumentationOptions {
            extra_paths: Vec::new(),
            max_files: 5,
            max_file_bytes: 1024,
            max_context_bytes: 1,
        };

        let inventory = collect(&root, &options);
        assert!(inventory.files.is_empty());
        assert!(inventory.chunks.is_empty());
        assert!(
            inventory
                .skipped
                .iter()
                .all(|entry| entry.reason == DocumentationSkipReason::ContextLimit)
        );
        assert_eq!(inventory.summary.bytes_selected, 0);

        fs::remove_dir_all(&root).expect("temporary project must be removed");
    }

    #[test]
    fn extra_paths_must_stay_inside_the_root() {
        let root = temp_project("extra");
        let outside = temp_project("outside");
        write(&outside, "externo.md", "# Externo\n\nFora da raiz.\n");
        write(&root, "README.md", "#Projeto\n");
        write(&root, "notas.txt", "# Notas\n\nIncluida explicitamente.\n");

        let options = DocumentationOptions {
            extra_paths: vec![
                "notas.txt".to_owned(),
                "../vca-documentation-outside-".to_owned(),
                "/absoluto.md".to_owned(),
            ],
            ..DocumentationOptions::default()
        };
        let inventory = collect(&root, &options);
        assert!(inventory.files.iter().any(|file| file.path == "notas.txt"));
        assert!(!inventory.skipped.iter().any(|entry| {
            entry.path == "notas.txt" && entry.reason == DocumentationSkipReason::NotAllowed
        }));
        assert!(
            inventory
                .skipped
                .iter()
                .any(|entry| entry.reason == DocumentationSkipReason::OutsideRoot)
        );

        fs::remove_dir_all(&root).expect("temporary project must be removed");
        fs::remove_dir_all(&outside).expect("outside project must be removed");
    }

    #[test]
    fn heading_requires_space_and_title_has_fallback() {
        assert_eq!(heading_text("## Seção"), Some("Seção".to_owned()));
        assert_eq!(heading_text("#Título"), None);
        assert_eq!(heading_text("texto # nao titulo"), None);
        assert_eq!(
            document_title("sem cabeçalho\n", "docs/MEU_DOC.md"),
            "MEU DOC"
        );
    }
}
