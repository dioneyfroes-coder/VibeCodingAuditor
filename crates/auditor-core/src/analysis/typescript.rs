//! Analisador determinístico de importações TypeScript e JavaScript.
//!
//! O scanner não executa código, não usa crate de regex e não adiciona
//! dependências. Aliases vêm do contexto determinístico lido de `tsconfig*.json`
//! local, sem `node_modules` e sem extends por pacote externo. Comentários, strings, template literals e regex
//! são mascarados em um documento contínuo; declarações são limitadas pela
//! profundidade de parênteses, colchetes e chaves. Assim um `import` multilinha
//! é uma única declaração, enquanto `import.meta` não consome literais de outras
//! instruções. Qualquer construção que não pode ser resolvida com segurança
//! vira limitação ou item de revisão, nunca conclusão inventada.

use std::collections::{BTreeSet, HashSet};
use std::path::{Component, Path};

use super::{
    AnalysisRecorder, DependencyKind, EdgeLocation, FileAnalysisInput, Module, ReviewItem,
    ReviewReason, find_word, is_word_char, record_external_package,
};
use crate::contract::Contract;
use crate::discovery::matches_pattern;
use crate::resolution::{AliasResolution, ResolutionContext};

/// Extensões com analisador disponível.
pub(super) fn is_supported_extension(extension: Option<&str>) -> bool {
    matches!(extension, Some("ts" | "tsx" | "js" | "jsx"))
}

/// Sufixos tentados, em ordem, para um especificador relativo sem extensão.
/// Sufixos tentados, em ordem, para um especificador relativo sem extensão.
const RESOLUTION_SUFFIXES: &[&str] = &[
    "",
    ".ts",
    ".tsx",
    ".js",
    ".jsx",
    ".mjs",
    ".cjs",
    ".mts",
    ".cts",
    ".d.ts",
    "/index.ts",
    "/index.tsx",
    "/index.js",
    "/index.jsx",
    "/index.mjs",
    "/index.cjs",
    "/index.mts",
    "/index.cts",
    "/index.d.ts",
];

/// Literal encontrado no texto mascarado.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Literal {
    value: String,
    dynamic: bool,
}

/// Estado preservado entre linhas para comentários de bloco e template literals.
#[derive(Default)]
struct ScanState {
    block_comment: bool,
    quote: Option<char>,
    literal: String,
    literal_dynamic: bool,
}

/// Contexto mínimo para distinguir regex de divisão.
#[derive(Default)]
struct Previous {
    significant: Option<char>,
    word: String,
}

impl Previous {
    /// Registra um caractere já classificado como código.
    fn note(&mut self, ch: char) {
        if is_word_char(ch) {
            self.word.push(ch);
            return;
        }
        if !self.word.is_empty() {
            let keyword = matches!(
                self.word.as_str(),
                "return"
                    | "throw"
                    | "case"
                    | "typeof"
                    | "instanceof"
                    | "in"
                    | "of"
                    | "yield"
                    | "await"
            );
            self.significant = if keyword { Some('=') } else { Some('a') };
            self.word.clear();
        }
        if !ch.is_whitespace() {
            self.significant = Some(ch);
        }
    }

    /// Indica se um `/` neste ponto provavelmente abre uma regex.
    fn allows_regex(&self) -> bool {
        if !self.word.is_empty() {
            return matches!(
                self.word.as_str(),
                "return"
                    | "throw"
                    | "case"
                    | "typeof"
                    | "instanceof"
                    | "in"
                    | "of"
                    | "yield"
                    | "await"
            );
        }
        matches!(
            self.significant,
            None | Some('=')
                | Some('(')
                | Some('[')
                | Some('{')
                | Some(',')
                | Some(';')
                | Some(':')
                | Some('!')
                | Some('?')
                | Some(')')
                | Some('}')
        )
    }
}

/// Fim de uma regex literal iniciada em `from`, sem usar expressões regulares.
fn regex_end(chars: &[char], from: usize) -> Option<usize> {
    let mut index = from;
    let mut in_class = false;
    while index < chars.len() {
        match chars[index] {
            '\\' => index += 2,
            '[' => {
                in_class = true;
                index += 1;
            }
            ']' => {
                in_class = false;
                index += 1;
            }
            '/' if !in_class => return Some(index),
            '\n' => return None,
            _ => index += 1,
        }
    }
    None
}

