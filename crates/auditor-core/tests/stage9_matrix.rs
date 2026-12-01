//! Matriz de referência da Etapa 9.7: doze projetos pequenos e isolados.
//!
//! Os testes apenas observam a saída do núcleo — nenhuma regra é reimplementada
//! aqui. Eles verificam determinismo, imutabilidade da árvore, evidência das
//! classificações, reconhecimento dos casos positivos e preservação de
//! ambiguidades. Nenhum arquivo de projeto é executado.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use auditor_core::audit::{DiscoveryReport, discover_project};
use auditor_core::discovery::components::{ComponentConfidence, ComponentOrigin, ComponentRole};
use auditor_core::discovery::integrations::{IntegrationKind, IntegrationState};

/// Nomes das doze fixtures obrigatórias, na ordem do plano da Etapa 9.
const MATRIX: &[&str] = &[
    "discovery_matrix_01_react_vite_single",
    "discovery_matrix_02_react_express_split",
    "discovery_matrix_03_react_fastify_monorepo",
    "discovery_matrix_04_react_python_split",
    "discovery_matrix_05_nextjs_fullstack",
    "discovery_matrix_06_multiple_manifests_no_workspaces",
    "discovery_matrix_07_conventional_dirs",
    "discovery_matrix_08_misleading_names",
    "discovery_matrix_09_custom_names",
    "discovery_matrix_10_declared_only",
    "discovery_matrix_11_external_url",
    "discovery_matrix_12_dynamic_http",
];

/// Grupo de controle: nomes convencionais enganosos, nomes personalizados e
/// dependências apenas declaradas não podem gerar confiança alta.
const CONTROLS: &[&str] = &[
    "discovery_matrix_08_misleading_names",
    "discovery_matrix_09_custom_names",
    "discovery_matrix_10_declared_only",
];

/// Caminho absoluto de uma fixture, relativo ao crate do núcleo.
fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/projects")
        .join(name)
}

/// Executa a descoberta de uma fixture; falha de leitura é erro de teste.
fn report(name: &str) -> DiscoveryReport {
    discover_project(&fixture(name)).unwrap_or_else(|error| panic!("{name}: {error}"))
}

/// Componente com nome exato; ausência é erro explícito.
fn component<'a>(
    report: &'a DiscoveryReport,
    name: &str,
) -> &'a auditor_core::discovery::components::ComponentObservation {
    report
        .candidates
        .component_topology
        .components
        .iter()
        .find(|item| item.name == name)
        .unwrap_or_else(|| panic!("componente {name} deve existir"))
}

/// Conteúdo completo de uma árvore, usado para provar que a descoberta é somente leitura.
fn snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn visit(base: &Path, directory: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        let mut entries = fs::read_dir(directory)
            .unwrap_or_else(|error| panic!("diretório legível esperado: {error}"))
            .filter_map(Result::ok)
            .collect::<Vec<_>>();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let path = entry.path();
            let relative = path
                .strip_prefix(base)
                .expect("entrada dentro da raiz")
                .to_string_lossy()
                .replace('\\', "/");
            let kind = entry.file_type().expect("tipo de entrada disponível");
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                visit(base, &path, out);
            } else if kind.is_file() {
                out.insert(relative, fs::read(&path).expect("arquivo legível"));
            }
        }
    }

    let mut out = BTreeMap::new();
    visit(root, root, &mut out);
    out
}

#[test]
fn matrix_is_deterministic_sorted_ordered_and_read_only() {
    for name in MATRIX {
        let root = fixture(name);
        let before = snapshot(&root);
        let first = discover_project(&root).unwrap_or_else(|error| panic!("{name}: {error}"));
        let second = discover_project(&root).unwrap_or_else(|error| panic!("{name}: {error}"));

        assert_eq!(first.inventory, second.inventory, "{name}: inventário");
        assert_eq!(first.analysis, second.analysis, "{name}: análise");
        assert_eq!(first.candidates, second.candidates, "{name}: candidatos");
        assert_eq!(
            before,
            snapshot(&root),
            "{name}: a descoberta alterou a árvore"
        );

        let topology = &first.candidates.component_topology;
        let ids: Vec<&str> = topology
            .components
            .iter()
            .map(|item| item.id.as_str())
            .collect();
        let unique: std::collections::BTreeSet<&str> = ids.iter().copied().collect();
        assert_eq!(ids.len(), unique.len(), "{name}: componentes duplicados");
        let manifests: Vec<&str> = topology
            .declared_packages
            .iter()
            .map(|item| item.manifest_path.as_str())
            .collect();
        assert!(
            manifests.windows(2).all(|pair| pair[0] <= pair[1]),
            "{name}: pacotes declarados não ordenados"
        );
        let integrations: Vec<(&str, &str, &str, Option<usize>, &str)> = first
            .candidates
            .integrations
            .iter()
            .map(|item| {
                (
                    item.component.as_str(),
                    item.kind.as_str(),
                    item.source.as_str(),
                    item.line,
                    item.target.as_str(),
                )
            })
            .collect();
        assert!(
            integrations.windows(2).all(|pair| pair[0] <= pair[1]),
            "{name}: integrações não ordenadas"
        );
        let limitations = &first.candidates.limitations;
        assert!(
            limitations.windows(2).all(|pair| pair[0] <= pair[1]),
            "{name}: limitações não ordenadas"
        );
    }
}

