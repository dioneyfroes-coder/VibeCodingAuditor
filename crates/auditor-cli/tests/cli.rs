//! Testes de ponta a ponta da CLI, incluindo modo descoberta e códigos de saída.
//!
//! Os comandos são executados como processos reais para verificar o que o
//! usuário vê, sem duplicar regras do núcleo no teste.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Caminho absoluto de uma fixture, relativo ao crate da CLI.
fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/projects")
        .join(name)
}

/// Caminho temporário único, sem dependência externa.
fn temp_path(label: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock must be after epoch")
        .as_nanos();
    std::env::temp_dir().join(format!("vca-cli-{label}-{}-{nanos}", std::process::id()))
}

/// Executa o binário e devolve código, saída padrão e saída de erro.
fn run(args: &[&Path]) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_vibe-coding-auditor-cli"))
        .args(args)
        .output()
        .expect("CLI binary must run");
    (
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// Argumento de caminho como `&Path`, usado por `run`.
fn arg(value: &str) -> &Path {
    Path::new(value)
}

#[test]
fn running_without_arguments_shows_presentation_and_help() {
    let (code, stdout, stderr) = run(&[]);

    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains("Vibe Coding Auditor"), "saída: {stdout}");
    assert!(stdout.contains("CLI"), "saída: {stdout}");
    assert!(stdout.contains("Usage:"), "saída: {stdout}");
    assert!(
        stdout.contains("vibe-coding-auditor-cli"),
        "saída: {stdout}"
    );
    assert!(stdout.contains("--help"), "saída: {stdout}");
    assert_eq!(stderr, "");
}

#[test]
fn scan_analyze_and_audit_work_without_contract() {
    let root = fixture("discovery_no_contract");

    let (code, stdout, stderr) = run(&[arg("scan"), root.as_path()]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains("Modo: descoberta (sem contrato)"));
    assert!(stdout.contains("Arquivos incluídos:"));

    let (code, stdout, stderr) = run(&[arg("analyze"), root.as_path()]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains("Modo: descoberta (sem contrato)"));
    assert!(stdout.contains("Arestas:"));
    assert!(stdout.contains("observada"));
    assert!(!stdout.contains("[permitida]"));
    assert!(!stdout.contains("[proibida]"));

    let (code, stdout, stderr) = run(&[arg("audit"), root.as_path(), arg("--format"), arg("json")]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains("\"mode\": \"discovery\""));
    assert!(stdout.contains("\"status\": \"missing\""));
    assert!(stdout.contains("\"report_schema_version\": 2"));
    assert!(stdout.contains("\"candidate_modules\""));

    let (code, stdout, stderr) = run(&[
        arg("audit"),
        root.as_path(),
        arg("--format"),
        arg("markdown"),
    ]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains("Modo: descoberta (sem contrato)"));
    assert!(stdout.contains("Módulos candidatos"));
    assert!(!stdout.contains("dep.not_allowed"));
}

