//! Observações de integrações entre componentes e entre processos.
//!
//!Este módulo não classifica dependências arquiteturais e não emite achados.
//!Ele reconhece apenas um subconjunto sintático pequeno e verificável:
//!chamadas `invoke` com primeiro argumento literal, comandos Tauri declarados
//!por `#[tauri::command]` e registrados em `generate_handler![...]`, e a chamada
//!literal da extensão ao CLI. Qualquer construção fora desse subconjunto vira
//!revisão ou limitação, nunca uma conclusão de conformidade.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use serde::Serialize;

use super::Inventory;
use super::candidates::{LanguageCoverage, analyzer_for};
use super::components::{
    self, ComponentTopology, DESKTOP_BACKEND_LABEL, DESKTOP_FRONTEND_LABEL, VSCODE_EXTENSION_LABEL,
};

/// Tipo de relação observada entre componentes ou processos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IntegrationKind {
    /// Frontend Tauri chamando um comando do backend.
    TauriInvoke,
    /// Comando Tauri registrado no backend.
    TauriCommand,
    /// Extensão VS Code invocando o executável da CLI.
    CliInvocation,
    /// Rota HTTP declarada em backend.
    HttpRoute,
    /// Chamada HTTP observada em frontend/cliente.
    HttpCall,
}

impl IntegrationKind {
    /// Rótulo estável usado em texto e Markdown.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TauriInvoke => "tauri_invoke",
            Self::TauriCommand => "tauri_command",
            Self::CliInvocation => "cli_invocation",
            Self::HttpRoute => "http_route",
            Self::HttpCall => "http_call",
        }
    }

    /// Descrição legível da relação, sem implicar conformidade.
    pub fn label(self) -> &'static str {
        match self {
            Self::TauriInvoke => "frontend Tauri → backend Tauri",
            Self::TauriCommand => "backend Tauri → registro de comando",
            Self::CliInvocation => "extensão VS Code → CLI",
            Self::HttpRoute => "backend HTTP → rota",
            Self::HttpCall => "frontend HTTP → chamada",
        }
    }
}

/// Estado da extração de uma integração, limitado ao subconjunto reconhecido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IntegrationState {
    /// Os dois lados foram extraídos como literais e correspondem.
    Matched,
    /// Há sinais de relação, mas detalhes não foram resolvidos com certeza.
    Probable,
    /// Destino externo identificável.
    External,
    /// A chamada ou destino foi encontrado sem par local comprovável.
    Unresolved,
    /// Mais de um destino possível ou extração ambígua.
    Ambiguous,
    /// A extração é dinâmica ou depende de geração/wrapper; revisão humana.
    NeedsReview,
}

impl IntegrationState {
    /// Rótulo estável usado em texto e Markdown.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Matched => "correspondida",
            Self::Probable => "provável",
            Self::External => "externa",
            Self::Unresolved => "não confirmada",
            Self::Ambiguous => "ambígua",
            Self::NeedsReview => "revisão necessária",
        }
    }
}

/// Uma relação entre processos observada no código, sem força de regra.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IntegrationObservation {
    /// Origem observada: rótulo de detector especializado ou componente genérico.
    pub component: String,
    /// Tipo da relação observada.
    pub kind: IntegrationKind,
    /// Arquivo de origem, relativo à raiz.
    pub source: String,
    /// Nome do comando, executável ou destino observado.
    pub target: String,
    /// Linha da declaração, quando localizada.
    pub line: Option<usize>,
    /// Texto curto usado como evidência.
    pub evidence: String,
    /// Estado da extração dentro do subconjunto sintático.
    pub state: IntegrationState,
    /// Explicação curta do estado e do que foi verificado.
    pub detail: String,
}

/// Cobertura de um componente por linguagem, derivada do inventário.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ComponentCoverage {
    /// Nome estável do componente.
    pub component: String,
    /// Quantidade de arquivos incluídos no componente.
    pub files: usize,
    /// Linguagens vistas no componente e analisadores disponíveis.
    pub languages: Vec<LanguageCoverage>,
}

/// Resultado aditivo da observação de integrações.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct IntegrationDiscovery {
    /// Relações observadas, ordenadas de forma determinística.
    pub observations: Vec<IntegrationObservation>,
    /// Limitações do subconjunto sintático reconhecido.
    pub limitations: Vec<String>,
}

/// Observa integrações nos arquivos do inventário, sem executar projeto algum.
pub fn observe_integrations(inventory: &Inventory) -> IntegrationDiscovery {
    let empty = ComponentTopology::default();
    observe_integrations_with_topology(inventory, &empty)
}