#[test]
fn node_shapes_recognize_frontend_backend_and_nested_packages() {
    let single = report(MATRIX[0]);
    assert_eq!(single.candidates.component_topology.components.len(), 1);
    let web = component(&single, "matrix-loja-web");
    assert_eq!(web.origin, ComponentOrigin::DeclaredPackage);
    assert_eq!(web.roles, vec![ComponentRole::Frontend]);
    assert_eq!(web.role_confidence, ComponentConfidence::Alta);
    assert!(
        single.candidates.integrations.is_empty(),
        "pacote único sem backend não deve ganhar backend fictício"
    );

    let split = report(MATRIX[1]);
    assert_eq!(split.candidates.component_topology.components.len(), 2);
    assert_eq!(
        component(&split, "matrix-split-web").roles,
        vec![ComponentRole::Frontend]
    );
    assert_eq!(
        component(&split, "matrix-split-api").roles,
        vec![ComponentRole::Backend]
    );
    assert!(
        split.candidates.integrations.iter().any(|item| {
            item.kind == IntegrationKind::HttpCall && item.state == IntegrationState::Matched
        }),
        "frontend e backend com rota literal devem ser associados"
    );

    let monorepo = report(MATRIX[2]);
    assert_eq!(monorepo.candidates.component_topology.components.len(), 3);
    assert_eq!(
        component(&monorepo, "@matrix/mono-web").roles,
        vec![ComponentRole::Frontend]
    );
    assert_eq!(
        component(&monorepo, "@matrix/mono-api").roles,
        vec![ComponentRole::Backend]
    );
    assert!(
        monorepo.candidates.integrations.iter().any(|item| {
            item.kind == IntegrationKind::HttpCall && item.state == IntegrationState::Matched
        }),
        "monorepo npm deve associar chamada e rota literais"
    );

    let collection = report(MATRIX[5]);
    assert_eq!(collection.candidates.component_topology.components.len(), 3);
    assert_eq!(
        component(&collection, "matrix-collection").roles,
        vec![ComponentRole::Unknown]
    );
    assert_eq!(
        component(&collection, "@matrix/collection-web").roles,
        vec![ComponentRole::Frontend]
    );
    assert_eq!(
        component(&collection, "@matrix/collection-api").roles,
        vec![ComponentRole::Backend]
    );
}

#[test]
fn mixed_languages_fullstack_and_declared_only_keep_their_limits() {
    let mixed = report(MATRIX[3]);
    assert_eq!(mixed.candidates.component_topology.components.len(), 2);
    let api = component(&mixed, "matrix-lang-api");
    assert_eq!(api.roles, vec![ComponentRole::Unknown]);
    assert_eq!(api.role_confidence, ComponentConfidence::Undetermined);
    assert!(
        mixed
            .candidates
            .limitations
            .iter()
            .any(|line| line.contains("equivalência determinística")),
        "limitação de cobertura entre linguagens deve ser explícita"
    );
    assert_eq!(
        component(&mixed, "matrix-lang-web").roles,
        vec![ComponentRole::Frontend]
    );

    let next = report(MATRIX[4]);
    assert_eq!(next.candidates.component_topology.components.len(), 1);
    let full = component(&next, "matrix-next-app");
    assert!(full.roles.contains(&ComponentRole::FullStack));
    assert_eq!(full.role_confidence, ComponentConfidence::Alta);
    assert!(
        !full.roles.contains(&ComponentRole::Backend),
        "Next.js não deve virar backend separado sem estrutura que sustente a divisão"
    );
    assert!(next.candidates.integrations.is_empty());

    let declared = report(MATRIX[9]);
    let root = component(&declared, "matrix-declared");
    assert!(root.roles.contains(&ComponentRole::Frontend));
    assert!(root.roles.contains(&ComponentRole::Backend));
    assert!(
        root.role_confidence == ComponentConfidence::Media,
        "dependências sem uso confirmado não sustentam confiança alta"
    );
    assert!(
        root.role_evidence
            .iter()
            .all(|item| item.detail.contains("não confirmado")),
        "cada papel declarado deve explicar a ausência de confirmação"
    );
}