/// Substitui comentários, strings, template literals e regex por espaços ou
/// marcadores `\0`, devolvendo os literais na ordem em que aparecem.
fn mask_line(line: &str, state: &mut ScanState) -> (String, Vec<Literal>) {
    let chars: Vec<char> = line.chars().collect();
    let mut masked = String::with_capacity(line.len());
    let mut literals = Vec::new();
    let mut previous = Previous::default();
    let mut index = 0;

    while index < chars.len() {
        let ch = chars[index];

        if state.block_comment {
            if ch == '*' && chars.get(index + 1) == Some(&'/') {
                state.block_comment = false;
                index += 2;
            } else {
                index += 1;
            }
            continue;
        }

        if let Some(quote) = state.quote {
            if ch == '\\' {
                if let Some(next) = chars.get(index + 1) {
                    state.literal.push(*next);
                    index += 2;
                } else {
                    index += 1;
                }
                continue;
            }
            if ch == quote {
                literals.push(Literal {
                    value: std::mem::take(&mut state.literal),
                    dynamic: state.literal_dynamic,
                });
                state.quote = None;
                state.literal_dynamic = false;
                masked.push('\0');
            } else {
                state.literal.push(ch);
            }
            index += 1;
            continue;
        }

        if ch == '/' && chars.get(index + 1) == Some(&'/') {
            break;
        }
        if ch == '/' && chars.get(index + 1) == Some(&'*') {
            state.block_comment = true;
            index += 2;
            continue;
        }
        if matches!(ch, '\'' | '"' | '`') {
            state.literal.clear();
            state.literal_dynamic = ch == '`';
            state.quote = Some(ch);
            index += 1;
            continue;
        }
        if ch == '/'
            && previous.allows_regex()
            && let Some(end) = regex_end(&chars, index + 1)
        {
            masked.push(' ');
            previous.note('/');
            index = end + 1;
            continue;
        }

        masked.push(ch);
        previous.note(ch);
        index += 1;
    }

    (masked, literals)
}

/// Devolve o literal seguinte dentro do intervalo da declaração.
fn literal_within(masked: &str, literals: &[Literal], from: usize, end: usize) -> Option<Literal> {
    let rest = masked.get(from..end)?;
    let marker = from + rest.find('\0')?;
    let index = masked[..marker].matches('\0').count();
    literals.get(index).cloned()
}

/// Avança sobre espaços e quebras de linha.
fn skip_whitespace(text: &str, from: usize) -> usize {
    text.get(from..)
        .map(|rest| from + rest.len() - rest.trim_start().len())
        .unwrap_or(from)
}

/// Fim da declaração corrente, respeitando parênteses, colchetes e chaves.
fn statement_end(masked: &str, from: usize) -> usize {
    let mut depth = 0_i32;
    for (offset, ch) in masked.char_indices() {
        if offset < from {
            continue;
        }
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = (depth - 1).max(0),
            ';' | '\n' if depth == 0 => return offset,
            _ => {}
        }
    }
    masked.len()
}

/// Especificador reconhecido em uma declaração.
#[derive(Clone, Debug, PartialEq, Eq)]
enum ParsedSpecifier {
    Static(String),
    DynamicLiteral(String),
    DynamicExpression,
}

/// Declaração encontrada, com deslocamento de início e fim no texto mascarado.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ParsedStatement {
    offset: usize,
    end: usize,
    specifier: ParsedSpecifier,
}

/// Converte um literal em especificador estático ou dinâmico.
fn specifier_from_literal(literal: Literal) -> ParsedSpecifier {
    if literal.dynamic {
        ParsedSpecifier::DynamicLiteral(literal.value)
    } else {
        ParsedSpecifier::Static(literal.value)
    }
}