/// Observa integrações com contexto da topologia genérica de componentes.
pub fn observe_integrations_with_topology(
    inventory: &Inventory,
    topology: &ComponentTopology,
) -> IntegrationDiscovery {
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    let mut result = IntegrationDiscovery::default();

    for file in &inventory.files {
        match fs::read_to_string(inventory.root.join(&file.path)) {
            Ok(text) => {
                texts.insert(file.path.clone(), text);
            }
            Err(error) => result.limitations.push(format!(
                "{} não pôde ser lida para observação de integrações: {}",
                file.path, error
            )),
        }
    }

    let is_extension_source = |path: &str, text: &str| {
        components::specialized_label(path, text) == Some(VSCODE_EXTENSION_LABEL)
            || (is_scripts(path)
                && (has_word(text, "DEFAULT_CLI_NAME")
                    || has_word(text, "cliCandidates")
                    || has_word(text, "vibeCodingAuditor")))
    };

    let default_cli_name = texts
        .iter()
        .filter(|(path, text)| is_extension_source(path, text))
        .find_map(|(_, text)| assigned_literal(text, "DEFAULT_CLI_NAME"));

    let cli_configuration = texts
        .iter()
        .filter(|(path, text)| is_extension_source(path, text))
        .find_map(|(_, text)| {
            if has_literal(text, "cliPath") && has_literal(text, "vibeCodingAuditor") {
                Some("vibeCodingAuditor.cliPath".to_owned())
            } else {
                None
            }
        });

    let automatic_resolution = texts
        .iter()
        .filter(|(path, text)| is_extension_source(path, text))
        .any(|(_, text)| has_word(text, "cliCandidates") && has_word(text, "existsSync"));

    for (path, text) in &texts {
        let label = components::specialized_label(path, text);
        if label == Some(DESKTOP_FRONTEND_LABEL) && is_scripts(path) {
            observe_invokes(path, text, &mut result);
        }
        if label == Some(DESKTOP_BACKEND_LABEL) && path.ends_with(".rs") {
            observe_tauri_commands(path, text, &mut result);
        }
        if label == Some(VSCODE_EXTENSION_LABEL) && is_scripts(path) {
            observe_cli_invocations(
                path,
                text,
                default_cli_name.as_deref(),
                cli_configuration.as_deref(),
                automatic_resolution,
                &mut result,
            );
        }
    }

    confirm_invokes(&mut result);
    observe_http_relations(&texts, topology, &mut result);
    result.observations.sort_by(|left, right| {
        (
            &left.component,
            left.kind,
            &left.source,
            left.line,
            &left.target,
        )
            .cmp(&(
                &right.component,
                right.kind,
                &right.source,
                right.line,
                &right.target,
            ))
    });
    result.limitations.sort();
    result.limitations.dedup();
    result
}

/// Cobertura por componente e linguagem, derivada da topologia genérica.
///
/// Detectores especializados podem renomear um arquivo por conteúdo, mas nunca
/// decidem quais componentes existem. A classificação básica vem dos pacotes
/// declarados ou, na ausência deles, de agrupamentos de diretório explícitos.
pub fn build_component_coverage(
    inventory: &Inventory,
    topology: &ComponentTopology,
) -> Vec<ComponentCoverage> {
    let mut counts: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for file in &inventory.files {
        let text = std::fs::read_to_string(inventory.root.join(&file.path)).ok();
        let component = text
            .as_deref()
            .and_then(|text| components::specialized_label(&file.path, text))
            .map(str::to_owned)
            .or_else(|| {
                components::component_for_path(topology, &file.path).map(|item| {
                    item.specialized_label
                        .clone()
                        .unwrap_or_else(|| item.name.clone())
                })
            })
            .unwrap_or_else(|| "raiz".to_owned());
        let extension = file
            .extension
            .clone()
            .unwrap_or_else(|| "unknown".to_owned());
        *counts
            .entry(component)
            .or_default()
            .entry(extension)
            .or_default() += 1;
    }

    counts
        .into_iter()
        .map(|(component, extensions)| {
            let files = extensions.values().sum();
            let languages = extensions
                .into_iter()
                .map(|(extension, files)| LanguageCoverage {
                    analyzer: analyzer_for(&extension).map(str::to_owned),
                    extension,
                    files,
                })
                .collect();
            ComponentCoverage {
                component,
                files,
                languages,
            }
        })
        .collect()
}

/// Extensões nas quais expressões de chamada são reconhecidas.
fn is_scripts(path: &str) -> bool {
    ["ts", "tsx", "js", "jsx"]
        .iter()
        .any(|extension| path.ends_with(&format!(".{extension}")))
}

/// Coleta chamadas `invoke` com primeiro argumento literal ou ambíguo.
fn observe_invokes(path: &str, text: &str, result: &mut IntegrationDiscovery) {
    for (index, line) in text.lines().enumerate() {
        let Some(position) = find_word_outside_literals(line, "invoke") else {
            continue;
        };
        let mut cursor = position + "invoke".len();
        let bytes = line.as_bytes();
        if bytes.get(cursor) == Some(&b'<') {
            let Some(next) = skip_type_parameters(line, cursor) else {
                push_ambiguous_invoke(path, text, line, index, result);
                continue;
            };
            cursor = next;
        }
        if bytes.get(cursor) != Some(&b'(') {
            continue;
        }
        let component = components::specialized_label(path, text)
            .unwrap_or(DESKTOP_FRONTEND_LABEL)
            .to_owned();
        let evidence = line.trim().to_owned();
        match first_argument(line, cursor + 1) {
            Argument::Literal(target) => {
                result.observations.push(IntegrationObservation {
                    component,
                    kind: IntegrationKind::TauriInvoke,
                    source: path.to_owned(),
                    target,
                    line: Some(index + 1),
                    evidence,
                    state: IntegrationState::Unresolved,
                    detail: "comando extraído de literal; registro no backend ainda não confirmado"
                        .to_owned(),
                });
            }
            Argument::Dynamic(expression) => {
                result.observations.push(IntegrationObservation {
                    component,
                    kind: IntegrationKind::TauriInvoke,
                    source: path.to_owned(),
                    target: expression.clone(),
                    line: Some(index + 1),
                    evidence,
                    state: IntegrationState::NeedsReview,
                    detail: format!(
                        "expressão dinâmica '{expression}'; nenhuma conclusão foi emitida"
                    ),
                });
                result.limitations.push(format!(
                    "{path}:{} — expressão '{expression}': chamada invoke fora do subconjunto literal",
                    index + 1
                ));
            }
        }
    }
}

