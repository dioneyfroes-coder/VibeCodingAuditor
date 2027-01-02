//! Projeção pura e determinística das estruturas de análise/descoberta para `SnapshotContent`.
//!
//! Nenhuma função deste módulo lê disco, Git, relógio ou IA. Toda lista que entra
//! em `SnapshotContent` sai ordenada e sem duplicatas, e nenhum texto prosaico de
//! limitação local entra em `content` (limitações originais são devolvidas à parte
//! para serem sanitizadas em `StructuralSnapshot.limitations`, fora do hash).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use crate::analysis::{Analysis, DependencyKind};
use crate::discovery::architecture_patterns::{
    ArchitecturePatternObservation, ArchitecturePatternState,
};
use crate::discovery::candidates::{
    DiscoveryCandidates, EvidenceCategory, ObservedResolution, analyzer_for,
};
use crate::discovery::components::{
    ComponentConfidence, ComponentOrigin, ComponentRole, component_for_path,
};
use crate::discovery::ecosystems::{
    EcosystemSignal, EcosystemSignalKind, RoleEvidence, SignalOrigin,
};
use crate::discovery::integrations::{IntegrationKind, IntegrationObservation, IntegrationState};
use crate::discovery::manifests::{
    DependencyDestination, DependencyScope, ManifestEcosystem, ManifestObservation, ManifestStatus,
};
use crate::discovery::responsibilities::DirectoryResponsibility;
use crate::discovery::{Inventory, SkipReason};
use crate::resolution::ExternalPackageState;
use crate::rules::{build_adjacency, find_cyclic_components};

use super::sanitize::{PathKind, normalize_path_for, sanitize_text, strip_url_query};
use super::{
    DYNAMIC_EXPRESSION_PLACEHOLDER, DYNAMIC_URL_PLACEHOLDER, SnapshotAmbiguity,
    SnapshotCandidateCategory, SnapshotCandidateModule, SnapshotCargoWorkspace, SnapshotComponent,
    SnapshotComponentOrigin, SnapshotComponentRelation, SnapshotConfidence, SnapshotContent,
    SnapshotContractStatus, SnapshotCoverage, SnapshotCycles, SnapshotDeclaredPackage,
    SnapshotDependencyDestination, SnapshotDependencyResolution, SnapshotDependencyScope,
    SnapshotDirectoryResponsibility, SnapshotEcosystemSignal, SnapshotError,
    SnapshotExtensionCount, SnapshotExternalPackage, SnapshotExternalPackageState,
    SnapshotFileDependency, SnapshotIntegration, SnapshotIntegrationKind, SnapshotIntegrationState,
    SnapshotLanguage, SnapshotLocalPackage, SnapshotManifest, SnapshotManifestDependency,
    SnapshotManifestEcosystem, SnapshotManifestStatus, SnapshotMode, SnapshotModuleDependency,
    SnapshotModuleDependencyKind, SnapshotPattern, SnapshotPatternEvidence, SnapshotPatternState,
    SnapshotRole, SnapshotRoleEvidence, SnapshotSignalKind, SnapshotSignalOrigin,
    SnapshotSkipCount, SnapshotSkipReason, candidate_epistemic_status, component_epistemic_status,
    integration_epistemic_status, invalid_field, pattern_epistemic_status,
    responsibility_epistemic_status, role_epistemic_status,
};

