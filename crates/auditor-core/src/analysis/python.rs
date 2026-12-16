//! Analisador determinístico de importações Python.
//!
//! O scanner não executa código do projeto: comentários `#` e strings,
//! inclusive triplas, são mascarados antes da leitura. Nomes absolutos só viram
//! aresta quando o primeiro segmento é um módulo do contrato; nomes relativos
//! são resolvidos contra o inventário. Fora disso, o nome é relacionado a uma
//! distribuição declarada somente quando a equivalência é determinística, ou a
//! um built-in conhecido. O que não pode ser resolvido vira revisão ou
//! limitação, nunca uma conclusão inventada.

use std::collections::{BTreeSet, HashSet};
use std::path::{Component, Path};

use super::{
    AnalysisRecorder, DependencyKind, EdgeLocation, FileAnalysisInput, Module, ReviewItem,
    ReviewReason, find_word, record_external_package,
};
use crate::contract::Contract;
use crate::discovery::matches_pattern;
use crate::resolution::ResolutionContext;

/// Extensões com analisador disponível.
pub(super) fn is_supported_extension(extension: Option<&str>) -> bool {
    extension == Some("py")
}

/// Sufixos de arquivo tentados para um caminho de módulo Python.
const MODULE_SUFFIXES: &[&str] = &[".py", "/__init__.py"];

/// Estado preservado entre linhas para strings triplas.
#[derive(Default)]
struct ScanState {
    quote: Option<char>,
    triple: bool,
}

/// Substitui comentários e strings por marcadores, preservando o código.
fn mask_line(line: &str, state: &mut ScanState) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut masked = String::with_capacity(line.len());
    let mut index = 0;

    while index < chars.len() {
        let ch = chars[index];

        if let Some(quote) = state.quote {
            if ch == '\\' {
                index += 2;
                continue;
            }
            if state.triple {
                if ch == quote
                    && index + 2 < chars.len()
                    && chars[index + 1] == quote
                    && chars[index + 2] == quote
                {
                    state.quote = None;
                    state.triple = false;
                    index += 3;
                    continue;
                }
            } else if ch == quote {
                state.quote = None;
            }
            index += 1;
            continue;
        }

        match ch {
            '#' => break,
            '\'' | '"' => {
                masked.push('\0');
                if index + 2 < chars.len() && chars[index + 1] == ch && chars[index + 2] == ch {
                    state.triple = true;
                    index += 3;
                } else {
                    state.triple = false;
                    index += 1;
                }
                state.quote = Some(ch);
            }
            _ => {
                masked.push(ch);
                index += 1;
            }
        }
    }

    masked
}

/// Fim do segmento atual, delimitado por ponto e vírgula.
fn segment_end(masked: &str, from: usize) -> usize {
    masked
        .get(from..)
        .and_then(|rest| rest.find(';'))
        .map(|offset| from + offset)
        .unwrap_or(masked.len())
}

/// Avança sobre espaços ASCII dentro do segmento.
fn skip_spaces(masked: &str, mut position: usize, end: usize) -> usize {
    while position < end
        && masked
            .as_bytes()
            .get(position)
            .is_some_and(|byte| byte.is_ascii_whitespace())
    {
        position += 1;
    }
    position
}

/// Lê um caminho pontuado formado por identificadores ASCII.
fn parse_dotted(text: &str, from: usize, end: usize) -> Option<(String, usize)> {
    let bytes = text.as_bytes();
    let mut position = from;
    let mut value = String::new();
    let mut after_dot = true;

    while position < end {
        let byte = bytes[position];
        if byte.is_ascii_alphanumeric() || byte == b'_' {
            value.push(byte as char);
            after_dot = false;
            position += 1;
        } else if byte == b'.' && !after_dot {
            value.push('.');
            after_dot = true;
            position += 1;
        } else {
            break;
        }
    }

    if value.is_empty() || after_dot {
        None
    } else {
        Some((value, position))
    }
}