/// Extrai as declarações de importação/exportação de um documento mascarado.
fn parse_specifiers(masked: &str, literals: &[Literal]) -> Vec<ParsedStatement> {
    let mut statements = Vec::new();

    let mut cursor = 0;
    while let Some(index) = find_word(masked, "import", cursor) {
        cursor = index + "import".len();
        let call = skip_whitespace(masked, cursor);
        let next = masked.get(call..).and_then(|rest| rest.chars().next());
        if next == Some('.') {
            continue;
        }
        let end = statement_end(masked, cursor);
        if next == Some('(') {
            let specifier = match literal_within(masked, literals, call + 1, end) {
                Some(literal) => specifier_from_literal(literal),
                None => ParsedSpecifier::DynamicExpression,
            };
            statements.push(ParsedStatement {
                offset: index,
                end,
                specifier,
            });
            cursor = end.max(cursor + 1);
            continue;
        }
        if let Some(from) = find_word(&masked[..end], "from", cursor) {
            if let Some(literal) = literal_within(masked, literals, from + "from".len(), end) {
                statements.push(ParsedStatement {
                    offset: index,
                    end,
                    specifier: specifier_from_literal(literal),
                });
            }
            cursor = (from + "from".len()).max(cursor + 1);
        } else if let Some(literal) = literal_within(masked, literals, cursor, end) {
            statements.push(ParsedStatement {
                offset: index,
                end,
                specifier: specifier_from_literal(literal),
            });
            cursor = end.max(cursor + 1);
        } else {
            cursor = end.max(cursor + 1);
        }
    }

    let mut cursor = 0;
    while let Some(index) = find_word(masked, "export", cursor) {
        cursor = index + "export".len();
        let end = statement_end(masked, cursor);
        if let Some(from) = find_word(&masked[..end], "from", cursor) {
            if let Some(literal) = literal_within(masked, literals, from + "from".len(), end) {
                statements.push(ParsedStatement {
                    offset: index,
                    end,
                    specifier: specifier_from_literal(literal),
                });
            }
            cursor = (from + "from".len()).max(cursor + 1);
        } else {
            cursor = end.max(cursor + 1);
        }
    }

    let mut cursor = 0;
    while let Some(index) = find_word(masked, "require", cursor) {
        cursor = index + "require".len();
        let call = skip_whitespace(masked, cursor);
        if masked
            .get(call..)
            .and_then(|rest| rest.chars().next())
            .is_none_or(|ch| ch != '(')
        {
            cursor = cursor.max(index + "require".len() + 1);
            continue;
        }
        let end = statement_end(masked, cursor);
        let specifier = match literal_within(masked, literals, call + 1, end) {
            Some(literal) => specifier_from_literal(literal),
            None => ParsedSpecifier::DynamicExpression,
        };
        statements.push(ParsedStatement {
            offset: index,
            end,
            specifier,
        });
        cursor = end.max(cursor + 1);
    }

    statements
}

/// Resolve um especificador relativo de forma conservadora.
///
/// Além dos sufixos diretos, tenta mapear `.js/.jsx/.mjs/.cjs` para
/// `.ts/.tsx` (padrão comum em ESM/TypeScript com `allowImportingTsExtensions`
/// desativado). Não consulta o disco fora do inventário.
fn resolve_relative_specifier(
    base: &str,
    specifier: &str,
    files: &HashSet<&str>,
) -> Option<String> {
    for suffix in RESOLUTION_SUFFIXES {
        let candidate = format!("{base}{suffix}");
        if files.contains(candidate.as_str()) {
            return Some(candidate);
        }
    }

    // TS ESM commonly imports "./foo.js" while source is "./foo.ts(x)".
    let ext = Path::new(specifier)
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase());
    let replacements: &[&str] = match ext.as_deref() {
        Some("js" | "mjs" | "cjs") => &[".ts", ".tsx", ".js", ".jsx"],
        Some("jsx") => &[".tsx", ".ts", ".jsx"],
        _ => &[],
    };
    if replacements.is_empty() {
        return None;
    }
    let (prefix, base_ext) = base.rsplit_once('.')?;
    if !matches!(
        base_ext.to_ascii_lowercase().as_str(),
        "js" | "jsx" | "mjs" | "cjs"
    ) {
        return None;
    }
    for replacement in replacements {
        let candidate = format!("{prefix}{replacement}");
        if files.contains(candidate.as_str()) {
            return Some(candidate);
        }
    }
    None
}

/// Normaliza `./` e `../` lexicalmente, sem acessar o disco.
fn normalize_relative(path: &str, specifier: &str) -> Option<String> {
    let mut parts: Vec<String> = Path::new(path)
        .parent()?
        .components()
        .filter_map(|component| match component {
            Component::Normal(value) => Some(value.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();

    for component in Path::new(specifier).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                parts.pop()?;
            }
            Component::Normal(value) => parts.push(value.to_string_lossy().into_owned()),
            _ => return None,
        }
    }

    if parts.is_empty() {
        None
    } else {
        Some(parts.join("/"))
    }
}