pub(super) fn build_content(
    inventory: &Inventory,
    analysis: &Analysis,
    candidates: Option<&DiscoveryCandidates>,
    mode: SnapshotMode,
    contract: SnapshotContractStatus,
) -> Result<(SnapshotContent, Vec<String>), SnapshotError> {
    let root = inventory.root.as_path();
    let mut raw_limitations: Vec<String> = analysis.limitations.clone();
    raw_limitations.push(
        "documentação, trechos literais de código, tamanhos de arquivo e números de linha são omitidos do snapshot por privacidade e estabilidade"
            .to_owned(),
    );

    let components = match candidates {
        Some(candidates) => build_components(candidates, root, &mut raw_limitations)?,
        None => Vec::new(),
    };

    let component_relations = match candidates {
        Some(candidates) => build_component_relations(candidates),
        None => Vec::new(),
    };

    let file_dependencies = match candidates {
        Some(candidates) => build_file_dependencies_from_candidates(candidates, root)?,
        None => {
            raw_limitations.push(
                "DiscoveryCandidates ausente: file_dependencies usa fallback das arestas observadas com resolution = unclassified e não afirma resolução interna/externa"
                    .to_owned(),
            );
            build_file_dependencies_fallback(analysis, root)?
        }
    };

    let declared_modules: Vec<String> = sorted_unique(
        analysis
            .modules
            .iter()
            .map(|module| sanitize_text(module, Some(root)))
            .filter(|module| !module.is_empty())
            .collect(),
    );

    let mut module_dependencies = Vec::new();
    for edge in analysis
        .edges
        .iter()
        .filter(|edge| edge.kind != DependencyKind::Observed)
    {
        let kind = match edge.kind {
            DependencyKind::Allowed => SnapshotModuleDependencyKind::Allowed,
            DependencyKind::Forbidden => SnapshotModuleDependencyKind::Forbidden,
            DependencyKind::Unresolved => SnapshotModuleDependencyKind::Unresolved,
            DependencyKind::Observed => continue,
        };
        module_dependencies.push(SnapshotModuleDependency {
            from: nonempty_text(&edge.from, root, "content.module_dependencies[].from")?,
            to: nonempty_text(&edge.to, root, "content.module_dependencies[].to")?,
            kind,
            path: normalize_path_for(
                &edge.path,
                PathKind::File,
                "content.module_dependencies[].path",
            )?,
        });
    }
    sort_dedup(&mut module_dependencies);

    let mut external_packages = Vec::new();
    for package in &analysis.external_packages {
        external_packages.push(SnapshotExternalPackage {
            specifier: nonempty_text(
                &package.specifier,
                root,
                "content.external_packages[].specifier",
            )?,
            base_name: nonempty_text(
                &package.base_name,
                root,
                "content.external_packages[].base_name",
            )?,
            state: map_external_package_state(package.state),
            path: normalize_path_for(
                &package.path,
                PathKind::File,
                "content.external_packages[].path",
            )?,
        });
    }
    sort_dedup(&mut external_packages);

    let cycles = build_cycles(analysis, &file_dependencies, &component_relations);

    let mut integrations = Vec::new();
    if let Some(candidates) = candidates {
        raw_limitations.extend(candidates.limitations.iter().cloned());
        raw_limitations.extend(candidates.component_topology.limitations.iter().cloned());
        for observation in &candidates.integrations {
            integrations.push(build_integration(observation, root)?);
        }
    }
    sort_dedup(&mut integrations);

    let patterns = match candidates {
        Some(candidates) => build_patterns(candidates, root, &mut raw_limitations)?,
        None => Vec::new(),
    };

    let candidate_modules = match candidates {
        Some(candidates) => build_candidate_modules(candidates, root)?,
        None => Vec::new(),
    };

    let mut ambiguities = Vec::new();
    if let Some(candidates) = candidates {
        for ambiguity in &candidates.ambiguities {
            let options: Vec<String> = sorted_unique(
                ambiguity
                    .options
                    .iter()
                    .map(|option| sanitize_text(option, Some(root)))
                    .filter(|option| !option.is_empty())
                    .collect(),
            );
            ambiguities.push(SnapshotAmbiguity {
                subject: nonempty_text(&ambiguity.subject, root, "content.ambiguities[].subject")?,
                options,
            });
        }
    }
    sort_dedup(&mut ambiguities);

    let manifests = match candidates {
        Some(candidates) => build_manifests(&candidates.manifests, root, &mut raw_limitations)?,
        None => Vec::new(),
    };

    let cargo_workspace = build_cargo_workspace(analysis, root)?;

    let coverage = build_coverage(inventory, analysis, candidates.is_some())?;

    let content = SnapshotContent {
        mode,
        contract,
        components,
        component_relations,
        file_dependencies,
        declared_modules,
        module_dependencies,
        external_packages,
        cycles,
        integrations,
        patterns,
        candidate_modules,
        ambiguities,
        manifests,
        cargo_workspace,
        coverage,
    };

    Ok((content, raw_limitations))
}

