use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};

use super::*;
use crate::analysis::{self, DependencyKind};
use crate::audit::{self, ContractStatus, ExecutionMode};
use crate::contract;
use crate::discovery::candidates;
use crate::discovery::{self, SkipReason};
use crate::rules;

static TMP_COUNTER: AtomicUsize = AtomicUsize::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let id = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "auditor-e12-snapshot-{label}-{}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("criar diretorio temporario");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn fixture_root(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/projects")
        .join(name)
}

fn copy_dir_recursive(src: &Path, dst: &Path) {
    fs::create_dir_all(dst).expect("criar destino");
    let mut entries: Vec<_> = fs::read_dir(src)
        .expect("ler origem")
        .collect::<Result<_, _>>()
        .expect("entradas do diretorio");
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let file_type = entry.file_type().expect("tipo de entrada");
        let target = dst.join(entry.file_name());
        if file_type.is_dir() {
            copy_dir_recursive(&entry.path(), &target);
        } else if file_type.is_file() {
            fs::copy(entry.path(), &target).expect("copiar arquivo");
        }
    }
}

fn write_file(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("criar diretorio pai");
    }
    fs::write(path, content).expect("escrever arquivo");
}

fn discovery_snapshot(root: &Path) -> StructuralSnapshot {
    let report = audit::discover_project(root).expect("descoberta deve funcionar");
    StructuralSnapshot::from_discovery_report(&report, SnapshotOptions::default())
        .expect("snapshot de descoberta deve ser valido")
}

fn fixture_snapshot(name: &str) -> StructuralSnapshot {
    discovery_snapshot(&fixture_root(name))
}

fn rehash(snapshot: &mut StructuralSnapshot) {
    snapshot.content_hash = compute_content_hash(&snapshot.content).expect("recomputar hash");
}

fn roundtrip(snapshot: &StructuralSnapshot) -> StructuralSnapshot {
    let json = snapshot.to_json().expect("to_json deve funcionar");
    StructuralSnapshot::from_json(&json).expect("from_json deve funcionar")
}

fn assert_roundtrip_and_integrity(snapshot: &StructuralSnapshot) {
    snapshot.validate().expect("validate deve passar");
    let loaded = roundtrip(snapshot);
    assert_eq!(&loaded, snapshot, "roundtrip JSON deve preservar igualdade");
    assert_eq!(
        snapshot.content_hash,
        snapshot.recompute_content_hash().expect("recomputo"),
        "content_hash deve corresponder a content"
    );
    assert_eq!(snapshot.content_hash.len(), 64);
    assert!(
        snapshot
            .content_hash
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "content_hash deve ser hex minusculo"
    );
}

fn invalid_field_path(err: SnapshotError) -> String {
    match err {
        SnapshotError::InvalidField { field, .. } => field,
        other => panic!("esperado InvalidField, obtido {other:?}"),
    }
}

fn collect_json_keys(value: &Value, keys: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                keys.insert(key.clone());
                collect_json_keys(child, keys);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_json_keys(item, keys);
            }
        }
        _ => {}
    }
}

fn assert_exact_keys(value: &Value, expected: &[&str]) {
    let object = value.as_object().expect("objeto JSON esperado");
    let actual: BTreeSet<&str> = object.keys().map(String::as_str).collect();
    let expected_set: BTreeSet<&str> = expected.iter().copied().collect();
    assert_eq!(actual, expected_set, "conjunto de chaves JSON divergente");
}

/// Verifica que nenhum objeto do JSON tem chaves de evidencia bruta/linha/doc/duplicacao.
///
/// `patterns[].evidence` existe como campo tipado (`path` + `detail`), portanto
/// a chave `evidence` so e aceita quando cada item e exatamente `{path, detail}`.
fn assert_no_raw_payload_keys(value: &Value) {
    let mut keys = BTreeSet::new();
    collect_json_keys(value, &mut keys);
    for forbidden in [
        "line",
        "documentation",
        "duplicate_lines",
        "chunks",
        "evidence_text",
    ] {
        assert!(
            !keys.contains(forbidden),
            "chave proibida `{forbidden}` presente no payload"
        );
    }

    fn walk(value: &Value) {
        match value {
            Value::Object(map) => {
                if let Some(evidence) = map.get("evidence") {
                    let items = evidence
                        .as_array()
                        .expect("evidence so pode existir como array tipado de padroes");
                    for item in items {
                        assert_exact_keys(item, &["path", "detail"]);
                    }
                }
                if let Some(role_evidence) = map.get("role_evidence") {
                    for item in role_evidence.as_array().expect("role_evidence array") {
                        assert_exact_keys(item, &["role", "confidence", "epistemic_status"]);
                    }
                }
                for child in map.values() {
                    walk(child);
                }
            }
            Value::Array(items) => {
                for item in items {
                    walk(item);
                }
            }
            _ => {}
        }
    }
    walk(value);
}

fn to_value(snapshot: &StructuralSnapshot) -> Value {
    let json = snapshot.to_json().expect("to_json valido");
    serde_json::from_str(&json).expect("json valido")
}

// ---------------------------------------------------------------------------
// Determinismo, canonicalizacao e independencia de caminho absoluto / linha / horario
// ---------------------------------------------------------------------------

#[test]
fn same_tree_same_version_produces_identical_hash_and_json() {
    let left = TempDir::new("abs-left");
    let right = TempDir::new("abs-right");
    copy_dir_recursive(&fixture_root("discovery_ts_no_contract"), left.path());
    copy_dir_recursive(&fixture_root("discovery_ts_no_contract"), right.path());

    let options = SnapshotOptions {
        project_name: Some("projeto-mesmo-nome".to_owned()),
        root_label: Some(".".to_owned()),
        ..SnapshotOptions::default()
    };
    let a = StructuralSnapshot::from_discovery_report(
        &audit::discover_project(left.path()).expect("discover a"),
        options.clone(),
    )
    .expect("snapshot a");
    let b = StructuralSnapshot::from_discovery_report(
        &audit::discover_project(right.path()).expect("discover b"),
        options,
    )
    .expect("snapshot b");

    assert_eq!(a.engine.name, crate::CORE_NAME);
    assert_eq!(a.engine.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(a.schema_version, SNAPSHOT_SCHEMA_VERSION);
    assert_eq!(a.content_hash, b.content_hash);
    assert_eq!(a.project.id, b.project.id);
    assert_eq!(a.project.root, ".");
    assert_eq!(a.project.name, "projeto-mesmo-nome");
    assert_eq!(a.project.id, project_id_for("projeto-mesmo-nome", "."));
    assert_eq!(a.to_json().expect("json a"), b.to_json().expect("json b"));

    let canonical_left = fs::canonicalize(left.path()).expect("canonical left");
    let canonical_left_native = canonical_left.to_string_lossy().to_string();
    let canonical_left_posix = canonical_left_native.replace('\\', "/");
    let canonical_left_no_verbatim = canonical_left_posix
        .strip_prefix("//?/")
        .unwrap_or(&canonical_left_posix)
        .to_owned();

    let json = a.to_json().expect("json");
    let debug = format!("{a:?}");
    for forbidden in [
        &canonical_left_native,
        &canonical_left_posix,
        &canonical_left_no_verbatim,
    ] {
        assert!(
            !json.contains(forbidden),
            "json contem caminho absoluto {forbidden}"
        );
        assert!(
            !debug.contains(forbidden),
            "Debug contem caminho absoluto {forbidden}"
        );
    }
}

#[test]
fn canonical_root_of_inventory_never_appears_in_payload_or_debug() {
    let temp = TempDir::new("canonical-root");
    write_file(&temp.path().join("src/lib.rs"), "pub fn item() {}\n");
    let report = audit::discover_project(temp.path()).expect("discover");
    let canonical = report.inventory.root.to_string_lossy().to_string();
    let canonical_posix = canonical.replace('\\', "/");
    let canonical_verbatim_stripped = canonical_posix
        .strip_prefix("//?/")
        .unwrap_or(&canonical_posix)
        .to_owned();
    assert!(!canonical.is_empty());

    let snapshot = StructuralSnapshot::from_discovery_report(
        &report,
        SnapshotOptions {
            extra_limitations: vec![
                format!(
                    "falha simulada em {}:12 com api_key = \"segredo-root-xyz\"",
                    report.inventory.root.join("src/lib.rs").display()
                ),
                "outro erro em C:\\Users\\alguem\\projeto-secreto\\src\\main.rs:44".to_owned(),
            ],
            ..SnapshotOptions::default()
        },
    )
    .expect("snapshot");

    let json = snapshot.to_json().expect("to_json");
    let debug_full = format!("{snapshot:?}");
    for text in [&json, &debug_full] {
        for forbidden in [
            canonical.as_str(),
            canonical_posix.as_str(),
            canonical_verbatim_stripped.as_str(),
            "C:/Users/alguem",
            "segredo-root-xyz",
        ] {
            assert!(
                !text.contains(forbidden),
                "vazamento de {forbidden:?} no payload"
            );
        }
    }
    // Posicoes `:12`/`:44` nao sobrevivem nas limitacoes sanitizadas. Nao usar
    // `json.contains(":12")` porque hashes hex podem comecar com `12` (`"content_hash":"12..."`).
    for limitation in &snapshot.limitations {
        assert!(
            !limitation.contains(".rs:12") && !limitation.contains(".rs:44"),
            "posicao de linha nao foi removida da limitacao: {limitation}"
        );
    }
    assert!(
        snapshot
            .limitations
            .iter()
            .any(|l| l.contains("[valor oculto]"))
    );
    assert!(
        snapshot
            .limitations
            .iter()
            .any(|l| l.contains("<caminho-absoluto-oculto>"))
    );
}

#[test]
fn hash_is_sha256_of_canonical_content_bytes_and_null_options_are_not_omitted() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );

    let snapshot = fixture_snapshot("discovery_ts_no_contract");
    assert_eq!(snapshot.captured_at, None);
    assert_eq!(snapshot.provenance, None);
    assert_eq!(snapshot.content.cargo_workspace, None);

    let expected_hash = sha256_hex(
        &serde_json::to_vec(&snapshot.content).expect("serializar content para referencia"),
    );
    assert_eq!(snapshot.content_hash, expected_hash);
    assert_eq!(
        compute_content_hash(&snapshot.content).expect("compute_content_hash"),
        expected_hash
    );

    let text = snapshot.to_json().expect("to_json");
    assert_eq!(
        text,
        serde_json::to_string(&snapshot).expect("serde to_string")
    );
    let value: Value = serde_json::from_str(&text).expect("parse json");
    assert_eq!(value.get("captured_at"), Some(&Value::Null));
    assert_eq!(value.get("provenance"), Some(&Value::Null));
    assert_eq!(
        value
            .get("content")
            .and_then(|content| content.get("cargo_workspace")),
        Some(&Value::Null)
    );
    assert_exact_keys(
        &value,
        &[
            "schema_version",
            "engine",
            "project",
            "captured_at",
            "provenance",
            "limitations",
            "content",
            "content_hash",
        ],
    );
    assert_exact_keys(
        &value["content"],
        &[
            "mode",
            "contract",
            "components",
            "component_relations",
            "file_dependencies",
            "declared_modules",
            "module_dependencies",
            "external_packages",
            "cycles",
            "integrations",
            "patterns",
            "candidate_modules",
            "ambiguities",
            "manifests",
            "cargo_workspace",
            "coverage",
        ],
    );

    if let Some(component) = snapshot
        .content
        .components
        .iter()
        .find(|component| component.parent.is_none())
    {
        let components = value["content"]["components"].as_array().expect("array");
        let found = components
            .iter()
            .find(|item| item["id"] == Value::String(component.id.clone()))
            .expect("componente no json");
        assert_eq!(found.get("parent"), Some(&Value::Null));
    }
    for dep in value["content"]["file_dependencies"]
        .as_array()
        .expect("file_dependencies array")
    {
        assert_exact_keys(dep, &["source", "target", "resolution", "resolved_path"]);
    }
}

#[test]
fn captured_at_provenance_and_extra_limitations_do_not_change_content_hash() {
    let report =
        audit::discover_project(&fixture_root("discovery_rust_no_contract")).expect("discover");
    let base = StructuralSnapshot::from_discovery_report(&report, SnapshotOptions::default())
        .expect("base");
    let with_metadata = StructuralSnapshot::from_discovery_report(
        &report,
        SnapshotOptions {
            captured_at: Some("  2027-01-02T10:20:30Z  ".to_owned()),
            provenance: Some(SnapshotProvenance::Commit {
                commit_oid: "0123456789abcdef0123456789abcdef01234567".to_owned(),
                tree_oid: "89abcdef0123456789abcdef0123456789abcdef".to_owned(),
                parent_oids: vec!["f".repeat(40)],
                local_ref: Some("refs/heads/main".to_owned()),
            }),
            extra_limitations: vec!["ressalva extra do chamador".to_owned()],
            ..SnapshotOptions::default()
        },
    )
    .expect("with metadata");

    assert_eq!(
        with_metadata.captured_at.as_deref(),
        Some("2027-01-02T10:20:30Z")
    );
    assert_eq!(base.content_hash, with_metadata.content_hash);
    assert_eq!(base.content, with_metadata.content);
    assert_ne!(base.captured_at, with_metadata.captured_at);
    assert_ne!(base.provenance, with_metadata.provenance);
    assert_ne!(base.limitations, with_metadata.limitations);
    assert_eq!(
        base.ensure_compatible_with(&with_metadata)
            .expect("metadata nao bloqueia compatibilidade"),
        base.compatibility_with(&base).warnings
    );

    for invalid_time in ["", "   ", "2027-01-01T00:00:00Z\u{0007}"] {
        let err = StructuralSnapshot::from_discovery_report(
            &report,
            SnapshotOptions {
                captured_at: Some(invalid_time.to_owned()),
                ..SnapshotOptions::default()
            },
        )
        .expect_err("captured_at invalido deve falhar");
        assert_eq!(invalid_field_path(err), "captured_at");
    }

    // from_json tambem rejeita captured_at com espacos nas pontas (sem normalizar).
    let mut raw = to_value(&base);
    raw["captured_at"] = json!(" 2027-01-02T10:20:30Z ");
    assert_eq!(
        invalid_field_path(
            StructuralSnapshot::from_json(&raw.to_string()).expect_err("captured_at com espacos")
        ),
        "captured_at"
    );
}