/// Registra uma chamada invoke com argumento de tipo não reconhecido.
fn push_ambiguous_invoke(
    path: &str,
    text: &str,
    line: &str,
    index: usize,
    result: &mut IntegrationDiscovery,
) {
    result.observations.push(IntegrationObservation {
        component: components::specialized_label(path, text)
            .unwrap_or(DESKTOP_FRONTEND_LABEL)
            .to_owned(),
        kind: IntegrationKind::TauriInvoke,
        source: path.to_owned(),
        target: "argumento de tipo ambíguo".to_owned(),
        line: Some(index + 1),
        evidence: line.trim().to_owned(),
        state: IntegrationState::NeedsReview,
        detail: "parênteses do tipo genérico não foram fechados de forma determinística".to_owned(),
    });
    result.limitations.push(format!(
        "{path}:{} — tipo genérico da chamada invoke não pôde ser ignorado com segurança",
        index + 1
    ));
}

/// Coleta comandos declarados e registrados no backend Tauri.
fn observe_tauri_commands(path: &str, text: &str, result: &mut IntegrationDiscovery) {
    let mut declared: BTreeSet<String> = BTreeSet::new();
    let mut declared_lines: BTreeMap<String, usize> = BTreeMap::new();
    let mut pending_attribute: Option<usize> = None;

    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("#[tauri::command]") {
            pending_attribute = Some(index + 1);
            continue;
        }
        let Some(attribute_line) = pending_attribute else {
            continue;
        };
        if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with("#[") {
            continue;
        }
        pending_attribute = None;
        if let Some(name) = function_name(trimmed) {
            declared.insert(name.clone());
            declared_lines.insert(name, attribute_line);
        } else {
            result.limitations.push(format!(
                "{path}:{} — comando Tauri declarado sem assinatura de função reconhecível",
                attribute_line
            ));
        }
    }

    let mut registered: BTreeMap<String, usize> = BTreeMap::new();
    let mut in_handler = false;
    for (index, line) in text.lines().enumerate() {
        let marker = "generate_handler![";
        let segment = if in_handler {
            line
        } else if let Some(position) = line.find(marker) {
            in_handler = true;
            &line[position + marker.len()..]
        } else {
            continue;
        };
        let closes = segment.contains(']') || segment.contains(')');
        for part in segment.split(',') {
            let token = part.trim().trim_end_matches([')', ']', ';']).trim();
            if token.is_empty() {
                continue;
            }
            if is_identifier(token) {
                registered.insert(token.to_owned(), index + 1);
            } else {
                result.limitations.push(format!(
                    "{path}:{} — item do generate_handler! não é identificador simples: {token}",
                    index + 1
                ));
            }
        }
        if closes {
            in_handler = false;
        }
    }

    for (name, line) in &registered {
        let state = if declared.contains(name) {
            IntegrationState::Matched
        } else {
            IntegrationState::Unresolved
        };
        result.observations.push(IntegrationObservation {
            component: components::specialized_label(path, text)
                .unwrap_or(DESKTOP_BACKEND_LABEL)
                .to_owned(),
            kind: IntegrationKind::TauriCommand,
            source: path.to_owned(),
            target: name.clone(),
            line: Some(*line),
            evidence: format!("generate_handler![... {name} ...]"),
            state,
            detail: if state == IntegrationState::Matched {
                "comando registrado e declarado com #[tauri::command]".to_owned()
            } else {
                "comando registrado, mas sem declaração reconhecida no subconjunto analisado"
                    .to_owned()
            },
        });
    }

    let registered_names: BTreeSet<String> = registered.keys().cloned().collect();
    for name in declared.difference(&registered_names) {
        let line = declared_lines.get(name).copied().unwrap_or(1);
        result.observations.push(IntegrationObservation {
            component: components::specialized_label(path, text)
                .unwrap_or(DESKTOP_BACKEND_LABEL)
                .to_owned(),
            kind: IntegrationKind::TauriCommand,
            source: path.to_owned(),
            target: name.clone(),
            line: Some(line),
            evidence: "#[tauri::command]".to_owned(),
            state: IntegrationState::Unresolved,
            detail: "comando declarado, mas ausente do generate_handler! reconhecido".to_owned(),
        });
    }
}