fn build_components(
    candidates: &DiscoveryCandidates,
    root: &Path,
    raw_limitations: &mut Vec<String>,
) -> Result<Vec<SnapshotComponent>, SnapshotError> {
    let mut components = Vec::new();
    for component in &candidates.component_topology.components {
        raw_limitations.extend(component.limitations.iter().cloned());
        let origin = map_component_origin(component.origin);
        let mut paths: Vec<String> = component
            .paths
            .iter()
            .map(|path| normalize_path_for(path, PathKind::Directory, "content.components[].paths"))
            .collect::<Result<Vec<_>, _>>()?;
        sort_dedup(&mut paths);
        if paths.is_empty() {
            return Err(invalid_field(
                "content.components[].paths",
                "componente sem diretório associado",
            ));
        }

        let mut language_counts: BTreeMap<String, usize> = BTreeMap::new();
        for language in &component.languages {
            let extension = language.extension.to_ascii_lowercase();
            if !valid_extension_key(&extension) || language.files == 0 {
                continue;
            }
            *language_counts.entry(extension).or_default() += language.files;
        }
        let languages = language_counts
            .into_iter()
            .map(|(extension, files)| SnapshotLanguage {
                analyzer: analyzer_for(&extension).map(str::to_owned),
                extension,
                files,
            })
            .collect();

        let mut signal_map: BTreeMap<(String, SnapshotSignalKind), BTreeSet<SnapshotSignalOrigin>> =
            BTreeMap::new();
        for signal in &component.ecosystem_signals {
            raw_limitations.extend(signal.limitations.iter().cloned());
            collect_signal(signal, root, &mut signal_map)?;
        }
        let ecosystem_signals: Vec<SnapshotEcosystemSignal> = signal_map
            .into_iter()
            .map(|((name, kind), origins)| SnapshotEcosystemSignal {
                name,
                kind,
                origins: origins.into_iter().collect(),
            })
            .collect();

        let mut packages: Vec<SnapshotDeclaredPackage> = Vec::new();
        for package in &component.packages {
            let manifest_path = normalize_path_for(
                &package.manifest_path,
                PathKind::File,
                "content.components[].packages.manifest_path",
            )?;
            let name = sanitize_text(&package.name, Some(root));
            packages.push(SnapshotDeclaredPackage {
                name: if name.is_empty() {
                    manifest_path.clone()
                } else {
                    name
                },
                ecosystem: nonempty_text(
                    &package.ecosystem,
                    root,
                    "content.components[].packages.ecosystem",
                )?,
                manifest_path,
                source_path: normalize_path_for(
                    &package.source_path,
                    PathKind::Directory,
                    "content.components[].packages.source_path",
                )?,
            });
        }
        sort_dedup(&mut packages);

        let mut roles: Vec<SnapshotRole> = component.roles.iter().copied().map(map_role).collect();
        sort_dedup(&mut roles);
        if roles.is_empty() {
            roles.push(SnapshotRole::Unknown);
        }

        let mut role_evidence: Vec<SnapshotRoleEvidence> = component
            .role_evidence
            .iter()
            .map(build_role_evidence)
            .collect();
        sort_dedup(&mut role_evidence);

        let mut responsibility_map: BTreeMap<String, SnapshotDirectoryResponsibility> =
            BTreeMap::new();
        for responsibility in &component.directory_responsibilities {
            raw_limitations.extend(responsibility.limitations.iter().cloned());
            let entry = build_responsibility(responsibility, root)?;
            responsibility_map
                .entry(entry.path.clone())
                .and_modify(|existing| {
                    let mut merged = existing.candidates.clone();
                    merged.extend(entry.candidates.iter().cloned());
                    existing.candidates = sorted_unique(merged);
                    existing.confidence = existing.confidence.max(entry.confidence);
                    existing.epistemic_status =
                        responsibility_epistemic_status(existing.confidence, &existing.candidates);
                })
                .or_insert(entry);
        }
        let directory_responsibilities: Vec<SnapshotDirectoryResponsibility> =
            responsibility_map.into_values().collect();

        let ecosystems: Vec<String> = sorted_unique(
            component
                .ecosystems
                .iter()
                .map(|item| sanitize_text(item, Some(root)))
                .filter(|item| !item.is_empty())
                .collect(),
        );
        let id = nonempty_text(&component.id, root, "content.components[].id")?;
        let name = sanitize_text(&component.name, Some(root));
        let epistemic_status = component_epistemic_status(origin);

        components.push(SnapshotComponent {
            id,
            name: if name.is_empty() {
                "componente".to_owned()
            } else {
                name
            },
            origin,
            paths,
            parent: component
                .parent
                .as_deref()
                .map(|value| sanitize_text(value, Some(root)))
                .filter(|value| !value.is_empty()),
            files: component.files,
            languages,
            ecosystems,
            ecosystem_signals,
            packages,
            roles,
            role_confidence: map_confidence(component.role_confidence),
            role_evidence,
            directory_responsibilities,
            epistemic_status,
        });
    }

    components.sort_by(|left, right| left.id.cmp(&right.id).then_with(|| left.cmp(right)));
    components.dedup_by(|left, right| left.id == right.id);
    Ok(components)
}

fn collect_signal(
    signal: &EcosystemSignal,
    root: &Path,
    out: &mut BTreeMap<(String, SnapshotSignalKind), BTreeSet<SnapshotSignalOrigin>>,
) -> Result<(), SnapshotError> {
    let name = nonempty_text(
        &signal.name,
        root,
        "content.components[].ecosystem_signals.name",
    )?;
    let kind = map_signal_kind(signal.kind);
    let origins = out.entry((name, kind)).or_default();
    for origin in &signal.origins {
        origins.insert(map_signal_origin(*origin));
    }
    Ok(())
}

fn build_role_evidence(evidence: &RoleEvidence) -> SnapshotRoleEvidence {
    let role = map_role(evidence.role);
    let confidence = map_confidence(evidence.confidence);
    SnapshotRoleEvidence {
        role,
        confidence,
        epistemic_status: role_epistemic_status(role, confidence),
    }
}

