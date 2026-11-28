# Autoauditoria multi-stack — Etapa 6.5

Data: 28/11/2026
Branch: `main`
Base: `c676bce` (`docs: marca subetapas 6.0 a 6.4.1 como concluídas no plano`)
Commit desta etapa: `feat: autoauditoria multi-stack da Etapa 6.5` (este relatório foi versionado no mesmo commit)

Este relatório registra a execução da Etapa 6.5 sobre o próprio Vibe Coding Auditor. O plano aprovado pediu separação entre imports internos e relações entre processos, desktop e extensão como componentes distintos, comparação sintática comprovável de `invoke`/comandos Tauri e verificação da integração extensão → CLI, sem transformar observação em aprovação ou violação.

## 1. Aprovações e preservação do trabalho local

- A proposta foi aprovada com `Aprovar com contrato v3`.
- O diff exato do `auditor.toml` raiz foi exibido antes da gravação; a confirmação separada foi `Aprovar e gravar`. Nenhum outro `auditor.toml` de projeto foi alterado.
- A exclusão local pré-existente de `PLANO_ETAPA_3_MODIFICACOES_E_EXECUCOES.md` foi preservada: o arquivo continua excluído no índice e não foi restaurado, commitado ou descartado.
- O contrato v2 de validação da Etapa 3 (`docs/validation/etapa-3/self-audit-v2.toml`) foi reequilibrado somente para continuar equivalente ao novo contrato raiz; não é contrato de projeto analisado.

`git status --short -b` durante a implementação mostrou `## main...origin/main`, a exclusão local acima, os arquivos alterados desta etapa e a nova fixture `tests/fixtures/projects/integration_observations/`.

## 2. Mudanças implementadas

- `crates/auditor-core/src/discovery/integrations.rs`: cobertura por componente/linguagem e observações `tauri_invoke`, `tauri_command` e `cli_invocation` com estados `matched`, `unresolved` e `needs_review`.
- `DEFAULT_IGNORED_DIRS`: inclusão de `.vscode-test` (qualquer profundidade) e do sufixo relativo `e2e/artifacts`. A mesma regra passou a valer para manifestos e busca de `tsconfig*.json`.
- `DiscoveryCandidates`: novos campos aditivos `components` e `integrations`; limitações do subconjunto sintático entram em `limitations`.
- Relatório texto, JSON e Markdown: seções „Componentes e linguagens" e „Integrações entre processos", além das contagens no resumo.
- `audit::discover_run` e CLI `discover <raiz> [--format text|json|markdown] [--output <arquivo>]`: forçam modo `discovery` mesmo com contrato válido, sem alterar o status real do contrato.
- `auditor.toml` raiz: `schema_version = 3`, `scan.include` com Rust, `.ts` e `.tsx`, exclusões de testes/artefatos e cinco módulos: `core`, `cli`, `desktop-backend`, `desktop-frontend` e `vscode-extension`.
- Fixture `tests/fixtures/projects/integration_observations`: cobre literal correspondido, comando ausente, chamada dinâmica, template literal, comando declarado fora do `generate_handler!`, `spawn` dinâmico e diretório `e2e/artifacts`.
- E2E da CLI: novo caso `discover mantém modo descoberta com contrato presente`.

Nenhuma dependência, workflow, manifesto de pacote, nome de binário, regra do motor, `bundle.active` ou contrato de outro projeto foi alterado.

## 3. Subconjunto sintático reconhecido

| Relação | Evidência aceita | Fora do subconjunto |
|---|---|---|
| Frontend → backend Tauri | `invoke('nome', ...)` com primeiro argumento literal, inclusive com parâmetro de tipo genérico fechado de forma determinística | expressão, template, variável, wrapper ou macro: `needs_review` + limitação |
| Backend Tauri → registro | `#[tauri::command]` seguido de assinatura `fn`/`pub fn`/`async fn` e item identificador simples em `generate_handler![...]` | macro na declaração ou item não identificador: limitação; comando sem contraparte fica `unresolved` |
| Extensão → CLI | `runCli(..., ['audit', ..., '--format', 'json'], ...)`, `DEFAULT_CLI_NAME`, configuração `vibeCodingAuditor.cliPath` e resolução por `cliCandidates` + `existsSync` | `spawn(command, args, { cwd })` é registrar como transporte dinâmico; não é tratado como aresta nem como conclusão extra |

Um `invoke` literal só vira `matched` quando o nome aparece entre os comandos registrados reconhecidos. A ausência de registro gera `unresolved`; nenhum desses estados produz achado de conformidade.

## 4. Autoauditoria em conformidade

Comando: `cargo run -q -p auditor-cli -- audit . --format json`
Código de saída: `1` (esperado: há achados de revisão; nenhum erro operacional)

| Campo | Valor observado |
|---|---:|
| `mode` | `compliance` |
| `contract.status` / `contract.schema_version` | `present` / `3` |
| `summary.files_included` | 32 |
| `summary.files_skipped` | 109 (todos intencionais) |
| `summary.modules` | 5 |
| `summary.packages` | 3 (contador estrutural Cargo) |
| `summary.edges` | 27 |
| `summary.findings` | 74 |
| `summary.errors` / `warnings` / `infos` | 0 / 0 / 0 |
| `summary.needs_review` | 74 |
| `coverage.code_files_included` / `analyzed` | 32 / 32 |
| `coverage.partial` | `false` |
| `limitations` | 22 |