#[test]
fn partial_coverage_notice_is_shown_in_human_formats_without_changing_json() {
    let root = fixture("partial_coverage");
    let notice = "Cobertura parcial: nem todo o código foi analisado. \"Nenhum problema encontrado\" vale somente para os arquivos analisados.";

    let (code, stdout, stderr) = run(&[arg("analyze"), root.as_path()]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains(notice), "saída: {stdout}");

    for format in ["text", "markdown"] {
        let (code, stdout, stderr) =
            run(&[arg("audit"), root.as_path(), arg("--format"), arg(format)]);
        assert_eq!(code, 0, "stderr: {stderr}");
        assert!(stdout.contains(notice), "saída {format}: {stdout}");
    }

    let (code, stdout, stderr) =
        run(&[arg("checkup"), root.as_path(), arg("--format"), arg("json")]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(!stdout.contains(notice), "JSON não deve ganhar campo novo");
    assert!(stdout.contains("\"coverage\""));
}

#[test]
fn compliance_exit_codes_and_json_fields_are_preserved() {
    let clean = fixture("clean");
    let (code, stdout, stderr) =
        run(&[arg("audit"), clean.as_path(), arg("--format"), arg("json")]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains("\"mode\": \"compliance\""));
    assert!(stdout.contains("\"status\": \"present\""));
    assert!(stdout.contains("\"schema_version\": 1"));
    assert!(stdout.contains("\"report_schema_version\": 2"));
    assert!(stdout.contains("\"findings\""));

    let with_findings = fixture("dependencies");
    let (code, stdout, stderr) = run(&[
        arg("audit"),
        with_findings.as_path(),
        arg("--format"),
        arg("json"),
    ]);
    assert_eq!(code, 1, "stderr: {stderr}");
    assert!(stdout.contains("\"explanation\": {"));
    assert!(stdout.contains("\"plain_title\":"));
    assert!(stdout.contains("\"next_steps\": ["));

    let (code, stdout, stderr) = run(&[
        arg("audit"),
        with_findings.as_path(),
        arg("--format"),
        arg("markdown"),
    ]);
    assert_eq!(code, 1, "stderr: {stderr}");
    assert!(stdout.contains("Modo: conformidade (contrato v1)"));
    assert!(stdout.contains("título simples:"));
    assert!(stdout.contains("Detalhes técnicos:"));
}

#[test]
fn invalid_contract_and_operational_failures_keep_exit_code_two() {
    let invalid = fixture("discovery_invalid_contract");
    let (code, _, stderr) = run(&[arg("audit"), invalid.as_path()]);
    assert_eq!(code, 2);
    assert!(stderr.contains("Falha operacional"));
    assert!(stderr.contains("contrato"));

    let missing_root = temp_path("raiz-inexistente");
    let (code, _, stderr) = run(&[arg("scan"), missing_root.as_path()]);
    assert_eq!(code, 2);
    assert!(stderr.contains("Falha operacional"));
}

#[test]
fn discovery_diff_reports_that_no_findings_were_filtered() {
    let root = fixture("discovery_candidates");
    let patch = temp_path("discovery.patch");
    std::fs::write(&patch, "diff --git a/web/app.ts b/web/app.ts\n--- a/web/app.ts\n+++ b/web/app.ts\n@@ -1 +1 @@\n-old\n+new\n").expect("patch must be writable");

    let (code, stdout, stderr) = run(&[
        arg("audit"),
        root.as_path(),
        arg("--format"),
        arg("json"),
        arg("--diff"),
        patch.as_path(),
    ]);
    let _ = std::fs::remove_file(&patch);

    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains("--diff não filtrou achados"));
    assert!(stdout.contains("\"mode\": \"discovery\""));
}

#[test]
fn history_record_without_contract_records_discovery_mode() {
    let root = fixture("discovery_no_contract");
    let database = temp_path("historico.db");
    let database_text = database.to_string_lossy().into_owned();

    let (code, stdout, stderr) = run(&[
        arg("history"),
        arg("--database"),
        Path::new(&database_text),
        arg("record"),
        root.as_path(),
    ]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains("Modo: descoberta (sem contrato)"));
    assert!(stdout.contains("Contrato: sem contrato"));

    let (code, stdout, stderr) = run(&[
        arg("history"),
        arg("--database"),
        Path::new(&database_text),
        arg("list"),
    ]);
    let _ = std::fs::remove_file(&database);

    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains("modo descoberta"));
    assert!(!stdout.contains("dep.not_allowed"));
}

#[test]
fn history_compare_rejects_runs_from_different_modes() {
    let discovery_root = fixture("discovery_no_contract");
    let compliance_root = fixture("dependencies");
    let database = temp_path("comparacao.db");
    let database_text = database.to_string_lossy().into_owned();

    let (code, _, stderr) = run(&[
        arg("history"),
        arg("--database"),
        Path::new(&database_text),
        arg("record"),
        discovery_root.as_path(),
    ]);
    assert_eq!(code, 0, "stderr: {stderr}");

    let (code, _, stderr) = run(&[
        arg("history"),
        arg("--database"),
        Path::new(&database_text),
        arg("record"),
        compliance_root.as_path(),
    ]);
    assert_eq!(code, 1, "stderr: {stderr}");

    let (code, _, stderr) = run(&[
        arg("history"),
        arg("--database"),
        Path::new(&database_text),
        arg("compare"),
        arg("1"),
        arg("2"),
    ]);
    let _ = std::fs::remove_file(&database);

    assert_eq!(code, 2);
    assert!(stderr.contains("não são comparáveis"), "stderr: {stderr}");
    assert!(stderr.contains("modos diferentes"), "stderr: {stderr}");
}