fn build_responsibility(
    responsibility: &DirectoryResponsibility,
    root: &Path,
) -> Result<SnapshotDirectoryResponsibility, SnapshotError> {
    let path = normalize_path_for(
        &responsibility.path,
        PathKind::Directory,
        "content.components[].directory_responsibilities.path",
    )?;
    let candidates: Vec<String> = sorted_unique(
        responsibility
            .candidates
            .iter()
            .map(|item| sanitize_text(item, Some(root)))
            .filter(|item| !item.is_empty())
            .collect(),
    );
    let confidence = map_confidence(responsibility.confidence);
    let epistemic_status = responsibility_epistemic_status(confidence, &candidates);
    Ok(SnapshotDirectoryResponsibility {
        path,
        candidates,
        confidence,
        epistemic_status,
    })
}

fn build_component_relations(candidates: &DiscoveryCandidates) -> Vec<SnapshotComponentRelation> {
    let mut pairs: BTreeSet<(String, String)> = BTreeSet::new();
    for dependency in &candidates.observed_dependencies {
        if dependency.resolution != ObservedResolution::Resolved {
            continue;
        }
        let Some(resolved_path) = dependency.resolved_path.as_deref() else {
            continue;
        };
        let source = component_for_path(&candidates.component_topology, &dependency.source);
        let target = component_for_path(&candidates.component_topology, resolved_path);
        if let (Some(source), Some(target)) = (source, target)
            && source.id != target.id
        {
            pairs.insert((source.id.clone(), target.id.clone()));
        }
    }

    let mut relations: Vec<SnapshotComponentRelation> = pairs
        .into_iter()
        .map(|(source, target)| SnapshotComponentRelation {
            id: format!("{source}->{target}"),
            source,
            target,
        })
        .collect();
    relations.sort_by(|left, right| {
        left.id
            .cmp(&right.id)
            .then_with(|| left.source.cmp(&right.source))
            .then_with(|| left.target.cmp(&right.target))
    });
    relations.dedup_by(|left, right| left.id == right.id);
    relations
}

fn build_file_dependencies_from_candidates(
    candidates: &DiscoveryCandidates,
    root: &Path,
) -> Result<Vec<SnapshotFileDependency>, SnapshotError> {
    let mut dependencies = Vec::new();
    for dependency in &candidates.observed_dependencies {
        let resolution = map_observed_resolution(dependency.resolution);
        let resolved_path = if resolution == SnapshotDependencyResolution::Resolved {
            dependency
                .resolved_path
                .as_deref()
                .map(|path| {
                    normalize_path_for(
                        path,
                        PathKind::File,
                        "content.file_dependencies[].resolved_path",
                    )
                })
                .transpose()?
        } else {
            None
        };
        dependencies.push(SnapshotFileDependency {
            source: normalize_path_for(
                &dependency.source,
                PathKind::File,
                "content.file_dependencies[].source",
            )?,
            target: nonempty_text(
                &dependency.target,
                root,
                "content.file_dependencies[].target",
            )?,
            resolution,
            resolved_path,
        });
    }
    sort_dedup(&mut dependencies);
    Ok(dependencies)
}

fn build_file_dependencies_fallback(
    analysis: &Analysis,
    root: &Path,
) -> Result<Vec<SnapshotFileDependency>, SnapshotError> {
    let mut dependencies = Vec::new();
    for edge in analysis
        .edges
        .iter()
        .filter(|edge| edge.kind == DependencyKind::Observed)
    {
        dependencies.push(SnapshotFileDependency {
            source: normalize_path_for(
                &edge.path,
                PathKind::File,
                "content.file_dependencies[].source",
            )?,
            target: nonempty_text(&edge.to, root, "content.file_dependencies[].target")?,
            resolution: SnapshotDependencyResolution::Unclassified,
            resolved_path: None,
        });
    }
    sort_dedup(&mut dependencies);
    Ok(dependencies)
}

fn build_cycles(
    analysis: &Analysis,
    file_dependencies: &[SnapshotFileDependency],
    component_relations: &[SnapshotComponentRelation],
) -> SnapshotCycles {
    let mut file_adjacency: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for dependency in file_dependencies {
        if dependency.resolution == SnapshotDependencyResolution::Resolved
            && let Some(resolved) = &dependency.resolved_path
        {
            file_adjacency
                .entry(dependency.source.clone())
                .or_default()
                .insert(resolved.clone());
        }
    }

    let mut component_adjacency: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for relation in component_relations {
        component_adjacency
            .entry(relation.source.clone())
            .or_default()
            .insert(relation.target.clone());
    }

    let module_adjacency = build_adjacency(analysis);

    SnapshotCycles {
        file_cycles: normalize_cycles(find_cyclic_components(&file_adjacency)),
        component_cycles: normalize_cycles(find_cyclic_components(&component_adjacency)),
        module_cycles: normalize_cycles(find_cyclic_components(&module_adjacency)),
    }
}

