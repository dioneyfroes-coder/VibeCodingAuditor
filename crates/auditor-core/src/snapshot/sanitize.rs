//! Normalização de caminhos relativos e sanitização determinística de textos livres.
//!
//! Nenhuma regra aqui depende de regex, IA, relógio ou locale. Caminhos nunca
//! preservam barras invertidas nem prefixos absolutos; textos livres passam por
//! `mask_secrets`, remoção da raiz absoluta e remoção de posições `:linha`.

use std::path::Path;

use crate::ai_context::mask_secrets;

use super::SnapshotError;

/// Categoria estrutural esperada de um caminho serializado no snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathKind {
    /// Caminho relativo de arquivo: não pode ser `"."` nem terminar em `/`.
    File,
    /// Caminho relativo de diretório: permite `"."` para a própria raiz lógica.
    Directory,
    /// Padrão glob relativo (por exemplo `src/**` ou `**`), sem saída da raiz.
    /// Metacaracteres glob (`*`, `?`, `[`, `{`) são permitidos livremente.
    Pattern,
}

/// Normaliza separadores (`\` -> `/`) e valida o caminho para construção.
///
/// Rejeita caminhos absolutos POSIX, UNC, drive Windows (`C:`/`C:` no 2º byte),
/// segmentos vazios internos/finais, `.` fora da raiz lógica e `..`.
pub fn normalize_path(value: &str, kind: PathKind) -> Result<String, SnapshotError> {
    normalize_path_for(value, kind, "path")
}

/// Igual a `normalize_path`, informando o campo lógico no erro de validação.
pub(crate) fn normalize_path_for(
    value: &str,
    kind: PathKind,
    field: &str,
) -> Result<String, SnapshotError> {
    let normalized = value.replace('\\', "/");
    validate_normalized(&normalized, kind, field)?;
    Ok(normalized)
}

/// Valida que um caminho já serializado está canônico (sem `\` e sem absolutos).
///
/// Diferente de `normalize_path`, não reescreve a entrada: JSON que traz `\` é
/// rejeitado para que caminho persistido e hash canônico nunca divirjam.
pub fn validate_path(value: &str, kind: PathKind) -> Result<(), SnapshotError> {
    validate_path_for(value, kind, "path")
}

/// Igual a `validate_path`, informando o campo lógico no erro de validação.
pub(crate) fn validate_path_for(
    value: &str,
    kind: PathKind,
    field: &str,
) -> Result<(), SnapshotError> {
    if value.contains('\\') {
        return Err(path_error(
            value,
            field,
            "caminho serializado contém barra invertida; use `/`",
        ));
    }
    validate_normalized(value, kind, field)
}

fn validate_normalized(value: &str, kind: PathKind, field: &str) -> Result<(), SnapshotError> {
    if value.is_empty() {
        return Err(path_error(value, field, "caminho vazio"));
    }
    if value.chars().any(char::is_control) {
        return Err(path_error(
            value,
            field,
            "caminho contém caractere de controle",
        ));
    }
    let bytes = value.as_bytes();
    if value.starts_with('/') {
        return Err(path_error(
            value,
            field,
            "caminho absoluto ou UNC não é permitido (esperado caminho relativo)",
        ));
    }
    if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
        return Err(path_error(
            value,
            field,
            "caminho com letra de unidade não é relativo",
        ));
    }
    if kind == PathKind::Directory && value == "." {
        return Ok(());
    }
    for segment in value.split('/') {
        if segment.is_empty() {
            return Err(path_error(
                value,
                field,
                "segmento vazio (barra duplicada, inicial ou final) não é canônico",
            ));
        }
        if segment == ".." {
            return Err(path_error(value, field, "segmento `..` não é permitido"));
        }
        if segment == "." {
            return Err(path_error(
                value,
                field,
                "segmento `.` só é permitido como caminho inteiro em diretório",
            ));
        }
    }
    Ok(())
}

fn path_error(value: &str, field: &str, reason: &str) -> SnapshotError {
    SnapshotError::InvalidField {
        field: field.to_owned(),
        reason: format!("caminho `{value}` inválido: {reason}"),
    }
}