#[test]
fn checkup_reports_reviews_without_contract_or_violation_exit_code() {
    let positive = fixture("checkup_cycle");
    let (code, stdout, stderr) = run(&[
        arg("checkup"),
        positive.as_path(),
        arg("--format"),
        arg("json"),
    ]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains("\"mode\": \"checkup\""));
    assert!(stdout.contains("\"status\": \"missing\""));
    assert!(stdout.contains("\"report_schema_version\": 3"));
    assert!(stdout.contains("\"rule_id\": \"checkup.cycle\""));
    assert!(stdout.contains("\"severity\": \"needs_review\""));
    assert!(stdout.contains("\"id\": \"checkup.cycle\""));
    assert!(stdout.contains("\"status\": \"needs_review\""));

    let (code, stdout, stderr) = run(&[arg("checkup"), positive.as_path()]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains("Modo: check-up rápido (sem usar contrato)"));
    assert!(stdout.contains("checkup.cycle"));

    let negative = fixture("checkup_no_cycle");
    let (code, stdout, stderr) = run(&[
        arg("checkup"),
        negative.as_path(),
        arg("--format"),
        arg("json"),
    ]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(!stdout.contains("\"rule_id\": \"checkup.cycle\""));
    assert!(stdout.contains("\"status\": \"no_findings\""));
}

#[test]
fn checkup_reports_duplication_and_concentration_as_reviews_without_violations() {
    for (project, rule_id) in [
        ("checkup_duplicated_block", "checkup.duplicated_block"),
        ("checkup_concentration", "checkup.concentration"),
    ] {
        let root = fixture(project);
        let (code, stdout, stderr) =
            run(&[arg("checkup"), root.as_path(), arg("--format"), arg("json")]);
        assert_eq!(code, 0, "{project}: {stderr}");
        assert!(stdout.contains("\"mode\": \"checkup\""), "{project}");
        assert!(stdout.contains("\"report_schema_version\": 3"), "{project}");
        assert!(
            stdout.contains(&format!("\"rule_id\": \"{rule_id}\"")),
            "{project}"
        );
        assert!(
            stdout.contains("\"severity\": \"needs_review\""),
            "{project}"
        );
        assert!(stdout.contains("\"errors\": 0"), "{project}");
        assert!(stdout.contains("\"warnings\": 0"), "{project}");
        assert!(
            stdout.contains("Não foram encontrados diretórios"),
            "{project}"
        );
        assert!(stdout.contains("não prova ausência de testes"), "{project}");

        let (code, stdout, stderr) = run(&[arg("checkup"), root.as_path()]);
        assert_eq!(code, 0, "{project}: {stderr}");
        assert!(stdout.contains("Blocos repetidos"), "{project}");
        assert!(stdout.contains("Concentração de ligações"), "{project}");
    }
}

#[test]
fn checkup_negative_fixtures_do_not_invent_new_findings() {
    for (project, rule_id) in [
        ("checkup_duplicated_block_no", "checkup.duplicated_block"),
        ("checkup_concentration_no", "checkup.concentration"),
    ] {
        let root = fixture(project);
        let (code, stdout, stderr) =
            run(&[arg("checkup"), root.as_path(), arg("--format"), arg("json")]);
        assert_eq!(code, 0, "{project}: {stderr}");
        assert!(
            !stdout.contains(&format!("\"rule_id\": \"{rule_id}\"")),
            "{project}"
        );
        assert!(stdout.contains("\"status\": \"no_findings\""), "{project}");
        assert!(stdout.contains("\"needs_review\": 0"), "{project}");
    }
}

#[test]
fn audit_keeps_discovery_and_checkup_is_an_explicit_subcommand() {
    let root = fixture("checkup_cycle");
    let (code, stdout, stderr) = run(&[arg("audit"), root.as_path(), arg("--format"), arg("json")]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains("\"mode\": \"discovery\""));
    assert!(stdout.contains("\"report_schema_version\": 2"));
    assert!(!stdout.contains("\"checkup\":"));
}

#[test]
fn history_record_checkup_is_labeled_and_not_comparable_with_compliance() {
    let checkup_root = fixture("checkup_cycle");
    let compliance_root = fixture("dependencies");
    let database = temp_path("checkup-historico.db");
    let database_text = database.to_string_lossy().into_owned();

    let (code, stdout, stderr) = run(&[
        arg("history"),
        arg("--database"),
        Path::new(&database_text),
        arg("record"),
        arg("--checkup"),
        checkup_root.as_path(),
    ]);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains("check-up rápido (sem usar contrato)"));
    assert!(stdout.contains("sem usar contrato"));

    let (code, _, stderr) = run(&[
        arg("history"),
        arg("--database"),
        Path::new(&database_text),
        arg("record"),
        compliance_root.as_path(),
    ]);
    assert_eq!(code, 1, "stderr: {stderr}");

    let (code, stdout, stderr) = run(&[
        arg("history"),
        arg("--database"),
        Path::new(&database_text),
        arg("list"),
    ]);
    let _ = std::fs::remove_file(&database);

    assert_eq!(code, 0, "stderr: {stderr}");
    assert!(stdout.contains("check-up rápido"));
    assert!(stdout.contains("sem usar contrato"));
}