fn normalize_cycles(mut cycles: Vec<Vec<String>>) -> Vec<Vec<String>> {
    for cycle in &mut cycles {
        sort_dedup(cycle);
    }
    cycles.retain(|cycle| !cycle.is_empty());
    sort_dedup(&mut cycles);
    cycles
}

fn build_integration(
    observation: &IntegrationObservation,
    root: &Path,
) -> Result<SnapshotIntegration, SnapshotError> {
    let kind = map_integration_kind(observation.kind);
    let state = map_integration_state(observation.state);
    let field = "content.integrations[].target";
    let target = match (kind, state) {
        (SnapshotIntegrationKind::TauriInvoke, SnapshotIntegrationState::NeedsReview) => {
            if observation.target == "argumento de tipo ambíguo" {
                "argumento de tipo ambíguo".to_owned()
            } else {
                DYNAMIC_EXPRESSION_PLACEHOLDER.to_owned()
            }
        }
        (SnapshotIntegrationKind::HttpCall, SnapshotIntegrationState::NeedsReview) => {
            DYNAMIC_URL_PLACEHOLDER.to_owned()
        }
        (SnapshotIntegrationKind::HttpRoute | SnapshotIntegrationKind::HttpCall, _) => {
            let stripped = strip_url_query(&observation.target);
            nonempty_text(&stripped, root, field)?
        }
        _ => nonempty_text(&observation.target, root, field)?,
    };

    Ok(SnapshotIntegration {
        component: nonempty_text(
            &observation.component,
            root,
            "content.integrations[].component",
        )?,
        kind,
        source: normalize_path_for(
            &observation.source,
            PathKind::File,
            "content.integrations[].source",
        )?,
        target,
        state,
        epistemic_status: integration_epistemic_status(state),
    })
}

fn build_patterns(
    candidates: &DiscoveryCandidates,
    root: &Path,
    raw_limitations: &mut Vec<String>,
) -> Result<Vec<SnapshotPattern>, SnapshotError> {
    let mut patterns: Vec<SnapshotPattern> = Vec::new();
    for pattern in &candidates.architecture_patterns {
        raw_limitations.extend(pattern.limitations.iter().cloned());
        patterns.push(build_pattern(pattern, root)?);
    }
    patterns.sort_by(|left, right| left.id.cmp(&right.id).then_with(|| left.cmp(right)));
    patterns.dedup_by(|left, right| left.id == right.id);
    Ok(patterns)
}

fn build_pattern(
    pattern: &ArchitecturePatternObservation,
    root: &Path,
) -> Result<SnapshotPattern, SnapshotError> {
    let state = match pattern.state {
        ArchitecturePatternState::Observed => SnapshotPatternState::Observed,
        ArchitecturePatternState::Possible => SnapshotPatternState::Possible,
        ArchitecturePatternState::NotEnoughEvidence => SnapshotPatternState::NotEnoughEvidence,
    };
    let mut evidence = Vec::new();
    for item in &pattern.evidence {
        evidence.push(SnapshotPatternEvidence {
            path: normalize_path_for(
                &item.path,
                PathKind::Directory,
                "content.patterns[].evidence[].path",
            )?,
            detail: nonempty_text(&item.detail, root, "content.patterns[].evidence[].detail")?,
        });
    }
    sort_dedup(&mut evidence);
    // Após remover `line`, dois registros que diferiam só na linha colapsam em
    // (path, detail); ordenar por (path, detail) mantém o hash imune a linhas.
    evidence.sort_by(|left, right| {
        left.path
            .cmp(&right.path)
            .then_with(|| left.detail.cmp(&right.detail))
    });
    evidence.dedup_by(|left, right| left.path == right.path && left.detail == right.detail);

    let contradictions: Vec<String> = sorted_unique(
        pattern
            .contradictions
            .iter()
            .map(|item| sanitize_text(item, Some(root)))
            .filter(|item| !item.is_empty())
            .collect(),
    );

    Ok(SnapshotPattern {
        id: pattern.id.to_owned(),
        name: pattern.name.to_owned(),
        state,
        confidence: map_confidence(pattern.confidence),
        epistemic_status: pattern_epistemic_status(state),
        evidence,
        contradictions,
    })
}