/// Sanitiza texto livre (limitações, alvos, detalhes de hipóteses) de forma estável.
///
/// Ordem fixa das etapas:
/// 1. `mask_secrets` (atribuições sensíveis, bearer, chaves AWS, PEM, `user:pass` em URL);
/// 2. junção de linhas com espaço (snapshot guarda frases de uma linha só);
/// 3. substituição da raiz absoluta (formas canônica, sem prefixo `\\?\` e com `/`) por `.`;
/// 4. remoção de referências de posição `:NN` / `:NN:NN` após caminho (preserva portas
///    em URLs com `://` e preserva `manifest:...` por não serem dígitos);
/// 5. redação de eventuais caminhos absolutos Windows/UNC remanescentes e troca de `\` por `/`.
pub fn sanitize_text(text: &str, absolute_root: Option<&Path>) -> String {
    let masked = mask_secrets(text).replace('\n', " ");
    let with_root = match absolute_root {
        Some(root) => replace_root_variants(&masked, root),
        None => masked,
    };
    let without_expressions = redact_quoted_expressions(&with_root);
    let without_positions = strip_line_positions(&without_expressions);
    let without_absolute = redact_absolute_tokens(&without_positions);
    let without_control: String = without_absolute
        .chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect();
    without_control
        .replace('\\', "/")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn replace_root_variants(text: &str, root: &Path) -> String {
    let raw = root.to_string_lossy().replace('\\', "/");
    let stripped = raw.strip_prefix("//?/").unwrap_or(&raw).to_owned();
    let native = root.to_string_lossy().to_string();
    let native_verbatim = native.strip_prefix(r"\\?\").unwrap_or(&native).to_owned();

    let mut variants = vec![raw, stripped, native, native_verbatim];
    variants.retain(|variant| !variant.is_empty() && variant != ".");
    variants.sort_by(|left, right| right.len().cmp(&left.len()).then_with(|| left.cmp(right)));
    variants.dedup();

    let mut result = text.to_owned();
    for variant in variants {
        result = result.replace(&variant, ".");
    }
    result
}

/// Remove `:12` e `:12:3` associados a caminhos sem tocar em `http://host:8080/api` ou `manifest:x`.
fn strip_line_positions(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    let mut index = 0_usize;
    while index < bytes.len() {
        if bytes[index] != b':' {
            index += 1;
            continue;
        }
        let digits_start = index + 1;
        let mut cursor = digits_start;
        while cursor < bytes.len() && bytes[cursor].is_ascii_digit() {
            cursor += 1;
        }
        if cursor == digits_start {
            index += 1;
            continue;
        }
        let mut token_start = index;
        while token_start > 0 {
            let previous = bytes[token_start - 1];
            if previous.is_ascii_whitespace() || matches!(previous, b'(' | b'[') {
                break;
            }
            token_start -= 1;
        }
        let token = &text[token_start..index];
        let next_is_slash = cursor < bytes.len() && bytes[cursor] == b'/';
        let looks_like_position = !token.is_empty()
            && !token.contains("://")
            && (token.contains('.')
                || token.contains('/')
                || token.bytes().all(|byte| byte.is_ascii_digit()));

        if looks_like_position && !next_is_slash {
            ranges.push((index, cursor));
        }
        index = cursor;
    }

    let mut result = String::with_capacity(text.len());
    let mut cursor = 0_usize;
    for (start, end) in ranges {
        if start < cursor {
            continue;
        }
        result.push_str(&text[cursor..start]);
        cursor = end;
    }
    result.push_str(&text[cursor..]);
    result
}

/// Substitui tokens que ainda começam com drive Windows (`C:/...`) ou UNC (`//server/...`).
fn redact_absolute_tokens(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for token in text.split(' ') {
        let normalized = token.replace('\\', "/");
        let trimmed_punct = normalized.trim_start_matches(['(', '[', '"', '\'']);
        let bytes = trimmed_punct.as_bytes();
        let is_drive = bytes.len() >= 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && bytes[2] == b'/';
        let is_unc = trimmed_punct.len() > 2
            && trimmed_punct.starts_with("//")
            && trimmed_punct.as_bytes()[2].is_ascii_alphanumeric();
        if !out.is_empty() {
            out.push(' ');
        }
        if is_drive || is_unc {
            out.push_str("<caminho-absoluto-oculto>");
        } else {
            out.push_str(token);
        }
    }
    out
}

/// Substitui `'...'` por `'<expressão oculta>'` quando introduzido por `expressão`/`dinâmica`.
///
/// Cobre as limitações de `integrations.rs` que citam expressões cruas entre aspas
/// simples (`expressão '{expr}'`, `URL dinâmica '{expr}'`, `expressão dinâmica '{expr}'`).
fn redact_quoted_expressions(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut cursor = 0_usize;
    let mut index = 0_usize;
    while index < bytes.len() {
        if bytes[index] != b'\'' {
            index += 1;
            continue;
        }
        let Some(relative_end) = text[index + 1..].find('\'') else {
            break;
        };
        let end = index + 1 + relative_end;
        let prefix = &text[..index];
        let mut words = prefix.split_whitespace().rev();
        let last_word = words.next().unwrap_or("");
        let triggered = matches!(last_word, "expressão" | "dinâmica");
        if triggered {
            out.push_str(&text[cursor..index]);
            out.push_str("'<expressão oculta>'");
            cursor = end + 1;
        }
        index = end + 1;
    }
    out.push_str(&text[cursor..]);
    out
}

/// Remove query string e fragmento de alvos HTTP (voláteis e porta potencial de segredo).
pub fn strip_url_query(target: &str) -> String {
    let cut = target
        .char_indices()
        .find(|(_, ch)| *ch == '?' || *ch == '#')
        .map_or(target.len(), |(index, _)| index);
    target[..cut].trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_normalization_accepts_relative_forms_and_rejects_escapes() {
        assert_eq!(
            normalize_path(r"src\domain\mod.rs", PathKind::File).expect("relative"),
            "src/domain/mod.rs"
        );
        assert_eq!(
            normalize_path(".", PathKind::Directory).expect("dot dir"),
            "."
        );
        for bad in [
            "/abs/a.rs",
            r"C:\abs\a.rs",
            "C:/abs/a.rs",
            r"\\server\share\a.rs",
            "../a.rs",
            "src/../a.rs",
            "src//a.rs",
            "src/a.rs/",
            "./src/a.rs",
            ".",
            "",
        ] {
            assert!(
                validate_path(bad, PathKind::File).is_err(),
                "deveria rejeitar {bad:?}"
            );
        }
        assert!(validate_path(".", PathKind::Directory).is_ok());
        assert!(validate_path("src\\a.rs", PathKind::File).is_err());
        assert!(validate_path("src/**", PathKind::Pattern).is_ok());
        assert!(validate_path("**", PathKind::Pattern).is_ok());
        assert!(validate_path("{src,tests}/**", PathKind::Pattern).is_ok());
        assert!(validate_path("app/[slug]/**", PathKind::Pattern).is_ok());
        assert!(validate_path("../**", PathKind::Pattern).is_err());
    }

    #[test]
    fn sanitize_masks_secrets_roots_and_line_positions() {
        let root = Path::new(r"C:\Users\ana\meu projeto");
        let text = "C:\\Users\\ana\\meu projeto\\src\\a.ts:12 falhou api_key = \"segredo-valor\" e http://u:p@localhost:8080/x e manifest:package.json";
        let clean = sanitize_text(text, Some(root));
        assert!(!clean.contains("segredo-valor"), "segredo vazou: {clean}");
        assert!(!clean.contains("u:p"), "credencial de URL vazou: {clean}");
        assert!(!clean.contains(r"C:\"), "raiz absoluta vazou: {clean}");
        assert!(!clean.contains(":12 "), "linha vazou: {clean}");
        assert!(
            clean.contains("manifest:package.json"),
            "manifesto alterado: {clean}"
        );
        assert!(
            clean.contains("localhost:8080"),
            "porta de URL alterada: {clean}"
        );

        let positions = sanitize_text("src/a.rs:12:3 e src/b.py:9 (destino)", None);
        assert!(
            !positions.contains(":12"),
            "posição dupla vazou: {positions}"
        );
        assert!(
            !positions.contains(":9 "),
            "posição com parêntese vazou: {positions}"
        );
    }

    #[test]
    fn redacts_quoted_dynamic_expressions_in_limitations() {
        let raw = "./src/a.ts:42 — expressão 'minhaVariavelSecreta(1)' fora; fetch com URL dinâmica 'base + id' não foi associado";
        let clean = sanitize_text(raw, None);
        assert!(
            !clean.contains("minhaVariavelSecreta"),
            "expressão vazou: {clean}"
        );
        assert!(!clean.contains("base + id"), "URL dinâmica vazou: {clean}");
        assert_eq!(
            clean,
            "./src/a.ts — expressão '<expressão oculta>' fora; fetch com URL dinâmica '<expressão oculta>' não foi associado"
        );
    }
}