/// Dados imutáveis usados ao classificar cada especificador TypeScript.
struct SpecifierContext<'a> {
    contract: &'a Contract,
    contract_names: &'a HashSet<String>,
    files: &'a HashSet<&'a str>,
    alias_files: &'a BTreeSet<&'a str>,
    resolution: &'a ResolutionContext,
    module: &'a Module,
    path: &'a str,
}

/// Especificador encontrado em uma posição do arquivo.
#[derive(Clone, Copy)]
struct SpecifierSite<'a> {
    line: usize,
    evidence: &'a str,
    specifier: &'a str,
}

impl SpecifierContext<'_> {
    /// Associa um arquivo já resolvido a um módulo do contrato, sem escolher ambiguidades.
    fn record_resolved_target(
        &self,
        site: SpecifierSite<'_>,
        resolved_path: &str,
        origin: &str,
        recorder: &mut AnalysisRecorder<'_>,
    ) {
        let SpecifierSite {
            line,
            evidence,
            specifier,
        } = site;
        let location = EdgeLocation {
            path: self.path,
            line: Some(line),
            evidence: Some(evidence),
        };

        let matching_modules: Vec<&Module> = self
            .contract
            .architecture
            .modules
            .iter()
            .filter(|candidate| matches_pattern(&candidate.path, resolved_path))
            .collect();

        if matching_modules.len() > 1 {
            recorder.analysis.reviews.push(ReviewItem {
                path: self.path.to_owned(),
                line: Some(line),
                reason: ReviewReason::UnresolvedDependency,
                detail: format!("{specifier}: destino ambíguo ({resolved_path})"),
            });
            return;
        }

        let Some(target_module) = matching_modules.first().copied() else {
            recorder.analysis.reviews.push(ReviewItem {
                path: self.path.to_owned(),
                line: Some(line),
                reason: ReviewReason::UnresolvedDependency,
                detail: format!(
                    "{specifier}: arquivo resolvido {resolved_path} não pertence a nenhum módulo do contrato"
                ),
            });
            return;
        };

        let target = target_module.name.as_str();
        if target == self.module.name {
            return;
        }

        let (kind, detail) = if self
            .module
            .allowed_dependencies
            .iter()
            .any(|allowed| allowed == target)
        {
            (
                DependencyKind::Allowed,
                format!("{origin} resolvido e presente em allowed_dependencies"),
            )
        } else {
            (
                DependencyKind::Forbidden,
                format!("{origin} resolvido no contrato, mas ausente de allowed_dependencies"),
            )
        };

        recorder.record_dependency(self.module, target, kind, detail, location);
    }
}

/// Classifica um especificador e registra a aresta, a revisão ou o pacote externo.
fn classify_specifier(
    inputs: &SpecifierContext<'_>,
    site: SpecifierSite<'_>,
    recorder: &mut AnalysisRecorder<'_>,
) {
    let line = site.line;
    let evidence = site.evidence;
    let specifier = site.specifier;
    let path = inputs.path;
    let location = EdgeLocation {
        path,
        line: Some(line),
        evidence: Some(evidence),
    };

    if specifier.starts_with('.') {
        let Some(base) = normalize_relative(path, specifier) else {
            let detail = "especificador relativo fora da raiz".to_owned();
            recorder
                .analysis
                .limitations
                .push(format!("{path}:{line} {detail}: {specifier}"));
            recorder.record_observed_dependency(path, specifier, detail, location);
            return;
        };

        let resolved = resolve_relative_specifier(&base, specifier, inputs.files);

        let Some(resolved_path) = resolved else {
            recorder.analysis.limitations.push(format!(
                "{path}:{line} import relativo não resolvido no inventário: {specifier}"
            ));
            recorder.record_observed_dependency(
                path,
                specifier,
                "caminho relativo não resolvido no inventário".to_owned(),
                location,
            );
            return;
        };

        inputs.record_resolved_target(site, &resolved_path, "destino relativo", recorder);
        return;
    }

    match inputs
        .resolution
        .resolve_alias(specifier, inputs.alias_files)
    {
        AliasResolution::Resolved(resolved_path) => {
            inputs.record_resolved_target(
                site,
                &resolved_path,
                &format!("alias tsconfig `{specifier}`"),
                recorder,
            );
            return;
        }
        AliasResolution::Ambiguous(options) => {
            recorder.record_dependency(
                inputs.module,
                specifier,
                DependencyKind::Unresolved,
                format!(
                    "alias `{specifier}` com destinos ambíguos ({})",
                    options.join(", ")
                ),
                location,
            );
            return;
        }
        AliasResolution::Unresolved(detail) => {
            recorder.record_dependency(
                inputs.module,
                specifier,
                DependencyKind::Unresolved,
                detail,
                location,
            );
            return;
        }
        AliasResolution::NoMatch => {}
    }

    if inputs.contract_names.contains(specifier) {
        recorder.record_dependency(
            inputs.module,
            specifier,
            DependencyKind::Unresolved,
            "especificador sem caminho relativo pode ser pacote externo ou alias; exige decisão humana"
                .to_owned(),
            location,
        );
        return;
    }

    record_external_package(
        specifier,
        inputs.resolution.classify_external(specifier),
        evidence,
        path,
        line,
        &mut *recorder.analysis,
    );
}