fn build_candidate_modules(
    candidates: &DiscoveryCandidates,
    root: &Path,
) -> Result<Vec<SnapshotCandidateModule>, SnapshotError> {
    let mut modules = Vec::new();
    for module in &candidates.candidate_modules {
        let category = match module.category {
            EvidenceCategory::Direct => SnapshotCandidateCategory::Direct,
            EvidenceCategory::InferredPath => SnapshotCandidateCategory::InferredPath,
            EvidenceCategory::Ambiguous => SnapshotCandidateCategory::Ambiguous,
        };
        modules.push(SnapshotCandidateModule {
            name: nonempty_text(&module.name, root, "content.candidate_modules[].name")?,
            path: normalize_path_for(
                &module.path,
                PathKind::Pattern,
                "content.candidate_modules[].path",
            )?,
            category,
            epistemic_status: candidate_epistemic_status(category),
            needs_confirmation: true,
        });
    }
    sort_dedup(&mut modules);
    Ok(modules)
}

fn build_manifests(
    manifests: &[ManifestObservation],
    root: &Path,
    raw_limitations: &mut Vec<String>,
) -> Result<Vec<SnapshotManifest>, SnapshotError> {
    let mut result = Vec::new();
    for manifest in manifests {
        raw_limitations.extend(manifest.limitations.iter().cloned());
        let status = match manifest.status {
            ManifestStatus::Parsed => SnapshotManifestStatus::Parsed,
            ManifestStatus::Malformed => SnapshotManifestStatus::Malformed,
            ManifestStatus::Unsupported => SnapshotManifestStatus::Unsupported,
        };
        if status != SnapshotManifestStatus::Parsed {
            let label = match status {
                SnapshotManifestStatus::Malformed => "malformed",
                SnapshotManifestStatus::Unsupported => "unsupported",
                SnapshotManifestStatus::Parsed => "parsed",
            };
            raw_limitations.push(format!(
                "manifesto {} com leitura {label}: dependências e pacotes declarados podem estar incompletos",
                manifest.path
            ));
        }

        let mut local_packages = Vec::new();
        for package in &manifest.local_packages {
            local_packages.push(SnapshotLocalPackage {
                name: nonempty_text(
                    &package.name,
                    root,
                    "content.manifests[].local_packages.name",
                )?,
                version: package
                    .version
                    .as_deref()
                    .map(|value| sanitize_text(value, Some(root)))
                    .filter(|value| !value.is_empty()),
                manifest_path: normalize_path_for(
                    &package.manifest_path,
                    PathKind::File,
                    "content.manifests[].local_packages.manifest_path",
                )?,
                source_path: normalize_path_for(
                    &package.source_path,
                    PathKind::Pattern,
                    "content.manifests[].local_packages.source_path",
                )?,
            });
        }
        sort_dedup(&mut local_packages);

        let mut dependencies = Vec::new();
        for dependency in &manifest.dependencies {
            dependencies.push(SnapshotManifestDependency {
                source_manifest: normalize_path_for(
                    &dependency.source_manifest,
                    PathKind::File,
                    "content.manifests[].dependencies[].source_manifest",
                )?,
                name: nonempty_text(
                    &dependency.name,
                    root,
                    "content.manifests[].dependencies[].name",
                )?,
                version: sanitize_text(&dependency.version, Some(root)),
                scope: map_dependency_scope(dependency.scope),
                destination: match dependency.destination {
                    DependencyDestination::External => SnapshotDependencyDestination::External,
                    DependencyDestination::LocalWorkspace => {
                        SnapshotDependencyDestination::LocalWorkspace
                    }
                },
                group: dependency
                    .group
                    .as_deref()
                    .map(|value| sanitize_text(value, Some(root)))
                    .filter(|value| !value.is_empty()),
            });
        }
        sort_dedup(&mut dependencies);

        result.push(SnapshotManifest {
            ecosystem: match manifest.ecosystem {
                ManifestEcosystem::Npm => SnapshotManifestEcosystem::Npm,
                ManifestEcosystem::Python => SnapshotManifestEcosystem::Python,
                ManifestEcosystem::Go => SnapshotManifestEcosystem::Go,
            },
            path: normalize_path_for(&manifest.path, PathKind::File, "content.manifests[].path")?,
            status,
            local_packages,
            dependencies,
        });
    }

    result.sort_by(|left, right| left.path.cmp(&right.path).then_with(|| left.cmp(right)));
    result.dedup_by(|left, right| left.path == right.path);
    Ok(result)
}

fn build_cargo_workspace(
    analysis: &Analysis,
    root: &Path,
) -> Result<Option<SnapshotCargoWorkspace>, SnapshotError> {
    let Some(workspace) = &analysis.workspace else {
        return Ok(None);
    };
    let mut packages = Vec::new();
    for package in &workspace.packages {
        packages.push(super::SnapshotWorkspacePackage {
            name: nonempty_text(&package.name, root, "content.cargo_workspace.packages.name")?,
            manifest_path: normalize_path_for(
                &package.manifest_path,
                PathKind::File,
                "content.cargo_workspace.packages.manifest_path",
            )?,
        });
    }
    sort_dedup(&mut packages);
    let declared_dependencies: Vec<String> = sorted_unique(
        workspace
            .declared_dependencies
            .iter()
            .map(|item| sanitize_text(item, Some(root)))
            .filter(|item| !item.is_empty())
            .collect(),
    );
    Ok(Some(SnapshotCargoWorkspace {
        packages,
        declared_dependencies,
    }))
}