/// Observa a chamada literal da extensão ao executável da CLI.
fn observe_cli_invocations(
    path: &str,
    text: &str,
    default_cli_name: Option<&str>,
    cli_configuration: Option<&str>,
    automatic_resolution: bool,
    result: &mut IntegrationDiscovery,
) {
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("function runCli") || trimmed.starts_with("async function runCli") {
            continue;
        }
        let Some(position) = find_word_outside_literals(line, "runCli") else {
            continue;
        };
        let Some(open) = line[position..].find('(').map(|offset| position + offset) else {
            continue;
        };
        let Some(close) = line[open + 1..].find(')').map(|offset| open + 1 + offset) else {
            result.limitations.push(format!(
                "{path}:{} — chamada runCli multilinha não foi extraída; revise a integração manualmente",
                index + 1
            ));
            continue;
        };
        let segment = &line[open + 1..close];
        let arguments = literal_strings(segment);
        let has_expected_args = arguments.iter().any(|value| value == "audit")
            && arguments.iter().any(|value| value == "--format")
            && arguments.iter().any(|value| value == "json");
        let complete = default_cli_name.is_some()
            && cli_configuration.is_some()
            && automatic_resolution
            && has_expected_args;
        let state = if complete {
            IntegrationState::Matched
        } else {
            IntegrationState::NeedsReview
        };
        let detail = format!(
            "nome padrão: {}; configuração: {}; resolução automática: {}; argumentos literais: {}; transporte: JSON no stdout",
            default_cli_name.unwrap_or("não identificado"),
            cli_configuration.unwrap_or("não identificada"),
            if automatic_resolution {
                "cliCandidates + existsSync reconhecidos"
            } else {
                "não reconhecida"
            },
            if has_expected_args {
                "audit --format json"
            } else {
                "argumentos dinâmicos ou ausentes"
            }
        );
        result.observations.push(IntegrationObservation {
            component: components::specialized_label(path, text)
                .unwrap_or(VSCODE_EXTENSION_LABEL)
                .to_owned(),
            kind: IntegrationKind::CliInvocation,
            source: path.to_owned(),
            target: default_cli_name.unwrap_or("cli dinâmico").to_owned(),
            line: Some(index + 1),
            evidence: line.trim().to_owned(),
            state,
            detail: detail.clone(),
        });
        if state != IntegrationState::Matched {
            result
                .limitations
                .push(format!("{path}:{} — {detail}", index + 1));
        }
        if text.contains("spawn(command, args") {
            result.limitations.push(format!(
                "{path} — spawn usa parâmetros dinâmicos; apenas a chamada wrapper runCli com literais foi confirmada"
            ));
        }
    }
}

/// Confirma cada `invoke` literal contra os comandos registrados no backend.
fn confirm_invokes(result: &mut IntegrationDiscovery) {
    let registered: BTreeSet<String> = result
        .observations
        .iter()
        .filter(|observation| observation.kind == IntegrationKind::TauriCommand)
        .map(|observation| observation.target.clone())
        .collect();
    for observation in &mut result.observations {
        if observation.kind != IntegrationKind::TauriInvoke
            || observation.state != IntegrationState::Unresolved
        {
            continue;
        }
        if registered.contains(&observation.target) {
            observation.state = IntegrationState::Matched;
            observation.detail =
                "argumento literal corresponde a comando registrado no backend".to_owned();
        } else {
            observation.detail =
                "argumento literal não corresponde a comando registrado no subconjunto analisado"
                    .to_owned();
        }
    }
}

/// Argumento literal ou dinâmico de uma chamada.
enum Argument {
    /// Texto entre aspas simples ou duplas, sem interpretar escapes.
    Literal(String),
    /// Expressão que exige revisão humana.
    Dynamic(String),
}

/// Lê o primeiro argumento de uma chamada a partir do parêntese de abertura.
fn first_argument(line: &str, from: usize) -> Argument {
    let bytes = line.as_bytes();
    let mut cursor = from;
    while bytes.get(cursor).is_some_and(u8::is_ascii_whitespace) {
        cursor += 1;
    }
    let Some(quote) = bytes.get(cursor).copied() else {
        return Argument::Dynamic("argumento ausente".to_owned());
    };
    if quote != b'\'' && quote != b'"' {
        let end = line[cursor..]
            .find([',', ')'])
            .map(|offset| cursor + offset)
            .unwrap_or(line.len());
        return Argument::Dynamic(line[cursor..end].trim().trim_matches('`').to_owned());
    }
    let mut value = String::new();
    cursor += 1;
    while let Some(byte) = bytes.get(cursor).copied() {
        if byte == quote {
            return Argument::Literal(value);
        }
        if byte == b'\\'
            && let Some(next) = bytes.get(cursor + 1).copied()
        {
            value.push(next as char);
            cursor += 2;
            continue;
        }
        value.push(byte as char);
        cursor += 1;
    }
    Argument::Dynamic("literal sem fechamento".to_owned())
}

/// Avança sobre parâmetros de tipo genérico até o `>` que precede os argumentos.
fn skip_type_parameters(line: &str, from: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (offset, byte) in line.bytes().enumerate().skip(from) {
        match byte {
            b'<' => depth += 1,
            b'>' if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    return Some(offset + 1);
                }
            }
            _ => {}
        }
    }
    None
}

/// Nome de uma função Rust simples, permitindo `pub` e `async`.
fn function_name(line: &str) -> Option<String> {
    let mut words = line
        .split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_')
        .filter(|word| !word.is_empty());
    while let Some(word) = words.next() {
        if word == "fn" {
            let name = words.next()?;
            return is_identifier(name).then(|| name.to_owned());
        }
    }
    None
}