/// Converte um deslocamento no documento mascarado em número de linha 1-based.
fn line_for_offset(line_starts: &[usize], offset: usize) -> usize {
    let mut line = 1;
    for &start in line_starts.iter().skip(1) {
        if offset < start {
            break;
        }
        line += 1;
    }
    line.min(line_starts.len().saturating_sub(1))
}

/// Registra especificadores TypeScript/JavaScript como relações observadas.
pub(super) fn observe_text(
    path: &str,
    text: &str,
    files: &BTreeSet<&str>,
    context: &ResolutionContext,
    recorder: &mut AnalysisRecorder<'_>,
) {
    let mut state = ScanState::default();
    let mut masked_document = String::new();
    let mut literals = Vec::new();
    let mut line_starts = Vec::new();
    let mut source_lines = Vec::new();

    for raw_line in text.lines() {
        line_starts.push(masked_document.len());
        source_lines.push(raw_line.trim());
        let (masked, mut line_literals) = mask_line(raw_line, &mut state);
        masked_document.push_str(&masked);
        masked_document.push('\n');
        literals.append(&mut line_literals);
    }
    line_starts.push(masked_document.len());

    for statement in parse_specifiers(&masked_document, &literals) {
        let line = line_for_offset(&line_starts, statement.offset);
        let end_line = line_for_offset(&line_starts, statement.end.saturating_sub(1));
        let first = line.saturating_sub(1);
        let last = end_line.max(line).min(source_lines.len());
        let evidence = source_lines[first..last].join(" ");

        match statement.specifier {
            ParsedSpecifier::Static(specifier) => {
                recorder.record_observed_dependency(
                    path,
                    &specifier,
                    "especificador observado; sem contrato para classificação".to_owned(),
                    EdgeLocation {
                        path,
                        line: Some(line),
                        evidence: Some(&evidence),
                    },
                );
                let is_alias = !specifier.starts_with('.')
                    && !matches!(
                        context.resolve_alias(&specifier, files),
                        AliasResolution::NoMatch
                    );
                if !is_alias {
                    record_external_package(
                        &specifier,
                        context.classify_external(&specifier),
                        &evidence,
                        path,
                        line,
                        &mut *recorder.analysis,
                    );
                }
            }
            ParsedSpecifier::DynamicLiteral(specifier) => {
                recorder.analysis.limitations.push(format!(
                    "{path}:{line} especificador de template literal não é resolvido: {specifier}"
                ));
            }
            ParsedSpecifier::DynamicExpression => {
                recorder.analysis.limitations.push(format!(
                    "{path}:{line} importação dinâmica sem literal estático não é resolvida"
                ));
            }
        }
    }
}