#[test]
fn project_name_defaults_to_root_segment_and_root_label_is_normalized() {
    let root = fixture_root("discovery_rust_no_contract");
    let report = audit::discover_project(&root).expect("discover");
    let default_options =
        StructuralSnapshot::from_discovery_report(&report, SnapshotOptions::default())
            .expect("default options");
    assert_eq!(default_options.project.name, "discovery_rust_no_contract");
    assert_eq!(default_options.project.root, ".");

    let nested = StructuralSnapshot::from_discovery_report(
        &report,
        SnapshotOptions {
            project_name: Some("app web".to_owned()),
            root_label: Some(r"apps\web".to_owned()),
            ..SnapshotOptions::default()
        },
    )
    .expect("root_label normalizado");
    assert_eq!(nested.project.root, "apps/web");
    assert_eq!(nested.project.name, "app web");
    assert_eq!(nested.project.id, project_id_for("app web", "apps/web"));
    assert_ne!(nested.project.id, default_options.project.id);

    for bad_label in ["/abs", "C:/abs", "../fora", "apps/../fora", ""] {
        let err = StructuralSnapshot::from_discovery_report(
            &report,
            SnapshotOptions {
                root_label: Some(bad_label.to_owned()),
                ..SnapshotOptions::default()
            },
        )
        .expect_err("root_label invalido");
        assert_eq!(invalid_field_path(err), "project.root");
    }

    let err = StructuralSnapshot::from_discovery_report(
        &report,
        SnapshotOptions {
            project_name: Some("   ".to_owned()),
            ..SnapshotOptions::default()
        },
    )
    .expect_err("project_name vazio apos sanitizar");
    assert_eq!(invalid_field_path(err), "project.name");
}

#[test]
fn project_id_formula_is_deterministic_and_prefix_sized() {
    let id = project_id_for("meu-app", ".");
    assert!(id.starts_with("project:"));
    assert_eq!(id.len(), "project:".len() + 32);
    assert_eq!(id, project_id_for("meu-app", "."));
    assert_ne!(id, project_id_for("outro-app", "."));
    assert_ne!(id, project_id_for("meu-app", "sub"));

    let expected = sha256_hex(b"meu-app\0.");
    assert_eq!(id, format!("project:{}", &expected[..32]));
}

#[test]
fn reordering_source_vectors_preserves_full_snapshot_and_hash() {
    let root = fixture_root("discovery_matrix_03_react_fastify_monorepo");
    let mut inventory = discovery::discover_without_contract(&root).expect("inventory");
    let mut analysis_result = analysis::analyze_observations(&root, &inventory).expect("analysis");
    let mut cand = candidates::build_candidates(&inventory, &analysis_result);

    let options = SnapshotOptions {
        project_name: Some("monorepo".to_owned()),
        ..SnapshotOptions::default()
    };
    let before = StructuralSnapshot::from_analysis(
        &inventory,
        &analysis_result,
        Some(&cand),
        ExecutionMode::Discovery,
        ContractStatus::Missing,
        options.clone(),
    )
    .expect("snapshot antes de reordenar");

    inventory.files.reverse();
    inventory.skipped.reverse();
    analysis_result.edges.reverse();
    analysis_result.external_packages.reverse();
    analysis_result.modules.reverse();
    analysis_result.limitations.reverse();
    analysis_result.reviews.reverse();
    analysis_result
        .coverage
        .unsupported_code_extensions
        .reverse();
    if let Some(workspace) = &mut analysis_result.workspace {
        workspace.packages.reverse();
        workspace.declared_dependencies.reverse();
    }

    cand.candidate_modules.reverse();
    cand.observed_dependencies.reverse();
    cand.ambiguities.reverse();
    cand.integrations.reverse();
    cand.languages.reverse();
    cand.manifests.reverse();
    cand.components.reverse();
    cand.component_topology.components.reverse();
    cand.component_topology.declared_packages.reverse();
    cand.architecture_patterns.reverse();
    cand.limitations.reverse();
    cand.component_topology.limitations.reverse();

    for component in &mut cand.component_topology.components {
        component.paths.reverse();
        component.languages.reverse();
        component.ecosystems.reverse();
        component.ecosystem_signals.reverse();
        component.packages.reverse();
        component.roles.reverse();
        component.role_evidence.reverse();
        component.directory_responsibilities.reverse();
        component.limitations.reverse();
        for signal in &mut component.ecosystem_signals {
            signal.origins.reverse();
        }
    }
    for pattern in &mut cand.architecture_patterns {
        pattern.evidence.reverse();
        pattern.contradictions.reverse();
        pattern.limitations.reverse();
    }
    for manifest in &mut cand.manifests {
        manifest.local_packages.reverse();
        manifest.dependencies.reverse();
        manifest.limitations.reverse();
    }
    for ambiguity in &mut cand.ambiguities {
        ambiguity.options.reverse();
    }

    let after = StructuralSnapshot::from_analysis(
        &inventory,
        &analysis_result,
        Some(&cand),
        ExecutionMode::Discovery,
        ContractStatus::Missing,
        options,
    )
    .expect("snapshot depois de reordenar");

    assert_eq!(before, after);
    assert_eq!(before.content_hash, after.content_hash);
}

#[test]
fn blank_lines_and_neutral_comments_do_not_change_hash_ids_or_module_edges() {
    let cases = [
        (
            "discovery_ts_no_contract",
            "web/app.ts",
            "\n\n// comentario neutro\n\n",
            false,
        ),
        (
            "discovery_python_no_contract",
            "script.py",
            "\n# comentario neutro\n\n",
            false,
        ),
        (
            "discovery_rust_no_contract",
            "src/lib.rs",
            "\n// comentario neutro\n\n",
            false,
        ),
        (
            "dependencies",
            "crates/application/src/lib.rs",
            "\n// comentario neutro\n\n",
            true,
        ),
    ];

    for (fixture, relative_file, prefix, compliance) in cases {
        let source_root = fixture_root(fixture);

        let (base, before_lines_for_file) = if compliance {
            let contract_file = contract::load_contract(&source_root.join("auditor.toml"))
                .expect("contrato da fixture");
            let inventory =
                discovery::discover(&source_root, &contract_file).expect("inventory compliance");
            let analysis_result =
                analysis::analyze(&source_root, &contract_file, &inventory).expect("analysis");
            let lines: Vec<usize> = analysis_result
                .edges
                .iter()
                .filter(|e| e.path == relative_file)
                .filter_map(|e| e.line)
                .collect();
            let snap = StructuralSnapshot::from_analysis(
                &inventory,
                &analysis_result,
                None,
                ExecutionMode::Compliance,
                ContractStatus::Present {
                    schema_version: contract_file.schema_version,
                },
                SnapshotOptions::default(),
            )
            .expect("snapshot compliance base");
            (snap, lines)
        } else {
            (fixture_snapshot(fixture), Vec::new())
        };

        let temp = TempDir::new("neutral-lines");
        copy_dir_recursive(&source_root, temp.path());
        let file_path = temp.path().join(relative_file);
        let original = fs::read_to_string(&file_path).expect("ler arquivo original");
        fs::write(&file_path, format!("{prefix}{original}\n{prefix}\n"))
            .expect("reescrever com linhas neutras");

        let after = if compliance {
            let contract_file = contract::load_contract(&temp.path().join("auditor.toml"))
                .expect("contrato copiado");
            let inventory =
                discovery::discover(temp.path(), &contract_file).expect("inventory depois");
            let analysis_result = analysis::analyze(temp.path(), &contract_file, &inventory)
                .expect("analysis depois");
            let after_lines_for_file: Vec<usize> = analysis_result
                .edges
                .iter()
                .filter(|e| e.path == relative_file)
                .filter_map(|e| e.line)
                .collect();
            assert!(
                !before_lines_for_file.is_empty()
                    && after_lines_for_file.iter().max() > before_lines_for_file.iter().max(),
                "pre-condicao: linhas das arestas mudaram em {fixture} (antes {before_lines_for_file:?}, depois {after_lines_for_file:?})"
            );
            StructuralSnapshot::from_analysis(
                &inventory,
                &analysis_result,
                None,
                ExecutionMode::Compliance,
                ContractStatus::Present {
                    schema_version: contract_file.schema_version,
                },
                SnapshotOptions::default(),
            )
            .expect("snapshot compliance depois")
        } else {
            discovery_snapshot(temp.path())
        };

        assert_eq!(
            base.content_hash, after.content_hash,
            "hash nao deve mudar por linhas/comentarios neutros em {fixture}"
        );
        assert_eq!(
            base.content
                .components
                .iter()
                .map(|c| &c.id)
                .collect::<Vec<_>>(),
            after
                .content
                .components
                .iter()
                .map(|c| &c.id)
                .collect::<Vec<_>>(),
            "ids de componentes nao mudam com linhas em {fixture}"
        );
        assert_eq!(base.content, after.content);
    }
}

#[test]
fn project_component_and_relation_ids_ignore_lines_and_file_order() {
    let first = fixture_snapshot("discovery_matrix_03_react_fastify_monorepo");
    assert!(!first.content.components.is_empty());
    let temp = TempDir::new("ids-stable");
    copy_dir_recursive(
        &fixture_root("discovery_matrix_03_react_fastify_monorepo"),
        temp.path(),
    );
    for relative in [
        "apps/web/src/api.ts",
        "apps/api/src/routes.ts",
        "apps/web/vite.config.ts",
    ] {
        let file = temp.path().join(relative);
        if file.exists() {
            let original = fs::read_to_string(&file).expect("ler fonte");
            fs::write(
                &file,
                format!("\n\n\n// deslocamento neutro\n{original}\n\n"),
            )
            .expect("escrever fonte");
        }
    }
    let second = discovery_snapshot(temp.path());
    let ids_first: Vec<&str> = first
        .content
        .components
        .iter()
        .map(|c| c.id.as_str())
        .collect();
    let ids_second: Vec<&str> = second
        .content
        .components
        .iter()
        .map(|c| c.id.as_str())
        .collect();
    assert_eq!(ids_first, ids_second);
    for id in &ids_first {
        assert!(
            id.starts_with("manifest:") || id.starts_with("path:"),
            "id de componente deve ser semantico/relativo, nao de linha: {id}"
        );
    }
    for relation in &first.content.component_relations {
        assert_eq!(
            relation.id,
            format!("{}->{}", relation.source, relation.target)
        );
        assert_ne!(relation.source, relation.target);
        assert!(!relation.source.starts_with('/'));
    }
}

// ---------------------------------------------------------------------------
// Privacidade, redacao de segredos, documentacao, duplicacao, dinamicos e epistemologia
// ---------------------------------------------------------------------------

#[test]
fn dynamic_invoke_and_http_targets_use_fixed_placeholders_and_hide_expressions() {
    let tauri = fixture_snapshot("integration_observations");
    let needs_review_invoke: Vec<_> = tauri
        .content
        .integrations
        .iter()
        .filter(|item| {
            item.kind == SnapshotIntegrationKind::TauriInvoke
                && item.state == SnapshotIntegrationState::NeedsReview
        })
        .collect();
    assert!(
        !needs_review_invoke.is_empty(),
        "fixture deve produzir invoke dinamico needs_review"
    );
    for item in &needs_review_invoke {
        assert_eq!(item.target, DYNAMIC_EXPRESSION_PLACEHOLDER);
        assert_eq!(item.epistemic_status, EpistemicStatus::Unknown);
    }

    let tauri_value = to_value(&tauri);
    assert_no_raw_payload_keys(&tauri_value);
    for item in tauri_value["content"]["integrations"]
        .as_array()
        .expect("integrations array")
    {
        assert_exact_keys(
            item,
            &[
                "component",
                "kind",
                "source",
                "target",
                "state",
                "epistemic_status",
            ],
        );
    }

    let tauri_json = tauri.to_json().expect("json tauri");
    let tauri_debug = format!("{tauri:?}");
    for text in [&tauri_json, &tauri_debug] {
        assert!(
            !text.contains("dynamicName"),
            "expressao de invoke vazou: {text}"
        );
        assert!(
            !text.contains("template_"),
            "template literal vazou: {text}"
        );
    }
    // Comando literal ('known_command'/'missing_command') e informacao arquitetural
    // legitima e deve permanecer; somente expressoes dinamicas sao substituidas.
    assert!(tauri_json.contains("known_command"));

    let http = fixture_snapshot("discovery_matrix_12_dynamic_http");
    let needs_review_http: Vec<_> = http
        .content
        .integrations
        .iter()
        .filter(|item| {
            item.kind == SnapshotIntegrationKind::HttpCall
                && item.state == SnapshotIntegrationState::NeedsReview
        })
        .collect();
    assert!(
        !needs_review_http.is_empty(),
        "fixture deve produzir HttpCall dinamico needs_review"
    );
    for item in &needs_review_http {
        assert_eq!(item.target, DYNAMIC_URL_PLACEHOLDER);
        assert_eq!(item.epistemic_status, EpistemicStatus::Unknown);
    }
    let http_json = http.to_json().expect("json http");
    assert!(
        !http_json.contains("recurso"),
        "variavel de URL dinamica vazou"
    );
    assert!(!http_json.contains("${"), "interpolacao dinamica vazou");
    assert_no_raw_payload_keys(&to_value(&http));
}

#[test]
fn ambiguous_invoke_generic_argument_uses_fixed_label_and_never_leaks_expression() {
    let temp = TempDir::new("ambiguous-invoke");
    write_file(
        &temp.path().join("src/App.tsx"),
        concat!(
            "import { invoke } from '@tauri-apps/api/core';\n",
            "export async function run() {\n",
            "  await invoke<Record<string, string>('comando_com_tipo_incompleto', {});\n",
            "}\n"
        ),
    );
    let report = audit::discover_project(temp.path()).expect("discover");
    assert!(
        report
            .candidates
            .integrations
            .iter()
            .any(|item| item.target == "argumento de tipo ambíguo"),
        "pre-condicao: detector emitiu argumento de tipo ambiguo"
    );

    let snapshot = StructuralSnapshot::from_discovery_report(&report, SnapshotOptions::default())
        .expect("snapshot");
    assert!(snapshot.content.integrations.iter().any(|item| {
        item.target == "argumento de tipo ambíguo"
            && item.state == SnapshotIntegrationState::NeedsReview
            && item.epistemic_status == EpistemicStatus::Unknown
    }));

    let json = snapshot.to_json().expect("json");
    let debug = format!("{snapshot:?}");
    assert!(
        !json.contains("comando_com_tipo_incompleto"),
        "evidencia do invoke vazou no JSON"
    );
    assert!(
        !debug.contains("comando_com_tipo_incompleto"),
        "evidencia do invoke vazou no Debug"
    );
    assert_no_raw_payload_keys(&to_value(&snapshot));
}