#[test]
fn responsibilities_remain_weak_suggestions() {
    let conventional = report(MATRIX[6]);
    let root = component(&conventional, "matrix-conventional");
    let paths: Vec<&str> = root
        .directory_responsibilities
        .iter()
        .map(|item| item.path.as_str())
        .collect();
    assert_eq!(
        paths,
        vec!["src/core", "src/domain", "src/models", "src/types"]
    );
    let types = root
        .directory_responsibilities
        .iter()
        .find(|item| item.path == "src/types")
        .expect("src/types deve ser observado");
    assert!(types.candidates.contains(&"tipos".to_owned()));
    assert_eq!(types.confidence, ComponentConfidence::Baixa);
    assert!(
        conventional
            .candidates
            .limitations
            .iter()
            .any(|line| line.contains("src/types") && line.contains("conflitantes")),
        "sinais conflitantes devem permanecer ambíguos"
    );

    let misleading = report(MATRIX[7]);
    let root = component(&misleading, "matrix-misleading");
    assert!(
        root.directory_responsibilities
            .iter()
            .all(|item| item.confidence < ComponentConfidence::Alta),
        "nomes convencionais usados fora do sentido típico não são confirmação"
    );
    assert_eq!(root.role_confidence, ComponentConfidence::Undetermined);

    let custom = report(MATRIX[8]);
    let root = component(&custom, "matrix-custom");
    assert!(root.directory_responsibilities.is_empty());
    assert_eq!(root.roles, vec![ComponentRole::Unknown]);
    assert_eq!(custom.candidates.component_topology.components.len(), 1);
}

#[test]
fn external_and_dynamic_http_are_never_forced_to_a_match() {
    let external = report(MATRIX[10]);
    let calls: Vec<_> = external
        .candidates
        .integrations
        .iter()
        .filter(|item| item.kind == IntegrationKind::HttpCall)
        .collect();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].state, IntegrationState::External);
    assert_eq!(calls[0].target, "https://api.exemplo.com/itens");
    assert!(
        !external
            .candidates
            .integrations
            .iter()
            .any(|item| item.kind == IntegrationKind::HttpRoute),
        "URL externa não cria backend local"
    );

    let dynamic = report(MATRIX[11]);
    assert!(
        !dynamic
            .candidates
            .integrations
            .iter()
            .any(|item| item.state == IntegrationState::Matched),
        "construção dinâmica não pode virar correspondência confirmada"
    );
    assert!(
        dynamic.candidates.integrations.iter().any(|item| {
            item.kind == IntegrationKind::HttpCall && item.state == IntegrationState::NeedsReview
        }),
        "URL com interpolação deve pedir revisão"
    );
    assert!(
        dynamic
            .candidates
            .limitations
            .iter()
            .any(|line| line.contains("rota HTTP dinâmica")),
        "rotas dinâmicas devem ser registradas como não associadas"
    );
}

#[test]
fn high_confidence_always_has_traceable_evidence() {
    for name in MATRIX {
        let current = report(name);
        for entry in &current.candidates.component_topology.components {
            assert!(
                !entry.evidence.is_empty(),
                "{name}/{}: componente sem evidência",
                entry.id
            );
            if entry.role_confidence == ComponentConfidence::Alta {
                assert_eq!(entry.origin, ComponentOrigin::DeclaredPackage, "{name}");
                assert!(
                    !entry.role_evidence.is_empty(),
                    "{name}/{}: confiança alta sem evidência de papel",
                    entry.id
                );
                assert!(
                    !entry.role_confidence_detail.is_empty(),
                    "{name}/{}: confiança alta sem motivo",
                    entry.id
                );
                assert!(
                    entry
                        .role_evidence
                        .iter()
                        .all(|item| !item.evidence.is_empty() && !item.detail.is_empty()),
                    "{name}/{}: papel sem evidência rastreável",
                    entry.id
                );
            }
            for item in &entry.directory_responsibilities {
                assert!(
                    item.confidence < ComponentConfidence::Alta,
                    "{name}/{}: responsabilidade por diretório não pode ser alta",
                    item.path
                );
                assert!(
                    !item.evidence.is_empty() && !item.confidence_detail.is_empty(),
                    "{name}/{}: responsabilidade sem evidência",
                    item.path
                );
            }
        }
        for item in &current.candidates.integrations {
            assert!(
                !item.evidence.is_empty() && !item.detail.is_empty(),
                "{name}: integração sem evidência"
            );
        }
    }

    for name in CONTROLS {
        let current = report(name);
        assert!(
            current
                .candidates
                .component_topology
                .components
                .iter()
                .all(|item| item.role_confidence < ComponentConfidence::Alta),
            "{name}: grupo de controle não pode ter confiança alta"
        );
    }
}