/// Encontra uma palavra ascii fora de comentários e literais de texto.
fn find_word_outside_literals(line: &str, word: &str) -> Option<usize> {
    let bytes = line.as_bytes();
    let needle = word.as_bytes();
    let mut index = 0;
    let mut quote: Option<u8> = None;
    while index < bytes.len() {
        if bytes[index..].starts_with(b"//") {
            return None;
        }
        if bytes[index..].starts_with(b"/*") {
            quote = Some(b'*');
            index += 2;
            continue;
        }
        if let Some(marker) = quote {
            if marker == b'*' {
                if bytes[index..].starts_with(b"*/") {
                    quote = None;
                    index += 2;
                    continue;
                }
            } else if bytes[index] == b'\\' {
                index += 2;
                continue;
            } else if bytes[index] == marker {
                quote = None;
            }
            index += 1;
            continue;
        }
        if matches!(bytes[index], b'\'' | b'"' | b'`') {
            quote = Some(bytes[index]);
            index += 1;
            continue;
        }
        if bytes[index..].starts_with(needle)
            && (index == 0 || !is_identifier_byte(bytes[index - 1]))
            && bytes
                .get(index + needle.len())
                .is_none_or(|byte| !is_identifier_byte(*byte))
        {
            return Some(index);
        }
        index += 1;
    }
    None
}

/// Lista literais de texto presentes em um segmento de código.
fn literal_strings(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut values = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte != b'\'' && byte != b'"' && byte != b'`' {
            index += 1;
            continue;
        }
        let quote = byte;
        let mut value = String::new();
        index += 1;
        while let Some(next) = bytes.get(index).copied() {
            if next == quote {
                values.push(value);
                index += 1;
                break;
            }
            if next == b'\\'
                && let Some(escaped) = bytes.get(index + 1).copied()
            {
                value.push(escaped as char);
                index += 2;
                continue;
            }
            value.push(next as char);
            index += 1;
        }
    }
    values
}

/// Localiza uma atribuição `NOME = 'literal'` em texto TypeScript.
fn assigned_literal(text: &str, name: &str) -> Option<String> {
    for line in text.lines() {
        let Some(position) = line.find(name) else {
            continue;
        };
        let rest = &line[position + name.len()..];
        let Some(equal) = rest.find('=') else {
            continue;
        };
        let argument = first_argument(rest, equal + 1);
        if let Argument::Literal(value) = argument {
            return Some(value);
        }
    }
    None
}

/// Indica se um texto contém um literal entre aspas simples ou duplas.
fn has_literal(text: &str, value: &str) -> bool {
    text.contains(&format!("'{value}'")) || text.contains(&format!("\"{value}\""))
}

/// Indica se um texto contém uma palavra ascii completa.
fn has_word(text: &str, word: &str) -> bool {
    let bytes = text.as_bytes();
    let needle = word.as_bytes();
    (0..=bytes.len().saturating_sub(needle.len())).any(|index| {
        bytes[index..].starts_with(needle)
            && (index == 0 || !is_identifier_byte(bytes[index - 1]))
            && bytes
                .get(index + needle.len())
                .is_none_or(|byte| !is_identifier_byte(*byte))
    })
}

/// Caracteres aceitos em identificadores do subconjunto analisado.
fn is_identifier(value: &str) -> bool {
    let Some(first) = value.as_bytes().first() else {
        return false;
    };
    (first.is_ascii_alphabetic() || *first == b'_')
        && value.as_bytes()[1..]
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
}