/// Extrai o módulo de um `from ... import ...`.
fn from_specifier(masked: &str, start: usize, import_at: usize) -> Option<String> {
    let raw = masked.get(start..import_at)?.trim();
    if raw.is_empty() {
        return None;
    }

    let mut dots = 0;
    while raw.as_bytes().get(dots) == Some(&b'.') {
        dots += 1;
    }
    if dots == raw.len() {
        return Some(".".repeat(dots));
    }
    let (path, _) = parse_dotted(raw, dots, raw.len())?;
    Some(format!("{}{}", ".".repeat(dots), path))
}

/// Extrai os módulos referenciados por `import` e `from ... import`.
fn parse_specifiers(masked: &str) -> Vec<String> {
    let mut specifiers = Vec::new();
    let mut consumed = Vec::new();

    let mut cursor = 0;
    while let Some(index) = find_word(masked, "from", cursor) {
        let start = index + "from".len();
        let end = segment_end(masked, start);
        let Some(import_at) = masked
            .get(start..end)
            .and_then(|segment| find_word(segment, "import", 0))
            .map(|at| start + at)
        else {
            cursor = start.max(index + 1);
            continue;
        };
        if let Some(specifier) = from_specifier(masked, start, import_at) {
            specifiers.push(specifier);
        }
        consumed.push((index, import_at + "import".len()));
        cursor = import_at + "import".len();
    }

    let mut cursor = 0;
    while let Some(index) = find_word(masked, "import", cursor) {
        cursor = index + "import".len();
        if consumed
            .iter()
            .any(|(start, end)| index >= *start && index < *end)
        {
            continue;
        }

        let end = segment_end(masked, cursor);
        let mut position = skip_spaces(masked, cursor, end);
        while position < end {
            let Some((path, next)) = parse_dotted(masked, position, end) else {
                break;
            };
            specifiers.push(path);
            position = skip_spaces(masked, next, end);

            while position < end && masked.as_bytes()[position] != b',' {
                position += 1;
            }

            if position < end && masked.as_bytes()[position] == b',' {
                position = skip_spaces(masked, position + 1, end);
                continue;
            }
            break;
        }
        cursor = end.max(cursor + 1);
    }

    specifiers
}