/// Analisa um arquivo TypeScript/JavaScript e acrescenta arestas e revisões.
pub(super) fn analyze_text(input: FileAnalysisInput<'_>, recorder: &mut AnalysisRecorder<'_>) {
    let files: HashSet<&str> = input
        .inventory
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    let alias_files: BTreeSet<&str> = files.iter().copied().collect();
    let Some(module) = input.module else {
        if input.contract.is_none() {
            observe_text(
                input.path,
                input.text,
                &alias_files,
                input.resolution,
                recorder,
            );
        }
        return;
    };
    let contract = input.contract.expect("mapped module requires a contract");
    let path = input.path;

    let specifiers = SpecifierContext {
        contract,
        contract_names: input.contract_names,
        files: &files,
        alias_files: &alias_files,
        resolution: input.resolution,
        module,
        path,
    };

    let mut state = ScanState::default();
    let mut masked_document = String::new();
    let mut literals = Vec::new();
    let mut line_starts = Vec::new();
    let mut source_lines = Vec::new();

    for raw_line in input.text.lines() {
        line_starts.push(masked_document.len());
        source_lines.push(raw_line.trim());
        let (masked, mut line_literals) = mask_line(raw_line, &mut state);
        masked_document.push_str(&masked);
        masked_document.push('\n');
        literals.append(&mut line_literals);
    }
    line_starts.push(masked_document.len());

    for statement in parse_specifiers(&masked_document, &literals) {
        let line = line_for_offset(&line_starts, statement.offset);
        let end_line = line_for_offset(&line_starts, statement.end.saturating_sub(1));
        let first = line.saturating_sub(1);
        let last = end_line.max(line).min(source_lines.len());
        let evidence = source_lines[first..last].join(" ");

        match statement.specifier {
            ParsedSpecifier::Static(specifier) => classify_specifier(
                &specifiers,
                SpecifierSite {
                    line,
                    evidence: &evidence,
                    specifier: &specifier,
                },
                recorder,
            ),
            ParsedSpecifier::DynamicLiteral(specifier) => {
                recorder.analysis.limitations.push(format!(
                    "{path}:{line} especificador de template literal não é resolvido: {specifier}"
                ));
            }
            ParsedSpecifier::DynamicExpression => {
                recorder.analysis.limitations.push(format!(
                    "{path}:{line} importação dinâmica sem literal estático não é resolvida"
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Especificadores estáticos de um conjunto de declarações.
    fn static_values(statements: &[ParsedStatement]) -> Vec<&str> {
        statements
            .iter()
            .filter_map(|statement| match &statement.specifier {
                ParsedSpecifier::Static(value) => Some(value.as_str()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn comments_and_literals_are_masked_without_losing_specifiers() {
        let mut state = ScanState::default();
        let (masked, literals) = mask_line("// import \"velho\"", &mut state);
        assert!(masked.is_empty());
        assert!(literals.is_empty());

        let (masked, literals) = mask_line("import { X } from \"novo\";", &mut state);
        assert_eq!(masked, "import { X } from \0;");
        assert_eq!(
            literals,
            vec![Literal {
                value: "novo".to_owned(),
                dynamic: false
            }]
        );
    }

    #[test]
    fn block_comments_span_lines() {
        let mut state = ScanState::default();
        let (masked, _) = mask_line("/* inicio", &mut state);
        assert!(masked.is_empty());
        let (masked, literals) = mask_line("import \"x\" */ import \"y\";", &mut state);
        assert_eq!(masked.trim_start(), "import \0;");
        assert_eq!(
            literals,
            vec![Literal {
                value: "y".to_owned(),
                dynamic: false
            }]
        );
    }

    #[test]
    fn every_import_form_is_recognized() {
        let mut state = ScanState::default();
        let forms = [
            "import X from \"estatico\";",
            "import { Y } from \"grupo\";",
            "import \"efeito\";",
            "export { Z } from \"reexporte\";",
            "const w = require(\"comum\");",
            "const lazy = await import(\"dinamico\");",
            "import \"a\"; import \"b\";",
            "export const valor = 1; export { outro } from \"segundo\";",
        ];
        let mut statements = Vec::new();
        for form in forms {
            let (masked, literals) = mask_line(form, &mut state);
            statements.extend(parse_specifiers(&masked, &literals));
        }
        assert_eq!(
            static_values(&statements),
            vec![
                "estatico",
                "grupo",
                "efeito",
                "reexporte",
                "comum",
                "dinamico",
                "a",
                "b",
                "segundo"
            ]
        );
        assert!(
            statements
                .iter()
                .all(|statement| matches!(statement.specifier, ParsedSpecifier::Static(_)))
        );
    }

    #[test]
    fn multiline_static_import_is_a_single_statement() {
        let mut state = ScanState::default();
        let mut masked_document = String::new();
        let mut literals = Vec::new();
        for line in [
            "import {",
            "  Entity,",
            "  Repository",
            "} from \"./domain\";",
        ] {
            let (masked, mut line_literals) = mask_line(line, &mut state);
            masked_document.push_str(&masked);
            masked_document.push('\n');
            literals.append(&mut line_literals);
        }

        let statements = parse_specifiers(&masked_document, &literals);
        assert_eq!(statements.len(), 1);
        assert_eq!(static_values(&statements), vec!["./domain"]);
    }

    #[test]
    fn relative_paths_are_normalized_without_touching_the_disk() {
        assert_eq!(
            normalize_relative("src/app/use-case.ts", "../domain/entity"),
            Some("src/domain/entity".to_owned())
        );
        assert_eq!(
            normalize_relative("src/app/use-case.ts", "./local"),
            Some("src/app/local".to_owned())
        );
        assert_eq!(normalize_relative("src/app.ts", "../../fora"), None);
    }

    #[test]
    fn js_esm_extension_maps_to_typescript_source() {
        let files: HashSet<&str> = ["src/b.ts", "src/c.tsx"].into_iter().collect();
        assert_eq!(
            resolve_relative_specifier("src/b.js", "./b.js", &files),
            Some("src/b.ts".to_owned())
        );
        assert_eq!(
            resolve_relative_specifier("src/c.jsx", "./c.jsx", &files),
            Some("src/c.tsx".to_owned())
        );
        let files_js: HashSet<&str> = ["src/d.js"].into_iter().collect();
        assert_eq!(
            resolve_relative_specifier("src/d.mjs", "./d.mjs", &files_js),
            Some("src/d.js".to_owned())
        );
    }

    #[test]
    fn import_meta_does_not_consume_a_later_literal() {
        let mut state = ScanState::default();
        let (masked, literals) = mask_line(
            "const url = import.meta.url; import \"domain\";",
            &mut state,
        );

        let statements = parse_specifiers(&masked, &literals);
        assert_eq!(statements.len(), 1);
        assert_eq!(static_values(&statements), vec!["domain"]);
    }

    #[test]
    fn regex_literal_is_not_an_import() {
        let mut state = ScanState::default();
        let (masked, literals) = mask_line("const re = /import \"domain\"/;", &mut state);

        assert!(parse_specifiers(&masked, &literals).is_empty());
    }

    #[test]
    fn template_literal_content_is_not_an_import() {
        let mut state = ScanState::default();
        let (masked, literals) = mask_line("const msg = `import \"domain\"`;", &mut state);

        assert!(parse_specifiers(&masked, &literals).is_empty());
    }

    #[test]
    fn scanner_regression_keeps_real_edges_and_ignores_known_noise() {
        let mut state = ScanState::default();
        let mut masked_document = String::new();
        let mut literals = Vec::new();
        for line in [
            "/* import \"falso-comentario\" */",
            "const texto = \"import 'falso-texto'\";",
            "const re = /import \"falso-regex\"/;",
            "const meta = import.meta.url;",
            "import {",
            "  Servico",
            "} from \"./domain/servico\";",
            "export { Servico } from \"./domain/servico\";",
            "const lazy = require(\"./domain/servico\");",
        ] {
            let (masked, mut line_literals) = mask_line(line, &mut state);
            masked_document.push_str(&masked);
            masked_document.push('\n');
            literals.append(&mut line_literals);
        }

        let statements = parse_specifiers(&masked_document, &literals);
        assert_eq!(
            static_values(&statements),
            vec!["./domain/servico", "./domain/servico", "./domain/servico"]
        );
        assert!(
            statements
                .iter()
                .all(|statement| matches!(statement.specifier, ParsedSpecifier::Static(_)))
        );
    }

    #[test]
    fn dynamic_specifiers_are_distinguished_from_static_ones() {
        let mut state = ScanState::default();
        let (masked, literals) = mask_line("const a = import(`modelo`);", &mut state);
        let statements = parse_specifiers(&masked, &literals);
        assert_eq!(
            statements
                .iter()
                .map(|statement| &statement.specifier)
                .collect::<Vec<_>>(),
            vec![&ParsedSpecifier::DynamicLiteral("modelo".to_owned())]
        );

        let mut state = ScanState::default();
        let (masked, literals) = mask_line("const b = require(alvo);", &mut state);
        let statements = parse_specifiers(&masked, &literals);
        assert_eq!(
            statements
                .iter()
                .map(|statement| &statement.specifier)
                .collect::<Vec<_>>(),
            vec![&ParsedSpecifier::DynamicExpression]
        );
    }
}