#[test]
fn http_targets_strip_query_and_fragment_and_validate_forbids_them() {
    let temp = TempDir::new("http-query");
    write_file(
        &temp.path().join("package.json"),
        r#"{"name":"http-query-test","dependencies":{"express":"4.18.2"}}"#,
    );
    write_file(
        &temp.path().join("backend/src/routes.ts"),
        "import express from 'express';\nconst app = express();\napp.get('/api/users', (_req: unknown, res: unknown) => res);\n",
    );
    write_file(
        &temp.path().join("frontend/src/api.ts"),
        concat!(
            "export async function load() {\n",
            "  await fetch('/api/users?token=segredoquery123#secao');\n",
            "  await fetch('https://api.example.com/v1/items?api_key=segredourl999#frag');\n",
            "}\n"
        ),
    );

    let snapshot = discovery_snapshot(temp.path());
    assert!(!snapshot.content.integrations.is_empty());
    for integration in &snapshot.content.integrations {
        if matches!(
            integration.kind,
            SnapshotIntegrationKind::HttpRoute | SnapshotIntegrationKind::HttpCall
        ) {
            assert!(
                !integration.target.contains('?'),
                "query em alvo HTTP: {}",
                integration.target
            );
            assert!(
                !integration.target.contains('#'),
                "fragmento em alvo HTTP: {}",
                integration.target
            );
        }
    }
    assert!(snapshot.content.integrations.iter().any(|item| {
        item.kind == SnapshotIntegrationKind::HttpCall
            && item.target == "https://api.example.com/v1/items"
            && item.state == SnapshotIntegrationState::External
            && item.epistemic_status == EpistemicStatus::Observed
    }));
    assert!(snapshot.content.integrations.iter().any(|item| {
        item.kind == SnapshotIntegrationKind::HttpCall && item.target.contains("/api/users")
    }));

    let json = snapshot.to_json().expect("to_json");
    let debug = format!("{snapshot:?}");
    for text in [&json, &debug] {
        assert!(!text.contains("segredoquery123"), "segredo de query vazou");
        assert!(
            !text.contains("segredourl999"),
            "api_key de URL externa vazou"
        );
        assert!(!text.contains("#secao"), "fragmento vazou");
    }

    let mut tampered = snapshot.clone();
    let http = tampered
        .content
        .integrations
        .iter_mut()
        .find(|item| item.kind == SnapshotIntegrationKind::HttpCall)
        .expect("http call existente");
    http.target = "https://api.example.com/v1/items?x=1".to_owned();
    assert!(matches!(
        tampered.validate(),
        Err(SnapshotError::InvalidField { .. })
    ));
}

#[test]
fn documentation_excerpts_duplicate_lines_and_raw_evidence_never_enter_snapshot() {
    let temp = TempDir::new("privacy-docs");
    write_file(
        &temp.path().join("README.md"),
        "# Arquitetura\n\napi_key = \"segredo-super-secreto-999\"\n\nDoc com credencial https://user:senha123@example.com/path\n",
    );
    write_file(
        &temp.path().join("package.json"),
        r#"{"name":"privacy-test"}"#,
    );
    let shared_line = "const duplicatedSentinelSecret = \"valor-sentinela-duplicado-777-comprimento-suficiente\";";
    write_file(
        &temp.path().join("src/a.ts"),
        format!(
            "import {{ helper }} from './b';\n{shared_line}\nexport function a() {{ return helper() + duplicatedSentinelSecret.length; }}\n"
        )
        .as_str(),
    );
    write_file(
        &temp.path().join("src/b.ts"),
        format!(
            "{shared_line}\nexport function helper() {{ return 1; }}\nexport function b() {{ return helper() + duplicatedSentinelSecret.length; }}\n"
        )
        .as_str(),
    );

    let report = audit::discover_project(temp.path()).expect("discover");
    assert!(
        !report.candidates.documentation.chunks.is_empty(),
        "pre-condicao: documentacao foi coletada em DiscoveryCandidates"
    );
    let doc_json = serde_json::to_string(&report.candidates.documentation).expect("doc json");
    // mask_secrets ja atua na coleta de documentacao (defesa em profundidade).
    assert!(
        !doc_json.contains("segredo-super-secreto-999"),
        "pre-condicao: coleta de documentacao ja mascara api_key"
    );
    assert!(doc_json.contains("[valor oculto]"));
    assert!(
        !report.analysis.duplicate_lines.is_empty(),
        "pre-condicao: duplicate_lines nao vazio"
    );
    assert!(
        serde_json::to_string(&report.analysis)
            .expect("analysis json")
            .contains("valor-sentinela-duplicado-777"),
        "pre-condicao: analysis bruto contem a linha duplicada com o sentinela"
    );
    assert!(
        report
            .candidates
            .observed_dependencies
            .iter()
            .any(|dep| dep.evidence.is_some()),
        "pre-condicao: DiscoveryCandidates tem evidence textual bruto"
    );

    let snapshot = StructuralSnapshot::from_discovery_report(
        &report,
        SnapshotOptions {
            extra_limitations: vec![
                "observacao manual: token = \"segredo-em-limitacao-555\" em https://u:p@host:8080/a".to_owned(),
            ],
            ..SnapshotOptions::default()
        },
    )
    .expect("snapshot");
    assert_roundtrip_and_integrity(&snapshot);
    assert_no_raw_payload_keys(&to_value(&snapshot));

    let json = snapshot.to_json().expect("to_json");
    let content_debug = format!("{:?}", snapshot.content);
    let full_debug = format!("{snapshot:?}");
    for forbidden in [
        "segredo-super-secreto-999",
        "senha123",
        "valor-sentinela-duplicado-777",
        "segredo-em-limitacao-555",
        "\"documentation\"",
        "\"duplicate_lines\"",
        "\"chunks\"",
    ] {
        assert!(!json.contains(forbidden), "JSON contem `{forbidden}`");
        assert!(
            !content_debug.contains(forbidden),
            "Debug(content) contem `{forbidden}`"
        );
        assert!(
            !full_debug.contains(forbidden),
            "Debug(snapshot) contem `{forbidden}`"
        );
    }

    // Alvo de dependencia com atribuicao sensivel tambem passa por mask_secrets.
    let mut report_with_target_secret = report.clone();
    for dep in &mut report_with_target_secret.candidates.observed_dependencies {
        dep.target = "api_key = \"segredo-no-target-888\"".to_owned();
    }
    let snap_target = StructuralSnapshot::from_discovery_report(
        &report_with_target_secret,
        SnapshotOptions::default(),
    )
    .expect("snapshot com target contendo atribuicao sensivel");
    let target_json = snap_target.to_json().expect("to_json target");
    assert!(!target_json.contains("segredo-no-target-888"));
}

#[test]
fn all_six_epistemic_mappings_are_enforced_by_validate() {
    let integration_snap = fixture_snapshot("discovery_http_relations");
    for item in &integration_snap.content.integrations {
        let expected = match item.state {
            SnapshotIntegrationState::Matched | SnapshotIntegrationState::External => {
                EpistemicStatus::Observed
            }
            SnapshotIntegrationState::Probable => EpistemicStatus::Probable,
            SnapshotIntegrationState::Unresolved
            | SnapshotIntegrationState::Ambiguous
            | SnapshotIntegrationState::NeedsReview => EpistemicStatus::Unknown,
        };
        assert_eq!(item.epistemic_status, expected);
    }

    let topology_snap = fixture_snapshot("discovery_matrix_03_react_fastify_monorepo");
    assert!(
        topology_snap
            .content
            .components
            .iter()
            .any(|c| !c.role_evidence.is_empty())
    );
    assert!(
        topology_snap
            .content
            .components
            .iter()
            .any(|c| !c.directory_responsibilities.is_empty())
    );

    // 1. component.epistemic_status
    let mut bad_component = topology_snap.clone();
    bad_component.content.components[0].epistemic_status =
        match bad_component.content.components[0].epistemic_status {
            EpistemicStatus::Observed => EpistemicStatus::Probable,
            _ => EpistemicStatus::Observed,
        };
    assert!(matches!(
        bad_component.validate(),
        Err(SnapshotError::InvalidField { ref field, .. }) if field.contains("epistemic_status")
    ));

    // 2. role_evidence[].epistemic_status
    let mut bad_role = topology_snap.clone();
    let role_ev = bad_role
        .content
        .components
        .iter_mut()
        .flat_map(|c| c.role_evidence.iter_mut())
        .next()
        .expect("ha role_evidence");
    role_ev.epistemic_status = match role_ev.epistemic_status {
        EpistemicStatus::Probable => EpistemicStatus::Observed,
        _ => EpistemicStatus::Probable,
    };
    assert!(matches!(
        bad_role.validate(),
        Err(SnapshotError::InvalidField { ref field, .. }) if field.contains("role_evidence.epistemic_status")
    ));

    // 3. directory_responsibilities[].epistemic_status
    let mut bad_resp = topology_snap.clone();
    let resp = bad_resp
        .content
        .components
        .iter_mut()
        .flat_map(|c| c.directory_responsibilities.iter_mut())
        .next()
        .expect("ha directory_responsibilities");
    resp.epistemic_status = match resp.epistemic_status {
        EpistemicStatus::Unknown => EpistemicStatus::Probable,
        _ => EpistemicStatus::Unknown,
    };
    assert!(matches!(
        bad_resp.validate(),
        Err(SnapshotError::InvalidField { ref field, .. }) if field.contains("epistemic_status")
    ));

    // 4. integrations[].epistemic_status
    let mut bad_integration = integration_snap.clone();
    bad_integration.content.integrations[0].epistemic_status =
        match bad_integration.content.integrations[0].epistemic_status {
            EpistemicStatus::Observed => EpistemicStatus::Unknown,
            _ => EpistemicStatus::Observed,
        };
    assert!(matches!(
        bad_integration.validate(),
        Err(SnapshotError::InvalidField { ref field, .. }) if field.contains("integrations") && field.contains("epistemic_status")
    ));

    // 5. patterns[].epistemic_status (usa fixture com hipoteses de padrao nao vazias)
    let pattern_snap = [
        "discovery_matrix_05_nextjs_fullstack",
        "discovery_matrix_01_react_vite_single",
        "discovery_ts_no_contract",
        "clean",
    ]
    .iter()
    .map(|name| fixture_snapshot(name))
    .find(|s| !s.content.patterns.is_empty())
    .expect("alguma fixture de matriz produz hipotese de padrao");
    let mut bad_pattern = pattern_snap.clone();
    let pattern = bad_pattern.content.patterns.first_mut().expect("padrao");
    pattern.epistemic_status = match pattern.epistemic_status {
        EpistemicStatus::Observed => EpistemicStatus::Unknown,
        _ => EpistemicStatus::Observed,
    };
    assert!(matches!(
        bad_pattern.validate(),
        Err(SnapshotError::InvalidField { ref field, .. }) if field.contains("patterns") && field.contains("epistemic_status")
    ));

    // Alvos NeedsReview obrigatoriamente usam placeholders fixos.
    let mut bad_target = integration_snap.clone();
    bad_target.content.integrations = vec![SnapshotIntegration {
        component: "frontend".to_owned(),
        kind: SnapshotIntegrationKind::TauriInvoke,
        source: "src/a.ts".to_owned(),
        target: "minhaExpressaoCrua".to_owned(),
        state: SnapshotIntegrationState::NeedsReview,
        epistemic_status: EpistemicStatus::Unknown,
    }];
    assert!(matches!(
        bad_target.validate(),
        Err(SnapshotError::InvalidField { .. })
    ));

    bad_target.content.integrations[0].target = "argumento de tipo ambíguo".to_owned();
    assert!(bad_target.validate().is_ok());

    bad_target.content.integrations[0].kind = SnapshotIntegrationKind::HttpCall;
    assert!(matches!(
        bad_target.validate(),
        Err(SnapshotError::InvalidField { .. })
    ));
    bad_target.content.integrations[0].target = DYNAMIC_URL_PLACEHOLDER.to_owned();
    assert!(bad_target.validate().is_ok());
}

// ---------------------------------------------------------------------------
// from_json: formato, versao, campos desconhecidos, tipos e ordem das etapas
// ---------------------------------------------------------------------------

#[test]
fn from_json_rejects_malformed_or_non_object_json_and_bad_schema_version_types() {
    for bad in [
        "{not json",
        "{\"schema_version\":",
        "",
        "[1, 2, 3]",
        "42",
        "null",
        "\"texto\"",
    ] {
        assert!(
            matches!(
                StructuralSnapshot::from_json(bad),
                Err(SnapshotError::InvalidFormat { .. })
            ),
            "entrada deve dar InvalidFormat: {bad:?}"
        );
    }

    let snapshot = fixture_snapshot("discovery_rust_no_contract");
    let base: Value = serde_json::from_str(&snapshot.to_json().expect("json")).expect("value");

    let mut missing_version = base.clone();
    missing_version
        .as_object_mut()
        .expect("obj")
        .remove("schema_version");
    assert_eq!(
        invalid_field_path(
            StructuralSnapshot::from_json(&missing_version.to_string()).expect_err("sem versao")
        ),
        "schema_version"
    );

    for bad_version in [json!("1"), json!(1.5), json!(-1), json!(true), Value::Null] {
        let mut value = base.clone();
        value["schema_version"] = bad_version;
        assert_eq!(
            invalid_field_path(
                StructuralSnapshot::from_json(&value.to_string()).expect_err("versao nao inteira")
            ),
            "schema_version"
        );
    }

    for unsupported in [0_u64, 2, u64::from(u32::MAX) + 1, u64::MAX] {
        let mut value = base.clone();
        value["schema_version"] = json!(unsupported);
        assert_eq!(
            StructuralSnapshot::from_json(&value.to_string()).expect_err("versao nao suportada"),
            SnapshotError::UnsupportedSchemaVersion {
                found: unsupported,
                supported: SNAPSHOT_SCHEMA_VERSION,
            }
        );
    }
}

#[test]
fn from_json_checks_schema_version_before_unknown_fields_and_hash() {
    let snapshot = fixture_snapshot("discovery_rust_no_contract");
    let mut value: Value =
        serde_json::from_str(&snapshot.to_json().expect("json")).expect("value object");

    value["schema_version"] = json!(2);
    value["campo_totalmente_desconhecido"] = json!({"x": 1});
    value["content_hash"] = json!("nao-e-hex");
    value["project"] = json!("tipo-errado");

    assert_eq!(
        StructuralSnapshot::from_json(&value.to_string()).expect_err("versao incompativel"),
        SnapshotError::UnsupportedSchemaVersion {
            found: 2,
            supported: SNAPSHOT_SCHEMA_VERSION,
        }
    );

    value["schema_version"] = json!(1);
    assert!(
        matches!(
            StructuralSnapshot::from_json(&value.to_string()),
            Err(SnapshotError::UnknownOrInvalidField { .. })
        ),
        "com versao 1, campos desconhecidos/tipo invalido falham antes do hash"
    );
}

