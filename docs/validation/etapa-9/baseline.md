# Baseline da Etapa 9.0 — Descoberta estrutural genérica

Data da execução: 30/11/2026. Base: commit `236d0fa7dbc965bc7dd07eb44b71c3f9bbc342ef`. Versão declarada nos quatro manifestos: `0.6.0-rc.2`. Estado herdado: Etapa 8 encerrada **com ressalva** em `docs/validation/etapa-8/8.7.md` (decisão `E8.7`).

Este documento congela o estado observável **antes** de qualquer alteração no núcleo. Nenhuma capacidade listada aqui como "alvo" está implementada: a 9.0 é somente baseline, matriz e especificação, conforme decisão `E9.0`.

## 1. Comandos executados e resultados

Todos os comandos foram executados na raiz do repositório, no Windows 11, com Rust `1.98.1` e Node `v24.19.0`.

| Comando | Resultado | Observação |
|---|---|---|
| `cargo fmt --all --check` | código `0`, sem saída | — |
| `cargo check --workspace --all-targets` | código `0`; `Finished \`dev\` profile ... in 2.06s` | — |
| `cargo test --workspace` | código `0`; **380 testes Rust** aprovados, 0 falhas | 14 unitários da CLI, 13 de integração da CLI, 6 de fixtures da CLI, 323 do núcleo, 24 do adaptador Tauri; 0 doc-tests |
| `cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings` | código `0`; `Finished \`dev\` profile ... in 11.53s` | Sem avisos. A opção `build.incremental=false` evita o aviso conhecido do OneDrive (`D1.6`) |
| `node scripts/check-version.mjs` | código `0`; saída `0.6.0-rc.2` | Quatro manifestos alinhados |
| `node --test tests/version.test.mjs tests/updateManifest.test.mjs` | código `0`; 8 testes aprovados | — |
| `npm --prefix apps/desktop test` | código `0`; 62 testes aprovados | Inclui `tsc -p tsconfig.test.json` |
| `npm --prefix apps/desktop run build` | código `0`; Vite 8.3.8, 33 módulos transformados | — |
| `npm --prefix extensions/vscode test` | código `0`; 29 testes aprovados | Inclui compilação TypeScript |
| `git diff --check` | código `0`, sem saída | Working tree continha o plano novo não rastreado e o plano da Etapa 8 excluído; nenhum foi alterado |
| `cargo run -q -p auditor-cli -- audit tests/fixtures/projects/discovery_no_contract --format json --output C:\Users\dratz\AppData\Local\Temp\opencode\e9-baseline-discovery.json` | código `0`; relatório gravado fora do repositório | Verificação puntual do modo de descoberta descrita em §4 |

Total de testes automatizados executados neste baseline: **479** (380 Rust + 8 versão/manifesto + 62 desktop + 29 extensão).

Não foram reexecutados nesta subfase: E2E da CLI em binário release, E2E da desktop em janela real, E2E da extensão em host real, empacotamento `.vsix` e build Tauri. Seus últimos resultados permanecem os registrados em `docs/validation/etapa-8/8.7.md` e `docs/validation/etapa-7/fechamento.md`; nenhum deles é atribuído a esta subfase.

## 2. Compatibilidade preservada

Os testes acima confirmam, sem mudança de código, o estado documentado na Etapa 8:

- **12 `rule_id`s de conformidade** inalterados (`crates/auditor-core/src/rules/mod.rs:14-37`): `dep.not_allowed`, `dep.layer_not_allowed`, `dep.domain_not_allowed`, `dep.custom_not_allowed`, `dep.unresolved`, `file.unmapped`, `file.ambiguous_module`, `dep.cycle`, `module.no_files`, `module.concentration`, `code.duplicated`, `module.unreferenced`.
- **3 verificações do check-up** inalteradas (`crates/auditor-core/src/checkup/mod.rs:18-28`): `checkup.cycle`, `checkup.duplicated_block`, `checkup.concentration`.
- Contratos v1, v2 e v3 continuam sendo lidos sem reescrita; TOML inválido continua sendo erro explícito, sem fallback silencioso para descoberta.
- CLI, desktop, extensão, histórico, versionamento, analisadores, dependências, workflows, tags e releases não foram alterados.
- Nenhum `auditor.toml` de projeto auditado foi criado, lido para escrita ou modificado.

