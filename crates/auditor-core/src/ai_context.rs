//! Geração determinística de contexto para compartilhamento manual com IA.
//!
//! O texto produzido aqui deriva somente de um relatório já calculado pelo
//! núcleo. Nenhuma regra é reavaliada, nenhum arquivo é lido neste módulo e
//! nenhum conteúdo é enviado a serviço externo: a cópia depende de uma ação
//! explícita da pessoa.

use std::error::Error;
use std::fmt;

use crate::audit::execution_mode_label;
use crate::findings::Finding;
use crate::report::{AuditReport, coverage_scope_notice, finding_location};

/// Número máximo de linhas copiadas de um trecho de evidência.
const MAX_SNIPPET_LINES: usize = 8;

/// Número máximo de caracteres copiados de um trecho de evidência.
const MAX_SNIPPET_CHARS: usize = 1200;

/// Falha ao selecionar o achado pedido para o contexto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AiContextError {
    /// O identificador informado não existe no relatório.
    FindingNotFound(String),
}

impl fmt::Display for AiContextError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FindingNotFound(id) => write!(formatter, "achado não encontrado: {id}"),
        }
    }
}

impl Error for AiContextError {}

/// Monta o contexto de um achado específico, ou de todos quando `id` é nulo.
///
/// A seleção é feita pelo identificador estável do achado; a ordem de
/// apresentação é sempre a ordem do relatório, nunca a dos filtros da interface.
pub fn context(report: &AuditReport, id: Option<&str>) -> Result<String, AiContextError> {
    let selected: Vec<&Finding> = match id {
        Some(id) => vec![
            report
                .findings
                .iter()
                .find(|finding| finding.id == id)
                .ok_or_else(|| AiContextError::FindingNotFound(id.to_owned()))?,
        ],
        None => report.findings.iter().collect(),
    };
    Ok(render(report, &selected))
}

/// Nomes de campos cujo valor é sempre ocultado no texto copiado.
///
/// A lista é curta e explícita: mascarar mais do que isso destruiria evidência
/// útil. O texto final continua sujeito à revisão da pessoa antes da cópia.
const SENSITIVE_NAMES: &[&str] = &[
    "client_secret",
    "client-secret",
    "private_key",
    "private-key",
    "password",
    "passwd",
    "secret",
    "token",
    "api_key",
    "api-key",
    "apikey",
    "access_key",
    "access-key",
    "authorization",
    "bearer",
    "session_id",
    "cookie",
];