#[test]
fn from_json_rejects_unknown_fields_in_every_nested_struct_and_enum() {
    let mut snapshot = fixture_snapshot("discovery_matrix_03_react_fastify_monorepo");
    snapshot.provenance = Some(SnapshotProvenance::WorkingTree {
        base_commit_oid: Some("a".repeat(40)),
        base_tree_oid: Some("b".repeat(40)),
        local_ref: Some("refs/heads/main".to_owned()),
        state: WorkingTreeState::Dirty {
            staged_paths: vec!["src/a.ts".to_owned()],
            unstaged_paths: vec![],
            untracked_paths: vec![],
        },
    });
    let base: Value = serde_json::from_str(&snapshot.to_json().expect("json")).expect("value");

    let mut cases: Vec<(String, Value)> = Vec::new();

    let mut v = base.clone();
    v["extra_top"] = json!(1);
    cases.push(("topo".to_owned(), v));

    let mut v = base.clone();
    v["content"]["extra_content"] = json!(1);
    cases.push(("content".to_owned(), v));

    let mut v = base.clone();
    v["engine"]["extra_engine"] = json!(1);
    cases.push(("engine".to_owned(), v));

    let mut v = base.clone();
    v["project"]["extra_project"] = json!(1);
    cases.push(("project".to_owned(), v));

    let mut v = base.clone();
    v["content"]["coverage"]["extra_cov"] = json!(1);
    cases.push(("coverage".to_owned(), v));

    let mut v = base.clone();
    v["content"]["cycles"]["extra_cycles"] = json!(1);
    cases.push(("cycles".to_owned(), v));

    // Variantes unitarias de enums com tag interna (`missing`, `clean`) precisam
    // rejeitar chaves extras de forma estrita (nao basta deny_unknown_fields do serde).
    let mut v = base.clone();
    assert_eq!(v["content"]["contract"]["status"], json!("missing"));
    v["content"]["contract"]["extra_contract"] = json!(1);
    cases.push(("contract missing com chave extra".to_owned(), v));

    let mut v = base.clone();
    v["content"]["contract"]["status"] = json!("approved");
    cases.push(("contract status desconhecido".to_owned(), v));

    let mut v = base.clone();
    v["content"]["components"][0]["extra_component"] = json!(1);
    cases.push(("components[0]".to_owned(), v));

    let mut v = base.clone();
    v["content"]["coverage"]["skips"][0]["extra_skip"] = json!(1);
    cases.push(("skips[0]".to_owned(), v));

    let mut v = base.clone();
    v["provenance"]["extra_prov"] = json!(1);
    cases.push(("provenance".to_owned(), v));

    let mut v = base.clone();
    v["provenance"]["state"]["extra_state"] = json!(1);
    cases.push(("provenance.state".to_owned(), v));

    let mut v = base.clone();
    v["provenance"]["kind"] = json!("branch");
    cases.push(("provenance kind desconhecido".to_owned(), v));

    let mut v = base.clone();
    v["provenance"]["state"]["status"] = json!("partially_dirty");
    cases.push(("working_tree status desconhecido".to_owned(), v));

    let mut v = base.clone();
    v["content"]["mode"] = json!("checkup");
    cases.push(("mode checkup nao serializavel".to_owned(), v));

    let mut v = base.clone();
    v["content"]["file_dependencies"] = json!([{
        "source": "src/a.rs",
        "target": "b",
        "resolution": "resolved",
        "resolved_path": null,
        "line": 1
    }]);
    cases.push(("file_dependencies[0].line campo desconhecido".to_owned(), v));

    let mut missing_required = base.clone();
    missing_required
        .as_object_mut()
        .expect("obj")
        .remove("content_hash");
    cases.push(("content_hash ausente".to_owned(), missing_required));

    for (label, value) in cases {
        assert!(
            matches!(
                StructuralSnapshot::from_json(&value.to_string()),
                Err(SnapshotError::UnknownOrInvalidField { .. })
            ),
            "caso {label} deveria dar UnknownOrInvalidField"
        );
    }

    // Cobre tambem `status = present`, `kind = commit` e `state.status = clean`.
    let mut present_snapshot = fixture_snapshot("discovery_rust_no_contract");
    present_snapshot.content.mode = SnapshotMode::Compliance;
    present_snapshot.content.contract = SnapshotContractStatus::Present { schema_version: 1 };
    rehash(&mut present_snapshot);
    present_snapshot.validate().expect("validate present");
    let mut present_value = to_value(&present_snapshot);
    present_value["content"]["contract"]["extra"] = json!(true);
    assert!(matches!(
        StructuralSnapshot::from_json(&present_value.to_string()),
        Err(SnapshotError::UnknownOrInvalidField { .. })
    ));

    let mut clean_wt = to_value(&fixture_snapshot("discovery_rust_no_contract"));
    clean_wt["provenance"] = json!({
        "kind": "working_tree",
        "base_commit_oid": null,
        "base_tree_oid": null,
        "local_ref": null,
        "state": { "status": "clean", "staged_paths": [] }
    });
    assert!(matches!(
        StructuralSnapshot::from_json(&clean_wt.to_string()),
        Err(SnapshotError::UnknownOrInvalidField { .. })
    ));
}

#[test]
fn from_json_runs_full_validate_before_content_hash_comparison() {
    let snapshot = fixture_snapshot("discovery_rust_no_contract");
    let mut value: Value = serde_json::from_str(&snapshot.to_json().expect("json")).expect("value");

    value["content_hash"] = json!("0".repeat(64));
    value["project"]["name"] = json!(" nome com espaco inicial");

    let err =
        StructuralSnapshot::from_json(&value.to_string()).expect_err("validate antes do hash");
    assert_eq!(invalid_field_path(err), "project.name");

    value["project"]["name"] = json!(snapshot.project.name.clone());
    let err = StructuralSnapshot::from_json(&value.to_string()).expect_err("agora hash diverge");
    assert_eq!(
        err,
        SnapshotError::ContentHashMismatch {
            computed: snapshot.recompute_content_hash().expect("hash correto"),
            declared: "0".repeat(64),
        }
    );

    let mut bad_format = value.clone();
    bad_format["content_hash"] = json!("ABCD");
    assert_eq!(
        invalid_field_path(
            StructuralSnapshot::from_json(&bad_format.to_string()).expect_err("hash formato")
        ),
        "content_hash"
    );

    let mut uppercase_hash = value.clone();
    uppercase_hash["content_hash"] = json!(snapshot.content_hash.to_uppercase());
    assert_eq!(
        invalid_field_path(
            StructuralSnapshot::from_json(&uppercase_hash.to_string())
                .expect_err("hash maiusculo rejeitado")
        ),
        "content_hash"
    );

    let mut bad_project_id = value.clone();
    bad_project_id["content_hash"] = json!(snapshot.content_hash.clone());
    bad_project_id["project"]["id"] = json!("project:00000000000000000000000000000000");
    assert_eq!(
        invalid_field_path(
            StructuralSnapshot::from_json(&bad_project_id.to_string()).expect_err("project.id")
        ),
        "project.id"
    );
}

#[test]
fn tampering_content_without_rehashing_fails_to_json_and_from_json() {
    let mut snapshot = fixture_snapshot("discovery_rust_no_contract");
    let declared = snapshot.content_hash.clone();
    snapshot.content.coverage.code_files_analyzed += 1;
    snapshot.content.coverage.code_files_included += 1;

    let computed = snapshot.recompute_content_hash().expect("recomputar");
    assert_ne!(computed, declared);
    assert_eq!(
        snapshot.to_json().expect_err("to_json rejeita hash velho"),
        SnapshotError::ContentHashMismatch {
            computed: computed.clone(),
            declared: declared.clone(),
        }
    );
    let raw = serde_json::to_string(&snapshot).expect("serde direto sem validacao");
    assert_eq!(
        StructuralSnapshot::from_json(&raw).expect_err("from_json rejeita hash velho"),
        SnapshotError::ContentHashMismatch { computed, declared }
    );

    // to_json tambem chama validate() antes de conferir hash.
    snapshot.project.name = " com espaco".to_owned();
    assert!(matches!(
        snapshot.to_json(),
        Err(SnapshotError::InvalidField { ref field, .. }) if field == "project.name"
    ));

    rehash(&mut snapshot);
    snapshot.project.name = "com espaco interno valido".to_owned();
    snapshot.project.id = project_id_for(&snapshot.project.name, &snapshot.project.root);
    assert_roundtrip_and_integrity(&snapshot);
}

#[test]
fn snapshot_error_variants_have_descriptive_display() {
    let errors = vec![
        SnapshotError::InvalidFormat {
            message: "falha parse".to_owned(),
        },
        SnapshotError::UnsupportedSchemaVersion {
            found: 9,
            supported: 1,
        },
        SnapshotError::UnknownOrInvalidField {
            message: "unknown field".to_owned(),
        },
        SnapshotError::InvalidField {
            field: "project.id".to_owned(),
            reason: "divergente".to_owned(),
        },
        SnapshotError::InvalidOid {
            field: "provenance.commit_oid".to_owned(),
            value: "xyz".to_owned(),
        },
        SnapshotError::InvalidProvenance {
            reason: "dirty vazio".to_owned(),
        },
        SnapshotError::DanglingReference {
            field: "content.components[].parent".to_owned(),
            id: "x".to_owned(),
        },
        SnapshotError::UnsupportedMode {
            mode: "checkup".to_owned(),
        },
        SnapshotError::ContentHashMismatch {
            computed: "a".to_owned(),
            declared: "b".to_owned(),
        },
        SnapshotError::IncompatibleSnapshots {
            reasons: vec!["motor difere".to_owned()],
        },
        SnapshotError::Serialization {
            message: "erro serde".to_owned(),
        },
    ];
    for err in errors {
        let message = err.to_string();
        assert!(!message.is_empty());
        let dyn_err: &dyn std::error::Error = &err;
        assert_eq!(dyn_err.to_string(), message);
        assert!(dyn_err.source().is_none());
    }
}

// ---------------------------------------------------------------------------
// validate(): caminhos, FKs, ciclos, canonicalizacao e invariantes estruturais
// ---------------------------------------------------------------------------

#[test]
fn path_helpers_and_validate_reject_absolute_traversal_backslash_and_noncanonical_paths() {
    for bad in [
        "/abs/a.rs",
        "C:/abs/a.rs",
        "C:\\abs\\a.rs",
        r"\\server\share\a.rs",
        "../a.rs",
        "src/../a.rs",
        "src//a.rs",
        "src/a.rs/",
        "./src/a.rs",
        ".",
        "",
        "src/a.rs\n",
        "src\\a.rs",
    ] {
        assert!(
            validate_path(bad, PathKind::File).is_err(),
            "validate_path(File) deveria rejeitar {bad:?}"
        );
        let mut snapshot = fixture_snapshot("discovery_rust_no_contract");
        snapshot.content.coverage.inventoried_files = vec![bad.to_owned()];
        assert!(
            matches!(snapshot.validate(), Err(SnapshotError::InvalidField { .. })),
            "validate() deveria rejeitar inventoried_files = [{bad:?}]"
        );
    }

    assert_eq!(
        normalize_path(r"src\domain\mod.rs", PathKind::File).expect("normaliza"),
        "src/domain/mod.rs"
    );
    assert_eq!(
        normalize_path(r"apps\web", PathKind::Directory).expect("normaliza dir"),
        "apps/web"
    );
    assert!(validate_path(".", PathKind::Directory).is_ok());
    assert!(validate_path(".", PathKind::File).is_err());
    assert!(validate_path(".", PathKind::Pattern).is_err());
    assert!(validate_path("src/**", PathKind::Pattern).is_ok());
    assert!(validate_path("**/*.rs", PathKind::Pattern).is_ok());
    assert!(validate_path("../**", PathKind::Pattern).is_err());
    assert!(validate_path("src/*.rs", PathKind::Directory).is_ok());
    assert!(validate_path("src/**", PathKind::File).is_ok());
}

#[test]
fn dangling_references_and_parent_cycles_are_rejected_with_exact_variants() {
    let mut snapshot = fixture_snapshot("discovery_matrix_03_react_fastify_monorepo");
    assert!(
        snapshot.content.components.len() >= 2,
        "monorepo precisa de pelo menos 2 componentes"
    );

    let mut parent_missing = snapshot.clone();
    parent_missing.content.components[0].parent = Some("componente-inexistente".to_owned());
    assert_eq!(
        parent_missing.validate().expect_err("parent inexistente"),
        SnapshotError::DanglingReference {
            field: "content.components[].parent".to_owned(),
            id: "componente-inexistente".to_owned(),
        }
    );

    let mut self_parent = snapshot.clone();
    let own_id = self_parent.content.components[0].id.clone();
    self_parent.content.components[0].parent = Some(own_id);
    assert_eq!(
        invalid_field_path(self_parent.validate().expect_err("self parent")),
        "content.components[].parent"
    );

    let mut parent_cycle = snapshot.clone();
    let id_a = parent_cycle.content.components[0].id.clone();
    let id_b = parent_cycle.content.components[1].id.clone();
    parent_cycle.content.components[0].parent = Some(id_b);
    parent_cycle.content.components[1].parent = Some(id_a);
    let err = parent_cycle.validate().expect_err("ciclo de parent");
    assert_eq!(invalid_field_path(err), "content.components[].parent");

    snapshot.content.component_relations = vec![SnapshotComponentRelation {
        id: "missing-a->missing-b".to_owned(),
        source: "missing-a".to_owned(),
        target: "missing-b".to_owned(),
    }];
    assert_eq!(
        snapshot.validate().expect_err("relacao com FK invalida"),
        SnapshotError::DanglingReference {
            field: "content.component_relations".to_owned(),
            id: "missing-a".to_owned(),
        }
    );

    let existing_id = snapshot.content.components[0].id.clone();
    snapshot.content.component_relations = vec![SnapshotComponentRelation {
        id: format!("{existing_id}->{existing_id}"),
        source: existing_id.clone(),
        target: existing_id.clone(),
    }];
    assert_eq!(
        invalid_field_path(
            snapshot
                .validate()
                .expect_err("self-loop em component_relations")
        ),
        "content.component_relations"
    );

    snapshot.content.component_relations = vec![SnapshotComponentRelation {
        id: "id-fora-do-padrao".to_owned(),
        source: existing_id.clone(),
        target: "outro".to_owned(),
    }];
    assert_eq!(
        invalid_field_path(snapshot.validate().expect_err("id de relacao incorreto")),
        "content.component_relations[].id"
    );
}