## 3. Snapshot dos contratos de dados

### 3.1 JSON e formatos legíveis

`crates/auditor-core/src/report/mod.rs:23` mantém `REPORT_SCHEMA_VERSION = 2` para conformidade e descoberta; `:29` mantém `CHECKUP_REPORT_SCHEMA_VERSION = 3` somente para check-up. Relatórios sem o campo são lidos como v1 pelas interfaces (`docs/architecture/REPORT_AND_HISTORY.md:13`).

`AuditReport` (`report/mod.rs:253-281`) expõe: `project`, `schema_version` (versão do contrato; `0` fora da conformidade), `report_schema_version`, `summary`, `skip_summary`, `findings`, `exceptions_applied`, `limitations`, `coverage`, `external_packages`, `mode`, `contract` e `checkup` (opcional). Cada achado mantém `id`, `rule_id`, `severity`, `title`, `message`, `path`, `line_start`, `line_end`, `evidence`, `expected`, `suggestion`, `confidence` e `explanation` opcional; `confidence` permanece nulo nas regras determinísticas.

`DiscoveryReport` (`crates/auditor-core/src/audit.rs:121-139`) mantém `report_schema_version`, `mode`, `contract`, `inventory`, `analysis`, `candidates`, `skip_summary` e `findings` (sempre vazio). A ordem determinística vem de `BTreeMap`/`BTreeSet` e das ordenações explícitas já testadas.

`DiscoveryCandidates` (`discovery/candidates.rs:129-147`) contém:

| Campo | Forma atual |
|---|---|
| `candidate_modules` | `name`, `path`, `category` (`direct`, `inferred_path`, `ambiguous`), `evidence`, `needs_confirmation: true` |
| `observed_dependencies` | `source`, `target`, `resolution` (`resolved`, `unresolved`, `external`, `ambiguous`), `resolved_path?`, `detail`, `line?`, `evidence?` |
| `ambiguities` | `subject`, `detail`, `options` |
| `languages` | `extension`, `files`, `analyzer?` |
| `manifests` | `ecosystem` (`npm`, `python`, `go`), `path`, `status` (`parsed`, `malformed`, `unsupported`), `local_packages`, `dependencies` com `scope` e `destination`, `limitations` |
| `components` | `component`, `files`, `languages` |
| `integrations` | `component`, `kind` (`tauri_invoke`, `tauri_command`, `cli_invocation`), `source`, `target`, `line?`, `evidence`, `state`, `detail` |
| `limitations` | textos ordenados e deduplicados |

### 3.2 SQLite

`crates/auditor-core/src/history/mod.rs:31` mantém `SCHEMA_VERSION = 4` e banco padrão `data/auditor.db`. Tabelas: `audit_runs`, `audit_findings`, `audit_limitations`, `audit_run_coverage`, `audit_coverage_unsupported_extensions`, `audit_coverage_skip_reasons` e `schema_migrations`. Migrações v2, v3 e v4 são aditivas; versão superior é rejeitada sem downgrade.

São gravados metadados da execução, modo, identidade do contrato, resumo, achados (inclusive `explanation`), limitações e cobertura agregada. **Não** são gravados conteúdo integral de arquivos, inventário de arquivos, candidatos, manifests, integrações, ambiguidades, `external_packages`, `report_schema_version`, seção `checkup`, contexto para IA nem exemplos de caminho dos motivos de exclusão.

### 3.3 Política de alteração estrutural congelada na 9.0

Qualquer dado novo de descoberta nas fases 9.1+ deve ser **aditivo** e com valor padrão para consumidores antigos. Antes de criar um campo obrigatório, uma coluna ou uma nova versão de `report_schema_version`, é necessária decisão explícita registrada; o valor `3` já pertence ao check-up e não deve ser reutilizado para descoberta. A versão do SQLite só muda por migração versionada e testada com bancos legados. Os 12 `rule_id`s e os 3 `rule_id`s do check-up permanecem estáveis, e nenhuma inferência nova vira achado de conformidade.