fn build_coverage(
    inventory: &Inventory,
    analysis: &Analysis,
    candidates_included: bool,
) -> Result<SnapshotCoverage, SnapshotError> {
    let mut unsupported: BTreeMap<String, usize> = BTreeMap::new();
    for entry in &analysis.coverage.unsupported_code_extensions {
        if entry.files > 0 {
            *unsupported
                .entry(entry.extension.to_ascii_lowercase())
                .or_default() += entry.files;
        }
    }
    let unsupported_code_extensions = unsupported
        .into_iter()
        .map(|(extension, files)| SnapshotExtensionCount { extension, files })
        .collect();

    let mut language_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut inventoried_files = Vec::new();
    for file in &inventory.files {
        inventoried_files.push(normalize_path_for(
            &file.path,
            PathKind::File,
            "content.coverage.inventoried_files[]",
        )?);
        if let Some(extension) = file.extension.as_deref() {
            let normalized = extension.to_ascii_lowercase();
            if valid_extension_key(&normalized) {
                *language_counts.entry(normalized).or_default() += 1;
            }
        }
    }
    sort_dedup(&mut inventoried_files);
    let languages = language_counts
        .into_iter()
        .map(|(extension, files)| SnapshotLanguage {
            analyzer: analyzer_for(&extension).map(str::to_owned),
            extension,
            files,
        })
        .collect();

    let mut excluded_paths = Vec::new();
    for skipped in &inventory.skipped {
        if matches!(
            skipped.reason,
            SkipReason::Excluded | SkipReason::NotIncluded
        ) {
            excluded_paths.push(normalize_path_for(
                &skipped.path,
                PathKind::Directory,
                "content.coverage.excluded_paths[]",
            )?);
        }
    }
    sort_dedup(&mut excluded_paths);

    let skips = SnapshotSkipReason::ALL
        .iter()
        .copied()
        .map(|reason| SnapshotSkipCount {
            reason,
            count: inventory
                .skipped
                .iter()
                .filter(|entry| map_skip_reason(entry.reason) == reason)
                .count(),
            reduces_coverage: reason.reduces_coverage(),
        })
        .collect();

    Ok(SnapshotCoverage {
        code_files_included: analysis.coverage.code_files_included,
        code_files_analyzed: analysis.coverage.code_files_analyzed,
        code_files_not_analyzed: analysis.coverage.code_files_not_analyzed,
        partial: analysis.coverage.code_files_not_analyzed > 0,
        unsupported_code_extensions,
        languages,
        skips,
        inventoried_files,
        excluded_paths,
        candidates_included,
    })
}

fn map_skip_reason(reason: SkipReason) -> SnapshotSkipReason {
    match reason {
        SkipReason::DefaultIgnored => SnapshotSkipReason::DefaultIgnored,
        SkipReason::Excluded => SnapshotSkipReason::Excluded,
        SkipReason::NotIncluded => SnapshotSkipReason::NotIncluded,
        SkipReason::Symlink => SnapshotSkipReason::Symlink,
        SkipReason::Inaccessible => SnapshotSkipReason::Inaccessible,
        SkipReason::Unsupported => SnapshotSkipReason::Unsupported,
    }
}

fn valid_extension_key(extension: &str) -> bool {
    !extension.is_empty() && !extension.contains(['/', '\\', '.']) && extension != "."
}

fn nonempty_text(value: &str, root: &Path, field: &str) -> Result<String, SnapshotError> {
    let clean = sanitize_text(value, Some(root));
    if clean.is_empty() {
        Err(invalid_field(field, "texto vazio após sanitização"))
    } else {
        Ok(clean)
    }
}

fn sort_dedup<T: Ord>(items: &mut Vec<T>) {
    items.sort();
    items.dedup();
}

fn sorted_unique<T: Ord>(items: Vec<T>) -> Vec<T> {
    let mut items = items;
    sort_dedup(&mut items);
    items
}

fn map_component_origin(origin: ComponentOrigin) -> SnapshotComponentOrigin {
    match origin {
        ComponentOrigin::DeclaredPackage => SnapshotComponentOrigin::DeclaredPackage,
        ComponentOrigin::InferredDirectory => SnapshotComponentOrigin::InferredDirectory,
    }
}