#[test]
fn file_dependency_and_module_dependency_path_rules() {
    let mut snapshot = fixture_snapshot("discovery_ts_no_contract");
    let some_file = snapshot
        .content
        .coverage
        .inventoried_files
        .first()
        .cloned()
        .expect("ha arquivos inventariados");

    snapshot.content.file_dependencies = vec![SnapshotFileDependency {
        source: some_file.clone(),
        target: "pkg".to_owned(),
        resolution: SnapshotDependencyResolution::External,
        resolved_path: Some(some_file.clone()),
    }];
    assert_eq!(
        invalid_field_path(snapshot.validate().expect_err("external com resolved_path")),
        "content.file_dependencies[].resolved_path"
    );

    snapshot.content.file_dependencies[0].resolution = SnapshotDependencyResolution::Resolved;
    snapshot.content.file_dependencies[0].resolved_path = Some("src/arquivo-ausente.ts".to_owned());
    assert_eq!(
        snapshot
            .validate()
            .expect_err("resolved_path fora do inventario"),
        SnapshotError::DanglingReference {
            field: "content.file_dependencies[].resolved_path".to_owned(),
            id: "src/arquivo-ausente.ts".to_owned(),
        }
    );

    snapshot.content.file_dependencies[0].resolved_path = Some(r"src\arquivo.ts".to_owned());
    assert_eq!(
        invalid_field_path(snapshot.validate().expect_err("backslash em resolved_path")),
        "content.file_dependencies[].resolved_path"
    );

    // Resolved com resolved_path None (associacao a candidato de modulo) e permitido.
    snapshot.content.file_dependencies[0].resolved_path = None;
    assert!(snapshot.validate().is_ok());

    // module_dependencies[].path e validado como PathKind::File (nao exige FK em inventario).
    snapshot.content.module_dependencies = vec![SnapshotModuleDependency {
        from: "a".to_owned(),
        to: "b".to_owned(),
        kind: SnapshotModuleDependencyKind::Allowed,
        path: "../fora.rs".to_owned(),
    }];
    assert_eq!(
        invalid_field_path(snapshot.validate().expect_err("module dep path invalido")),
        "content.module_dependencies[].path"
    );
}

#[test]
fn cycles_validation_allows_self_loops_checks_members_and_rejects_duplicates() {
    let mut snapshot = fixture_snapshot("discovery_rust_no_contract");
    let file = snapshot.content.coverage.inventoried_files[0].clone();

    snapshot.content.cycles.file_cycles = vec![vec![file.clone()]];
    assert!(
        snapshot.validate().is_ok(),
        "self-loop de 1 arquivo e permitido em file_cycles"
    );

    snapshot.content.cycles.file_cycles = vec![vec!["arquivo-nao-inventariado.rs".to_owned()]];
    assert_eq!(
        snapshot
            .validate()
            .expect_err("membro de file_cycles inexistente"),
        SnapshotError::DanglingReference {
            field: "content.cycles.file_cycles".to_owned(),
            id: "arquivo-nao-inventariado.rs".to_owned(),
        }
    );

    snapshot.content.cycles.component_cycles = vec![vec!["componente-inexistente".to_owned()]];
    assert_eq!(
        snapshot
            .validate()
            .expect_err("membro de component_cycles inexistente"),
        SnapshotError::DanglingReference {
            field: "content.cycles.component_cycles".to_owned(),
            id: "componente-inexistente".to_owned(),
        }
    );

    snapshot.content.cycles.module_cycles = vec![vec![]];
    assert_eq!(
        invalid_field_path(snapshot.validate().expect_err("ciclo vazio")),
        "content.cycles.module_cycles"
    );

    snapshot.content.cycles.module_cycles = vec![vec!["b".to_owned(), "a".to_owned()]];
    assert_eq!(
        invalid_field_path(
            snapshot
                .validate()
                .expect_err("ciclo interno fora de ordem")
        ),
        "content.cycles.module_cycles"
    );

    snapshot.content.cycles.file_cycles = vec![vec![file.clone(), file.clone()]];
    assert_eq!(
        invalid_field_path(
            snapshot
                .validate()
                .expect_err("membro duplicado dentro do ciclo")
        ),
        "content.cycles.file_cycles"
    );
}

#[test]
fn coverage_invariants_unsorted_lists_and_candidate_needs_confirmation() {
    let base = fixture_snapshot("discovery_rust_no_contract");

    let mut bad_sum = base.clone();
    bad_sum.content.coverage.code_files_included += 1;
    assert_eq!(
        invalid_field_path(bad_sum.validate().expect_err("soma invalida")),
        "content.coverage.code_files_included"
    );

    let mut bad_partial = base.clone();
    bad_partial.content.coverage.partial = !bad_partial.content.coverage.partial;
    assert_eq!(
        invalid_field_path(bad_partial.validate().expect_err("partial invalido")),
        "content.coverage.partial"
    );

    let mut bad_skips = base.clone();
    bad_skips.content.coverage.skips.pop();
    assert_eq!(
        invalid_field_path(bad_skips.validate().expect_err("menos de 6 skips")),
        "content.coverage.skips"
    );

    let mut bad_skip_order = base.clone();
    bad_skip_order.content.coverage.skips.swap(0, 1);
    assert_eq!(
        invalid_field_path(
            bad_skip_order
                .validate()
                .expect_err("ordem de skips invalida")
        ),
        "content.coverage.skips"
    );

    let mut bad_skip_flag = base.clone();
    bad_skip_flag.content.coverage.skips[3].reduces_coverage = false;
    assert_eq!(
        invalid_field_path(
            bad_skip_flag
                .validate()
                .expect_err("reduces_coverage adulterado")
        ),
        "content.coverage.skips"
    );

    let mut bad_analyzer = base.clone();
    let rs_lang = bad_analyzer
        .content
        .coverage
        .languages
        .iter_mut()
        .find(|l| l.extension == "rs")
        .expect("rs em languages");
    rs_lang.analyzer = None;
    assert_eq!(
        invalid_field_path(bad_analyzer.validate().expect_err("analyzer errado")),
        "content.coverage.languages"
    );

    let mut bad_lang_zero = base.clone();
    bad_lang_zero.content.coverage.languages[0].files = 0;
    assert_eq!(
        invalid_field_path(bad_lang_zero.validate().expect_err("language files=0")),
        "content.coverage.languages"
    );

    let mut bad_unsupported_zero = base.clone();
    bad_unsupported_zero
        .content
        .coverage
        .unsupported_code_extensions = vec![SnapshotExtensionCount {
        extension: "go".to_owned(),
        files: 0,
    }];
    assert_eq!(
        invalid_field_path(
            bad_unsupported_zero
                .validate()
                .expect_err("unsupported files=0")
        ),
        "content.coverage.unsupported_code_extensions"
    );

    let mut unsorted_limitations = base.clone();
    unsorted_limitations.limitations = vec!["zzz".to_owned(), "aaa".to_owned()];
    assert_eq!(
        invalid_field_path(
            unsorted_limitations
                .validate()
                .expect_err("limitations fora de ordem")
        ),
        "limitations"
    );

    let mut bad_candidate_flag = base.clone();
    bad_candidate_flag.content.candidate_modules = vec![SnapshotCandidateModule {
        name: "modulo".to_owned(),
        path: "src/**".to_owned(),
        category: SnapshotCandidateCategory::Direct,
        epistemic_status: EpistemicStatus::Probable,
        needs_confirmation: false,
    }];
    assert_eq!(
        invalid_field_path(
            bad_candidate_flag
                .validate()
                .expect_err("needs_confirmation false")
        ),
        "content.candidate_modules[].needs_confirmation"
    );

    bad_candidate_flag.content.candidate_modules[0].needs_confirmation = true;
    bad_candidate_flag.content.candidate_modules[0].epistemic_status = EpistemicStatus::Unknown;
    assert_eq!(
        invalid_field_path(
            bad_candidate_flag
                .validate()
                .expect_err("categoria Direct nao e unknown")
        ),
        "content.candidate_modules[].epistemic_status"
    );

    bad_candidate_flag.content.candidate_modules[0].category = SnapshotCandidateCategory::Ambiguous;
    assert!(bad_candidate_flag.validate().is_ok());

    bad_candidate_flag.content.candidate_modules[0].needs_confirmation = false;
    assert_eq!(
        invalid_field_path(
            bad_candidate_flag
                .validate()
                .expect_err("ambiguous tambem exige true")
        ),
        "content.candidate_modules[].needs_confirmation"
    );
}

// ---------------------------------------------------------------------------
// Proveniencia Git: imutavel vs working tree, normalizacao, validacao e OIDs
// ---------------------------------------------------------------------------

#[test]
fn commit_provenance_preserves_parent_order_normalizes_case_and_accepts_root_commit() {
    let report =
        audit::discover_project(&fixture_root("discovery_rust_no_contract")).expect("discover");
    let parent_b = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let parent_a = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    let snapshot = StructuralSnapshot::from_discovery_report(
        &report,
        SnapshotOptions {
            provenance: Some(SnapshotProvenance::Commit {
                commit_oid: "ABCDEF0123456789ABCDEF0123456789ABCDEF01".to_owned(),
                tree_oid: "0123456789ABCDEF0123456789ABCDEF01234567".to_owned(),
                parent_oids: vec![parent_b.to_ascii_uppercase(), parent_a.to_owned()],
                local_ref: Some("  refs/heads/main  ".to_owned()),
            }),
            ..SnapshotOptions::default()
        },
    )
    .expect("commit provenance");

    let Some(SnapshotProvenance::Commit {
        commit_oid,
        tree_oid,
        parent_oids,
        local_ref,
    }) = &snapshot.provenance
    else {
        panic!("esperado Commit provenance");
    };
    assert_eq!(commit_oid, "abcdef0123456789abcdef0123456789abcdef01");
    assert_eq!(tree_oid, "0123456789abcdef0123456789abcdef01234567");
    assert_eq!(parent_oids, &vec![parent_b.to_owned(), parent_a.to_owned()]);
    assert_eq!(local_ref.as_deref(), Some("refs/heads/main"));
    assert_roundtrip_and_integrity(&snapshot);

    let value = to_value(&snapshot);
    assert_eq!(value["provenance"]["kind"], json!("commit"));
    assert_eq!(
        value["provenance"]["parent_oids"],
        json!([parent_b, parent_a])
    );
    assert!(value["provenance"].get("state").is_none());
    assert!(
        !snapshot
            .limitations
            .iter()
            .any(|l| l.contains("working tree sujo"))
    );

    let root_commit = StructuralSnapshot::from_discovery_report(
        &report,
        SnapshotOptions {
            provenance: Some(SnapshotProvenance::Commit {
                commit_oid: "c".repeat(40),
                tree_oid: "d".repeat(40),
                parent_oids: Vec::new(),
                local_ref: None,
            }),
            ..SnapshotOptions::default()
        },
    )
    .expect("commit raiz sem pais e valido");
    assert!(matches!(
        root_commit.provenance,
        Some(SnapshotProvenance::Commit { ref parent_oids, .. }) if parent_oids.is_empty()
    ));

    let duplicate_parents = StructuralSnapshot::from_discovery_report(
        &report,
        SnapshotOptions {
            provenance: Some(SnapshotProvenance::Commit {
                commit_oid: "c".repeat(40),
                tree_oid: "d".repeat(40),
                parent_oids: vec![parent_b.to_owned(), parent_b.to_owned()],
                local_ref: None,
            }),
            ..SnapshotOptions::default()
        },
    )
    .expect_err("parent duplicado rejeitado");
    assert!(matches!(
        duplicate_parents,
        SnapshotError::InvalidProvenance { .. }
    ));

    // from_json tambem rejeita parent_oids duplicados (sem passar pelo construtor).
    let mut raw = to_value(&root_commit);
    raw["provenance"]["parent_oids"] = json!([parent_a, parent_a]);
    assert!(matches!(
        StructuralSnapshot::from_json(&raw.to_string()),
        Err(SnapshotError::InvalidProvenance { .. })
    ));
}

#[test]
fn working_tree_clean_and_dirty_are_distinct_and_never_attribute_dirty_to_commit() {
    let report =
        audit::discover_project(&fixture_root("discovery_ts_no_contract")).expect("discover");
    let clean = StructuralSnapshot::from_discovery_report(
        &report,
        SnapshotOptions {
            provenance: Some(SnapshotProvenance::WorkingTree {
                base_commit_oid: Some("E".repeat(40)),
                base_tree_oid: None,
                local_ref: Some("refs/heads/main".to_owned()),
                state: WorkingTreeState::Clean,
            }),
            ..SnapshotOptions::default()
        },
    )
    .expect("clean working tree");

    let dirty = StructuralSnapshot::from_discovery_report(
        &report,
        SnapshotOptions {
            provenance: Some(SnapshotProvenance::WorkingTree {
                base_commit_oid: Some("E".repeat(40)),
                base_tree_oid: None,
                local_ref: Some("refs/heads/main".to_owned()),
                state: WorkingTreeState::Dirty {
                    staged_paths: vec![
                        r"src\z.ts".to_owned(),
                        "src/a.ts".to_owned(),
                        "src/a.ts".to_owned(),
                    ],
                    unstaged_paths: vec!["src/m.ts".to_owned()],
                    untracked_paths: vec!["src/new.ts".to_owned()],
                },
            }),
            ..SnapshotOptions::default()
        },
    )
    .expect("dirty working tree");

    assert_eq!(clean.content_hash, dirty.content_hash);
    assert_ne!(clean.provenance, dirty.provenance);
    assert!(
        clean
            .limitations
            .iter()
            .any(|l| l.contains("working tree limpo"))
    );
    assert!(dirty.limitations.iter().any(|l| {
        l.contains("ainda não commitadas") && l.contains("não deve ser atribuído ao último commit")
    }));
    assert!(
        !dirty
            .limitations
            .iter()
            .any(|l| l.contains("working tree limpo"))
    );

    let Some(SnapshotProvenance::WorkingTree { state, .. }) = &dirty.provenance else {
        panic!("esperado WorkingTree");
    };
    assert_eq!(
        state,
        &WorkingTreeState::Dirty {
            staged_paths: vec!["src/a.ts".to_owned(), "src/z.ts".to_owned()],
            unstaged_paths: vec!["src/m.ts".to_owned()],
            untracked_paths: vec!["src/new.ts".to_owned()],
        }
    );
    assert_roundtrip_and_integrity(&clean);
    assert_roundtrip_and_integrity(&dirty);

    let value = to_value(&dirty);
    assert_eq!(value["provenance"]["kind"], json!("working_tree"));
    assert_eq!(value["provenance"]["state"]["status"], json!("dirty"));
    assert!(value["provenance"]["state"].get("commit_oid").is_none());
}