/// Mascara padrões óbvios de segredo em trechos de código ou configuração.
///
/// A detecção é conservadora e local: chaves privadas PEM, credenciais em URL,
/// identificadores de chave AWS e atribuições com nome sensível conhecido.
/// Texto que não contém nenhum desses padrões permanece intacto.
pub fn mask_secrets(text: &str) -> String {
    text.lines()
        .map(|line| {
            let mut ranges = assignment_ranges(line);
            ranges.extend(bearer_ranges(line));
            ranges.extend(aws_key_ranges(line));
            ranges.sort_by_key(|(start, _)| *start);
            ranges.dedup();

            let mut masked = String::new();
            let mut cursor = 0;
            for (start, end) in ranges {
                if start < cursor || end > line.len() {
                    continue;
                }
                masked.push_str(&line[cursor..start]);
                masked.push_str("[valor oculto]");
                cursor = end;
            }
            masked.push_str(&line[cursor..]);

            if masked.contains("-----BEGIN") && masked.contains("PRIVATE KEY-----") {
                "[linha com chave privada oculta]".to_owned()
            } else {
                mask_url_credentials(&masked)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Encontra valores logo após nomes sensíveis, sem usar expressões regulares.
fn assignment_ranges(line: &str) -> Vec<(usize, usize)> {
    let lower = line.to_ascii_lowercase();
    let mut ranges = Vec::new();

    for name in SENSITIVE_NAMES {
        for (start, _) in lower.match_indices(name) {
            let after_name = start + name.len();
            let mut cursor = after_name;
            let bytes = line.as_bytes();
            while cursor < bytes.len() && matches!(bytes[cursor], b' ' | b'\t') {
                cursor += 1;
            }
            let has_delimiter = cursor < bytes.len() && matches!(bytes[cursor], b':' | b'=');
            let bearer_word = *name == "bearer" && cursor == after_name;
            if !has_delimiter && !bearer_word {
                continue;
            }
            if has_delimiter {
                cursor += 1;
                while cursor < bytes.len() && matches!(bytes[cursor], b' ' | b'\t') {
                    cursor += 1;
                }
            }
            let quoted = cursor < bytes.len() && matches!(bytes[cursor], b'"' | b'\'');
            let value_start = if quoted { cursor + 1 } else { cursor };
            let value_end = if quoted {
                let quote = bytes[cursor];
                line[value_start..]
                    .find(quote as char)
                    .map_or(line.len(), |offset| value_start + offset)
            } else {
                value_end(line, cursor)
            };
            if value_end > value_start && !line[value_start..value_end].starts_with('[') {
                if quoted {
                    let end = if value_end < line.len() {
                        value_end + 1
                    } else {
                        value_end
                    };
                    ranges.push((cursor, end));
                } else {
                    ranges.push((value_start, value_end));
                }
            }
        }
    }

    ranges
}

/// Fim de um valor delimitado por espaço, pontuação comum ou fim da linha.
fn value_end(line: &str, start: usize) -> usize {
    for (offset, character) in line[start..].char_indices() {
        if matches!(
            character,
            ' ' | '\t' | ',' | ';' | '"' | '\'' | ')' | '}' | ']'
        ) {
            return start + offset;
        }
    }
    line.len()
}

/// Tokens após `Bearer` são ocultados mesmo quando o cabeçalho já foi mascarado.
fn bearer_ranges(line: &str) -> Vec<(usize, usize)> {
    let lower = line.to_ascii_lowercase();
    let bytes = line.as_bytes();
    lower
        .match_indices("bearer")
        .filter_map(|(start, _)| {
            let mut cursor = start + "bearer".len();
            while cursor < bytes.len() && matches!(bytes[cursor], b' ' | b'\t') {
                cursor += 1;
            }
            let end = value_end(line, cursor);
            (end > cursor).then_some((cursor, end))
        })
        .collect()
}

/// Identificadores de chave AWS têm formato fixo e são sempre ocultados.
fn aws_key_ranges(line: &str) -> Vec<(usize, usize)> {
    line.match_indices("AKIA")
        .filter_map(|(start, _)| {
            let end = start + 20;
            if end <= line.len()
                && line[start..end]
                    .chars()
                    .all(|character| character.is_ascii_uppercase() || character.is_ascii_digit())
            {
                Some((start, end))
            } else {
                None
            }
        })
        .collect()
}

/// Substitui `usuario:senha` em URLs por um marcador, mantendo o host visível.
fn mask_url_credentials(line: &str) -> String {
    let Some(scheme) = line.find("://") else {
        return line.to_owned();
    };
    let after_scheme = scheme + 3;
    let Some(at) = line[after_scheme..].find('@') else {
        return line.to_owned();
    };
    let at = after_scheme + at;
    let credentials = &line[after_scheme..at];
    if !credentials.contains(':') || credentials.contains(char::is_whitespace) {
        return line.to_owned();
    }
    format!("{}://[credenciais ocultas]{}", &line[..scheme], &line[at..])
}

/// Limita o trecho copiado para evitar incluir arquivos ou blocos grandes.
fn bounded(text: &str) -> String {
    let mut out = String::new();
    let mut lines = 0;
    let mut truncated = false;
    for (chars, character) in text.chars().enumerate() {
        if character == '\n' && lines + 1 >= MAX_SNIPPET_LINES {
            truncated = true;
            break;
        }
        if chars >= MAX_SNIPPET_CHARS {
            truncated = true;
            break;
        }
        if character == '\n' {
            lines += 1;
        }
        out.push(character);
    }
    if truncated {
        out.push_str("\n[... trecho limitado]");
    }
    out
}

fn push_line(lines: &mut Vec<String>, label: &str, value: &str) {
    let value = value.trim();
    if !value.is_empty() {
        lines.push(format!("{label}: {value}"));
    }
}

fn render(report: &AuditReport, selected: &[&Finding]) -> String {
    let mut lines = vec![
        "# Contexto para IA — Vibe Coding Auditor".to_owned(),
        String::new(),
        "Texto gerado localmente. Revise antes de copiar: nada foi enviado automaticamente."
            .to_owned(),
        String::new(),
        format!("Projeto: {}", report.project),
        execution_mode_label(report.mode, &report.contract),
        format!(
            "Achados incluídos: {} de {}",
            selected.len(),
            report.findings.len()
        ),
    ];

    if selected.is_empty() {
        lines.push(String::new());
        lines.push(
            "Não há achados neste relatório; não existe contexto de achado para copiar.".to_owned(),
        );
    }

    for (index, finding) in selected.iter().enumerate() {
        lines.push(String::new());
        lines.push(format!("## Achado {}", index + 1));
        push_line(&mut lines, "Identificador", &finding.id);
        push_line(&mut lines, "Título", finding.person_title());
        push_line(
            &mut lines,
            "Regra técnica",
            &format!("{} — {}", finding.rule_id, finding.person_kind_label()),
        );
        push_line(&mut lines, "Local", &finding_location(finding));

        if let Some(explanation) = &finding.explanation {
            push_line(&mut lines, "O que foi observado", &explanation.observed);
            push_line(&mut lines, "O que isso significa", &explanation.meaning);
            push_line(
                &mut lines,
                "Por que merece atenção",
                &explanation.why_it_matters,
            );
            push_line(
                &mut lines,
                "O que fazer agora",
                &explanation.next_steps.join("; "),
            );
            push_line(
                &mut lines,
                "Quando revisar antes de mudar",
                &explanation.review_before_changing,
            );
            push_line(&mut lines, "O que foi verificado", &explanation.scope);
        } else {
            push_line(&mut lines, "O que foi observado", &finding.message);
        }

        if let Some(evidence) = &finding.evidence {
            let snippet = bounded(&mask_secrets(evidence));
            if !snippet.trim().is_empty() {
                lines.push(String::new());
                lines.push("Evidência (trecho limitado; segredos óbvios mascarados):".to_owned());
                lines.push(snippet);
            }
        }
        push_line(&mut lines, "Esperado", &mask_secrets(&finding.expected));
        push_line(&mut lines, "Sugestão", &mask_secrets(&finding.suggestion));
    }

    lines.push(String::new());
    lines.push("## Fronteiras do relatório".to_owned());
    // O núcleo já replica as limitações do check-up em `report.limitations`.
    // Reler `checkup.limitations` duplicaria as mesmas frases no texto copiado.
    for limitation in &report.limitations {
        push_line(&mut lines, "Limitação", limitation);
    }
    push_line(
        &mut lines,
        "Cobertura",
        &format!(
            "{} de {} arquivo(s) de código analisados",
            report.coverage.code_files_analyzed, report.coverage.code_files_included
        ),
    );
    if let Some(notice) = coverage_scope_notice(&report.coverage) {
        push_line(&mut lines, "Aviso", &notice);
    }

    lines.push(String::new());
    lines.push("## Objetivo da conversa".to_owned());
    lines.push(
        "Explique a causa provável, apresente opções e indique riscos antes de propor alterações."
            .to_owned(),
    );
    lines.push(
        "Não altere arquivos, não remova regras ou dispensas e não aprove a arquitetura sem decisão humana."
            .to_owned(),
    );
    lines.push(
        "Trate este contexto como hipótese a revisar: regras, severidades e conclusões continuam sob responsabilidade humana."
            .to_owned(),
    );

    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::AnalysisCoverage;
    use crate::audit::{ContractStatus, ExecutionMode};
    use crate::findings::{FindingExplanation, FindingKind, Severity};
    use crate::report::{CheckupSection, ReportSummary, SkipReasonSummary};

    fn report_with(findings: Vec<Finding>) -> AuditReport {
        AuditReport {
            project: "projeto-teste".to_owned(),
            schema_version: 1,
            report_schema_version: 2,
            summary: ReportSummary {
                files_included: 4,
                files_skipped: 0,
                modules: 2,
                packages: 0,
                edges: 1,
                findings: findings.len(),
                errors: 0,
                warnings: 0,
                infos: 0,
                needs_review: findings.len(),
            },
            skip_summary: SkipReasonSummary::default(),
            findings,
            exceptions_applied: Vec::new(),
            limitations: vec!["somente imports estáticos foram lidos".to_owned()],
            coverage: AnalysisCoverage {
                code_files_included: 4,
                code_files_analyzed: 3,
                code_files_not_analyzed: 1,
                unsupported_code_extensions: Vec::new(),
                partial: true,
            },
            external_packages: Vec::new(),
            mode: ExecutionMode::Checkup,
            contract: ContractStatus::Missing,
            checkup: None,
        }
    }

    fn finding() -> Finding {
        Finding {
            id: "checkup.cycle:src/a.rs".to_owned(),
            rule_id: "checkup.cycle".to_owned(),
            severity: Severity::NeedsReview,
            title: "Ciclo detectado".to_owned(),
            message: "Há um ciclo entre arquivos.".to_owned(),
            path: "src/a.rs".to_owned(),
            line_start: Some(3),
            line_end: None,
            evidence: Some("use crate::b::B;".to_owned()),
            expected: "nenhum ciclo".to_owned(),
            suggestion: "Revise a ligação.".to_owned(),
            confidence: None,
            explanation: Some(FindingExplanation {
                plain_title: "Uma parte depende de outra e volta".to_owned(),
                kind: FindingKind::NeedsReview,
                observed: "O arquivo A usa o arquivo B e o B volta ao A.".to_owned(),
                meaning: "A mudança em um ponto afeta o outro.".to_owned(),
                why_it_matters: "Pode dificultar alterações isoladas.".to_owned(),
                next_steps: vec!["Confirme a intenção".to_owned()],
                review_before_changing: "Revise antes de mudar.".to_owned(),
                scope: "Arquivos incluídos na análise.".to_owned(),
            }),
        }
    }

    #[test]
    fn context_is_bounded_and_keeps_the_core_explanation() {
        let report = report_with(vec![finding()]);
        let text = context(&report, None).expect("context must succeed");

        assert!(text.contains("Uma parte depende de outra e volta"));
        assert!(text.contains("checkup.cycle"));
        assert!(text.contains("src/a.rs:3"));
        assert!(text.contains("use crate::b::B;"));
        assert!(text.contains("somente imports estáticos foram lidos"));
        assert!(text.contains("Cobertura parcial:"));
        assert!(text.contains("Não altere arquivos"));
        assert_eq!(text, context(&report, None).expect("deterministic context"));
    }

    #[test]
    fn context_does_not_repeat_the_mode_prefix_or_checkup_limitations() {
        let mut report = report_with(vec![finding()]);
        report.checkup = Some(CheckupSection {
            checks: Vec::new(),
            limitations: vec!["somente imports estáticos foram lidos".to_owned()],
            observations: Vec::new(),
        });

        let text = context(&report, None).expect("context must succeed");
        assert!(!text.contains("Modo: Modo:"));
        assert!(text.contains("Modo: check-up rápido"));
        assert_eq!(
            text.matches("Limitação: somente imports estáticos foram lidos")
                .count(),
            1
        );
    }

    #[test]
    fn context_selects_one_finding_by_stable_id() {
        let mut second = finding();
        second.id = "checkup.cycle:src/b.rs".to_owned();
        second.path = "src/b.rs".to_owned();
        let report = report_with(vec![finding(), second]);

        let text = context(&report, Some("checkup.cycle:src/b.rs"))
            .expect("existing finding must be selected");
        assert!(text.contains("src/b.rs:3"));
        assert!(!text.contains("src/a.rs:3"));
        assert!(text.contains("Achados incluídos: 1 de 2"));

        assert_eq!(
            context(&report, Some("inexistente")),
            Err(AiContextError::FindingNotFound("inexistente".to_owned()))
        );
    }

    #[test]
    fn context_without_findings_says_so_instead_of_inventing_content() {
        let text = context(&report_with(Vec::new()), None).expect("empty context must succeed");
        assert!(text.contains("Não há achados neste relatório"));
        assert!(text.contains("Achados incluídos: 0 de 0"));
    }

    #[test]
    fn context_falls_back_to_the_core_message_without_an_explanation() {
        let mut item = finding();
        item.explanation = None;
        let text = context(&report_with(vec![item]), None).expect("context must succeed");
        assert!(text.contains("Há um ciclo entre arquivos."));
        assert!(text.contains("Ciclo detectado"));
    }

    #[test]
    fn mask_secrets_hides_obvious_credentials_and_keeps_plain_code() {
        let masked = mask_secrets(
            "const password = \"abc123\";\nAuthorization: Bearer eyJhbGciOi\nhttps://user:secret@host/db\nAKIA1234567890ABCDEF\n-----BEGIN PRIVATE KEY-----",
        );
        assert!(masked.contains("password = [valor oculto]"));
        assert!(masked.contains("Authorization: [valor oculto]"));
        assert!(masked.contains("https://[credenciais ocultas]@host/db"));
        assert!(masked.contains("[valor oculto]"));
        assert!(!masked.contains("abc123"));
        assert!(!masked.contains("eyJhbGciOi"));
        assert!(!masked.contains("AKIA1234567890ABCDEF"));
        assert!(masked.contains("[linha com chave privada oculta]"));
        assert_eq!(
            mask_secrets("use crate::domain::Entity;"),
            "use crate::domain::Entity;"
        );
    }

    #[test]
    fn long_evidence_is_limited_without_copying_a_whole_file() {
        let mut item = finding();
        item.evidence = Some("linha\n".repeat(40));
        let text = context(&report_with(vec![item]), None).expect("context must succeed");
        assert!(text.contains("[... trecho limitado]"));
        assert!(!text.contains("linha\nlinha\nlinha\nlinha\nlinha\nlinha\nlinha\nlinha\nlinha"));
    }
}