fn map_role(role: ComponentRole) -> SnapshotRole {
    match role {
        ComponentRole::Frontend => SnapshotRole::Frontend,
        ComponentRole::Backend => SnapshotRole::Backend,
        ComponentRole::Api => SnapshotRole::Api,
        ComponentRole::FullStack => SnapshotRole::FullStack,
        ComponentRole::Library => SnapshotRole::Library,
        ComponentRole::Cli => SnapshotRole::Cli,
        ComponentRole::DesktopApp => SnapshotRole::DesktopApp,
        ComponentRole::Worker => SnapshotRole::Worker,
        ComponentRole::Shared => SnapshotRole::Shared,
        ComponentRole::Unknown => SnapshotRole::Unknown,
    }
}

fn map_confidence(confidence: ComponentConfidence) -> SnapshotConfidence {
    match confidence {
        ComponentConfidence::Alta => SnapshotConfidence::High,
        ComponentConfidence::Media => SnapshotConfidence::Medium,
        ComponentConfidence::Baixa => SnapshotConfidence::Low,
        ComponentConfidence::Undetermined => SnapshotConfidence::Undetermined,
    }
}

fn map_signal_kind(kind: EcosystemSignalKind) -> SnapshotSignalKind {
    match kind {
        EcosystemSignalKind::Framework => SnapshotSignalKind::Framework,
        EcosystemSignalKind::Library => SnapshotSignalKind::Library,
        EcosystemSignalKind::BuildTool => SnapshotSignalKind::BuildTool,
        EcosystemSignalKind::Runtime => SnapshotSignalKind::Runtime,
        EcosystemSignalKind::Configuration => SnapshotSignalKind::Configuration,
        EcosystemSignalKind::PackageMetadata => SnapshotSignalKind::PackageMetadata,
    }
}

fn map_signal_origin(origin: SignalOrigin) -> SnapshotSignalOrigin {
    match origin {
        SignalOrigin::DeclaredDependency => SnapshotSignalOrigin::DeclaredDependency,
        SignalOrigin::Configuration => SnapshotSignalOrigin::Configuration,
        SignalOrigin::Source => SnapshotSignalOrigin::Source,
        SignalOrigin::PackageMetadata => SnapshotSignalOrigin::PackageMetadata,
    }
}

fn map_observed_resolution(resolution: ObservedResolution) -> SnapshotDependencyResolution {
    match resolution {
        ObservedResolution::Resolved => SnapshotDependencyResolution::Resolved,
        ObservedResolution::Unresolved => SnapshotDependencyResolution::Unresolved,
        ObservedResolution::External => SnapshotDependencyResolution::External,
        ObservedResolution::Ambiguous => SnapshotDependencyResolution::Ambiguous,
    }
}

fn map_external_package_state(state: ExternalPackageState) -> SnapshotExternalPackageState {
    match state {
        ExternalPackageState::Builtin => SnapshotExternalPackageState::Builtin,
        ExternalPackageState::Declared => SnapshotExternalPackageState::Declared,
        ExternalPackageState::Unconfirmed => SnapshotExternalPackageState::Unconfirmed,
        ExternalPackageState::WorkspaceLocal => SnapshotExternalPackageState::WorkspaceLocal,
    }
}

fn map_integration_kind(kind: IntegrationKind) -> SnapshotIntegrationKind {
    match kind {
        IntegrationKind::TauriInvoke => SnapshotIntegrationKind::TauriInvoke,
        IntegrationKind::TauriCommand => SnapshotIntegrationKind::TauriCommand,
        IntegrationKind::CliInvocation => SnapshotIntegrationKind::CliInvocation,
        IntegrationKind::HttpRoute => SnapshotIntegrationKind::HttpRoute,
        IntegrationKind::HttpCall => SnapshotIntegrationKind::HttpCall,
    }
}

fn map_integration_state(state: IntegrationState) -> SnapshotIntegrationState {
    match state {
        IntegrationState::Matched => SnapshotIntegrationState::Matched,
        IntegrationState::Probable => SnapshotIntegrationState::Probable,
        IntegrationState::External => SnapshotIntegrationState::External,
        IntegrationState::Unresolved => SnapshotIntegrationState::Unresolved,
        IntegrationState::Ambiguous => SnapshotIntegrationState::Ambiguous,
        IntegrationState::NeedsReview => SnapshotIntegrationState::NeedsReview,
    }
}

fn map_dependency_scope(scope: DependencyScope) -> SnapshotDependencyScope {
    match scope {
        DependencyScope::Runtime => SnapshotDependencyScope::Runtime,
        DependencyScope::Development => SnapshotDependencyScope::Development,
        DependencyScope::Peer => SnapshotDependencyScope::Peer,
        DependencyScope::Optional => SnapshotDependencyScope::Optional,
        DependencyScope::OptionalGroup => SnapshotDependencyScope::OptionalGroup,
        DependencyScope::Workspace => SnapshotDependencyScope::Workspace,
        DependencyScope::Require => SnapshotDependencyScope::Require,
        DependencyScope::Replace => SnapshotDependencyScope::Replace,
        DependencyScope::Exclude => SnapshotDependencyScope::Exclude,
    }
}