#[test]
fn invalid_provenance_combinations_and_oids_are_rejected_explicitly() {
    let report =
        audit::discover_project(&fixture_root("discovery_rust_no_contract")).expect("discover");

    let dirty_empty = StructuralSnapshot::from_discovery_report(
        &report,
        SnapshotOptions {
            provenance: Some(SnapshotProvenance::WorkingTree {
                base_commit_oid: None,
                base_tree_oid: None,
                local_ref: None,
                state: WorkingTreeState::Dirty {
                    staged_paths: vec![],
                    unstaged_paths: vec![],
                    untracked_paths: vec![],
                },
            }),
            ..SnapshotOptions::default()
        },
    )
    .expect_err("dirty vazio deve falhar");
    assert!(matches!(
        dirty_empty,
        SnapshotError::InvalidProvenance { .. }
    ));

    for bad_ref in ["", "main branch"] {
        let snapshot = StructuralSnapshot::from_discovery_report(
            &report,
            SnapshotOptions {
                provenance: Some(SnapshotProvenance::WorkingTree {
                    base_commit_oid: None,
                    base_tree_oid: None,
                    local_ref: Some(bad_ref.to_owned()),
                    state: WorkingTreeState::Clean,
                }),
                ..SnapshotOptions::default()
            },
        );
        assert!(
            matches!(snapshot, Err(SnapshotError::InvalidProvenance { .. })),
            "local_ref invalido {bad_ref:?} deveria falhar"
        );
    }

    // Construtor faz trim, mas JSON serializado com espaco interno/pontas e rejeitado.
    for bad_ref_json in [" com-espaco", "com espaco", "com\ttab"] {
        let mut raw: Value = serde_json::from_str(
            &fixture_snapshot("discovery_rust_no_contract")
                .to_json()
                .expect("json"),
        )
        .expect("value");
        raw["provenance"] = json!({
            "kind": "commit",
            "commit_oid": "a".repeat(40),
            "tree_oid": "b".repeat(40),
            "parent_oids": [],
            "local_ref": bad_ref_json
        });
        assert!(
            matches!(
                StructuralSnapshot::from_json(&raw.to_string()),
                Err(SnapshotError::InvalidProvenance { .. })
            ),
            "local_ref JSON invalido {bad_ref_json:?} deveria dar InvalidProvenance"
        );
    }

    let mut bad_dirty_path = fixture_snapshot("discovery_rust_no_contract");
    bad_dirty_path.provenance = Some(SnapshotProvenance::WorkingTree {
        base_commit_oid: None,
        base_tree_oid: None,
        local_ref: None,
        state: WorkingTreeState::Dirty {
            staged_paths: vec![".".to_owned()],
            unstaged_paths: vec![],
            untracked_paths: vec![],
        },
    });
    assert!(matches!(
        bad_dirty_path.validate(),
        Err(SnapshotError::InvalidField { .. })
    ));

    // JSON sem normalizador: paths fora de ordem ou com `\` falham em validate_path/check_sorted_unique.
    let mut dirty_base = bad_dirty_path.clone();
    dirty_base.provenance = Some(SnapshotProvenance::WorkingTree {
        base_commit_oid: None,
        base_tree_oid: None,
        local_ref: None,
        state: WorkingTreeState::Dirty {
            staged_paths: vec!["src/a.ts".to_owned()],
            unstaged_paths: vec![],
            untracked_paths: vec![],
        },
    });
    let mut dirty_json = to_value(&dirty_base);

    dirty_json["provenance"]["state"]["staged_paths"] = json!(["src/z.ts", "src/a.ts"]);
    assert_eq!(
        invalid_field_path(
            StructuralSnapshot::from_json(&dirty_json.to_string()).expect_err("dirty nao ordenado")
        ),
        "provenance.staged_paths"
    );

    dirty_json["provenance"]["state"]["staged_paths"] = json!(["src\\a.ts"]);
    assert_eq!(
        invalid_field_path(
            StructuralSnapshot::from_json(&dirty_json.to_string())
                .expect_err("dirty com backslash")
        ),
        "provenance.staged_paths"
    );

    dirty_json["provenance"]["state"]["staged_paths"] = json!([]);
    assert!(matches!(
        StructuralSnapshot::from_json(&dirty_json.to_string()),
        Err(SnapshotError::InvalidProvenance { .. })
    ));

    let base = fixture_snapshot("discovery_rust_no_contract");
    for bad_oid in [
        "ABCDEF".to_owned(),
        "a".repeat(39),
        "a".repeat(41),
        "g".repeat(40),
        "0123456789ABCDEF0123456789ABCDEF01234567".to_owned(),
    ] {
        let mut value: Value = serde_json::from_str(&base.to_json().expect("json")).expect("value");
        value["provenance"] = json!({
            "kind": "commit",
            "commit_oid": bad_oid,
            "tree_oid": "b".repeat(40),
            "parent_oids": [],
            "local_ref": null
        });
        assert!(
            matches!(
                StructuralSnapshot::from_json(&value.to_string()),
                Err(SnapshotError::InvalidOid { ref field, .. }) if field == "provenance.commit_oid"
            ),
            "OID invalido {bad_oid:?} deveria dar InvalidOid"
        );
    }

    // SHA-256 (64 hex) e SHA-1 (40 hex) minúsculos sao aceitos inclusive misturados.
    let mut value: Value = serde_json::from_str(&base.to_json().expect("json")).expect("value");
    value["provenance"] = json!({
        "kind": "commit",
        "commit_oid": "a".repeat(64),
        "tree_oid": "b".repeat(40),
        "parent_oids": ["c".repeat(64), "d".repeat(40)],
        "local_ref": "refs/heads/main"
    });
    let loaded = StructuralSnapshot::from_json(&value.to_string()).expect("sha256 oids");
    assert_roundtrip_and_integrity(&loaded);

    let mut wt_value: Value = serde_json::from_str(&base.to_json().expect("json")).expect("value");
    wt_value["provenance"] = json!({
        "kind": "working_tree",
        "base_commit_oid": "xyz",
        "base_tree_oid": null,
        "local_ref": null,
        "state": { "status": "clean" }
    });
    assert!(matches!(
        StructuralSnapshot::from_json(&wt_value.to_string()),
        Err(SnapshotError::InvalidOid { ref field, .. }) if field == "provenance.base_commit_oid"
    ));
}

// ---------------------------------------------------------------------------
// Compatibilidade: bloqueios, avisos, validacao previa de hash e compatibilidade
// ---------------------------------------------------------------------------

#[test]
fn compatibility_blocks_on_engine_project_mode_and_contract() {
    let base = fixture_snapshot("discovery_rust_no_contract");
    assert!(base.ensure_compatible_with(&base).is_ok());

    let mut engine_version = base.clone();
    engine_version.engine.version = "9.9.9".to_owned();

    let mut engine_name = base.clone();
    engine_name.engine.name = "outro-motor".to_owned();

    let mut project_root = base.clone();
    project_root.project.root = "sub".to_owned();
    project_root.project.id =
        project_id_for(&project_root.project.name, &project_root.project.root);

    let mut project_name = base.clone();
    project_name.project.name = "outro-nome".to_owned();
    project_name.project.id =
        project_id_for(&project_name.project.name, &project_name.project.root);

    let mut mode_other = base.clone();
    mode_other.content.mode = SnapshotMode::Compliance;
    rehash(&mut mode_other);

    let mut contract_present = base.clone();
    contract_present.content.contract = SnapshotContractStatus::Present { schema_version: 1 };
    rehash(&mut contract_present);

    let mut contract_schema_version = base.clone();
    contract_schema_version.content.contract =
        SnapshotContractStatus::Present { schema_version: 2 };
    rehash(&mut contract_schema_version);

    let cases = [
        ("engine.version", engine_version),
        ("engine.name", engine_name),
        ("project.root", project_root),
        ("project.name", project_name),
        ("content.mode", mode_other),
        ("content.contract (presente vs missing)", contract_present),
        (
            "content.contract (schema 2 vs schema 1)",
            contract_schema_version,
        ),
    ];
    for (label, other) in cases {
        let report = base.compatibility_with(&other);
        assert!(
            !report.is_compatible(),
            "caso {label} deveria ter bloqueios"
        );
        assert!(!report.blockers.is_empty());
        match base.ensure_compatible_with(&other) {
            Err(SnapshotError::IncompatibleSnapshots { reasons }) => {
                assert_eq!(reasons, report.blockers, "caso {label}");
            }
            other_result => {
                panic!("caso {label} esperava IncompatibleSnapshots, obteve {other_result:?}")
            }
        }
    }

    // schema_version divergente aparece como bloqueio em compatibility_with, mas
    // ensure_compatible_with valida schema_version antes (UnsupportedSchemaVersion).
    let mut version_only = base.clone();
    version_only.schema_version = 2;
    assert!(!base.compatibility_with(&version_only).is_compatible());
    assert_eq!(
        base.ensure_compatible_with(&version_only)
            .expect_err("versao"),
        SnapshotError::UnsupportedSchemaVersion {
            found: 2,
            supported: SNAPSHOT_SCHEMA_VERSION,
        }
    );

    // ensure_compatible_with confere o hash antes de avaliar bloqueios de compatibilidade.
    let mut bad_hash = base.clone();
    bad_hash.engine.version = "9.9.9".to_owned();
    bad_hash.content.coverage.code_files_analyzed += 1;
    bad_hash.content.coverage.code_files_included += 1;
    assert!(matches!(
        base.ensure_compatible_with(&bad_hash),
        Err(SnapshotError::ContentHashMismatch { .. })
    ));
}

#[test]
fn compatibility_warns_on_coverage_gaps_without_blocking() {
    let base = fixture_snapshot("discovery_rust_no_contract");
    let baseline_warnings = base.compatibility_with(&base).warnings;

    // Mudanca apenas em metadados (fora do hash) nao gera bloqueio nem avisos extras.
    let mut metadata_only = base.clone();
    metadata_only.captured_at = Some("2027-12-31T23:59:59Z".to_owned());
    metadata_only.provenance = Some(SnapshotProvenance::Commit {
        commit_oid: "a".repeat(40),
        tree_oid: "b".repeat(40),
        parent_oids: vec![],
        local_ref: None,
    });
    assert_eq!(
        base.ensure_compatible_with(&metadata_only)
            .expect("meta ok"),
        baseline_warnings
    );

    let assert_warns = |label: &str, mutate: fn(&mut StructuralSnapshot)| {
        let mut other = base.clone();
        mutate(&mut other);
        other
            .validate()
            .unwrap_or_else(|e| panic!("{label}: validate falhou: {e}"));
        rehash(&mut other);
        let warnings = base
            .ensure_compatible_with(&other)
            .unwrap_or_else(|e| panic!("{label}: nao deveria bloquear: {e}"));
        assert!(
            !warnings.is_empty(),
            "{label}: deveria gerar avisos de cobertura"
        );
        warnings
    };

    let partial_warnings = assert_warns("partial", |other| {
        other.content.coverage.code_files_not_analyzed = 1;
        other.content.coverage.code_files_included = other.content.coverage.code_files_analyzed + 1;
        other.content.coverage.partial = true;
    });
    assert!(
        partial_warnings
            .iter()
            .any(|w| w.contains("cobertura parcial"))
    );

    let unsupported_warnings = assert_warns("unsupported ext", |other| {
        other.content.coverage.unsupported_code_extensions = vec![SnapshotExtensionCount {
            extension: "go".to_owned(),
            files: 2,
        }];
    });
    assert!(
        unsupported_warnings
            .iter()
            .any(|w| w.contains("sem analisador"))
    );

    let lang_count_warnings = assert_warns("lang count diff", |other| {
        other.content.coverage.languages[0].files += 1;
    });
    assert!(
        lang_count_warnings
            .iter()
            .any(|w| w.contains("quantidade de arquivos inventariados da extensão"))
    );

    let mut ext_set_other = base.clone();
    let new_extension = ["ts", "py", "tsx"]
        .into_iter()
        .find(|ext| {
            !ext_set_other
                .content
                .coverage
                .languages
                .iter()
                .any(|l| l.extension == *ext)
        })
        .expect("ha extensao ausente");
    ext_set_other
        .content
        .coverage
        .languages
        .push(SnapshotLanguage {
            extension: new_extension.to_owned(),
            files: 1,
            analyzer: candidates::analyzer_for(new_extension).map(str::to_owned),
        });
    ext_set_other
        .content
        .coverage
        .languages
        .sort_by(|a, b| a.extension.cmp(&b.extension));
    ext_set_other.validate().expect("validate ext set");
    rehash(&mut ext_set_other);
    let ext_set_warnings = base
        .ensure_compatible_with(&ext_set_other)
        .expect("ext set nao bloqueia");
    assert!(
        ext_set_warnings
            .iter()
            .any(|w| w.contains("conjunto de extensões"))
    );

    let mut analyzer_diff = base.clone();
    analyzer_diff.content.coverage.languages[0].analyzer = None;
    assert!(
        analyzer_diff
            .compatibility_with(&base)
            .warnings
            .iter()
            .any(|w| w.contains("analisador disponível para a extensão"))
    );
    assert!(analyzer_diff.validate().is_err());

    let skip_warnings = assert_warns("reducing skips", |other| {
        let symlink = other
            .content
            .coverage
            .skips
            .iter_mut()
            .find(|s| s.reason == SnapshotSkipReason::Symlink)
            .expect("symlink skip");
        assert!(symlink.reduces_coverage);
        symlink.count = 3;
    });
    assert!(
        skip_warnings
            .iter()
            .any(|w| w.contains("reduzem cobertura"))
    );

    // Skips de escopo (Excluded / NotIncluded / DefaultIgnored) nao sao falha de cobertura:
    // alterar somente sua contagem nao adiciona nenhum aviso.
    for scope_reason in [
        SnapshotSkipReason::DefaultIgnored,
        SnapshotSkipReason::Excluded,
        SnapshotSkipReason::NotIncluded,
    ] {
        let mut other = base.clone();
        let entry = other
            .content
            .coverage
            .skips
            .iter_mut()
            .find(|s| s.reason == scope_reason)
            .expect("skip de escopo");
        assert!(!entry.reduces_coverage);
        entry.count += 10;
        other.validate().expect("validate skip de escopo");
        rehash(&mut other);
        let warnings = base
            .ensure_compatible_with(&other)
            .expect("skip de escopo nao bloqueia");
        assert_eq!(
            warnings, baseline_warnings,
            "skip de escopo {scope_reason:?} nao deve gerar aviso extra"
        );
    }

    let ambiguity_warnings = assert_warns("ambiguities", |other| {
        other.content.ambiguities = vec![SnapshotAmbiguity {
            subject: "./shared".to_owned(),
            options: vec!["a".to_owned(), "b".to_owned()],
        }];
    });
    assert!(
        ambiguity_warnings
            .iter()
            .any(|w| w.contains("ambiguidades"))
    );

    for fixture in [
        "discovery_manifest_npm_invalid",
        "discovery_manifest_python_unsupported",
    ] {
        let s = fixture_snapshot(fixture);
        assert!(
            s.content
                .manifests
                .iter()
                .any(|m| m.status != SnapshotManifestStatus::Parsed)
        );
        let warnings = s
            .ensure_compatible_with(&s)
            .expect("mesmo snapshot com manifesto ruim");
        assert!(
            warnings
                .iter()
                .any(|w| w.contains("manifestos malformed ou unsupported"))
        );
    }

    let root = fixture_root("discovery_rust_no_contract");
    let report = audit::discover_project(&root).expect("discover");
    let no_cand = StructuralSnapshot::from_analysis(
        &report.inventory,
        &report.analysis,
        None,
        ExecutionMode::Discovery,
        ContractStatus::Missing,
        SnapshotOptions::default(),
    )
    .expect("snapshot sem candidates");
    let warnings = base
        .ensure_compatible_with(&no_cand)
        .expect("sem candidates nao bloqueia");
    assert!(
        warnings
            .iter()
            .any(|w| w.contains("DiscoveryCandidates ausente"))
    );
}