Distribuição dos achados: `code.duplicated` = 72 e `module.unreferenced` = 2. Todos são `needs_review`; nenhum foi silenciado. As duas revisões `module.unreferenced` são esperadas: `desktop-frontend` e `vscode-extension` não têm arestas de import porque suas comunicações são entre processos, registradas separadamente na descoberta. Os 72 `code.duplicated` são repetições exatas de linha e exigem decisão humana; a regra não faz juízo semântico.

Limitações relevantes da execução real: três imports relativos não resolvidos no inventário (`./builderFlow.js`, `./status.js` em `BuilderWizard.tsx` e `./styles.css` em `main.tsx`), scripts npm não executados, e limitações já conhecidas dos manifests de fixture (Go, Python e workspace npm parcialmente suportados). O contador estrutural de pacotes continua se referindo apenas ao Cargo, embora os manifests npm sejam lidos como observação.

## 5. Autoauditoria em descoberta explícita

Comando: `cargo run -q -p auditor-cli -- discover . --format json`
Código de saída: `0`

| Campo | Valor observado |
|---|---:|
| `mode` | `discovery` |
| `contract.status` / `contract.schema_version` | `present` / `3` |
| `inventory.files` | 209 |
| `candidates.components` | 5 |
| `candidates.integrations` | 36 |
| `candidates.limitations` | 20 |

Cobertura por componente:

| Componente | Arquivos | Linguagens |
|---|---:|---|
| `cli` | 1 | `rs:1` |
| `core` | 17 | `rs:17` |
| `desktop-backend` | 2 | `rs:2` |
| `desktop-frontend` | 9 | `ts:6`, `tsx:3` |
| `vscode-extension` | 5 | `ts:5` |

Integrações observadas: `tauri_command/matched` = 14, `tauri_invoke/matched` = 21 e `cli_invocation/matched` = 1. Nenhuma integração virou achado. As 20 limitações incluem o `spawn` dinâmico da extensão, scripts npm não executados e as limitações de manifests/tsconfig das fixtures. A ausência de contrato não foi simulada neste comando: o modo é forçado e o contrato real continua informado.

Os números acima não são somados aos da conformidade: a seção 4 usa `scan.include`/`scan.exclude` do contrato e produz achados; a seção 5 inventaria a árvore com defaults seguros e produz apenas observações.

## 6. Verificação focada

| Comando | Código | Resultado |
|---|---:|---|
| `cargo test -p auditor-core discovery::integrations` | `0` | 5 testes: literais, comandos, CLI, cobertura por componente e ignorados aninhados |
| `cargo test -p auditor-core report::tests::discovery_report_separates` | `0` | texto, Markdown e JSON contêm componentes e integrações |
| `cargo test -p auditor-cli` | `0` | 13 testes unitários, 7 de CLI ponta a ponta e 6 de fixtures; inclui parsing do `discover` |
| `cargo test -p auditor-core audit::tests::v2_equivalent_self_audit_preserves_findings` | `0` | contrato v2 reequilibrado preserva resumo, achados, limitações e cobertura |

Na primeira execução da suíte completa, `v2_equivalent_self_audit_preserves_findings` falhou porque o fixture v2 ainda usava o escopo Rust-only: `left` tinha 32 arquivos/5 módulos/74 achados e `right` tinha 20 arquivos/3 módulos/70 achados. O fixture foi ajustado ao escopo v3 aprovado e o teste passou; a suíte final está verde.

## 7. Suíte completa final

| Comando | Código | Resultado |
|---|---:|---|
| `cargo fmt --all --check` | `0` | sem diferenças de formatação |
| `cargo check --workspace --all-targets` | `0` | todos os alvos compilados |
| `cargo test --workspace` | `0` | 327 testes: 13 + 7 + 6 na CLI, 285 no núcleo, 16 no desktop; 0 falhas |
| `cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings` | `0` | sem avisos |
| `cargo build --release -p auditor-cli` | `0` | binário release gerado |
| `node --test tests/e2e/cli/cli.e2e.test.mjs` | `0` | 10 testes, 10 passaram, 0 falharam |
| `npm --prefix apps/desktop test` | `0` | 43 testes, 43 passaram, 0 falharam |
| `npm --prefix apps/desktop run build` | `0` | frontend compilado |
| `npm --prefix extensions/vscode test` | `0` | 20 testes, 20 passaram, 0 falharam |
| `npm --prefix extensions/vscode run package` | `0` | 10 arquivos, 15,57 kB |
| `git diff --check` | `0` | apenas avisos LF/CRLF esperados do OneDrive |

## 8. Limitações que permanecem

- Não há afirmação de conformidade total: 74 revisões e 22 limitações continuam visíveis na autoauditoria.
- `code.duplicated` compara linhas exatas; falsos positivos exigem revisão humana.
- `module.unreferenced` nos componentes TypeScript é um efeito esperado da separação entre imports e integrações entre processos, não evidência de código morto.
- Integrações são reconhecidas apenas no subconjunto sintático declarado; macro, wrapper, template e gerência dinâmica de comando não são resolvidos.
- O `spawn(command, args, { cwd })` da extensão continua dinâmico; apenas a chamada wrapper com literais foi confirmada.
- Scripts npm não são executados e nenhum registry é consultado.
- E2E desktop e validação em host real da extensão não foram reexecutados nesta subetapa; a validação manual anterior permanece como evidência histórica.
- Etapas 6.6–6.8 continuam pendentes.