/// Converte `..pacote.modulo` em um caminho relativo à raiz, sem tocar o disco.
fn resolve_relative(path: &str, specifier: &str) -> Option<String> {
    let dots = specifier.chars().take_while(|ch| *ch == '.').count();
    if dots == 0 {
        return None;
    }

    let mut parts: Vec<String> = Path::new(path)
        .parent()?
        .components()
        .filter_map(|component| match component {
            Component::Normal(value) => Some(value.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect();

    if dots > parts.len() {
        return None;
    }
    for _ in 1..dots {
        parts.pop()?;
    }

    let rest = &specifier[dots..];
    if !rest.is_empty() {
        for component in rest.split('.') {
            if component.is_empty() {
                return None;
            }
            parts.push(component.to_owned());
        }
    }

    if parts.is_empty() {
        None
    } else {
        Some(parts.join("/"))
    }
}

/// Caminhos de arquivo possíveis para uma base de módulo Python.
fn candidate_files(base: &str) -> Vec<String> {
    MODULE_SUFFIXES
        .iter()
        .map(|suffix| format!("{base}{suffix}"))
        .collect()
}

/// Encontra arquivos do inventário que correspondem a um módulo absoluto.
fn absolute_files(files: &HashSet<&str>, dotted: &str) -> Vec<String> {
    let shared: BTreeSet<&str> = files.iter().copied().collect();
    crate::resolution::resolve_python_module(dotted, &shared)
}

/// Dados imutáveis usados ao classificar cada especificador Python.
struct SpecifierContext<'a> {
    contract: &'a Contract,
    contract_names: &'a HashSet<String>,
    files: &'a HashSet<&'a str>,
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

/// Classifica um especificador e registra arestas, revisões ou limitações.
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
    let relative = specifier.starts_with('.');
    let dots = specifier.chars().take_while(|ch| *ch == '.').count();

    if relative && dots == specifier.len() {
        recorder.analysis.limitations.push(format!(
            "{path}:{line} import relativo sem módulo nomeado não gera aresta"
        ));
        return;
    }

    let candidate_paths: Vec<String> = if relative {
        let Some(base) = resolve_relative(path, specifier) else {
            recorder.analysis.limitations.push(format!(
                "{path}:{line} import relativo fora da raiz: {specifier}"
            ));
            return;
        };
        candidate_files(&base)
            .into_iter()
            .filter(|candidate| inputs.files.contains(candidate.as_str()))
            .collect()
    } else {
        let Some(first) = specifier.split('.').next() else {
            return;
        };
        if !inputs.contract_names.contains(first) {
            record_external_package(
                specifier,
                inputs.resolution.classify_python(first),
                evidence,
                path,
                line,
                &mut *recorder.analysis,
            );
            return;
        }
        absolute_files(inputs.files, specifier)
    };

    if candidate_paths.is_empty() {
        if relative {
            let detail = "import relativo não resolvido no inventário".to_owned();
            recorder
                .analysis
                .limitations
                .push(format!("{path}:{line} {detail}: {specifier}"));
            recorder.record_observed_dependency(path, specifier, detail, location);
        } else {
            recorder.analysis.reviews.push(ReviewItem {
                path: path.to_owned(),
                line: Some(line),
                reason: ReviewReason::UnresolvedDependency,
                detail: format!(
                    "{specifier}: módulo do contrato sem arquivo Python correspondente"
                ),
            });
        }
        return;
    }

    if candidate_paths.len() > 1 {
        recorder.analysis.reviews.push(ReviewItem {
            path: path.to_owned(),
            line: Some(line),
            reason: ReviewReason::UnresolvedDependency,
            detail: format!(
                "{specifier}: destino ambíguo ({})",
                candidate_paths.join(", ")
            ),
        });
        return;
    }

    let resolved_path = &candidate_paths[0];
    let matching_modules: Vec<&Module> = inputs
        .contract
        .architecture
        .modules
        .iter()
        .filter(|candidate| matches_pattern(&candidate.path, resolved_path))
        .collect();

    if matching_modules.len() > 1 {
        let mut candidates: Vec<&str> = matching_modules
            .iter()
            .map(|module| module.name.as_str())
            .collect();
        candidates.sort_unstable();
        recorder.record_dependency(
            inputs.module,
            specifier,
            DependencyKind::Unresolved,
            format!(
                "destino Python ambíguo entre módulos do contrato (candidatos: {})",
                candidates.join(", ")
            ),
            location,
        );
        return;
    }

    let Some(target_module) = matching_modules.first().copied() else {
        recorder.analysis.reviews.push(ReviewItem {
            path: path.to_owned(),
            line: Some(line),
            reason: ReviewReason::UnresolvedDependency,
            detail: format!(
                "{specifier}: arquivo resolvido {resolved_path} não pertence a nenhum módulo do contrato"
            ),
        });
        return;
    };

    let target = target_module.name.as_str();
    if target == inputs.module.name {
        return;
    }

    let (kind, detail) = if inputs
        .module
        .allowed_dependencies
        .iter()
        .any(|allowed| allowed == target)
    {
        (
            DependencyKind::Allowed,
            "destino Python resolvido e presente em allowed_dependencies".to_owned(),
        )
    } else {
        (
            DependencyKind::Forbidden,
            "destino Python resolvido no contrato, mas ausente de allowed_dependencies".to_owned(),
        )
    };

    recorder.record_dependency(inputs.module, target, kind, detail, location);
}

/// Registra especificadores Python como relações observadas, com estado de pacote.
pub(super) fn observe_text(
    path: &str,
    text: &str,
    context: &ResolutionContext,
    recorder: &mut AnalysisRecorder<'_>,
) {
    let mut state = ScanState::default();
    for (index, raw_line) in text.lines().enumerate() {
        let masked = mask_line(raw_line, &mut state);
        for specifier in parse_specifiers(&masked) {
            recorder.record_observed_dependency(
                path,
                &specifier,
                "especificador Python observado; sem contrato para classificação".to_owned(),
                EdgeLocation {
                    path,
                    line: Some(index + 1),
                    evidence: Some(raw_line.trim()),
                },
            );
            if !specifier.starts_with('.') {
                let first = specifier.split('.').next().unwrap_or(&specifier);
                record_external_package(
                    &specifier,
                    context.classify_python(first),
                    raw_line.trim(),
                    path,
                    index + 1,
                    &mut *recorder.analysis,
                );
            }
        }
    }
}

/// Analisa um arquivo Python e acrescenta arestas, revisões e limitações.
pub(super) fn analyze_text(input: FileAnalysisInput<'_>, recorder: &mut AnalysisRecorder<'_>) {
    let Some(module) = input.module else {
        if input.contract.is_none() {
            observe_text(input.path, input.text, input.resolution, recorder);
        }
        return;
    };
    let contract = input.contract.expect("mapped module requires a contract");

    let files: HashSet<&str> = input
        .inventory
        .files
        .iter()
        .map(|file| file.path.as_str())
        .collect();
    let specifiers = SpecifierContext {
        contract,
        contract_names: input.contract_names,
        files: &files,
        resolution: input.resolution,
        module,
        path: input.path,
    };
    let mut state = ScanState::default();

    for (index, raw_line) in input.text.lines().enumerate() {
        let masked = mask_line(raw_line, &mut state);
        for specifier in parse_specifiers(&masked) {
            classify_specifier(
                &specifiers,
                SpecifierSite {
                    line: index + 1,
                    evidence: raw_line.trim(),
                    specifier: &specifier,
                },
                recorder,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{Analysis, AnalysisCoverage};
    use crate::contract::{Architecture, ArchitectureStyle, Project, Scan};

    #[test]
    fn comments_and_triple_strings_are_masked() {
        let mut state = ScanState::default();
        assert_eq!(mask_line("# from domain.entity import X", &mut state), "");
        assert_eq!(mask_line("texto = \"\"\"", &mut state), "texto = \0");
        assert_eq!(mask_line("from domain.entity import X", &mut state), "");
        assert_eq!(mask_line("\"\"\"", &mut state), "");
        assert_eq!(
            mask_line("from infra.client import Y", &mut state),
            "from infra.client import Y"
        );
    }

    #[test]
    fn absolute_and_relative_imports_are_recognized() {
        let masked = mask_line(
            "import domain.entity, infra.client as client",
            &mut ScanState::default(),
        );
        assert_eq!(
            parse_specifiers(&masked),
            vec!["domain.entity", "infra.client"]
        );

        let masked = mask_line(
            "from ..domain.entity import Entity",
            &mut ScanState::default(),
        );
        assert_eq!(parse_specifiers(&masked), vec!["..domain.entity"]);

        let masked = mask_line("from . import local", &mut ScanState::default());
        assert_eq!(parse_specifiers(&masked), vec!["."]);
    }

    #[test]
    fn from_import_does_not_create_a_second_specifier() {
        let masked = mask_line(
            "from domain.entity import Entity",
            &mut ScanState::default(),
        );
        assert_eq!(parse_specifiers(&masked), vec!["domain.entity"]);
    }

    #[test]
    fn relative_paths_are_normalized_without_touching_the_disk() {
        assert_eq!(
            resolve_relative("src/application/use_case.py", "..domain.entity"),
            Some("src/domain/entity".to_owned())
        );
        assert_eq!(
            resolve_relative("src/application/use_case.py", ".dominio"),
            Some("src/application/dominio".to_owned())
        );
        assert_eq!(resolve_relative("src/use_case.py", "..fora"), None);
    }

    #[test]
    fn scanner_regression_ignores_comments_and_triple_strings() {
        let mut state = ScanState::default();
        let masked = [
            "# from dominio.entidade import Falso",
            "texto = \"\"\"",
            "from infra.cliente import Falso",
            "\"\"\"",
            "from ..dominio.entidade import Verdadeiro;",
            "import dominio.servico as servico;",
        ]
        .iter()
        .map(|line| mask_line(line, &mut state))
        .collect::<Vec<_>>()
        .join("\n");

        assert_eq!(
            parse_specifiers(&masked),
            vec!["..dominio.entidade", "dominio.servico"]
        );
    }

    #[test]
    fn ambiguous_python_target_is_unresolved_regardless_of_module_order() {
        let application = Module {
            name: "application".to_owned(),
            path: "src/application/**".to_owned(),
            responsibility: "Casos de uso".to_owned(),
            allowed_dependencies: vec!["domain".to_owned()],
        };
        let domain = Module {
            name: "domain".to_owned(),
            path: "src/domain/**".to_owned(),
            responsibility: "Domínio".to_owned(),
            allowed_dependencies: Vec::new(),
        };
        let entities = Module {
            name: "entities".to_owned(),
            path: "src/**/entity.py".to_owned(),
            responsibility: "Entidades".to_owned(),
            allowed_dependencies: Vec::new(),
        };

        for modules in [
            vec![application.clone(), domain.clone(), entities.clone()],
            vec![entities, domain, application.clone()],
        ] {
            let contract = Contract {
                schema_version: 1,
                project: Project {
                    name: "ambiguidade-python".to_owned(),
                },
                scan: Scan {
                    include: vec!["src/**/*.py".to_owned()],
                    exclude: Vec::new(),
                },
                architecture: Architecture {
                    style: ArchitectureStyle::ModularMonolith,
                    modules,
                    layers: Vec::new(),
                    domains: Vec::new(),
                    exceptions: Vec::new(),
                    rules: Vec::new(),
                },
            };
            let contract_names: HashSet<String> = contract
                .architecture
                .modules
                .iter()
                .map(|module| module.name.clone())
                .collect();
            let files: HashSet<&str> = ["src/application/use_case.py", "src/domain/entity.py"]
                .into_iter()
                .collect();
            let mut analysis = Analysis {
                modules: Vec::new(),
                workspace: None,
                edges: Vec::new(),
                external_packages: Vec::new(),
                reviews: Vec::new(),
                module_declarations: Vec::new(),
                limitations: Vec::new(),
                duplicate_lines: Vec::new(),
                coverage: AnalysisCoverage::default(),
            };
            let mut recorded_edge_keys = HashSet::new();
            let mut recorder = AnalysisRecorder {
                analysis: &mut analysis,
                recorded_edge_keys: &mut recorded_edge_keys,
            };

            classify_specifier(
                &SpecifierContext {
                    contract: &contract,
                    contract_names: &contract_names,
                    files: &files,
                    resolution: &ResolutionContext::default(),
                    module: &application,
                    path: "src/application/use_case.py",
                },
                SpecifierSite {
                    line: 1,
                    evidence: "from domain.entity import Entity",
                    specifier: "domain.entity",
                },
                &mut recorder,
            );

            assert_eq!(analysis.edges.len(), 1);
            let edge = &analysis.edges[0];
            assert_eq!(edge.from, "application");
            assert_eq!(edge.to, "domain.entity");
            assert_eq!(edge.kind, DependencyKind::Unresolved);

            let review = analysis
                .reviews
                .iter()
                .find(|review| review.reason == ReviewReason::UnresolvedDependency)
                .expect("ambiguous target must require review");
            assert_eq!(
                review.detail,
                "domain.entity: destino Python ambíguo entre módulos do contrato (candidatos: domain, entities)"
            );
        }
    }
}