// ---------------------------------------------------------------------------
// Linguagens sem analisador, cobertura parcial por outra linguagem e exclusoes
// ---------------------------------------------------------------------------

#[test]
fn unsupported_language_does_not_assert_absence_of_change_but_rs_can() {
    let temp = TempDir::new("go-rs");
    write_file(&temp.path().join("src/lib.rs"), "pub fn ok() {}\n");
    write_file(
        &temp.path().join("src/tool.go"),
        "package main\nfunc main() {}\n",
    );
    write_file(
        &temp.path().join("auditor.toml"),
        concat!(
            "schema_version = 1\n\n",
            "[project]\n",
            "name = \"go-rs\"\n\n",
            "[scan]\n",
            "include = [\"**/*.rs\", \"**/*.go\"]\n",
            "exclude = []\n\n",
            "[architecture]\n",
            "style = \"modular_monolith\"\n\n",
            "[[architecture.modules]]\n",
            "name = \"src\"\n",
            "path = \"src/**\"\n",
            "responsibility = \"Codigo fonte\"\n",
            "allowed_dependencies = []\n"
        ),
    );

    let contract_file =
        contract::load_contract(&temp.path().join("auditor.toml")).expect("contrato valido");
    let inventory = discovery::discover(temp.path(), &contract_file).expect("inventory");
    let analysis_result =
        analysis::analyze(temp.path(), &contract_file, &inventory).expect("analysis");
    let candidates = candidates::build_candidates(&inventory, &analysis_result);
    let snapshot = StructuralSnapshot::from_analysis(
        &inventory,
        &analysis_result,
        Some(&candidates),
        ExecutionMode::Discovery,
        ContractStatus::Present {
            schema_version: contract_file.schema_version,
        },
        SnapshotOptions::default(),
    )
    .expect("snapshot go+rs");

    assert!(snapshot.content.coverage.partial);
    assert_eq!(snapshot.content.coverage.code_files_not_analyzed, 1);
    let go_lang = snapshot
        .content
        .coverage
        .languages
        .iter()
        .find(|l| l.extension == "go")
        .expect("go em languages");
    assert_eq!(go_lang.analyzer, None);
    assert!(
        snapshot
            .content
            .coverage
            .unsupported_code_extensions
            .iter()
            .any(|e| e.extension == "go" && e.files == 1)
    );

    assert!(!snapshot.can_assert_language_unchanged("go"));
    assert!(!snapshot.can_assert_language_unchanged(".go"));
    assert!(!snapshot.can_assert_language_unchanged("GO"));
    assert!(!snapshot.can_assert_language_unchanged("py"));
    assert!(!snapshot.can_assert_language_unchanged(""));
    assert!(!snapshot.can_assert_language_unchanged("  .  "));
    assert!(snapshot.can_assert_language_unchanged("rs"));
    assert!(snapshot.can_assert_language_unchanged(".rs"));
    assert!(snapshot.can_assert_language_unchanged(" RS "));
    assert!(snapshot.limitations.iter().any(|l| {
        l.contains("'go'") && l.contains("ausência de mudança não pode ser afirmada")
    }));

    let mut excluded_rs = snapshot.clone();
    excluded_rs.content.coverage.excluded_paths = vec!["src/ignorado.rs".to_owned()];
    assert!(!excluded_rs.can_assert_language_unchanged("rs"));

    // NotIncluded tambem entra em excluded_paths: um .rs fora do include tambem desliga rs.
    let mut not_included_rs = snapshot.clone();
    not_included_rs.content.coverage.excluded_paths = vec!["tools/script.rs".to_owned()];
    assert!(!not_included_rs.can_assert_language_unchanged("rs"));

    let mut reducing_skip = snapshot.clone();
    let symlink = reducing_skip
        .content
        .coverage
        .skips
        .iter_mut()
        .find(|s| s.reason == SnapshotSkipReason::Symlink)
        .expect("symlink skip");
    symlink.count = 1;
    assert!(!reducing_skip.can_assert_language_unchanged("rs"));

    // Exclusao real por scan.exclude do contrato tambem e refletida em excluded_paths.
    write_file(
        &temp.path().join("auditor.toml"),
        concat!(
            "schema_version = 1\n\n",
            "[project]\n",
            "name = \"go-rs\"\n\n",
            "[scan]\n",
            "include = [\"**/*.rs\"]\n",
            "exclude = [\"src/excluded.rs\"]\n\n",
            "[architecture]\n",
            "style = \"modular_monolith\"\n\n",
            "[[architecture.modules]]\n",
            "name = \"src\"\n",
            "path = \"src/**\"\n",
            "responsibility = \"Codigo fonte\"\n",
            "allowed_dependencies = []\n"
        ),
    );
    write_file(
        &temp.path().join("src/excluded.rs"),
        "pub fn excluded() {}\n",
    );
    let contract_excl =
        contract::load_contract(&temp.path().join("auditor.toml")).expect("contrato excl");
    let inv_excl = discovery::discover(temp.path(), &contract_excl).expect("inventory excl");
    assert!(
        inv_excl
            .skipped
            .iter()
            .any(|s| s.reason == SkipReason::Excluded && s.path == "src/excluded.rs")
    );
    let ana_excl =
        analysis::analyze(temp.path(), &contract_excl, &inv_excl).expect("analysis excl");
    let snap_excl = StructuralSnapshot::from_analysis(
        &inv_excl,
        &ana_excl,
        None,
        ExecutionMode::Compliance,
        ContractStatus::Present {
            schema_version: contract_excl.schema_version,
        },
        SnapshotOptions::default(),
    )
    .expect("snapshot excl");
    assert!(
        snap_excl
            .content
            .coverage
            .excluded_paths
            .contains(&"src/excluded.rs".to_owned())
    );
    assert!(!snap_excl.can_assert_language_unchanged("rs"));
}

#[test]
fn go_manifest_fixture_reads_go_mod_but_default_discovery_scope_skips_go_files() {
    let snapshot = fixture_snapshot("discovery_manifest_go");
    assert!(
        snapshot
            .content
            .manifests
            .iter()
            .any(|m| m.ecosystem == SnapshotManifestEcosystem::Go
                && m.path == "go.mod"
                && m.status == SnapshotManifestStatus::Parsed)
    );

    // DEFAULT_DISCOVERY_INCLUDE cobre rs/ts/tsx/js/jsx/py; main.go fica NotIncluded.
    assert!(
        snapshot
            .content
            .coverage
            .excluded_paths
            .contains(&"main.go".to_owned())
    );
    assert!(
        !snapshot
            .content
            .coverage
            .languages
            .iter()
            .any(|l| l.extension == "go")
    );
    assert!(
        snapshot
            .content
            .coverage
            .skips
            .iter()
            .any(|s| s.reason == SnapshotSkipReason::NotIncluded && s.count >= 1)
    );
    assert!(!snapshot.can_assert_language_unchanged("go"));
    assert!(!snapshot.content.coverage.partial);
    assert_roundtrip_and_integrity(&snapshot);
}

// ---------------------------------------------------------------------------
// Modos, fallback sem DiscoveryCandidates, contrato em discovery e ciclos
// ---------------------------------------------------------------------------

#[test]
fn checkup_mode_is_rejected_with_exact_error() {
    let report =
        audit::discover_project(&fixture_root("discovery_rust_no_contract")).expect("discover");
    assert_eq!(
        StructuralSnapshot::from_analysis(
            &report.inventory,
            &report.analysis,
            Some(&report.candidates),
            ExecutionMode::Checkup,
            ContractStatus::Missing,
            SnapshotOptions::default(),
        )
        .expect_err("checkup rejeitado"),
        SnapshotError::UnsupportedMode {
            mode: "checkup".to_owned(),
        }
    );
}

#[test]
fn compliance_dependencies_preserves_module_graph_and_uses_unclassified_fallback() {
    let root = fixture_root("dependencies");
    let contract_file = contract::load_contract(&root.join("auditor.toml")).expect("contrato");
    let inventory = discovery::discover(&root, &contract_file).expect("inventory");
    let run = audit::analyze_run(&root).expect("analyze_run compliance");
    assert_eq!(run.mode, ExecutionMode::Compliance);
    assert!(
        run.candidates.is_none(),
        "pipeline de compliance (analyze_run) nao gera DiscoveryCandidates"
    );

    let analysis_result = run.analysis.clone();
    assert!(
        analysis_result
            .edges
            .iter()
            .all(|edge| edge.kind != DependencyKind::Observed)
    );

    let contract_status = ContractStatus::Present {
        schema_version: contract_file.schema_version,
    };
    let fallback = StructuralSnapshot::from_analysis(
        &inventory,
        &analysis_result,
        run.candidates.as_ref(),
        run.mode,
        run.contract.clone(),
        SnapshotOptions::default(),
    )
    .expect("fallback compliance");

    assert_eq!(fallback.content.mode, SnapshotMode::Compliance);
    assert_eq!(
        fallback.content.contract,
        SnapshotContractStatus::Present {
            schema_version: contract_file.schema_version,
        }
    );
    assert!(!fallback.content.coverage.candidates_included);
    assert!(fallback.content.components.is_empty());
    assert!(fallback.content.component_relations.is_empty());
    assert!(fallback.content.integrations.is_empty());
    assert!(fallback.content.patterns.is_empty());
    assert!(fallback.content.candidate_modules.is_empty());
    assert!(fallback.content.ambiguities.is_empty());
    assert!(fallback.content.manifests.is_empty());
    assert!(fallback.content.cycles.file_cycles.is_empty());
    assert!(fallback.content.cycles.component_cycles.is_empty());
    assert!(fallback.content.file_dependencies.is_empty());

    for kind in [
        SnapshotModuleDependencyKind::Allowed,
        SnapshotModuleDependencyKind::Forbidden,
        SnapshotModuleDependencyKind::Unresolved,
    ] {
        assert!(
            fallback
                .content
                .module_dependencies
                .iter()
                .any(|d| d.kind == kind),
            "module_dependencies preserva {kind:?} mesmo sem candidates"
        );
    }
    assert_eq!(
        fallback.content.declared_modules,
        vec![
            "application".to_owned(),
            "domain".to_owned(),
            "infrastructure".to_owned()
        ]
    );
    assert!(fallback.content.cargo_workspace.is_some());
    assert!(
        fallback
            .limitations
            .iter()
            .any(|l| l.contains("DiscoveryCandidates ausente") && l.contains("unclassified"))
    );
    assert_roundtrip_and_integrity(&fallback);

    let cand = candidates::build_candidates(&inventory, &analysis_result);
    let with_candidates = StructuralSnapshot::from_analysis(
        &inventory,
        &analysis_result,
        Some(&cand),
        ExecutionMode::Compliance,
        contract_status,
        SnapshotOptions::default(),
    )
    .expect("compliance com candidates");

    assert!(with_candidates.content.coverage.candidates_included);
    assert_eq!(
        with_candidates.content.module_dependencies, fallback.content.module_dependencies,
        "module_dependencies vem de analysis.edges e nao depende de candidates"
    );
    assert_eq!(
        with_candidates.content.file_dependencies, fallback.content.file_dependencies,
        "sem arestas Observed, file_dependencies e vazio nos dois modos"
    );
    assert!(!with_candidates.content.components.is_empty());

    let warnings = fallback
        .ensure_compatible_with(&with_candidates)
        .expect("fallback e compativel com candidatos, apenas avisa");
    assert!(
        warnings
            .iter()
            .any(|w| w.contains("DiscoveryCandidates ausente"))
    );

    // Invariantes de candidates_included = false tem campos de erro especificos.
    let mut invalid_mix = fallback.clone();
    invalid_mix.content.candidate_modules = with_candidates.content.candidate_modules.clone();
    invalid_mix.content.candidate_modules.truncate(1);
    assert!(!invalid_mix.content.candidate_modules.is_empty());
    assert_eq!(
        invalid_field_path(
            invalid_mix
                .validate()
                .expect_err("candidates_included incoerente")
        ),
        "content.coverage.candidates_included"
    );

    let mut invalid_resolution_mix = fallback.clone();
    invalid_resolution_mix.content.file_dependencies = vec![SnapshotFileDependency {
        source: "crates/application/src/lib.rs".to_owned(),
        target: "domain".to_owned(),
        resolution: SnapshotDependencyResolution::Resolved,
        resolved_path: None,
    }];
    assert_eq!(
        invalid_field_path(
            invalid_resolution_mix
                .validate()
                .expect_err("resolution nao unclassified sem candidates")
        ),
        "content.file_dependencies"
    );
}

#[test]
fn compliance_observed_edges_become_unclassified_fallback_and_classified_with_candidates() {
    let temp = TempDir::new("compliance-observed");
    write_file(
        &temp.path().join("auditor.toml"),
        concat!(
            "schema_version = 1\n\n",
            "[project]\nname = \"ts-compliance\"\n\n",
            "[scan]\ninclude = [\"src/**/*.ts\"]\nexclude = []\n\n",
            "[architecture]\nstyle = \"modular_monolith\"\n\n",
            "[[architecture.modules]]\n",
            "name = \"app\"\npath = \"src/**\"\n",
            "responsibility = \"App\"\nallowed_dependencies = []\n"
        ),
    );
    write_file(
        &temp.path().join("src/index.ts"),
        "import missing from './nao-existe';\nexport const value = missing;\n",
    );

    let contract_file =
        contract::load_contract(&temp.path().join("auditor.toml")).expect("contrato");
    let inventory = discovery::discover(temp.path(), &contract_file).expect("inventory");
    let run = audit::analyze_run(temp.path()).expect("analyze_run");
    assert_eq!(run.mode, ExecutionMode::Compliance);
    assert_eq!(run.contract, ContractStatus::Present { schema_version: 1 });
    assert!(run.candidates.is_none());

    let observed_edges: Vec<_> = run
        .analysis
        .edges
        .iter()
        .filter(|edge| edge.kind == DependencyKind::Observed)
        .collect();
    assert!(
        !observed_edges.is_empty(),
        "import relativo nao resolvido deve gerar aresta Observed mesmo em compliance"
    );

    let fallback = StructuralSnapshot::from_analysis(
        &inventory,
        &run.analysis,
        None,
        run.mode,
        run.contract.clone(),
        SnapshotOptions::default(),
    )
    .expect("fallback");

    assert!(!fallback.content.coverage.candidates_included);
    assert!(!fallback.content.file_dependencies.is_empty());
    assert!(fallback.content.file_dependencies.iter().all(|dep| {
        dep.resolution == SnapshotDependencyResolution::Unclassified && dep.resolved_path.is_none()
    }));

    let expected_pairs: BTreeSet<(String, String)> = observed_edges
        .iter()
        .map(|edge| (edge.path.clone(), edge.to.clone()))
        .collect();
    let actual_pairs: BTreeSet<(String, String)> = fallback
        .content
        .file_dependencies
        .iter()
        .map(|dep| (dep.source.clone(), dep.target.clone()))
        .collect();
    assert_eq!(actual_pairs, expected_pairs);
    assert!(
        fallback
            .content
            .file_dependencies
            .iter()
            .any(|d| d.target == "./nao-existe")
    );

    let cand = candidates::build_candidates(&inventory, &run.analysis);
    let with_candidates = StructuralSnapshot::from_analysis(
        &inventory,
        &run.analysis,
        Some(&cand),
        run.mode,
        run.contract.clone(),
        SnapshotOptions::default(),
    )
    .expect("com candidates");

    assert!(with_candidates.content.coverage.candidates_included);
    assert!(
        with_candidates
            .content
            .file_dependencies
            .iter()
            .any(|d| d.target == "./nao-existe"
                && d.resolution == SnapshotDependencyResolution::Unresolved)
    );
    assert!(
        with_candidates
            .content
            .file_dependencies
            .iter()
            .all(|d| d.resolution != SnapshotDependencyResolution::Unclassified)
    );
    assert_roundtrip_and_integrity(&fallback);
    assert_roundtrip_and_integrity(&with_candidates);
}

