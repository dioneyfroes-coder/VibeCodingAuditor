# Modelo de snapshot estrutural — especificação da Etapa 12 (fase 12.1)

Status: **implementado na fase 12.1** em `crates/auditor-core/src/snapshot/` (`mod.rs`, `build.rs`, `sanitize.rs`, `tests.rs`), exportado por `pub mod snapshot` em `crates/auditor-core/src/lib.rs` (`CORE_NAME = "auditor-core"`).

Data da especificação implementada: 02/01/2027. Base: `main` após `5e47371` (`12.0` e gate da Etapa 11 por `E11.18`), versão dos manifestos `0.6.0-rc.5` (candidata local **não publicada**). Decisão: `E12.1` em `docs/DECISIONS.md`. Validação e comandos executados: `docs/validation/etapa-12/12.1.md`.

## 1. Propósito, escopo da 12.1 e limites de camada

`StructuralSnapshot` é uma representação **versionada, determinística e serializável em JSON** do estado arquitetural observado de um projeto dentro da cobertura real dos analisadores. Ele existe para sustentar persistência de snapshots (12.2), leitura Git local (12.3), comparação de topologia (12.4) e riscos determinísticos (12.5) **sem misturar metadados de captura com conteúdo arquitetural** e **sem converter hipóteses em aprovação**.

Princípios invioláveis:

1. **Descoberta/snapshot não aprovam arquitetura.** Snapshot não grava `auditor.toml`, não altera fontes, não produz `findings`, `rule_id` ou severidade e não substitui o contrato aprovado pelo usuário.
2. **Somente leitura e determinístico.** Construtores não fazem I/O de escrita, não executam arquivos do projeto, não acessam rede, não usam relógio interno (`captured_at` vem do chamador), não abrem `.git` nem SQLite e não usam IA.
3. **Sem conteúdo bruto nem segredos por construção.** Não entram linhas (`line`), tamanhos (`size`), trechos literais de código (`evidence` textual de imports/chamadas, `evidence_text`, `chunks`), linhas duplicadas (`duplicate_lines`), inventário/trechos de documentação (`documentation`) nem texto de prompt de IA.
4. **Identidade estável.** IDs de componentes e relações dependem de caminhos/manifestos relativos e identidades semânticas, nunca de número de linha nem da ordem incidental de enumeração de arquivos.
5. **Privacidade por omissão e sanitização.** Caminhos absolutos da máquina nunca são serializados; textos livres passam por mascaramento de segredos, remoção da raiz e remoção de posições `:linha`.

**Dentro do escopo da 12.1:** modelo tipado versionado (`SNAPSHOT_SCHEMA_VERSION = 1`), construção a partir de resultados já produzidos pelo núcleo, canonicalização, hash SHA-256, serialização/leitura JSON estrita, validação de invariantes/FKs/redações, relatório de compatibilidade, checagem conservadora de cobertura por linguagem, proveniência Git opcional recebida como dado, documentação e testes unitários/de integração em `auditor-core`.

**Fora da 12.1 (fases posteriores ou congeladas):**

- SQLite / persistência / baseline aceita: **12.2** e **12.6**.
- Leitor Git (commits, objetos `tree`/`blob`, refs, `diff`): **12.3** (a proveniência na 12.1 **não** é lida do Git).
- Comparação/diff de topologia entre snapshots: **12.4** (`compatibility_with`/`ensure_compatible_with` apenas decidem se um diff futuro é permitido e quais ressalvas exige; **não** calculam diff de componentes/arestas).
- Detecção de riscos/regressões (**12.5**), relatório acessível (**12.7**), integração CLI / desktop / extensão VS Code (**12.8**), CI *report-only* (**12.9**).
- **12.10 (explicação por IA): fora do escopo congelado** por `E11.18`. Nenhuma regra do snapshot depende de IA.
- **Superfície exposta na 12.1:** apenas a API Rust de `auditor_core::snapshot`. Nenhum subcomando/opção de CLI, comando Tauri, tela desktop ou mensagem/comando VS Code foi adicionado. O app/NSIS instalados `0.6.0-rc.5` não contêm este código.

### Dependência adicionada

`sha2 = { version = "0.10.9", default-features = false }` no `Cargo.toml` do workspace, referenciada somente por `crates/auditor-core/Cargo.toml`.

- **Justificativa:** calcular SHA-256 (de `content` e de `project.id`) em Rust puro, sem bindings C/`ring` e sem features extras. `sha2 0.10.9` já constava no grafo de dependências do workspace (`Cargo.lock` apenas adicionou `"sha2 0.10.9"` à lista de dependências de `auditor-core`, sem novos pacotes).
- **Alternativas consideradas:** reutilizar `ring` (acopla ao backend TLS e tem features/escopo desnecessários para hash puro) ou escrever SHA-256 próprio (reinventar primitiva criptográfica sem necessidade). Rejeitadas.

## 2. Fontes de dados, construtores e API pública

### 2.1 Fontes usadas (e não usadas)

O snapshot é projetado **exclusivamente** a partir de resultados em memória já produzidos pelo núcleo determinístico:

| Fonte | O que fornece ao snapshot | O que **não** é aproveitado |
|---|---|---|
| `discovery::Inventory` | `root` (usado internamente para relativizar/sanitizar e obter nome padrão — **nunca serializado**), `files[].path` e `files[].extension` (`coverage.inventoried_files` e `coverage.languages`), `skipped` (`coverage.skips` e `coverage.excluded_paths`) | `root` absoluto, `size` de arquivo e campos voláteis à linha |
| `analysis::Analysis` | `modules` (`declared_modules`), `edges` (`module_dependencies` e fallback `unclassified` de `file_dependencies`; `module_cycles` via `rules::build_adjacency`), `external_packages` (`external_packages`), `workspace` (`cargo_workspace`), `coverage` (contagens e `unsupported_code_extensions`), `limitations` (sanitizadas em `limitations` do envelope) | `line`, `evidence`, `detail` textual de arestas, `reviews`, `module_declarations` cruas, `duplicate_lines`, prosa bruta de limitações sem sanitizar |
| `discovery::candidates::DiscoveryCandidates` (**opcional**) | `component_topology` e sinais de componentes (`components`), `observed_dependencies` (`file_dependencies` classificadas e `component_relations` derivadas), `integrations` (`integrations`), `architecture_patterns` (`patterns`), `candidate_modules` (`candidate_modules`), `ambiguities` (`ambiguities`), `manifests` (`manifests`), `limitations`/`component_topology.limitations`/limitações de manifesto (para `limitations` do envelope) | `documentation` (inventário/trechos de documentos — **omitido integralmente de `content`**), `detail` prosaico de dependências/ambiguidades, `evidence` literal de código/declarações, `line` |

`audit::report::AuditReport` (`report/mod.rs`) **não** é fonte direta: não há `from_audit_report`, porque o relatório de conformidade/check-up não carrega o inventário completo nem os candidatos estruturais de descoberta. `checkup` é rejeitado explicitamente (`UnsupportedMode`).

### 2.2 Construtores

- `StructuralSnapshot::from_discovery_report(report: &DiscoveryReport, options: SnapshotOptions) -> Result<Self, SnapshotError>`
  - Delega a `from_analysis(&report.inventory, &report.analysis, Some(&report.candidates), report.mode, report.contract.clone(), options)`.
  - Serve para `audit::discover_project` (sem contrato) e `audit::discover_run` (com contrato válido, `audit.rs:327`: `mode` permanece `ExecutionMode::Discovery` e `contract` vem `Present`). Logo `from_discovery_report` sempre produz `content.mode = discovery` e `coverage.candidates_included = true`.
- `StructuralSnapshot::from_analysis(inventory: &Inventory, analysis: &Analysis, candidates: Option<&DiscoveryCandidates>, mode: ExecutionMode, contract: ContractStatus, options: SnapshotOptions) -> Result<Self, SnapshotError>`
  - Caminho geral. Para compliance via `audit::analyze_run(root)` (retorna `AnalyzeRun { mode, contract, analysis, candidates }`, **sem** `inventory` e com `candidates: None` em compliance), o chamador obtém o inventário com `discovery::discover(root, &contract_file)` e passa `run.candidates.as_ref()`. Alternativamente, o chamador pode executar `candidates::build_candidates(&inventory, &analysis)` e passar `Some(&candidates)` para enriquecer o snapshot de compliance com topologia/resolução de arquivos (testado em `compliance_observed_edges_become_unclassified_fallback_and_classified_with_candidates`).
  - `ExecutionMode::Checkup` retorna imediatamente `Err(SnapshotError::UnsupportedMode { mode: "checkup".to_owned() })`.

### 2.3 `SnapshotOptions` (entrada não serializada)

`SnapshotOptions` implementa `Default` e **não** faz parte do JSON do snapshot:

| Campo | Tipo | Comportamento no construtor |
|---|---|---|
| `project_name` | `Option<String>` | `None`: último segmento (`file_name`) de `inventory.root` sanitizado com `sanitize_text`; se vazio/ausente, fallback `"projeto"`. `Some`: sanitizado; se ficar vazio após sanitização, erro `InvalidField` em `"project.name"`. |
| `root_label` | `Option<String>` | `None`: `"."`. `Some`: normalizado (`\`→`/`) e validado como `PathKind::Directory` (`normalize_path_for(..., "project.root")`). |
| `captured_at` | `Option<String>` | Horário fornecido pelo chamador (ex.: ISO-8601). No construtor sofre `trim` e exige não-vazio e sem caracteres de controle. **Não** valida sintaxe RFC 3339. Serializado como string ou `null`. Fora do hash. |
| `provenance` | `Option<SnapshotProvenance>` | Proveniência Git fornecida como dado pelo chamador (ver seção 8). Normalizada no construtor e validada. Fora do hash. |
| `extra_limitations` | `Vec<String>` | Ressalvas do chamador, sanitizadas com a raiz de `inventory`, fundidas às demais limitações, ordenadas, sem duplicatas e sem entradas vazias. Fora do hash. |

### 2.4 Funções e métodos públicos em `auditor_core::snapshot`

Constantes:
- `SNAPSHOT_SCHEMA_VERSION: u32 = 1`
- `DYNAMIC_EXPRESSION_PLACEHOLDER: &str = "<expressão dinâmica>"`
- `DYNAMIC_URL_PLACEHOLDER: &str = "<URL dinâmica>"`

Funções livres:
- `normalize_path(value: &str, kind: PathKind) -> Result<String, SnapshotError>` (normaliza `\`→`/` e valida)
- `validate_path(value: &str, kind: PathKind) -> Result<(), SnapshotError>` (valida sem reescrever; rejeita `\`)
- `compute_content_hash(content: &SnapshotContent) -> Result<String, SnapshotError>` (`pub`; SHA-256 hex minúsculo de `serde_json::to_vec(content)`)
- `project_id_for(name: &str, root: &str) -> String` (`pub`; fórmula canônica de `project.id`)

Tipos de caminho:
- `PathKind::{File, Directory, Pattern}` (`pub`, `Copy`, `Eq`)

Métodos em `StructuralSnapshot`:
- `from_discovery_report` e `from_analysis` (construtores acima)
- `to_json(&self) -> Result<String, SnapshotError>` — serialização oficial: exige `validate()` e hash válido antes de `serde_json::to_string(self)` (compacto, ordem fixa de declaração dos campos).
- `from_json(json: &str) -> Result<Self, SnapshotError>` — leitura oficial estrita (ordem de 5 etapas na seção 9.2).
- `recompute_content_hash(&self) -> Result<String, SnapshotError>` — devolve o hash recomputado de `self.content` sem alterar `self`.
- `validate(&self) -> Result<(), SnapshotError>` — valida invariantes estruturais/semânticas/canônicas e formato de `content_hash` (64 hex minúsculos), **sem** recomputar `content_hash` e **sem** reexecutar analisadores/ciclos.
- `compatibility_with(&self, other: &Self) -> CompatibilityReport` — função **pura** de comparação (não valida nem confere hash; retorna `{ blockers: Vec<String>, warnings: Vec<String> }` e `is_compatible() = blockers.is_empty()`).
- `ensure_compatible_with(&self, other: &Self) -> Result<Vec<String>, SnapshotError>` — executa `validate()` e `ensure_valid_hash()` em `self` e em `other` primeiro; depois aplica `compatibility_with`; retorna `Ok(warnings)` ou `Err(IncompatibleSnapshots { reasons: report.blockers })`.
- `can_assert_language_unchanged(&self, extension: &str) -> bool` — consulta conservadora de cobertura (seção 7.2).

Todas as structs/enums de dados do schema derivam `Debug, Clone, PartialEq, Eq, Serialize, Deserialize` (enums simples e structs com chaves ordenáveis derivam também `PartialOrd, Ord` conforme necessário à ordenação canônica; `CompatibilityReport` e `SnapshotOptions` **não** são serializados). `SnapshotError` implementa `Debug`, `Clone`, `PartialEq`, `Eq`, `Display` descritivo em PT-BR e `std::error::Error` (`source()` = `None`).

## 3. Envelope: camadas e o que entra (ou não) em `content_hash`

`StructuralSnapshot` tem exatamente 8 campos serializados, nesta ordem fixa:

| Campo JSON | Tipo JSON | Entra em `content_hash`? | Papel na compatibilidade |
|---|---|---|---|
| `schema_version` | inteiro (`u32`, valor `1`) | **Não** | Bloqueio se diferente (`compatibility_with`); em `from_json` e `validate`, valor ≠ 1 já falha antes (`UnsupportedSchemaVersion`). |
| `engine` | `{"name": "auditor-core", "version": "<CARGO_PKG_VERSION>"}` | **Não** | `engine.name` e `engine.version` diferentes são bloqueios. No construtor, `name = crate::CORE_NAME` (`"auditor-core"`) e `version = env!("CARGO_PKG_VERSION")` (`"0.6.0-rc.5"` na 12.1). |
| `project` | `{"id": "project:<32 hex>", "name": "<nome>", "root": "<dir relativo>"}` | **Não** | `project.id`, `project.name` e `project.root` diferentes são bloqueios. `validate()` exige `project.id == project_id_for(project.name, project.root)`. |
| `captured_at` | `string \| null` | **Não** | Ignorado na compatibilidade (horário de captura não muda arquitetura). |
| `provenance` | `object \| null` (ver seção 8) | **Não** | Ignorado na compatibilidade (Git base/commit não muda o conteúdo estrutural analisado; sujeira vira aviso semântico via `limitations`, não blocker). |
| `limitations` | `string[]` (ordenada, sem duplicatas, sem vazios) | **Não** | Ignorado na compatibilidade. Ressalvas ficam fora do hash para que mudar texto de aviso não finja mudança de arquitetura. |
| `content` | `SnapshotContent` (16 campos, seção 5) | **Sim — única parte** | `content.mode` e `content.contract` bloqueiam; cobertura, manifestos e ambiguidades dentro de `content` geram avisos específicos; qualquer mudança real em `content` muda `content_hash`. |
| `content_hash` | `string` (64 hex minúsculos) | — (é o digest) | Integridade: conferido por `to_json`, `from_json` e `ensure_compatible_with`. |

**Por que essa separação?**
- Duas capturas com a mesma arquitetura observada e a mesma cobertura, mas feitas em horários diferentes (`captured_at`), em branches diferentes (`provenance.local_ref`) ou sobre o mesmo conteúdo em commits diferentes (`provenance.commit_oid`), produzem **o mesmo `content_hash`** e o mesmo `content` serializado — permitindo reconhecer igualdade estrutural sem apagar quem/quando/com qual proveniência capturou.
- Em contrapartida, `mode` (`discovery` vs `compliance`), `contract` (`missing` vs `present { schema_version }`) e `coverage` (incluindo `inventoried_files`, `excluded_paths`, `skips`, `languages` e `candidates_included`) **ficam dentro de `content`** porque comparam arquitetura produzida sob escopo/contrato/cobertura diferente sem declarar o fato seria enganoso. Mudanças neles mudam `content_hash`.
- `project` e `engine` ficam fora de `content_hash` e são protegidos pela **checagem de compatibilidade** (`blockers`): nunca compare snapshots de `engine.version` ou `project.id` diferentes, mesmo que `content_hash` coincida.

Fórmulas canônicas:

```text
content_hash   = lowercase_hex( SHA-256( serde_json::to_vec(&content) ) )   // 64 chars hex minúsculos
project.id     = "project:" + lowercase_hex( SHA-256( "{name}\0{root}" ) )[..32]
```

`project_id_for` recebe `name` e `root` já normalizados no construtor (`project_name` sanitizado e `root_label` normalizado como diretório, `"."` por padrão). O separador `NUL` (`\0`) evita colisão por concatenação ambígua (`("ab","c")` vs `("a","bc")`). `validate()` recusa qualquer snapshot cujo `project.id` não corresponda a `project.name` e `project.root` (`InvalidField` em `"project.id"`).

## 4. Regras gerais do formato JSON e canonicalização (schema v1)

1. **Ordem fixa de campos na serialização.** O hash usa `serde_json::to_vec(content)` sobre a **struct tipada** `SnapshotContent` (e não sobre `serde_json::Value` nem `BTreeMap`). O `serde` de structs serializa campos na ordem em que estão declarados em Rust, de forma independente da feature `preserve_order` de mapas. A ordem declarada de cada struct neste documento é parte do contrato do hash da v1.
2. **Nenhum `Option` omitido.** Não há `#[serde(skip_serializing_if = ...)]` nem `#[serde(default)]` em nenhum campo de `snapshot/mod.rs`. Todo campo opcional aparece como chave presente com valor `null` quando ausente (ex.: `"captured_at": null`, `"parent": null`, `"resolved_path": null`, `"cargo_workspace": null`, `"analyzer": null`). Consequência: na leitura (`from_json`), **todos os campos são obrigatórios no JSON**, inclusive os que podem ser `null` — omitir `"parent"` gera `UnknownOrInvalidField` (`missing field`).
3. **Enums simples em `snake_case`.** Todos os enums sem dados usam `#[serde(rename_all = "snake_case")]` e rejeitam variantes desconhecidas (`UnknownOrInvalidField` no `from_json`).
4. **Enums com tag interna (`tag = ...`, `rename_all = "snake_case"`).** Existem exatamente três:
   - `content.contract` (`SnapshotContractStatus`, `tag = "status"`):
     - `{"status":"missing"}`
     - `{"status":"present","schema_version":<u32>}`
   - `provenance` (`SnapshotProvenance`, `tag = "kind"`):
     - `{"kind":"commit","commit_oid":"...","tree_oid":"...","parent_oids":[...],"local_ref":...}`
     - `{"kind":"working_tree","base_commit_oid":...,"base_tree_oid":...,"local_ref":...,"state":{...}}`
   - `provenance.state` (`WorkingTreeState`, `tag = "status"`):
     - `{"status":"clean"}`
     - `{"status":"dirty","staged_paths":[...],"unstaged_paths":[...],"untracked_paths":[...]}`

   ### Lacuna conhecida do `serde` corrigida na 12.1 (não esconder)

   Em enums com `tag` interna, o atributo `deny_unknown_fields` do `serde` é aplicado às variantes com campos nomeados, mas **variantes unitárias** (`{"status":"missing"}` e `{"status":"clean"}`) desserializam por `visit_unit` e **descartam silenciosamente chaves extras do objeto JSON**. Antes da correção, `{"status":"missing","extra_contract":1}` era aceito, violando o requisito de rejeitar dados desconhecidos.

   **Correção implementada:** `from_json` executa `ensure_exact_keys_in_tagged_enums(&value)` **antes** de `serde_json::from_value`. Para `content.contract`, `provenance` e `provenance.state` que estejam presentes no JSON como objeto e tenham a chave de tag com valor de string conhecido, verifica que todas as chaves do objeto pertencem ao conjunto permitido daquela variante:

   | Objeto | Tag | Chaves exatas permitidas |
   |---|---|---|
   | `content.contract` | `"status": "missing"` | `status` |
   | `content.contract` | `"status": "present"` | `status`, `schema_version` |
   | `provenance` | `"kind": "commit"` | `kind`, `commit_oid`, `tree_oid`, `parent_oids`, `local_ref` |
   | `provenance` | `"kind": "working_tree"` | `kind`, `base_commit_oid`, `base_tree_oid`, `local_ref`, `state` |
   | `provenance.state` | `"status": "clean"` | `status` |
   | `provenance.state` | `"status": "dirty"` | `status`, `staged_paths`, `unstaged_paths`, `untracked_paths` |

   Chave extra nesses objetos retorna `SnapshotError::UnknownOrInvalidField` com a lista ordenada das chaves inesperadas. Tags desconhecidas (ex.: `"status":"approved"`, `"status":"partially_dirty"`, `"kind":"branch"`) seguem para `serde_json::from_value` e também retornam `UnknownOrInvalidField`. A pré-checagem **não exige** que chaves obrigatórias estejam presentes (quem faz isso com erro claro do schema tipado é `serde_json::from_value`) e não altera o JSON serializado nem o hash. Todas as structs de dados também têm `#[serde(deny_unknown_fields)]`, rejeitando chaves extras em qualquer nível aninhado.

5. **Ordenação e deduplicação canônica de todas as listas de `content`.**
   - O construtor (`build.rs`) ordena e deduplica todas as coleções de `content` deterministicamente: por chave única quando ela existe (`components` por `id`, `component_relations` por `id`, `patterns` por `id`, `manifests` por `path`, `languages` e `unsupported_code_extensions` por `extension`, `directory_responsibilities` por `path` via `BTreeMap`) e pelo `Ord` derivado da struct (ordem lexicográfica dos campos na ordem declarada; `None < Some`) nos demais casos.
   - `validate()` verifica **estritamente crescente** (`pair[0] < pair[1]` em janelas de 2 — logo ordenado e sem duplicatas, ou `pair[0].key() < pair[1].key()` para chaves) em **todas** as listas de `content` e nas listas de textos/OIDs aplicáveis. Exceções explícitas de ordenação:
     - `provenance.parent_oids`: **preserva a ordem original do commit** (o primeiro pai de um merge é semanticamente relevante); rejeita apenas duplicatas e OIDs inválidos, sem exigir ordem alfabética.
     - `coverage.skips`: exige a ordem fixa de `SnapshotSkipReason::ALL` (seção 7.1), não ordem alfabética.
   - Reordenar as coleções de entrada (`analysis.edges`, `candidates.observed_dependencies`, `components`, `integrations`, `patterns`, `manifests`, `inventory.files` etc.) produz **exatamente o mesmo snapshot (`PartialEq`) e o mesmo `content_hash`** (testado em `reordering_source_vectors_preserves_full_snapshot_and_hash`).
6. **Listas de texto validadas (`check_nonempty_trimmed`) e caminhos (`PathKind`).**
   - Textos curtos validados por `check_nonempty_trimmed` exigem: não vazio, `value.trim() == value` (sem espaço nas pontas), **sem caracteres de controle** e **sem barra invertida `\`** (erro `InvalidField` caso contrário). É por isso que `sanitize_text` converte `\` em `/`, substitui controles por espaço e colapsa espaços com `split_whitespace().join(" ")` — todo texto produzido pelo construtor passa nessa checagem.
   - `PathKind` e caminhos canônicos (seção 4.1).

### 4.1 `PathKind`, `normalize_path` e `validate_path` (`sanitize.rs`)

| Variante | Significado semântico | Aceita `"."` inteiro? | Regras sintáticas comuns |
|---|---|---|---|
| `PathKind::File` | Caminho relativo de arquivo (`src/lib.rs`, `package.json`, `go.mod`). | Não | Não vazio; sem `\` em `validate_path` (`normalize_path` converte `\`→`/`); sem caracteres de controle; não começa com `/` (barra absoluto POSIX ou UNC `//server`); segundo byte não pode ser `:` com primeiro byte letra ASCII (`C:`/`c:` de drive Windows); todo segmento entre `/` é não vazio (proíbe `//`, barra inicial/final) e diferente de `.` e `..`. |
| `PathKind::Directory` | Caminho relativo de diretório (`src`, `crates/core`, `"."` = raiz lógica) ou caminho relativo de arquivo/diretório em listas de exclusão e evidência de padrão. | **Sim** (`"."` retorna válido antes do loop de segmentos) | Mesmas regras acima para os demais valores; `.` **interno** (`./src`, `src/./a`, `src/.`) continua proibido. |
| `PathKind::Pattern` | Padrão glob relativo compatível com `architecture.modules[].path` (`src/**`, `**`). | Não | Na validação atual (`validate_normalized`), `Pattern` segue **exatamente** a mesma regra sintática de segmentos de `File` (metacaracteres glob como `*`, `?`, `[`, `{` não são caracteres proibidos e portanto passam livremente; `"**"` é segmento comum válido). Não há parsing/validação semântica específica de gramática glob além disso. |

Diferença essencial construtor vs leitura:
- `normalize_path` (usado pelo construtor) troca `\` por `/` e valida — pode ser usado na entrada Rust.
- `validate_path` (usado em `validate()`/`from_json` via `validate_path_for`) **não reescreve**: um JSON persistido contendo `\` em campo de caminho é rejeitado (`InvalidField`) para que o JSON persistido seja canônico e seu `content_hash` corresponda à forma canônica. Também não resolve links simbólicos nem toca o sistema de arquivos.

## 5. Catálogo completo do schema v1 (`SnapshotContent` e filhos)

Ordem exata dos 16 campos de `SnapshotContent` (único objeto coberto por `content_hash`):

| # | Campo | Tipo JSON | Conteúdo e origem |
|---|---|---|---|
| 1 | `mode` | `"discovery"` \| `"compliance"` | `SnapshotMode` (`ExecutionMode::Checkup` nunca vira snapshot). Participa do hash e é blocker de compatibilidade. |
| 2 | `contract` | objeto tag `"status"` | `SnapshotContractStatus` (`missing` ou `present { schema_version: u32 }`). Participa do hash e é blocker de compatibilidade. |
| 3 | `components` | `SnapshotComponent[]` | Ordenado estritamente por `id`. Vazio quando `candidates == None`. |
| 4 | `component_relations` | `SnapshotComponentRelation[]` | Ordenado estritamente por `id`. Vazio quando `candidates == None`. |
| 5 | `file_dependencies` | `SnapshotFileDependency[]` | Dependências observadas de arquivo (ou fallback `unclassified`), ordenadas e sem duplicatas (`Ord` de struct). |
| 6 | `declared_modules` | `string[]` | Nomes de `analysis.modules` sanitizados, ordenados e sem duplicatas. Presente mesmo sem `DiscoveryCandidates`. |
| 7 | `module_dependencies` | `SnapshotModuleDependency[]` | Arestas de `analysis.edges` com `kind != observed` (`allowed`/`forbidden`/`unresolved`), ordenadas e sem duplicatas. Presente mesmo sem `DiscoveryCandidates`. |
| 8 | `external_packages` | `SnapshotExternalPackage[]` | Projeção de `analysis.external_packages`, ordenada e sem duplicatas. |
| 9 | `cycles` | `SnapshotCycles` | `{ file_cycles, component_cycles, module_cycles }` (seção 6.3). |
| 10 | `integrations` | `SnapshotIntegration[]` | Integrações observadas (`DiscoveryCandidates.integrations`), ordenadas e sem duplicatas. Vazio sem candidatos. |
| 11 | `patterns` | `SnapshotPattern[]` | Hipóteses de padrões arquiteturais, ordenadas estritamente por `id`. Vazio sem candidatos. |
| 12 | `candidate_modules` | `SnapshotCandidateModule[]` | Módulos candidatos (todos com `needs_confirmation: true`), ordenados e sem duplicatas (`Ord`). Vazio sem candidatos. |
| 13 | `ambiguities` | `SnapshotAmbiguity[]` | Conflitos pendentes de decisão humana, ordenados e sem duplicatas. Vazio sem candidatos. |
| 14 | `manifests` | `SnapshotManifest[]` | Manifestos lidos por `DiscoveryCandidates.manifests` (`npm`, `python`, `go`), ordenados estritamente por `path`. Vazio sem candidatos. (`Cargo.toml` de workspace aparece em `cargo_workspace` e nos componentes/pacotes, não em `SnapshotManifestEcosystem`.) |
| 15 | `cargo_workspace` | `SnapshotCargoWorkspace \| null` | Resumo de `analysis.workspace` quando presente (`null` caso contrário). Continua presente mesmo sem `DiscoveryCandidates`. |
| 16 | `coverage` | `SnapshotCoverage` | Cobertura, linguagens, exclusões, skips e presença de candidatos (seção 7). |

### 5.1 Estruturas de componentes

- **`SnapshotComponent`** (`deny_unknown_fields`; `Ord` lexicográfico pelos campos abaixo, mas lista ordenada por `id`):
  1. `id: string` — herdado de `ComponentObservation.id` (`manifest:<manifest_path>` ou `path:<chave_relativa>`); identidade semântica/caminho, imune a linhas e ordem de leitura. Único entre componentes.
  2. `name: string` — nome legível sanitizado (não-vazio, sem `\`/controles).
  3. `origin: SnapshotComponentOrigin` — `"declared_package"` ou `"inferred_directory"`.
  4. `paths: string[]` — diretórios associados (`PathKind::Directory`), ordenados, sem duplicatas e **não vazios** (`paths` vazio é rejeitado).
  5. `parent: string \| null` — FK obrigatória para algum `components[].id` quando `Some` (`DanglingReference` em `"content.components[].parent"` se inexistente); `parent != id` e cadeia de pais sem ciclos (`InvalidField`).
  6. `files: usize` — quantidade de arquivos no componente.
  7. `languages: SnapshotLanguage[]` — `{ extension: string, files: usize, analyzer: string | null }`, ordenado estritamente por `extension`, `extension` não-vazia e sem `/`, `\` ou `.` em nenhuma posição, `files > 0`, e `analyzer` igual a `analyzer_for(extension)` (`rs`→`"rust"`, `ts|tsx|js|jsx`→`"typescript_javascript"`, `py`→`"python"`, demais→`null`).
  8. `ecosystems: string[]` — ordenado, sem duplicatas, itens não-vazios/trimados.
  9. `ecosystem_signals: SnapshotEcosystemSignal[]` — `{ name: string, kind: SnapshotSignalKind, origins: SnapshotSignalOrigin[] }` (`name` não-vazio; `origins` ordenado e sem duplicatas; lista de sinais ordenada e sem duplicatas; **sem `evidence` textual**).
  10. `packages: SnapshotDeclaredPackage[]` — `{ name: string, ecosystem: string, manifest_path: string (File), source_path: string (Directory) }`, ordenada e sem duplicatas (**sem `evidence` de linha**).
  11. `roles: SnapshotRole[]` — papéis sugeridos, ordenados e sem duplicatas (hipóteses, nunca fatos; `unknown` quando insuficiente).
  12. `role_confidence: SnapshotConfidence` — confiança agregada do papel (`high`, `medium`, `low`, `undetermined` — substitui strings PT de `ComponentConfidence`).
  13. `role_evidence: SnapshotRoleEvidence[]` — `{ role: SnapshotRole, confidence: SnapshotConfidence, epistemic_status: EpistemicStatus }`, ordenada e sem duplicatas; **sem `detail`/`evidence` prosaicos**. `epistemic_status` deve obedecer ao mapeamento da seção 10.
  14. `directory_responsibilities: SnapshotDirectoryResponsibility[]` — `{ path: string (Directory), candidates: string[], confidence: SnapshotConfidence, epistemic_status: EpistemicStatus }`. `candidates` preserva o vocabulário PT de `responsibilities.rs` (ex.: `"domínio"`, `"aplicação"`, `"infraestrutura"`), ordenado e sem duplicatas, itens não-vazios. Ordenada e sem duplicatas.
  15. `epistemic_status: EpistemicStatus` — derivado de `origin` (`declared_package`→`observed`, `inferred_directory`→`probable`); coerência exigida em `validate`.

  Limitações prosaicas de componentes (`ComponentObservation.limitations`) **não** ficam em `SnapshotComponent`; quando relevantes, são reunidas sanitizadas em `StructuralSnapshot.limitations` (fora do hash). Não se serializam `specialized_label` nem `role_confidence_detail` em `SnapshotComponent`.

- **`SnapshotComponentRelation`**: `{ id: string, source: string, target: string }`.
  - `id` deve ser exatamente `"{source}->{target}"` (`InvalidField` caso contrário).
  - `source != target` (relações entre pares distintos; `source == target` é rejeitado em `validate`).
  - `source` e `target` devem existir em `components[].id` (`DanglingReference` em `"content.component_relations"`).
  - Construídas em `build_component_relations` a partir de `candidates.observed_dependencies` com `resolution == Resolved` e `resolved_path = Some`, mapeando `source` e `resolved_path` por `discovery::components::component_for_path(&candidates.component_topology, ...)`, descartando pares sem componente ou com mesmo componente (`source.id == target.id`), deduplicadas por par e com `id = format!("{source}->{target}")`.

Enums usados nos componentes (todos `snake_case`):
- `SnapshotComponentOrigin`: `declared_package`, `inferred_directory`
- `SnapshotRole`: `frontend`, `backend`, `api`, `full_stack`, `library`, `cli`, `desktop_app`, `worker`, `shared`, `unknown`
- `SnapshotConfidence`: `high`, `medium`, `low`, `undetermined` (mapeado de `ComponentConfidence::{Alta, Media, Baixa, Undetermined}`)
- `SnapshotSignalKind`: `framework`, `library`, `build_tool`, `runtime`, `configuration`, `package_metadata`
- `SnapshotSignalOrigin`: `declared_dependency`, `configuration`, `source`, `package_metadata`
- `EpistemicStatus`: `observed`, `probable`, `unknown`

### 5.2 Dependências, pacotes externos e ciclos

- **`SnapshotFileDependency`**: `{ source: string (File), target: string, resolution: SnapshotDependencyResolution, resolved_path: string | null (File quando Some) }`.
  - `source` e `target` não-vazios; `source` é caminho relativo `File` (`target` é especificador/destino observado passado por `sanitize_text` — pode ser `"./utils"`, `"crate::infra"` ou nome de pacote, por isso não é `PathKind::File`).
  - `resolved_path` **só pode ser `Some` quando `resolution == "resolved"`** (`InvalidField` em `"content.file_dependencies[].resolved_path"` se `resolution != resolved` e `resolved_path.is_some()`).
  - Quando `resolved_path` é `Some`, deve ser `PathKind::File` válido **e constar em `coverage.inventoried_files`** (`DanglingReference` em `"content.file_dependencies[].resolved_path"` caso contrário).
  - Quando `resolution == "resolved"` e `resolved_path == null`, o destino foi associado a candidato de módulo interno sem arquivo único inequívoco (`ObservedDependency.resolved_path`: "`None` ... associados apenas a um candidato de módulo").
  - `SnapshotDependencyResolution`: `resolved`, `unresolved`, `external`, `ambiguous`, `unclassified`.
- **`SnapshotModuleDependency`**: `{ from: string, to: string, kind: SnapshotModuleDependencyKind, path: string (File) }`.
  - `from` e `to` são nomes de módulos do contrato ou especificador não resolvido (texto sanitizado, não caminho); `path` é o arquivo de origem onde a importação ocorreu (`PathKind::File`).
  - `path` **não** exige FK em `coverage.inventoried_files` (regra diferente de `file_dependencies[].resolved_path`; testado em `file_dependency_and_module_dependency_path_rules`).
  - `SnapshotModuleDependencyKind`: `allowed`, `forbidden`, `unresolved` (`observed` não existe nesse enum: arestas `Observed` não entram em `module_dependencies`).
- **`SnapshotExternalPackage`**: `{ specifier: string, base_name: string, state: SnapshotExternalPackageState, path: string (File) }`, de `analysis.external_packages`.
  - `SnapshotExternalPackageState`: `builtin`, `declared`, `unconfirmed`, `workspace_local` (mapeamento 1:1 de `ExternalPackageState`).
- **`SnapshotCycles`**: `{ file_cycles: string[][], component_cycles: string[][], module_cycles: string[][] }` (seção 6.3 para origem e FKs).

### 5.3 Integrações, padrões, candidatos e ambiguidades

- **`SnapshotIntegration`**: `{ component: string, kind: SnapshotIntegrationKind, source: string (File), target: string, state: SnapshotIntegrationState, epistemic_status: EpistemicStatus }`.
  - `component` pode ser rótulo especializado (`desktop-frontend`, etc.), por isso **não** é FK obrigatória de `components[].id` (apenas texto não-vazio/trimado).
  - `SnapshotIntegrationKind`: `tauri_invoke`, `tauri_command`, `cli_invocation`, `http_route`, `http_call`.
  - `SnapshotIntegrationState`: `matched`, `probable`, `external`, `unresolved`, `ambiguous`, `needs_review`.
  - Regras de `target` e `epistemic_status` nas seções 10 e 11.
- **`SnapshotPattern`**: `{ id: string, name: string, state: SnapshotPatternState, confidence: SnapshotConfidence, epistemic_status: EpistemicStatus, evidence: SnapshotPatternEvidence[], contradictions: string[] }`.
  - `id` (ex.: `pattern.*`) único na lista (`patterns` ordenado estritamente por `id`); `name` não-vazio.
  - `SnapshotPatternState`: `observed`, `possible`, `not_enough_evidence` (mapeamento de `ArchitecturePatternState`).
  - `SnapshotPatternEvidence`: `{ path: string, detail: string }`. `path` validado como arquivo **ou** diretório (`validate_file_or_directory_path` → `PathKind::Directory`, que aceita qualquer caminho relativo canônico inclusive `"."`); `detail` não-vazio/trimado/sem `\` (já sanitizado no builder). `evidence` ordenado e sem duplicatas.
  - `contradictions: string[]`: textos sanitizados e sem posição `:linha`, ordenados e sem duplicatas, não-vazios.
  - `evidence` aqui **é o único campo chamado `evidence` permitido em `content`**, e sempre com a forma fechada `{path, detail}` (o teste de privacidade recorre ao JSON exigindo exatamente as chaves `{path, detail}` nesse caminho; nenhuma outra chave `evidence` é permitida).
- **`SnapshotCandidateModule`**: `{ name: string, path: string (Pattern), category: SnapshotCandidateCategory, epistemic_status: EpistemicStatus, needs_confirmation: bool }`.
  - `path` validado como `PathKind::Pattern`; `name` não-vazio.
  - `SnapshotCandidateCategory`: `direct`, `inferred_path`, `ambiguous`.
  - `needs_confirmation` é **sempre `true`**: construtor fixa `true` e `validate()` rejeita `false` (`InvalidField` em `"content.candidate_modules[].needs_confirmation"`).
  - Lista ordenada e sem duplicatas por `Ord` da struct (`name`, `path`, `category`, ...).
- **`SnapshotAmbiguity`**: `{ subject: string, options: string[] }`.
  - `subject` é arquivo, especificador ou nome sanitizado (texto não-vazio, **não** `PathKind::File`); `options` sanitizadas, ordenadas e sem duplicatas, itens não-vazios.
  - Não carrega `detail` prosaico nem `epistemic_status` serializado próprio — semanticamente permanece incerteza/`unknown` para decisão humana; a presença de ambiguidades gera aviso em `compatibility_with`.

### 5.4 Manifestos e workspace Cargo

- **`SnapshotManifest`**: `{ ecosystem: SnapshotManifestEcosystem, path: string (File), status: SnapshotManifestStatus, local_packages: SnapshotLocalPackage[], dependencies: SnapshotManifestDependency[] }`.
  - Lista ordenada **estritamente por `path`** (um manifesto por caminho); `path` `File`.
  - `SnapshotManifestEcosystem`: `npm` (`package.json`), `python` (`pyproject.toml`), `go` (`go.mod`).
  - `SnapshotManifestStatus`: `parsed`, `malformed`, `unsupported`. Quando `status != parsed`, o construtor adiciona às `limitations` do envelope (fora do hash, sanitizada): `"manifesto {path} com leitura {malformed|unsupported}: dependências e pacotes declarados podem estar incompletos"`. E `compatibility_with` emite aviso (seção 9.4).
  - `SnapshotLocalPackage`: `{ name: string, version: string | null, manifest_path: string (File), source_path: string (Pattern) }` (sem `evidence`). `name` não-vazio; `version` quando `Some` não-vazia/trimada; `manifest_path` `File`; `source_path` `Pattern`. Lista ordenada e sem duplicatas.
  - `SnapshotManifestDependency`: `{ source_manifest: string (File), name: string, version: string, scope: SnapshotDependencyScope, destination: SnapshotDependencyDestination, group: string | null }`. `source_manifest` `File`; `name` não-vazio; `version` sanitizada com `mask_secrets` (via texto do builder). Lista ordenada e sem duplicatas.
  - `SnapshotDependencyScope`: `runtime`, `development`, `peer`, `optional`, `optional_group`, `workspace`, `require`, `replace`, `exclude`.
  - `SnapshotDependencyDestination`: `external`, `local_workspace`.
- **`SnapshotCargoWorkspace`**: `{ packages: SnapshotWorkspacePackage[], declared_dependencies: string[] }`, de `analysis.workspace` (`null` quando ausente).
  - `SnapshotWorkspacePackage`: `{ name: string, manifest_path: string (File) }`.
  - `packages` ordenado e sem duplicatas, `manifest_path` `File`, `name` não-vazio; `declared_dependencies` ordenado e sem duplicatas.

## 6. Regras de projeção estrutural (arestas, fallbacks e ciclos)

### 6.1 `file_dependencies` e separação de estados

1. **Com `DiscoveryCandidates`** (`coverage.candidates_included = true`): `file_dependencies` vem de `candidates.observed_dependencies`, mapeando `ObservedResolution` 1:1 para `SnapshotDependencyResolution` (`Resolved`→`resolved`, `Unresolved`→`unresolved`, `External`→`external`, `Ambiguous`→`ambiguous`). `detail`, `line` e `evidence` de `ObservedDependency` são **descartados**. `resolved_path` só é copiado (normalizado `File`) quando `resolution == resolved`.
2. **Sem `DiscoveryCandidates`** (`candidates_included = false`, ex.: `analyze_run` em compliance):
   - Fallback de `file_dependencies` usa **somente** arestas de `analysis.edges` com `edge.kind == DependencyKind::Observed`, produzindo `{ source: edge.path, target: edge.to, resolution: unclassified, resolved_path: null }` (ordenado/deduplicado).
   - Nunca usa arestas `Allowed`, `Forbidden` ou `Unresolved` como dependência de arquivo — evita fingir resolução interna de arquivo que o fallback não classificou.
   - Limitação adicionada em `limitations`: `"DiscoveryCandidates ausente: file_dependencies usa fallback das arestas observadas com resolution = unclassified e não afirma resolução interna/externa"`.
   - `validate()` exige, quando `candidates_included == false`, que **todo** item de `file_dependencies` tenha `resolution == unclassified` (qualquer outro valor dá `InvalidField` em `"content.file_dependencies"`) e que as 7 listas dependentes de candidatos (`components`, `component_relations`, `integrations`, `patterns`, `candidate_modules`, `ambiguities`, `manifests`) estejam **vazias** (erro `InvalidField` em `"content.coverage.candidates_included"`). `declared_modules`, `module_dependencies` e `cargo_workspace` **continuam preenchidos** normalmente.
   - Consequência real observada nos testes: em compliance Rust puro de fixture `dependencies`, todas as arestas são de contrato (não `Observed`) → `file_dependencies` fica vazio tanto sem candidatos quanto no caminho de fallback; já em compliance TS com import relativo sem destino interno classificado como `Observed` (ex.: `./nao-existe`), o fallback produz `unclassified`, enquanto passar `DiscoveryCandidates` produz `unresolved` classificado e topologia de componentes (`compliance_observed_edges_become_unclassified_fallback_and_classified_with_candidates`).

### 6.2 `module_dependencies` vs `file_dependencies`

- `module_dependencies` projeta `analysis.edges` com `edge.kind != DependencyKind::Observed` (`Allowed`→`allowed`, `Forbidden`→`forbidden`, `Unresolved`→`unresolved`) com `from`, `to`, `kind` e `path` (caminho `edge.path` do arquivo). Não entram `line`, `detail` nem `evidence`.
- Separação epistêmica deliberada: `module_dependencies` representa relações avaliadas entre **módulos declarados no contrato** (inclusive `unresolved` para módulo); `file_dependencies` representa relações observadas entre **arquivos/especificadores** na descoberta (ou fallback explicitamente não classificado). Um não substitui o outro nem é duplicado no outro.

### 6.3 Ciclos (`SnapshotCycles`)

Todos computados com `rules::find_cyclic_components` (`pub(crate)`, exposto ao módulo `snapshot` — Tarjan iterativo determinístico usado por `dep.cycle`), que **inclui auto-laços (self-loops)**:

| Campo | Grafo de entrada | FK de membros em `validate()` |
|---|---|---|
| `file_cycles` | Adjacência construída de `file_dependencies` filtradas por `resolution == Resolved` e `resolved_path = Some` (`source -> resolved_path`) | Cada membro deve estar em `coverage.inventoried_files` (`DanglingReference` em `"content.cycles.file_cycles"`) |
| `component_cycles` | Adjacência construída de `component_relations` (`source -> target`); como `component_relations` exclui `source == target`, não surge auto-laço unitário por `component_relations` | Cada membro deve estar em `components[].id` (`DanglingReference` em `"content.cycles.component_cycles"`) |
| `module_cycles` | `rules::build_adjacency(analysis)` — apenas arestas `DependencyKind::Allowed \| DependencyKind::Forbidden` (`edge.from -> edge.to`), exatamente como `dep.cycle` (ignora `Unresolved` e `Observed`) | Não há FK obrigatória de membros em `declared_modules` (apenas `check_cycles` abaixo) |

Normalização (`normalize_cycles`): cada ciclo (componente fortemente conexo) tem membros ordenados e deduplicados, ciclos vazios são descartados e a lista de ciclos é ordenada e deduplicada.

`check_cycles` (em `validate()`) exige para as 3 listas: lista externa estritamente crescente/sem duplicatas, cada ciclo não-vazio, membros de cada ciclo em ordem estritamente crescente/sem duplicatas e não-vazios/trimados/sem `\`. Auto-laços (`["src/self.ts"]`) são válidos em `check_cycles` e ocorrem de verdade em projeto TS com auto-import (`./self`) (testado em `cycles_cover_real_file_cycles_self_loops_and_module_tarjan_without_external_noise`). Limitação explícita adicionada pelo construtor em `limitations`: `"ciclos incluem auto-laços (self-loops); file_cycles usa somente dependências de arquivo resolved com arquivo destino conhecido"`.

## 7. Cobertura, exclusões e linguagens (`SnapshotCoverage`)

### 7.1 Campos e invariantes

`SnapshotCoverage` (`deny_unknown_fields`, sem `Ord` na struct — validada campo a campo):

| Campo | Tipo | Origem / invariante exigida por `validate()` |
|---|---|---|
| `code_files_included` | `usize` | `analysis.coverage.code_files_included`. Deve ser igual a `code_files_analyzed + code_files_not_analyzed` (soma com `checked_add`; overflow vira `InvalidField` em `"content.coverage"`). |
| `code_files_analyzed` | `usize` | `analysis.coverage.code_files_analyzed`. |
| `code_files_not_analyzed` | `usize` | `analysis.coverage.code_files_not_analyzed`. |
| `partial` | `bool` | Construtor define `code_files_not_analyzed > 0`; `validate()` exige `partial == (code_files_not_analyzed > 0)`. |
| `unsupported_code_extensions` | `SnapshotExtensionCount[]` | `{ extension: string, files: usize }` agregado (soma e lowercase) de `analysis.coverage.unsupported_code_extensions` com `files > 0`. `validate()` exige ordem estritamente crescente e única por `extension`, `files > 0`, `extension` não-vazia e sem `/` ou `\`. |
| `languages` | `SnapshotLanguage[]` | Calculado no builder contando **todos** os arquivos de `inventory.files` com extensão válida (`valid_extension_key`: não-vazia e sem `/`, `\` nem `.` em nenhuma posição — `extension != "."` também consta na função, redundante com a proibição de `.` — aplicada após `to_ascii_lowercase()`), com `analyzer = analyzer_for(extension)` (extensão previamente convertida com `to_ascii_lowercase()`). Ordenado por `extension` única; `files > 0`; `analyzer` deve ser exatamente `analyzer_for(extension)` (qualquer divergência dá `InvalidField` em `"content.coverage.languages"`). |
| `skips` | `SnapshotSkipCount[]` | `{ reason: SnapshotSkipReason, count: usize, reduces_coverage: bool }` — **exatamente 6 elementos** na ordem fixa de `SnapshotSkipReason::ALL` (`default_ignored`, `excluded`, `not_included`, `symlink`, `inaccessible`, `unsupported`), cada um com `reason` na posição esperada e `reduces_coverage` igual a `reason.reduces_coverage()` (`true` **somente** para `symlink`, `inaccessible`, `unsupported`). `count` no builder conta `inventory.skipped` do motivo correspondente; em `validate()` `count` pode ser `0` (não há exigência de `count > 0`). |
| `inventoried_files` | `string[]` | `inventory.files[].path` normalizados como `File`, ordenados e deduplicados, validados `File`, **sem `size`**. Serve de universo de FK para `file_dependencies[].resolved_path` e `file_cycles`. |
| `excluded_paths` | `string[]` | `inventory.skipped` com `reason == Excluded` **ou** `reason == NotIncluded`, caminho normalizado e ordenado sem duplicatas; `validate()` valida como arquivo ou diretório relativo (`validate_file_or_directory_path`). Skips `DefaultIgnored` e redutores de cobertura não entram em `excluded_paths` (aparecem apenas em `skips`). |
| `candidates_included` | `bool` | `true` se `candidates` foi fornecido na construção (`Some`), `false` se `None`. |

`analyzer_for` (`discovery/candidates.rs:698`, tornado `pub(crate)` para reutilização pelo módulo `snapshot` — regra única compartilhada, sem duplicar tabela):
```text
"rs"                  -> Some("rust")
"ts" | "tsx" | "js" | "jsx" -> Some("typescript_javascript")
"py"                  -> Some("python")
qualquer outra        -> None
```

**Atenção à diferença entre `languages` e `unsupported_code_extensions`:**
- `languages` lista **toda extensão presente em `inventory.files`** (inclusive `md`, `json`, `toml`, `go` etc., quando inventariadas), marcando `analyzer: null` nas que não têm analisador determinístico. Para **cada** item de `coverage.languages` com `analyzer: null`, o construtor adiciona uma limitação em `StructuralSnapshot.limitations`: `"extensão '{ext}' sem analisador determinístico ({n} arquivo(s) inventariado(s)): ausência de mudança não pode ser afirmada nesta linguagem"`.
- `unsupported_code_extensions` vem especificamente de `analysis.coverage.unsupported_code_extensions` (código incluído reconhecido como código sem analisador pela camada de análise). Por isso um arquivo `.go` não incluído no `scan.include` não entra em `languages` nem em `unsupported_code_extensions`, mas aparece em `excluded_paths` e em `skips` (`not_included`).

### 7.2 `can_assert_language_unchanged(extension: &str) -> bool`

Método conservador que responde: **"este snapshot tem cobertura estrutural suficiente para sustentar a afirmação de ausência de mudança nessa extensão"**. Ele responde `false` (não arrisca afirmar ausência de mudança) em qualquer uma destas condições, nesta ordem:

1. Extensão normalizada (`trim`, remove todos os `.` iniciais, lowercase ASCII) é **vazia** ou `analyzer_for(&normalized)` é **`None`** (ex.: `go`, `rb`, `java` nunca retornam `true`).
2. Há entrada em `unsupported_code_extensions` com `extension` igual (case-insensitive) e `files > 0`.
3. **Não** existe entrada em `coverage.languages` com `extension` igual (case-insensitive), `analyzer.is_some()` **e** `files > 0`. (Logo linguagem sem nenhum arquivo inventariado no snapshot também retorna `false` — presença observada é exigida.)
4. Há caminho em `excluded_paths` cujo `to_ascii_lowercase()` termina com `".{normalized}"` (inclui tanto skips `Excluded` quanto `NotIncluded` que sejam arquivos dessa extensão).
5. Há qualquer entrada em `skips` com `reduces_coverage == true && count > 0` (um symlink não seguido, entrada inacessível ou não suportada pode ocultar arquivo daquela linguagem em qualquer diretório).

Caso contrário retorna `true`.

Consequências verificadas em testes (importantes para não ler o método de forma mais forte do que ele é):

- **Escopo padrão de descoberta sem contrato:** usa `DEFAULT_DISCOVERY_INCLUDE` (`rs`, `ts`, `tsx`, `js`, `jsx`, `py`). Na fixture `discovery_manifest_go`, `go.mod` é lido (`manifests` tem `ecosystem = go`, `path = "go.mod"`, `status = parsed`), mas `main.go` fica `NotIncluded`: aparece em `excluded_paths`, `skips` tem `not_included` com `count >= 1`, `languages` **não** contém `go`, `coverage.partial` é `false` (pois `main.go` não foi incluído na contagem de código a analisar) e `can_assert_language_unchanged("go") == false` (`go_manifest_fixture_reads_go_mod_but_default_discovery_scope_skips_go_files`). Ler manifesto Go **não** significa analisar Go.
- **Com contrato incluindo `**/*.go` (fixture temporária `go-rs` com `src/lib.rs` e `src/tool.go`):** `languages` contém `go` com `analyzer: null`, `partial == true` e `code_files_not_analyzed == 1`, `go` aparece em `unsupported_code_extensions`; `can_assert_language_unchanged("go") == false`, enquanto `can_assert_language_unchanged("rs") == true` — `partial` causado por **outra** extensão sem analisador não contamina a afirmação sobre `.rs`, desde que `.rs` esteja presente com analisador, sem exclusões `.rs` em `excluded_paths` e sem skips redutores de cobertura (`unsupported_language_does_not_assert_absence_of_change_but_rs_can`).
- Exclusão explícita por arquivo (`scan.exclude = ["src/excluded.rs"]`) coloca `src/excluded.rs` em `excluded_paths` e faz `can_assert_language_unchanged("rs") == false` (testado logo em seguida no mesmo teste).
- **Limite conhecido do método (declarado, não oculto):**
  - Só detecta exclusões em `excluded_paths` cujo **próprio caminho** termine com `.{ext}`. Exclusão de um **diretório inteiro** (ex.: `scan.exclude` excluindo `src/legacy` como diretório) registra `src/legacy` em `excluded_paths` (mudando `content.coverage` e portanto `content_hash`), mas não termina com `.rs` e portanto não desliga `can_assert_language_unchanged("rs")` por esse critério do sufixo. Além disso, como em `validate()` a FK não exige que `content` derive de um inventário real, o método só deve ser aplicado a snapshots construídos por `from_discovery_report`/`from_analysis` e validados com `ensure_valid_hash`/`from_json`.
  - Mesmo retornando `true`, ele fala de **cobertura de varredura/analisador para a extensão**, não de completude semântica do parser (ver limitações da seção 12).

## 8. Proveniência Git (`SnapshotProvenance`) — dado externo, nunca confundido com conteúdo

A proveniência é **opcional** (`provenance: SnapshotProvenance | null` no envelope) e fica **fora de `content_hash`**. Na **12.1 não há leitor Git**: nenhum código do módulo abre `.git`, executa `git` ou lê `HEAD`/index. Os dados chegam prontos via `SnapshotOptions::provenance` (ou via JSON em `from_json`); a coleta local somente leitura de objetos/refs/estado Git pertence à **fase 12.3**.

### 8.1 Variantes e formato JSON

`SnapshotProvenance` (`#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields")]`):

- **`Commit`** (`kind = "commit"`):
  ```json
  { "kind": "commit", "commit_oid": "<40|64 hex minúsculo>", "tree_oid": "<40|64 hex minúsculo>", "parent_oids": [], "local_ref": null }
  ```
  - Semântica exigida: snapshot da **árvore imutável** daquele commit (`tree_oid` exatamente analisada). Nunca usar esta variante para working tree com alterações não commitadas.
  - `parent_oids` vazio representa commit raiz (válido). A ordem declarada é preservada (primeiro pai de merge importa); duplicatas são proibidas.
  - O construtor **não** adiciona limitação extra de proveniência para `Commit` (`provenance_limitation` retorna `None` para `Commit` e `None`); a responsabilidade de analisar exatamente a árvore do commit recai sobre o chamador (ver ressalva de verificação abaixo).

- **`WorkingTree`** (`kind = "working_tree"`):
  ```json
  {
    "kind": "working_tree",
    "base_commit_oid": "<40|64 hex minúsculo>" ,
    "base_tree_oid": null,
    "local_ref": "main",
    "state": { "status": "dirty", "staged_paths": ["src/a.rs"], "unstaged_paths": ["src/b.rs"], "untracked_paths": ["notes/tmp.rs"] }
  }
  ```
  (Em `WorkingTree`, `base_commit_oid` pode ser `null` em repositório sem commit e `base_tree_oid` pode ser `null` quando desconhecido.)
  - `state` é `WorkingTreeState` (`tag = "status"`):
    - `Clean` (`{"status":"clean"}`): **não possui listas**.
    - `Dirty` (`{"status":"dirty","staged_paths":[...],"unstaged_paths":[...],"untracked_paths":[...]}`): exige **ao menos uma** das três listas não vazia. Se as três forem vazias, `validate()` retorna `InvalidProvenance` ("use clean para árvore limpa") — impossível representar árvore limpa como `dirty` vazio ou misturar tags.
  - Separação `staged_paths` / `unstaged_paths` / `untracked_paths`: o mesmo arquivo pode aparecer em `staged_paths` e `unstaged_paths` simultaneamente (edições parcialmente estagiadas são reais); cada lista individualmente deve estar ordenada, sem duplicatas e com caminhos relativos `PathKind::File` (`\` em `from_json` é rejeitado por `InvalidField` no campo `provenance.staged_paths`/`unstaged_paths`/`untracked_paths`).
  - Limitações adicionadas pelo construtor em `StructuralSnapshot.limitations` (fora do hash, ordenadas/deduplicadas):
    - `WorkingTree` `clean`: `"proveniência do working tree limpo: conteúdo corresponde à base informada, não necessariamente auditada via objeto Git nesta fase"`.
    - `WorkingTree` `dirty`: `"proveniência de working tree sujo: content inclui alterações ainda não commitadas (staged/unstaged/untracked) e não deve ser atribuído ao último commit"`.

### 8.2 Regras de OID, `local_ref`, construtor vs `from_json`

- **Formato de OID (`check_oid`):** comprimento **40** (SHA-1) ou **64** (SHA-256) caracteres, todos `0-9` ou `a-f` (**hex minúsculo**). Qualquer outro formato (curto, maiúsculo em `from_json`, não hex) retorna `SnapshotError::InvalidOid { field, value }` com `field` exato (`"provenance.commit_oid"`, `"provenance.tree_oid"`, `"provenance.parent_oids"`, `"provenance.base_commit_oid"`, `"provenance.base_tree_oid"`). `content_hash` é validado separadamente (64 hex minúsculos em `InvalidField("content_hash")`).
- **`local_ref` (`validate_local_ref`):** quando `Some`, não pode ser vazia, nem ter `value.trim() != value`, nem conter qualquer whitespace (`chars().any(char::is_whitespace)`) ou caractere de controle. Violação retorna `InvalidProvenance`.
- **Construtor (`normalize_provenance`, chamado dentro de `from_analysis` antes de `validate()`):**
  - Converte todos os OIDs presentes (`commit_oid`, `tree_oid`, `parent_oids`, `base_commit_oid`, `base_tree_oid`) para lowercase ASCII (aceita entrada do chamador em caixa alta).
  - Faz `trim` em `local_ref` quando `Some` (depois `validate_local_ref` ainda rejeita whitespace interno).
  - Em `Dirty`, converte `\`→`/` e ordena/deduplica `staged_paths`, `unstaged_paths` e `untracked_paths`.
  - **Não** ordena `parent_oids` (só lowercase).
  - Como `provenance` fica fora de `content`, nada disso afeta `content_hash` — o teste confirma que mudar `captured_at`, `provenance` (limpa/suja/commit) ou `extra_limitations` **não** muda `content_hash`, enquanto o JSON completo muda.
- **`from_json` e `validate()` (leitura de JSON externo) NÃO normalizam:** exigem a forma canônica já pronta. OID com letra maiúscula → `InvalidOid`; `local_ref` com espaço nas pontas → `InvalidProvenance`; listas de `Dirty` fora de ordem, com duplicatas, com `\` ou contendo `..`/caminho absoluto → `InvalidField` (não são silenciosamente reordenadas, pois alterar `provenance` não muda `content_hash`, mas mudaria o JSON canônico esperado). Testado em `commit_provenance_preserves_parent_order_normalizes_case_and_accepts_root_commit`, `working_tree_clean_and_dirty_are_distinct_and_never_attribute_dirty_to_commit` e `invalid_provenance_combinations_and_oids_are_rejected_explicitly`.

**Ressalva de verificação (transparência sobre o que a 12.1 garante):** como a 12.1 não lê objetos Git, `validate()`/`from_json` **não** verificam matematicamente que o `content` corresponde ao `tree_oid`/`commit_oid` informado. Para garantir que snapshot de `Commit` descreve a árvore imutável (sugestão técnica do plano), o chamador (na 12.3+) deve construir o `content` a partir da árvore extraída localmente do objeto Git correspondente, e não do diretório de trabalho sujo. Na 12.1, o modelo garante a **separação estrutural** (metadados fora de `content_hash`, impossibilidade de `dirty` vazio, ressalvas obrigatórias em `WorkingTree`, distinção rígida `Commit` vs `WorkingTree`), e deixa a prova de correspondência com o objeto Git explicitamente fora do escopo da fase.

## 9. Validação, serialização, erros e compatibilidade

### 9.1 Variantes de `SnapshotError`

Enum público (`Debug, Clone, PartialEq, Eq`, implementa `Display` e `std::error::Error`, sem `source` encadeado):

| Variante | Campos | Quando ocorre |
|---|---|---|
| `InvalidFormat` | `{ message: String }` | Texto não é JSON sintaticamente válido ou não é um objeto JSON no topo (passo 1 de `from_json`). |
| `UnsupportedSchemaVersion` | `{ found: u64, supported: u32 }` | `schema_version` inteiro não negativo mas diferente de `1` (passo 2 de `from_json` antes do parse tipado; também em `validate()` quando `self.schema_version != 1`). |
| `UnknownOrInvalidField` | `{ message: String }` | Chave extra em variante conhecida de enum com tag (pré-checagem `ensure_exact_keys_in_tagged_enums`), ou falha de `serde_json::from_value` tipado: chave desconhecida em struct com `deny_unknown_fields`, campo obrigatório ausente (inclusive `null` omitido), tipo incompatível, variante de enum inexistente, tag desconhecida. |
| `InvalidField` | `{ field: String, reason: String }` | Campo conhecido viola invariante semântica, de caminho, canonicalização/ordenação, política epistêmica, redação fixa, cobertura ou coerência de `project.id`/`file_dependencies`/`contract`/etc. `field` traz caminho lógico (`"content.components[0].paths"`, `"project.root"`, `"schema_version"`, etc.). |
| `InvalidOid` | `{ field: String, value: String }` | OID fora de hex minúsculo de 40 ou 64 caracteres. |
| `InvalidProvenance` | `{ reason: String }` | `Dirty` com as 3 listas vazias, `parent_oids` duplicado ou `local_ref` inválida. |
| `DanglingReference` | `{ field: String, id: String }` | FK interna quebrada: `components[].parent` ausente, `component_relations` endpoint inexistente, `file_dependencies[].resolved_path` fora de `inventoried_files`, membro de `component_cycles` fora de `components` ou de `file_cycles` fora de `inventoried_files`. |
| `UnsupportedMode` | `{ mode: String }` | Construção com `ExecutionMode::Checkup` (`mode: "checkup"`). |
| `ContentHashMismatch` | `{ computed: String, declared: String }` | `content_hash` declarado difere de `compute_content_hash(&self.content)` (formato de 64 hex já conferido antes em `validate()`). |
| `IncompatibleSnapshots` | `{ reasons: Vec<String> }` | `ensure_compatible_with` encontrou um ou mais `blockers` em `compatibility_with` (`reasons == report.blockers`, na mesma ordem fixa). |
| `Serialization` | `{ message: String }` | Falha interna de `serde_json` ao serializar `content` (`compute_content_hash`) ou o snapshot (`to_json`). |

### 9.2 Ordem exata de `from_json`, `to_json` e `validate`

`StructuralSnapshot::from_json(json: &str)` executa **nesta ordem obrigatória** (testado em `from_json_checks_schema_version_before_unknown_fields_and_hash`, `from_json_rejects_malformed_or_non_object_json_and_bad_schema_version_types` e `from_json_runs_full_validate_before_content_hash_comparison`):

1. **Formato bruto:** `serde_json::from_str::<serde_json::Value>(json)`. Falha de sintaxe → `InvalidFormat`. Se o valor não for objeto JSON (`Value::as_object()` = `None`) → `InvalidFormat`.
2. **`schema_version` antes do parse tipado:**
   - `schema_version` ausente → `InvalidField { field: "schema_version", reason: "campo obrigatório ausente" }`.
   - `schema_version` presente mas não representável por `as_u64()` (string, `null`, negativo, booleano, etc.) → `InvalidField` (`"schema_version deve ser inteiro não negativo"`).
   - `version != SNAPSHOT_SCHEMA_VERSION` (`1`) → `UnsupportedSchemaVersion { found: version, supported: 1 }`. Isso garante que JSON de versão futura (mesmo cheio de campos novos desconhecidos ou `content` com hash divergente) receba `UnsupportedSchemaVersion`, nunca `UnknownOrInvalidField` enganoso nem validação parcial silenciosa.
3. **Chaves exatas em enums com tag interna + parse tipado:**
   - `ensure_exact_keys_in_tagged_enums(&value)?` (fecha a lacuna de variantes unitárias `missing`/`clean`; erro `UnknownOrInvalidField`).
   - `serde_json::from_value::<StructuralSnapshot>(value)` com `deny_unknown_fields` → erro mapeado para `UnknownOrInvalidField { message }`.
   - `from_json` **não** reordena vetores nem normaliza OIDs/`local_ref`/caminhos: a forma canônica deve vir no JSON.
4. **`snapshot.validate()?`** — todas as invariantes semânticas, caminhos, OIDs, ordenação estrita, FKs, mapeamentos epistêmicos, regras de cobertura, `candidates_included` e redações fixas (inclui `self.schema_version == 1` novamente, `content_hash` com formato 64 hex minúsculos, `project.id` coerente). Roda **antes** de comparar hash: um JSON com `content` adulterado que viola invariante (ex.: FK quebrada, `unresolved` com `resolved_path`, epistêmico incoerente) falha com o erro da invariante (`DanglingReference`/`InvalidField`/`InvalidProvenance`/`InvalidOid`), e não com `ContentHashMismatch` (testado).
5. **`snapshot.ensure_valid_hash()?`** — recomputa `compute_content_hash(&snapshot.content)` e compara com `snapshot.content_hash`; divergência → `ContentHashMismatch { computed, declared }`. Só retorna `Ok(snapshot)` se as 5 etapas passarem.

`StructuralSnapshot::to_json(&self)` executa `self.validate()?` → `self.ensure_valid_hash()?` → `serde_json::to_string(self)` (erro mapeado para `Serialization`). Ou seja: adulterar `content` em memória sem atualizar `content_hash` faz `to_json()` falhar com `ContentHashMismatch` (testado em `tampering_content_without_rehashing_fails_to_json_and_from_json`).

Nota de API: como `StructuralSnapshot` implementa `serde::Serialize`, chamadas diretas a `serde_json::to_string(&snapshot)` em Rust compilam e **contornam** `validate()`/`ensure_valid_hash()`. A API oficial de exportação é **`snapshot.to_json()`**, e a leitura oficial é **`StructuralSnapshot::from_json()`**. Consumidores que receberem `serde_json::Value` de outra origem devem passar por `from_json` (ou `validate()` + hash).

Escopo de `validate()` (e por que não basta): `validate()` verifica coerência **interna** do documento, não reexecuta os analisadores nem lê disco/Git/SQLite. Alguém que monte manualmente um `SnapshotContent` falso porém internamente consistente e calcule `compute_content_hash` consegue gerar JSON que passa em `from_json`. Portanto `content_hash` fornece **integridade contra corrupção/edição não acompanhada de rehash e identidade determinística de conteúdo**, **não autenticidade/assinatura do produtor**.

### 9.3 `compatibility_with` vs `ensure_compatible_with`

- `compatibility_with(&self, other) -> CompatibilityReport` é **puro e infalível**: não chama `validate()` nem `ensure_valid_hash()`. Produz `blockers` e `warnings` em ordem determinística fixa de código (não alfabética).
- `ensure_compatible_with(&self, other) -> Result<Vec<String>, SnapshotError>` executa na ordem:
  1. `self.validate()?` → 2. `other.validate()?` → 3. `self.ensure_valid_hash()?` → 4. `other.ensure_valid_hash()?` → 5. `let report = self.compatibility_with(other)`.
  - Se `report.is_compatible()` (`blockers.is_empty()`), retorna `Ok(report.warnings)` (avisos **não** bloqueiam).
  - Caso contrário retorna `Err(SnapshotError::IncompatibleSnapshots { reasons: report.blockers })` (`reasons` contém exatamente `report.blockers`, sem `warnings` dentro de `reasons`).
  - Consequência da ordem (testada): `schema_version = 2` em struct validada dá `UnsupportedSchemaVersion` (não `IncompatibleSnapshots`); hash adulterado dá `ContentHashMismatch`; `project.id` adulterado isoladamente (sem recomputar `project_id_for`) dá `InvalidField` antes da comparação.

**Bloqueios (`blockers`) — 8 regras fixas, nesta ordem de avaliação:**

| # | Condição | Mensagem em `blockers` |
|---|---|---|
| 1 | `self.schema_version != other.schema_version` | `"schema_version difere ({a} vs {b})"` |
| 2 | `self.engine.name != other.engine.name` | `"motor difere ({a} vs {b})"` |
| 3 | `self.engine.version != other.engine.version` | `"versão do motor/analisadores difere ({a} vs {b}): diff automático bloqueado"` (política conservadora: qualquer bump de versão do motor bloqueia diff automático, porque parsers/analisadores podem ter mudado cobertura) |
| 4 | `self.project.id != other.project.id` | `"identidade do projeto difere ({a} vs {b})"` |
| 5 | `self.project.name != other.project.name` | `"nome do projeto difere ({a} vs {b})"` |
| 6 | `self.project.root != other.project.root` | `"raiz relativa do projeto difere ({a} vs {b})"` |
| 7 | `self.content.mode != other.content.mode` | `"modo difere ({a:?} vs {b:?})"` (`Discovery` vs `Compliance` no `Debug` do enum) |
| 8 | `self.content.contract != other.content.contract` | `"estado ou versão de schema do contrato difere"` |

Não são bloqueios: diferença de `captured_at`, `provenance`, `limitations`, `content_hash` (é esperado que conteúdo mude para haver diff!) ou `content.coverage` (cobertura diferente gera avisos ou aviso via hash, não bloqueio cego — desde que schema/motor/projeto/modo/contrato sejam os mesmos).

**Avisos (`warnings`) — 9 regras (4 e 5 podem emitir múltiplas entradas, uma por extensão afetada, em ordem crescente de `extension` por causa de `BTreeMap`):**

1. Se `self` ou `other` têm `coverage.partial == true`: `"cobertura parcial em pelo menos um snapshot"`.
2. Se `unsupported_code_extensions` não está vazio em pelo menos um: `"há extensões de código sem analisador em pelo menos um snapshot: ausência de mudança não pode ser afirmada nessas linguagens"`.
3. Se o conjunto de chaves (`extension`) de `coverage.languages` difere entre os dois: `"conjunto de extensões inventariadas difere entre os snapshots"`.
4. Para cada `extension` presente nos dois com `analyzer` diferente (em ordem `BTreeMap`): `"analisador disponível para a extensão '{ext}' difere entre os snapshots"`.
5. Para cada `extension` presente nos dois com `files` diferente (em ordem `BTreeMap`): `"quantidade de arquivos inventariados da extensão '{ext}' difere entre os snapshots"`.
6. Se algum skip tem `reduces_coverage == true && count > 0` em pelo menos um: `"há entradas não varridas que reduzem cobertura (symlink/inacessível/não suportado) em pelo menos um snapshot"`.
7. Se `coverage.candidates_included == false` em pelo menos um: `"DiscoveryCandidates ausente em pelo menos um snapshot: topologia, integrações, padrões e resolução de arquivo estão incompletos"`.
8. Se algum manifesto tem `status != parsed` em pelo menos um: `"há manifestos malformed ou unsupported em pelo menos um snapshot"`.
9. Se `ambiguities` não está vazio em pelo menos um: `"há ambiguidades de descoberta pendentes em pelo menos um snapshot"`.

Mudanças de contagem em skips de escopo (`default_ignored`, `excluded`, `not_included` — cujo `reduces_coverage` é `false`) **não** geram aviso adicional em `compatibility_with` além dos avisos de baseline aplicáveis (testado: `warnings == baseline_warnings`); elas continuam alterando `content.coverage` e portanto `content_hash`, preservando rastreabilidade sem alarme redundante.

## 10. Política epistêmica e de não aprovação

O snapshot separa **fato estrutural observado no subconjunto analisado**, **hipótese sustentada por sinais** e **incerteza/ambiguidade**. Seis mapeamentos são aplicados pelo construtor (`build.rs`) e **reverificados obrigatoriamente** por `validate()` — adulterar qualquer `epistemic_status` (e até recomputar o hash) faz `validate()` falhar com `InvalidField` no campo correspondente (testado individualmente em `all_six_epistemic_mappings_are_enforced_by_validate`):

| Alvo (`content...`) | Condição de entrada | `epistemic_status` obrigatório | Campo em erro de `validate()` |
|---|---|---|---|
| 1. Componente (`components[].epistemic_status`) | `origin == "declared_package"` / `origin == "inferred_directory"` | `observed` (limite de pacote declarado em manifesto) / `probable` (agrupamento inferido por diretório) | `content.components[{i}].epistemic_status` |
| 2. Evidência de papel (`components[].role_evidence[].epistemic_status`) | `role == "unknown"` **ou** `confidence == "undetermined"` / demais casos | `unknown` / `probable` (**papel sugerido nunca é `observed`**) | `...role_evidence.epistemic_status` |
| 3. Responsabilidade de diretório (`components[].directory_responsibilities[].epistemic_status`) | `confidence == "undetermined"` **ou** `candidates` vazio / demais casos | `unknown` / `probable` (**responsabilidade nunca é `observed`**) | `...directory_responsibilities.epistemic_status` |
| 4. Padrão arquitetural (`patterns[].epistemic_status`) | `state` `observed` / `possible` / `not_enough_evidence` | `observed` / `probable` / `unknown` | `content.patterns[].epistemic_status` |
| 5. Módulo candidato (`candidate_modules[].epistemic_status` + `needs_confirmation`) | `category == "ambiguous"` / `direct` ou `inferred_path` | `unknown` / `probable`; e `needs_confirmation` **sempre `true`** (`false` → `InvalidField` em `...needs_confirmation`) | `content.candidate_modules[].epistemic_status` e `...needs_confirmation` |
| 6. Integração (`integrations[].epistemic_status`) | `state` `matched` ou `external` / `probable` / `unresolved`, `ambiguous` ou `needs_review` | `observed` / `probable` / `unknown` | `content.integrations[].epistemic_status` |

Notas de interpretação essenciais:
- `observed` em **componente** significa que o **limite/unidade** vem de manifesto declarado (`declared_package`); não significa que o papel funcional do componente é certeza (por isso `role_evidence` e `roles` ficam em `probable`/`unknown`).
- `observed` em **padrão** (`state == "observed"`, vários tipos de evidência convergiram no detector `architecture_patterns.rs`) é **hipótese observada de padrão arquitetural**, nunca conformidade aprovada. O comentário de schema e as `limitations` do envelope repetem isso.
- `observed` em **integração** com `state = "external"` significa que o literal de URL externa foi sintaticamente observado (ex.: chamada HTTP literal para `https://api.exemplo.com/x`), não que dependência externa foi aprovada.
- `ambiguities` não recebe `epistemic_status` (seu próprio tipo representa conflito pendente) e dispara aviso em `compatibility_with`.
- Limitações fixas inseridas em `StructuralSnapshot.limitations` pelo construtor (além das derivadas):
  - `"snapshot descreve arquitetura observada dentro da cobertura dos analisadores; não aprova arquitetura nem substitui contrato"`
  - `"ciclos incluem auto-laços (self-loops); file_cycles usa somente dependências de arquivo resolved com arquivo destino conhecido"`
  - `"documentação, trechos literais de código, tamanhos de arquivo e números de linha são omitidos do snapshot por privacidade e estabilidade"` (originada em `build_content`)

## 11. Privacidade, mascaramento e integrações (`sanitize.rs` e `build.rs`)

### 11.1 Ausência estrutural de campos sensíveis (`content`)

O teste `documentation_excerpts_duplicate_lines_and_raw_evidence_never_enter_snapshot` (executado também sobre a matriz de fixtures em `fixture_matrix_covers_real_analyzers_roundtrip_and_canonical_content` via `assert_no_raw_payload_keys`) verifica recursivamente o JSON:

- **Chaves proibidas em qualquer lugar de `content`:** `line`, `documentation`, `duplicate_lines`, `chunks`, `evidence_text`, `evidence` (exceto exatamente `patterns[].evidence`), `detail` (exceto exatamente `patterns[].evidence[].detail` e em formato `{path, detail}`), e chaves de texto prosaico de evidência. (`role_evidence` é permitido, mas é array de objetos `{role, confidence, epistemic_status}` tipados, sem `detail`/`evidence` internos.)
- `DiscoveryCandidates.documentation` (inventário local de documentos e seus trechos mascarados) **não tem nenhum campo correspondente** em `SnapshotContent` nem em `StructuralSnapshot` — nem trecho, nem título de seção, nem conteúdo integral. Não é coletado.
- `Inventory`/`Analysis` `size` de arquivo e `line`/`evidence` de arestas não são copiados: adicionar/remover **linhas em branco e comentários neutros** em arquivos Rust, TS e Python (fixture `discovery_rust_no_contract` `src/lib.rs`, `discovery_ts_no_contract` `web/app.ts`, `discovery_python_no_contract` `script.py` e compliance `dependencies` `crates/application/src/lib.rs`) desloca os números de linha das arestas posteriores (`max(edge.line)` aumenta — comprovado no teste), mas produz **o mesmo `StructuralSnapshot` inteiro, mesmos IDs e mesmo `content_hash`** (`blank_lines_and_neutral_comments_do_not_change_hash_ids_or_module_edges`). Mesma imunidade de IDs para ordem de arquivos (`project_component_and_relation_ids_ignore_lines_and_file_order`).

### 11.2 Alvos de integração (`build_integration` e `validate()`)

- **`tauri_invoke` com `state == "needs_review"`:**
  - Expressão dinâmica (não literal): `target` é substituído pelo marcador fixo `DYNAMIC_EXPRESSION_PLACEHOLDER` = `"<expressão dinâmica>"`. A expressão crua **nunca** entra em `content`.
  - Argumento de tipo genérico ambíguo (`invoke<T...` cujo fechamento de `>` não é determinístico — `push_ambiguous_invoke` em `discovery/integrations.rs`): `observation.target` é `"argumento de tipo ambíguo"`, e o snapshot preserva exatamente `"argumento de tipo ambíguo"` (rótulo fixo, nunca a expressão crua). Se o valor original fosse `"argumento de tipo ambíguo"` mas vier de outro caminho, o construtor só usa esse rótulo quando `observation.target == "argumento de tipo ambíguo"` (senão usa `<expressão dinâmica>`).
  - `validate()` exige que `target` de `tauri_invoke` `needs_review` seja **exatamente** um desses dois valores (`"<expressão dinâmica>"` ou `"argumento de tipo ambíguo"`); qualquer expressão literal ali é rejeitada com `InvalidField` em `"content.integrations[].target"`.
- **`http_call` com `state == "needs_review"`:** `target` é fixado em `DYNAMIC_URL_PLACEHOLDER` = `"<URL dinâmica>"`, exigido identicamente por `validate()`.
- **`http_route` e `http_call` (quaisquer estados):** `target` passa por `strip_url_query` (`sanitize.rs`), que corta no primeiro `?` ou `#` (`target[..cut].trim()`), removendo query strings (que podem carregar tokens/senhas e são voláteis) e fragmentos. `validate()` rejeita qualquer `?` ou `#` remanescente em `target` de `http_route`/`http_call` (`InvalidField` em `"content.integrations[].target"`). Testado em `http_targets_strip_query_and_fragment_and_validate_forbids_them`.
- **Comandos `invoke` literais conhecidos** (ex.: `"known_command"`, com estado `matched`/`unresolved`/`ambiguous` conforme o núcleo classificou) **não são mascarados**: são nomes de comando parte da arquitetura de integração observada. Somente expressões dinâmicas/ambíguas são redigidas. Limitações originais de `integrations.rs` que citavam expressões dinâmicas entre aspas simples passam por `redact_quoted_expressions` em `sanitize_text` (viram `'<expressão oculta>'`) quando sanitizadas para `StructuralSnapshot.limitations`.

### 11.3 `sanitize_text(text, absolute_root)` — pipeline determinístico (sem regex, sem IA)

Ordem exata em `sanitize.rs:135`:

1. **`mask_secrets`** (`crate::ai_context::mask_secrets`, heurística já usada no núcleo): mascara padrões como atribuições sensíveis (`api_key = ...`, `token: ...`), `Bearer ...`, chaves AWS, blocos `PRIVATE KEY`, `usuario:senha@` em URL (substituindo por marcadores como `[valor oculto]`). Os trechos de `DiscoveryCandidates.documentation` já trazem `mask_secrets` da origem, e nem chegam ao snapshot. `.replace('\n', " ")` elimina quebras de linha.
2. **Remoção da raiz absoluta (`replace_root_variants`):** monta 4 variantes de `root` (com `/` no lugar de `\`, sem prefixo `//?/`, nativa, nativa sem `\\?\`), remove vazias e `"."`, ordena da mais longa para a mais curta (desempate lexicográfico) e substitui cada ocorrência por `"."`. Caminhos internos passam a começar com `./` em frases de limitação, sem drive/pasta de usuário.
3. **Redação de expressões dinâmicas entre aspas (`redact_quoted_expressions`):** trechos `'...'` cuja última palavra anterior (separada por espaço) seja exatamente `"expressão"` ou `"dinâmica"` são substituídos por `'<expressão oculta>'` (cobre `"expressão '{expr}'"`, `"expressão dinâmica '{expr}'"`, `"URL dinâmica '{expr}'"`).
4. **Remoção de posições `:linha` (`strip_line_positions`):** encontra `:` seguido de um ou mais dígitos ASCII; volta no token até espaço/`(`/`[` e só remove os `:dígitos` quando o token prefixo **não contém `://`** e (contém `.` **ou** contém `/` **ou** é composto só de dígitos), **e** o caractere logo após os dígitos não é `/`. Assim:
   - Remove `src/lib.rs:12` (e o segundo `:coluna` em `:12:3`, pois após remover o primeiro resta token com `.` seguido de `:3`), `main.rs:44` etc.
   - Preserva `http://host:8080/api` (`token` contém `://` **e** próximo char é `/`) e `manifest:foo` (sem dígitos).
5. **Redação de caminhos absolutos remanescentes (`redact_absolute_tokens`):** para cada token separado por espaço (desconsiderando prefixos de pontuação `(`, `[`, `"`, `'`), se após normalizar `\`→`/` começar com drive Windows `X:/` (letra ASCII + `:` + `/` com 3+ bytes) ou UNC `//` seguido de alfanumérico, o token inteiro vira `<caminho-absoluto-oculto>`.
6. **Normalização final:** caracteres de controle viram `' '`, `\` vira `/`, e o texto é recolapsado com `split_whitespace().collect::<Vec<_>>().join(" ")` (resultado sem espaços nas pontas, sem `\`, sem controles, sem `\n`).

`StructuralSnapshot.limitations` recebe `analysis.limitations`, `candidates.limitations`, `candidates.component_topology.limitations`, limitações de manifestos e `options.extra_limitations` — todas passadas por `sanitize_text(item, Some(&inventory.root))`, mais as mensagens fixas derivadas já descritas — e no final é `sort()` + `dedup()` + remoção de strings vazias. Também campos textuais de conteúdo (`target` de `file_dependencies`, `from`/`to` de `module_dependencies`, `specifier`/`base_name` de `external_packages`, `subject`/`options` de `ambiguities`, `detail`/`contradictions` de `patterns`, `version` de dependências de manifesto etc.) passam por `nonempty_text`/`sanitize_text` no builder.

**Limite honesto do mascaramento:** `mask_secrets` e as redações de texto são **heurísticas determinísticas**, não prova formal de que toda string arbitrária esteja livre de qualquer credencial malformada ou segredo sem padrão. Identificadores arquiteturais (nomes de pacotes, especificadores de import, URLs literais sem query/fragmento, nomes de módulos) permanecem por necessidade estrutural. O snapshot deve permanecer **local por padrão** e revisado antes de qualquer compartilhamento externo.

## 12. Modos, contrato e compatibilidade de versões (resumo operacional)

| `ExecutionMode` (Rust) | `ContractStatus` (Rust) | Resultado em `content.mode` / `content.contract` | Observação |
|---|---|---|---|
| `Discovery` | `Missing` | `discovery` / `{"status":"missing"}` | Descoberta sem contrato (`discover_project` sem `auditor.toml`); `file_dependencies` classificadas quando há candidatos. |
| `Discovery` | `Present { schema_version }` | `discovery` / `{"status":"present","schema_version":N}` | `discover_run` / `discover_project` com contrato presente e válido: continua descoberta (não aplica `findings` de conformidade), mas `contract` presente entra em `content` e bloqueia comparação com snapshot `missing` ou de outro `schema_version` de contrato. |
| `Compliance` | `Present { schema_version }` | `compliance` / `{"status":"present","schema_version":N}` | Típico de `analyze_run` com `auditor.toml` válido. Com `candidates: None` (padrão do pipeline `analyze_run`), gera fallback `unclassified` + listas de candidatos vazias e aviso `"DiscoveryCandidates ausente..."` em `compatibility_with`; passando `Some(&DiscoveryCandidates)` construído externamente, preenche topologia/resoluções completas. |
| `Compliance` | `Missing` | `compliance` / `{"status":"missing"}` | Combinação tipada aceita por `from_analysis` e testada (`compliance_with_missing_contract_and_discovery_with_present_contract_are_supported`) para quem monta `analysis` manualmente; o comando `audit` normal do núcleo usa descoberta quando o contrato está ausente e trata TOML inválido como **erro explícito** (nunca gera snapshot silenciosamente a partir de contrato inválido). |
| `Checkup` | qualquer | **erro** `UnsupportedMode { mode: "checkup" }` | Check-up não gera snapshot estrutural. JSON com `"mode": "checkup"` falha em `from_json` com `UnknownOrInvalidField` (pois `SnapshotMode` só tem `discovery` e `compliance`). |

Detecção de diferenças de parser/schema/motor:
- Mudança de formato do JSON do snapshot → nova `SNAPSHOT_SCHEMA_VERSION` (`schema_version` no envelope). `from_json` rejeita qualquer versão `!= 1` com `UnsupportedSchemaVersion` **antes** de tentar interpretar o restante. Não há leitura tolerante nem migração automática silenciosa.
- Mesma versão de schema mas versão do motor (`engine.version` = `CARGO_PKG_VERSION`) diferente → `compatibility_with` marca `blockers` (`versão do motor/analisadores difere...`) e `ensure_compatible_with` retorna `IncompatibleSnapshots`, impedindo diff automático que confunda mudança de parser com mudança de arquitetura.
- Mesmo motor/schema/projeto, mas escopo de contrato, modo ou presença de contrato diferentes → bloqueio (`content.mode`/`content.contract`).
- Mesmo motor/schema/projeto/modo/contrato, mas cobertura diferente (extensões, analisadores, contagens por extensão, cobertura parcial, extensões sem analisador, skips que reduzem cobertura, ausência de `DiscoveryCandidates`, manifestos `malformed`/`unsupported`, ambiguidades) → **permitido** por `compatibility_with`/`ensure_compatible_with`, porém com `warnings` explícitos que a fase 12.4 (comparação) e 12.7 (relatório) deverão exibir junto a qualquer comparação. Alterações em `content.coverage` também mudam `content_hash`, sinalizando que o conteúdo+cobertura não é idêntico.

## 13. Limitações conhecidas e adiamentos formais (sem mascarar)

1. **Item 3 de `E11.18` — rótulo `(externa)` de `src/domain.rs -> infra` com `src/infra.rs` presente:** segue **formalmente adiado** por decisão explícita (`E11.18`), **não corrigido nem declarado resolvido** pela 12.1. Aquele rótulo `(externa)` pertence à montagem de contexto para IA (`code:dep`); o snapshot não consome esse texto de prompt. No snapshot:
   - `file_dependencies` preserva `resolution` tipada de `ObservedDependency` (`resolved`, `unresolved`, `external`, `ambiguous`) sem converter `unresolved` ou `ambiguous` em `external`;
   - `module_dependencies` preserva `allowed`/`forbidden`/`unresolved` sem transformar `unresolved` em externo;
   - `external_packages` usa `analysis.external_packages` com estados explícitos (`builtin`, `declared`, `unconfirmed`, `workspace_local`), sem fundir pacote externo com aresta interna não resolvida.
   - Ainda assim, classificações upstream (`analysis`/`candidates`) **não** são auditadas/corrigidas pela 12.1; se uma origem classificar algo incorretamente dentro da lógica existente, o snapshot preserva a observação classificada e sua ressalva de cobertura, em vez de inventar uma regra nova.
2. **Cobertura sintática limitada dos analisadores (subconjunto real):** Rust cobre `mod`, `use` de topo, `crate::`/`self::`/`super::`, caminhos qualificados declarados e `path` locais de dependências, mas não `use` dentro de corpos de função, macros complexas, código gerado ou nomes montados em runtime. TS/JS e Python cobrem imports estáticos reconhecidos, não imports dinâmicos/arbitrários em runtime. Integrações cobrem literais `invoke`, `#[tauri::command]`, chamadas CLI literais e rotas/chamadas HTTP literais reconhecidas; expressões dinâmicas viram `needs_review` (com `epistemic_status = unknown`). **Ausência de relação no snapshot não prova ausência de acoplamento real.**
3. **`can_assert_language_unchanged` é heurística de cobertura conservadora, não prova de ausência semântica de mudança:** exige `files > 0` em `languages` (linguagem com zero arquivos retorna `false`), só olha sufixo `.{ext}` em `excluded_paths` (exclusão de diretório pai não termina em `.{ext}`, embora altere `content_hash` via `excluded_paths`) e depende de integridade do snapshot (`from_json`/`ensure_valid_hash`) e de uso sobre snapshot produzido pelos construtores oficiais.
4. **Proveniência Git não verificada contra objetos Git na 12.1:** `Commit` e `WorkingTree::Clean` recebem dados do chamador sem checagem de `git cat-file`/`git rev-parse` (essa leitura local somente leitura é a fase 12.3). A limitação automática de `WorkingTree::Clean` declara explicitamente `"não necessariamente auditada via objeto Git nesta fase"`; para `Commit`, a responsabilidade é do chamador pela regra documentada.
5. **`captured_at` não valida formato de data:** apenas string não-vazia sem caracteres de controle e sem espaços nas pontas (`check_nonempty_trimmed` também proíbe `\`). Não há parse de timezone, relógio ou conversão de fuso.
6. **Amostra de evidências de padrões limitada na origem:** `architecture_patterns.rs` trunca evidências por padrão em `MAX_EVIDENCE_PER_PATTERN = 24` (`architecture_patterns.rs:122` e `:380`). O snapshot preserva e ordena essa amostra (sem `line`), não a lista exaustiva de ocorrências.
7. **Ciclos e auto-laços:** `file_cycles` inclui auto-laços reais (`["src/self.ts"]`) e usa apenas dependências `resolved` com `resolved_path` de arquivo conhecido (`resolved` com `resolved_path = null` de candidato de módulo não cria aresta de arquivo em `file_cycles`); `module_cycles` segue `Allowed`/`Forbidden` de `build_adjacency` (ignora `Unresolved`); `component_cycles` deriva de `component_relations` entre componentes distintos.
8. **Sem diff, riscos, baseline, SQLite, Git, CLI, UI, extensão ou IA na 12.1:** `compatibility_with` não compara topologia (12.4); não grava em SQLite (12.2) nem marca baseline aceita (12.6); não produz relatório acessível (12.7) nem entra na CLI/desktop/VS Code (12.8). App instalado e NSIS `0.6.0-rc.5` seguem sem este código.
9. **Integridade ≠ autenticidade e mascaramento ≠ prova formal:** `content_hash` (SHA-256 não assinado) detecta divergência entre `content` e `content_hash` e identifica conteúdo igual, mas não impede que alguém gere JSON de conteúdo inventado porém consistente com hash recalculado (`from_json` não reexecuta analisadores). Mascaramento de segredos é heurístico. Processamento permanece local por padrão.

## 14. Referência rápida para fases seguintes

- **12.2 (SQLite aditivo):** persistir `snapshot.to_json()` (string JSON canônica) associado a `project.id`, `schema_version`, `engine.version`, `mode`, `contract`, `content_hash` e identidade de baseline, sem reescrever tabelas de `findings` existentes nem guardar conteúdo bruto adicional. Ao ler do banco, usar sempre `StructuralSnapshot::from_json(&row_json)` (valida schema/invariantes e reconfere `content_hash`).
- **12.3 (Git local somente leitura):** preencher `SnapshotOptions.provenance` a partir de leitura local (sem `checkout`/`reset`/`clean`/`fetch`/hooks). Para `Commit`, analisar a árvore do objeto Git correspondente (não um working tree sujo) e informar `commit_oid`, `tree_oid`, `parent_oids` (ordem real dos pais), `local_ref` se conhecida; para `WorkingTree`, preencher `base_commit_oid`/`base_tree_oid` e `state` (`clean` sem listas ou `dirty` com as 3 listas de caminhos relativos de arquivo). Construtor aceita OIDs em maiúsculas e normaliza; o recomendado é já informar minúsculas.
- **12.4 (comparação de topologia):** chamar sempre `a.ensure_compatible_with(&b)?` antes de calcular diff estrutural (ou expor `compatibility_with` + aviso de validação na UI quando apropriado); propagar `warnings` de cobertura no resultado; respeitar `can_assert_language_unchanged` por linguagem antes de afirmar ausência de mudanças; usar `file_dependencies` (`resolved_path`) e `component_relations`/`module_dependencies` conforme o modo e `coverage.candidates_included`, sem tratar `unresolved`/`ambiguous`/`unclassified` como equivalência com `external` ou ausência de relação.