## 4. Evidência do problema atual

- `component_for()` em `crates/auditor-core/src/discovery/integrations.rs:233-247` reconhece somente `crates/auditor-core`, `crates/auditor-cli`, `apps/desktop/src-tauri`, `apps/desktop/src` e `extensions/vscode`.
- `observe_integrations()` em `integrations.rs:131-169` filtra Tauri por `apps/desktop/src/` e `apps/desktop/src-tauri/src/`, e a chamada à CLI por `extensions/vscode/src/`.
- `inferred_candidates()` em `discovery/candidates.rs` agrupa pelo primeiro segmento do caminho; `src/domain`, `src/core`, `src/models` e `src/types` desaparecem dentro de um candidato `src`.
- `build_candidates()` já lê `package.json`, `pyproject.toml` e `go.mod`, mas apenas como `ManifestObservation`: dependências como `react` ou `express` não são interpretadas como papel provável de componente.
- Smoke no baseline: `audit tests/fixtures/projects/discovery_no_contract --format json` produziu `mode: "discovery"`, `contract.status: "missing"`, `report_schema_version: 2`, `findings: []`, `candidates.components: []` e nenhuma integração. Isso é o comportamento esperado para a fixture, mas ilustra que não há reconhecedor genérico de componentes.

Nada acima é classificado como falha de regra nem como violação: é a fronteira corrente da descoberta.

## 5. Controles de regressão preservados

As fixtures da Etapa 8 continuam como controle e não foram alteradas. Em especial: `ai_assisted`, `clean`, `dependencies`, `partial`, `partial_coverage`, `discovery_no_contract`, `checkup_cycle`, `checkup_no_cycle`, `checkup_duplicated_block`, `checkup_duplicated_block_no`, `checkup_concentration`, `checkup_concentration_no`, `discovery_manifest_npm`, `discovery_manifest_npm_workspace`, `discovery_manifest_npm_invalid`, `discovery_manifest_mixed`, `discovery_manifest_go`, `discovery_manifest_python`, `discovery_python_no_contract`, `discovery_ts_no_contract`, `integration_observations` e `layer_boundaries`. O diretório contém 55 projetos de fixture; a suíte completa os exerce.

## 6. Escopo congelado

A matriz de projetos-alvo está em `docs/product/DISCOVERY_RECOGNITION_MATRIX.md` e a especificação do modelo em `docs/architecture/DISCOVERY_MODEL_E9.md`. Elas separam reconhecido hoje, parcialmente reconhecido e não suportado, além de declarar o que é alvo das fases 9.1–9.4 e ainda não existe.

Fora do escopo desta subfase e da Etapa 9: IA nas regras, envio de código a serviços externos, execução de scripts/builds/testes do projeto auditado, instalação de dependências, analisadores completos para todas as linguagens, aprovação automática de arquitetura, gravação de `auditor.toml` sem confirmação e publicação de release.

## 7. Limitações e pendências

- O piloto com pessoas iniciantes da Etapa 8 não foi realizado; nenhuma métrica de compreensão foi medida. A Etapa 9 deve manter a pendência explícita e registrar participantes reais quando houver, sem inventar resultados.
- E2E da desktop em janela real, Paleta rápida do comando de detalhes da extensão e empacotamento da extensão não foram reexecutados neste baseline.
- `PLANO_ETAPA_9_DESCOBERTA_ESTRUTURAL_GENERICA.md` permanece como arquivo não rastreado e `PLANO_ETAPA_8_AUDITORIA_UTIL_E_EXPERIENCIA_ACESSIVEL.md` permanece excluído do working tree, por orientação explícita do usuário nesta subfase.
- O relatório JSON usado no smoke foi gravado em `C:\Users\dratz\AppData\Local\Temp\opencode\e9-baseline-discovery.json`, fora do repositório; nenhum arquivo do projeto auditado foi modificado.
- A ausência de uma capacidade neste baseline não é declaração de que ela é impossível: é apenas o limite verificável antes da implementação das fases seguintes.