#[test]
fn compliance_with_missing_contract_and_discovery_with_present_contract_are_supported() {
    let root = fixture_root("dependencies");
    let contract_file = contract::load_contract(&root.join("auditor.toml")).expect("contrato");
    let inventory = discovery::discover(&root, &contract_file).expect("inventory");
    let analysis_result = analysis::analyze(&root, &contract_file, &inventory).expect("analysis");

    let compliance_missing = StructuralSnapshot::from_analysis(
        &inventory,
        &analysis_result,
        None,
        ExecutionMode::Compliance,
        ContractStatus::Missing,
        SnapshotOptions::default(),
    )
    .expect("compliance sem contrato valido");
    assert_eq!(compliance_missing.content.mode, SnapshotMode::Compliance);
    assert_eq!(
        compliance_missing.content.contract,
        SnapshotContractStatus::Missing
    );
    assert_roundtrip_and_integrity(&compliance_missing);

    // discover_run forca modo discovery com escopo seguro, apenas marcando contrato presente.
    let report = audit::discover_run(&root).expect("discover_run com contrato presente");
    assert_eq!(report.mode, ExecutionMode::Discovery);
    assert!(matches!(report.contract, ContractStatus::Present { .. }));
    let discovery_present =
        StructuralSnapshot::from_discovery_report(&report, SnapshotOptions::default())
            .expect("discovery com contrato presente");
    assert_eq!(discovery_present.content.mode, SnapshotMode::Discovery);
    assert_eq!(
        discovery_present.content.contract,
        SnapshotContractStatus::Present {
            schema_version: contract_file.schema_version,
        }
    );
    assert!(discovery_present.content.coverage.candidates_included);
    assert_roundtrip_and_integrity(&discovery_present);
}

#[test]
fn cycles_cover_real_file_cycles_self_loops_and_module_tarjan_without_external_noise() {
    let temp = TempDir::new("cycles-ts");
    write_file(
        &temp.path().join("package.json"),
        r#"{"name":"cycles-fixture"}"#,
    );
    write_file(
        &temp.path().join("src/a.ts"),
        "import { b } from './b';\nexport const a = b + 1;\n",
    );
    write_file(
        &temp.path().join("src/b.ts"),
        "import { a } from './a';\nexport const b = a + 1;\n",
    );
    write_file(
        &temp.path().join("src/self.ts"),
        "import { s } from './self';\nexport const s = 1;\nexport const t = s;\n",
    );
    write_file(
        &temp.path().join("src/unused_external.ts"),
        concat!(
            "import ext from 'pacote-externo-inexistente';\n",
            "import local from './nao-existe';\n",
            "export const u = [ext, local];\n"
        ),
    );

    let snapshot = discovery_snapshot(temp.path());
    assert!(snapshot.content.file_dependencies.iter().any(|d| {
        d.resolution == SnapshotDependencyResolution::External
            || d.target.contains("pacote-externo")
    }));
    assert!(snapshot.content.file_dependencies.iter().any(|d| {
        d.resolution == SnapshotDependencyResolution::Unresolved && d.target == "./nao-existe"
    }));

    let mut adjacency: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for dep in &snapshot.content.file_dependencies {
        if dep.resolution == SnapshotDependencyResolution::Resolved
            && let Some(resolved) = &dep.resolved_path
        {
            adjacency
                .entry(dep.source.clone())
                .or_default()
                .insert(resolved.clone());
        }
    }
    let mut expected_file_cycles: Vec<Vec<String>> = rules::find_cyclic_components(&adjacency)
        .into_iter()
        .map(|mut cycle| {
            cycle.sort();
            cycle.dedup();
            cycle
        })
        .collect();
    expected_file_cycles.sort();
    expected_file_cycles.dedup();
    assert_eq!(snapshot.content.cycles.file_cycles, expected_file_cycles);
    assert!(
        snapshot
            .content
            .cycles
            .file_cycles
            .contains(&vec!["src/a.ts".to_owned(), "src/b.ts".to_owned()]),
        "ciclo a<->b deve aparecer em file_cycles: {:?}",
        snapshot.content.cycles.file_cycles
    );
    assert!(
        snapshot
            .content
            .cycles
            .file_cycles
            .contains(&vec!["src/self.ts".to_owned()]),
        "auto-import real './self' deve produzir self-loop em file_cycles: {:?}",
        snapshot.content.cycles.file_cycles
    );
    for cycle in &snapshot.content.cycles.file_cycles {
        for member in cycle {
            assert!(snapshot.content.coverage.inventoried_files.contains(member));
        }
    }
    assert!(
        snapshot
            .limitations
            .iter()
            .any(|l| l.contains("self-loops") && l.contains("file_cycles"))
    );

    // module_cycles usa exatamente rules::build_adjacency(analysis) (Allowed/Forbidden).
    let dep_root = fixture_root("dependencies");
    let contract_file = contract::load_contract(&dep_root.join("auditor.toml")).expect("contrato");
    let inv = discovery::discover(&dep_root, &contract_file).expect("inv");
    let mut ana = analysis::analyze(&dep_root, &contract_file, &inv).expect("ana");
    if let Some(path) = inv.files.first().map(|f| f.path.clone()) {
        ana.edges.push(analysis::DependencyEdge {
            from: "domain".to_owned(),
            to: "application".to_owned(),
            kind: DependencyKind::Allowed,
            path,
            line: Some(99),
            evidence: Some("use application::Service;".to_owned()),
            detail: "ciclo sintetico para teste".to_owned(),
        });
    }
    let mod_cycles_expected = rules::find_cyclic_components(&rules::build_adjacency(&ana));
    let comp_snapshot = StructuralSnapshot::from_analysis(
        &inv,
        &ana,
        None,
        ExecutionMode::Compliance,
        ContractStatus::Present {
            schema_version: contract_file.schema_version,
        },
        SnapshotOptions::default(),
    )
    .expect("snapshot module cycles");
    assert_eq!(
        comp_snapshot.content.cycles.module_cycles,
        mod_cycles_expected
    );
}

#[test]
fn cargo_workspace_and_component_epistemic_origin_are_consistent() {
    let snapshot = fixture_snapshot("discovery_workspace");
    assert!(snapshot.content.cargo_workspace.is_some());
    let ws = snapshot
        .content
        .cargo_workspace
        .as_ref()
        .expect("workspace");
    assert!(ws.packages.len() >= 2);
    assert!(
        ws.packages
            .iter()
            .any(|p| p.manifest_path.ends_with("Cargo.toml"))
    );
    assert!(
        snapshot
            .content
            .components
            .iter()
            .any(|c| c.origin == SnapshotComponentOrigin::DeclaredPackage
                && c.epistemic_status == EpistemicStatus::Observed)
    );
    assert!(snapshot.content.components.iter().all(|c| {
        c.epistemic_status
            == if c.origin == SnapshotComponentOrigin::DeclaredPackage {
                EpistemicStatus::Observed
            } else {
                EpistemicStatus::Probable
            }
    }));
    assert!(
        snapshot
            .content
            .candidate_modules
            .iter()
            .all(|c| c.needs_confirmation)
    );
    assert_roundtrip_and_integrity(&snapshot);
}

// ---------------------------------------------------------------------------
// Matriz de cobertura real: Rust, TS/JS, Python, monorepos mistos, Go e HTTP
// ---------------------------------------------------------------------------

#[test]
fn fixture_matrix_covers_real_analyzers_roundtrip_and_canonical_content() {
    let discovery_fixtures = [
        "discovery_rust_no_contract",
        "discovery_workspace",
        "discovery_ts_no_contract",
        "discovery_python_no_contract",
        "discovery_matrix_01_react_vite_single",
        "discovery_matrix_03_react_fastify_monorepo",
        "discovery_matrix_04_react_python_split",
        "discovery_matrix_05_nextjs_fullstack",
        "discovery_manifest_mixed",
        "discovery_http_relations",
        "discovery_matrix_12_dynamic_http",
        "integration_observations",
        "discovery_manifest_go",
        "discovery_ambiguous",
    ];

    for name in discovery_fixtures {
        let snapshot = fixture_snapshot(name);
        assert_eq!(
            snapshot.content.mode,
            SnapshotMode::Discovery,
            "modo em {name}"
        );
        assert_roundtrip_and_integrity(&snapshot);
        assert_no_raw_payload_keys(&to_value(&snapshot));
        assert!(
            snapshot
                .limitations
                .iter()
                .any(|l| l.contains("não aprova arquitetura")),
            "limitacao epistemica presente em {name}"
        );
        assert_eq!(snapshot.content.coverage.skips.len(), 6);
    }

    let rust = fixture_snapshot("discovery_rust_no_contract");
    assert!(rust.can_assert_language_unchanged("rs"));
    assert!(!rust.can_assert_language_unchanged("ts"));

    let ts = fixture_snapshot("discovery_ts_no_contract");
    assert!(ts.content.coverage.languages.iter().any(|l| {
        l.extension == "ts" && l.analyzer.as_deref() == Some("typescript_javascript")
    }));

    let py = fixture_snapshot("discovery_python_no_contract");
    assert!(py.can_assert_language_unchanged("py"));

    let split = fixture_snapshot("discovery_matrix_04_react_python_split");
    assert!(
        split
            .content
            .coverage
            .languages
            .iter()
            .any(|l| l.analyzer.as_deref() == Some("python"))
    );
    assert!(
        split
            .content
            .coverage
            .languages
            .iter()
            .any(|l| l.analyzer.as_deref() == Some("typescript_javascript"))
    );

    let mixed = fixture_snapshot("discovery_manifest_mixed");
    let ecosystems: BTreeSet<_> = mixed
        .content
        .manifests
        .iter()
        .map(|m| m.ecosystem)
        .collect();
    assert!(ecosystems.contains(&SnapshotManifestEcosystem::Npm));
    assert!(ecosystems.contains(&SnapshotManifestEcosystem::Python));
    assert!(ecosystems.contains(&SnapshotManifestEcosystem::Go));

    // Modo compliance real via pipeline com contrato para Rust, TS/JS e Python.
    for name in ["clean", "dependencies", "typescript", "python"] {
        let root = fixture_root(name);
        let run = audit::analyze_run(&root).expect("analyze_run compliance da fixture");
        assert_eq!(run.mode, ExecutionMode::Compliance);
        assert_eq!(run.contract, ContractStatus::Present { schema_version: 1 });
        assert!(run.candidates.is_none());

        let snapshot = StructuralSnapshot::from_analysis(
            &discovery::discover(
                &root,
                &contract::load_contract(&root.join("auditor.toml")).expect("contrato"),
            )
            .expect("inventory compliance"),
            &run.analysis,
            run.candidates.as_ref(),
            run.mode,
            run.contract.clone(),
            SnapshotOptions::default(),
        )
        .expect("snapshot compliance da matriz");
        assert_eq!(snapshot.content.mode, SnapshotMode::Compliance);
        assert_eq!(
            snapshot.content.contract,
            SnapshotContractStatus::Present { schema_version: 1 }
        );
        assert!(!snapshot.content.declared_modules.is_empty());
        assert!(!snapshot.content.module_dependencies.is_empty());
        assert_roundtrip_and_integrity(&snapshot);
        assert_no_raw_payload_keys(&to_value(&snapshot));
    }
}

#[test]
fn ambiguity_fixture_preserves_unknown_epistemic_status_and_options() {
    let snapshot = fixture_snapshot("discovery_candidates_ambiguous");
    assert!(
        !snapshot.content.ambiguities.is_empty(),
        "fixture discovery_candidates_ambiguous deve gerar ambiguidades"
    );
    for ambiguity in &snapshot.content.ambiguities {
        assert!(!ambiguity.options.is_empty());
    }
    for candidate in &snapshot.content.candidate_modules {
        if candidate.category == SnapshotCandidateCategory::Ambiguous {
            assert_eq!(candidate.epistemic_status, EpistemicStatus::Unknown);
        } else {
            assert_eq!(candidate.epistemic_status, EpistemicStatus::Probable);
        }
    }
    assert_roundtrip_and_integrity(&snapshot);
}

#[test]
fn snapshot_never_approves_contract_or_mutates_sources() {
    let temp = TempDir::new("readonly");
    copy_dir_recursive(&fixture_root("discovery_rust_no_contract"), temp.path());
    let contract_path = temp.path().join("auditor.toml");
    write_file(
        &contract_path,
        concat!(
            "schema_version = 1\n\n",
            "[project]\nname = \"intocado\"\n\n",
            "[scan]\ninclude = [\"**/*.rs\"]\nexclude = []\n\n",
            "[architecture]\nstyle = \"modular_monolith\"\n\n",
            "[[architecture.modules]]\nname = \"src\"\npath = \"src/**\"\n",
            "responsibility = \"Fontes\"\nallowed_dependencies = []\n"
        ),
    );
    let before_bytes = fs::read(&contract_path).expect("ler contrato antes");
    let snapshot = discovery_snapshot(temp.path());
    let after_bytes = fs::read(&contract_path).expect("ler contrato depois");
    assert_eq!(
        before_bytes, after_bytes,
        "snapshot nunca altera auditor.toml"
    );
    assert!(
        snapshot
            .content
            .candidate_modules
            .iter()
            .all(|c| c.needs_confirmation)
    );
    let json = snapshot.to_json().expect("json");
    assert!(!json.contains("\"findings\""));
    assert!(!json.contains("\"approved\""));
}