/// Versão byte a byte de `is_identifier` para busca em texto.
fn is_identifier_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct HttpRouteObservation {
    component: String,
    source: String,
    line: usize,
    method: String,
    path: String,
    evidence: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct HttpCallObservation {
    component: String,
    source: String,
    line: usize,
    method: Option<String>,
    path: String,
    evidence: String,
    dynamic: bool,
    external: bool,
}

fn observe_http_relations(
    texts: &BTreeMap<String, String>,
    topology: &ComponentTopology,
    result: &mut IntegrationDiscovery,
) {
    let mut routes = Vec::new();
    let mut calls = Vec::new();

    for (path, text) in texts {
        let component = component_name_for_file(topology, path, text);
        let roles = component_roles_for_file(topology, path, text);
        let is_backend = roles.iter().any(|role| {
            matches!(
                role,
                components::ComponentRole::Backend
                    | components::ComponentRole::Api
                    | components::ComponentRole::FullStack
            )
        });
        let is_frontend = roles.iter().any(|role| {
            matches!(
                role,
                components::ComponentRole::Frontend | components::ComponentRole::FullStack
            )
        });

        if is_backend || has_backend_route_hint(text) {
            collect_http_routes(path, text, &component, &mut routes, &mut result.limitations);
        }
        if is_frontend || has_frontend_http_hint(text) {
            collect_http_calls(path, text, &component, &mut calls, &mut result.limitations);
        }
    }

    for route in &routes {
        result.observations.push(IntegrationObservation {
            component: route.component.clone(),
            kind: IntegrationKind::HttpRoute,
            source: route.source.clone(),
            target: format!("{} {}", route.method.to_ascii_uppercase(), route.path),
            line: Some(route.line),
            evidence: route.evidence.clone(),
            state: IntegrationState::Unresolved,
            detail: "rota HTTP observada no backend; nenhuma chamada correspondente confirmada"
                .to_owned(),
        });
    }

    for call in &calls {
        if call.dynamic {
            result.observations.push(IntegrationObservation {
                component: call.component.clone(),
                kind: IntegrationKind::HttpCall,
                source: call.source.clone(),
                target: call.path.clone(),
                line: Some(call.line),
                evidence: call.evidence.clone(),
                state: IntegrationState::NeedsReview,
                detail: "URL ou método dinâmico; nenhuma associação automática foi feita"
                    .to_owned(),
            });
            result.limitations.push(format!(
                "{}:{} — chamada HTTP dinâmica não foi associada a destino local",
                call.source, call.line
            ));
            continue;
        }
        if call.external {
            result.observations.push(IntegrationObservation {
                component: call.component.clone(),
                kind: IntegrationKind::HttpCall,
                source: call.source.clone(),
                target: call.path.clone(),
                line: Some(call.line),
                evidence: call.evidence.clone(),
                state: IntegrationState::External,
                detail: "destino externo identificável; não foi associado a componente local"
                    .to_owned(),
            });
            continue;
        }

        let method = call.method.as_deref().unwrap_or("ANY");
        let matches: Vec<&HttpRouteObservation> = routes
            .iter()
            .filter(|route| route_matches_call(route, method, &call.path))
            .collect();
        let (state, detail) = match matches.len() {
            0 => (
                IntegrationState::Unresolved,
                "chamada HTTP local observada sem rota local correspondente comprovável".to_owned(),
            ),
            1 => (
                IntegrationState::Matched,
                format!(
                    "método e caminho correspondem à rota em {}:{}",
                    matches[0].source, matches[0].line
                ),
            ),
            _ => {
                let options = matches
                    .iter()
                    .map(|route| format!("{}:{}", route.source, route.line))
                    .collect::<Vec<_>>()
                    .join(", ");
                (
                    IntegrationState::Ambiguous,
                    format!("mais de um destino local possível: {options}"),
                )
            }
        };
        result.observations.push(IntegrationObservation {
            component: call.component.clone(),
            kind: IntegrationKind::HttpCall,
            source: call.source.clone(),
            target: format!("{} {}", method.to_ascii_uppercase(), call.path),
            line: Some(call.line),
            evidence: call.evidence.clone(),
            state,
            detail,
        });
    }

    let matched_targets: BTreeSet<String> = result
        .observations
        .iter()
        .filter(|obs| {
            obs.kind == IntegrationKind::HttpCall && obs.state == IntegrationState::Matched
        })
        .map(|obs| obs.target.clone())
        .collect();
    for route in &mut result.observations {
        if route.kind != IntegrationKind::HttpRoute || route.state != IntegrationState::Unresolved {
            continue;
        }
        if matched_targets.contains(&route.target) {
            route.state = IntegrationState::Matched;
            route.detail = "rota HTTP corresponde a chamada local observada".to_owned();
        }
    }
}

fn component_name_for_file(topology: &ComponentTopology, path: &str, text: &str) -> String {
    if let Some(label) = components::specialized_label(path, text) {
        return label.to_owned();
    }
    components::component_for_path(topology, path)
        .map(|item| item.name.clone())
        .unwrap_or_else(|| "raiz".to_owned())
}

fn component_roles_for_file(
    topology: &ComponentTopology,
    path: &str,
    text: &str,
) -> Vec<components::ComponentRole> {
    if let Some(component) = components::component_for_path(topology, path) {
        return component.roles.clone();
    }
    if components::specialized_label(path, text) == Some(DESKTOP_FRONTEND_LABEL) {
        return vec![components::ComponentRole::Frontend];
    }
    if components::specialized_label(path, text) == Some(DESKTOP_BACKEND_LABEL) {
        return vec![components::ComponentRole::Backend];
    }
    Vec::new()
}

fn has_backend_route_hint(text: &str) -> bool {
    [
        "app.get(",
        "router.post(",
        "fastify.get(",
        "@Get(",
        "@Controller(",
    ]
    .iter()
    .any(|needle| text.contains(needle))
}

fn has_frontend_http_hint(text: &str) -> bool {
    ["fetch(", "axios.get(", "axios.post(", "axios("]
        .iter()
        .any(|needle| text.contains(needle))
}

fn collect_http_routes(
    path: &str,
    text: &str,
    component: &str,
    routes: &mut Vec<HttpRouteObservation>,
    limitations: &mut Vec<String>,
) {
    let methods = ["get", "post", "put", "delete", "patch"];
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") || trimmed.starts_with("/*") || trimmed.starts_with('*') {
            continue;
        }
        for method in methods {
            for pattern in [format!(".{method}("), format!("@{}(", capitalize(method))] {
                if let Some(pos) = line.find(&pattern) {
                    let arg_start = pos + pattern.len();
                    match first_argument(line, arg_start) {
                        Argument::Literal(route_path) if route_path.starts_with('/') => {
                            routes.push(HttpRouteObservation {
                                component: component.to_owned(),
                                source: path.to_owned(),
                                line: index + 1,
                                method: method.to_owned(),
                                path: normalize_http_path(&route_path),
                                evidence: trimmed.to_owned(),
                            });
                        }
                        Argument::Literal(_) => {}
                        Argument::Dynamic(expr) => {
                            limitations.push(format!(
                                "{}:{} — rota HTTP dinâmica '{}' não foi associada",
                                path,
                                index + 1,
                                expr
                            ));
                        }
                    }
                }
            }
        }
    }
}

fn collect_http_calls(
    path: &str,
    text: &str,
    component: &str,
    calls: &mut Vec<HttpCallObservation>,
    limitations: &mut Vec<String>,
) {
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") || trimmed.starts_with("/*") || trimmed.starts_with('*') {
            continue;
        }
        if let Some(pos) = find_word_outside_literals(line, "fetch")
            && line.as_bytes().get(pos + 5) == Some(&b'(')
        {
            match first_argument(line, pos + 6) {
                Argument::Literal(url) => calls.push(http_call_from_url(
                    component,
                    path,
                    index + 1,
                    None,
                    url,
                    trimmed.to_owned(),
                    line,
                )),
                Argument::Dynamic(expr) => {
                    calls.push(HttpCallObservation {
                        component: component.to_owned(),
                        source: path.to_owned(),
                        line: index + 1,
                        method: None,
                        path: expr.clone(),
                        evidence: trimmed.to_owned(),
                        dynamic: true,
                        external: false,
                    });
                    limitations.push(format!(
                        "{}:{} — fetch com URL dinâmica '{}' não foi associado",
                        path,
                        index + 1,
                        expr
                    ));
                }
            }
        }
        for method in ["get", "post", "put", "delete", "patch"] {
            let needle = format!("axios.{method}(");
            if let Some(pos) = line.find(&needle) {
                let arg_start = pos + needle.len();
                match first_argument(line, arg_start) {
                    Argument::Literal(url) => calls.push(http_call_from_url(
                        component,
                        path,
                        index + 1,
                        Some(method.to_owned()),
                        url,
                        trimmed.to_owned(),
                        line,
                    )),
                    Argument::Dynamic(expr) => {
                        calls.push(HttpCallObservation {
                            component: component.to_owned(),
                            source: path.to_owned(),
                            line: index + 1,
                            method: Some(method.to_owned()),
                            path: expr.clone(),
                            evidence: trimmed.to_owned(),
                            dynamic: true,
                            external: false,
                        });
                        limitations.push(format!(
                            "{}:{} — axios.{method} com URL dinâmica '{}' não foi associado",
                            path,
                            index + 1,
                            expr
                        ));
                    }
                }
            }
        }
    }
}

fn http_call_from_url(
    component: &str,
    path: &str,
    line: usize,
    explicit_method: Option<String>,
    url: String,
    evidence: String,
    full_line: &str,
) -> HttpCallObservation {
    let method = explicit_method.or_else(|| extract_fetch_method(full_line));
    let external = url.starts_with("http://") || url.starts_with("https://");
    let dynamic = url.contains("${") || (!url.starts_with('/') && !external);
    let normalized = if external || dynamic {
        url
    } else {
        normalize_http_path(&url)
    };
    HttpCallObservation {
        component: component.to_owned(),
        source: path.to_owned(),
        line,
        method,
        path: normalized,
        evidence,
        dynamic,
        external,
    }
}

fn extract_fetch_method(line: &str) -> Option<String> {
    let lower = line.to_ascii_lowercase();
    for method in ["get", "post", "put", "delete", "patch"] {
        if lower.contains(&format!("method: '{method}'"))
            || lower.contains(&format!("method: \"{method}\""))
        {
            return Some(method.to_owned());
        }
    }
    None
}

fn normalize_http_path(path: &str) -> String {
    let no_query = path.split(['?', '#']).next().unwrap_or(path);
    if no_query.is_empty() {
        "/".to_owned()
    } else if no_query.starts_with('/') {
        no_query.to_owned()
    } else {
        format!("/{no_query}")
    }
}

fn route_matches_call(route: &HttpRouteObservation, method: &str, path: &str) -> bool {
    let method_ok = method == "ANY" || route.method.eq_ignore_ascii_case(method);
    method_ok && normalize_http_path(&route.path) == normalize_http_path(path)
}

fn capitalize(value: &str) -> String {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let mut out = first.to_ascii_uppercase().to_string();
    out.push_str(chars.as_str());
    out
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::analysis::analyze_observations;
    use crate::discovery::discover_without_contract;
    use crate::discovery::manifests::read_manifests;

    fn fixture(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/projects")
            .join(name)
    }

    fn observations(name: &str) -> IntegrationDiscovery {
        let root = fixture(name);
        let inventory = discover_without_contract(&root).expect("fixture inventory must succeed");
        observe_integrations(&inventory)
    }

    #[test]
    fn invokes_match_registered_commands_and_dynamic_calls_need_review() {
        let result = observations("integration_observations");
        let invoke = |target: &str| {
            result
                .observations
                .iter()
                .find(|item| item.kind == IntegrationKind::TauriInvoke && item.target == target)
                .expect("invoke observation must exist")
        };

        assert_eq!(invoke("known_command").state, IntegrationState::Matched);
        assert_eq!(
            invoke("missing_command").state,
            IntegrationState::Unresolved
        );
        assert_eq!(invoke("dynamicName").state, IntegrationState::NeedsReview);
        assert_eq!(
            invoke("template_${name}").state,
            IntegrationState::NeedsReview
        );
        assert!(
            result
                .limitations
                .iter()
                .any(|line| line.contains("chamada invoke fora do subconjunto literal"))
        );
    }

    #[test]
    fn tauri_commands_are_registered_declarations_not_import_edges() {
        let result = observations("integration_observations");
        assert!(result.observations.iter().any(|item| {
            item.kind == IntegrationKind::TauriCommand
                && item.target == "known_command"
                && item.state == IntegrationState::Matched
        }));
        assert!(result.observations.iter().any(|item| {
            item.kind == IntegrationKind::TauriCommand
                && item.target == "configured_command"
                && item.state == IntegrationState::Unresolved
        }));
        assert!(
            result
                .limitations
                .iter()
                .any(|line| line.contains("sem assinatura de função reconhecível"))
        );
    }

    #[test]
    fn extension_to_cli_records_binary_config_arguments_and_json_transport() {
        let result = observations("integration_observations");
        let cli = result
            .observations
            .iter()
            .find(|item| item.kind == IntegrationKind::CliInvocation)
            .expect("CLI observation must exist");
        assert_eq!(cli.component, "vscode-extension");
        assert_eq!(cli.state, IntegrationState::Matched);
        assert_eq!(cli.target, "vibe-coding-auditor-cli");
        assert!(cli.detail.contains("vibeCodingAuditor.cliPath"));
        assert!(cli.detail.contains("audit --format json"));
        assert!(
            result
                .limitations
                .iter()
                .any(|line| line.contains("spawn usa parâmetros dinâmicos"))
        );
    }

    #[test]
    fn component_coverage_separates_desktop_and_extension() {
        let root = fixture("integration_observations");
        let inventory = discover_without_contract(&root).expect("fixture inventory must succeed");
        let analysis =
            analyze_observations(&root, &inventory).expect("observation analysis must succeed");
        let files: BTreeSet<&str> = inventory
            .files
            .iter()
            .map(|file| file.path.as_str())
            .collect();
        let manifests = read_manifests(&root, &files);
        let topology =
            components::build_topology(&root, &inventory, &analysis, &manifests.observations);
        let coverage = build_component_coverage(&inventory, &topology);
        let names: Vec<&str> = coverage
            .iter()
            .map(|item| item.component.as_str())
            .collect();
        assert_eq!(
            names,
            vec!["desktop-backend", "desktop-frontend", "vscode-extension"]
        );
        assert!(
            coverage
                .iter()
                .all(|item| item.languages.iter().all(|language| language.files > 0))
        );
    }

    #[test]
    fn http_relations_are_classified_without_inventing_destinations() {
        let root = fixture("discovery_http_relations");
        let inventory = discover_without_contract(&root).expect("fixture inventory must succeed");
        let analysis =
            analyze_observations(&root, &inventory).expect("observation analysis must succeed");
        let files: BTreeSet<&str> = inventory
            .files
            .iter()
            .map(|file| file.path.as_str())
            .collect();
        let manifests = read_manifests(&root, &files);
        let topology =
            components::build_topology(&root, &inventory, &analysis, &manifests.observations);
        let result = observe_integrations_with_topology(&inventory, &topology);

        let calls: Vec<&IntegrationObservation> = result
            .observations
            .iter()
            .filter(|obs| obs.kind == IntegrationKind::HttpCall)
            .collect();
        assert!(calls.iter().any(|obs| {
            obs.state == IntegrationState::Matched && obs.target.contains("POST /api/users")
        }));
        assert!(calls.iter().any(|obs| {
            obs.state == IntegrationState::Ambiguous && obs.target.contains("/api/users")
        }));
        assert!(calls.iter().any(
            |obs| obs.state == IntegrationState::External && obs.target.contains("example.com")
        ));
        assert!(
            calls
                .iter()
                .any(|obs| obs.state == IntegrationState::NeedsReview)
        );
        assert!(
            calls
                .iter()
                .any(|obs| obs.state == IntegrationState::Unresolved
                    && obs.target.contains("/api/missing"))
        );
        assert!(result.observations.iter().any(|obs| {
            obs.kind == IntegrationKind::HttpRoute
                && obs.state == IntegrationState::Matched
                && obs.target.contains("/api/users")
        }));
    }

    #[test]
    fn component_coverage_does_not_depend_on_fixed_paths() {
        let root = fixture("discovery_generic_topology");
        let inventory = discover_without_contract(&root).expect("fixture inventory must succeed");
        let analysis =
            analyze_observations(&root, &inventory).expect("observation analysis must succeed");
        let files: BTreeSet<&str> = inventory
            .files
            .iter()
            .map(|file| file.path.as_str())
            .collect();
        let manifests = read_manifests(&root, &files);
        let topology =
            components::build_topology(&root, &inventory, &analysis, &manifests.observations);
        let coverage = build_component_coverage(&inventory, &topology);
        let names: Vec<&str> = coverage
            .iter()
            .map(|item| item.component.as_str())
            .collect();

        assert!(names.contains(&DESKTOP_FRONTEND_LABEL));
        assert!(names.contains(&"@loja/faturamento"));
        assert!(names.contains(&"rascunhos"));
    }

    #[test]
    fn nested_artifacts_directory_is_ignored_by_default() {
        assert!(super::super::is_default_ignored_dir(
            "extensions/vscode/e2e/artifacts"
        ));
        assert!(super::super::is_default_ignored_dir(
            "extensions/vscode/.vscode-test"
        ));
        assert!(!super::super::is_default_ignored_dir("src/artifacts"));
    }
}
