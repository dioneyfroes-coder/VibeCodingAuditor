# Baseline da Etapa 8 — utilidade e compreensão

Data: 29/11/2026. Versão declarada nos quatro manifestos: `0.6.0-rc.2` (`node scripts/check-version.mjs`). Estado do Git antes da Etapa 8: `main` em `97d6618`, com duas exclusões de planos antigos pré-existentes e o plano da Etapa 8 não rastreado; decisão do usuário: incluir tudo no commit da 8.0.

## Comandos executados e resultados

| Comando | Resultado |
|---|---|
| `cargo fmt --all --check` | `0` |
| `cargo check --workspace --all-targets` | `0` |
| `cargo test --workspace` | `0` — 331 testes Rust (285 núcleo, 13 unidade CLI, 7 integração CLI, 6 fixtures CLI, 20 adaptador desktop; 2 binários com 0 testes e 0 doc-tests) |
| `cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings` | `0` |
| `git diff --check` | `0` (sem avisos LF/CRLF nesta execução) |
| `npm --prefix apps/desktop test` | `0` — 44 testes |
| `npm --prefix apps/desktop run build` | `0` |
| `npm --prefix extensions/vscode test` | `0` — 21 testes |
| `node scripts/check-version.mjs` | `0.6.0-rc.2`, saída `0` |
| `node --test tests/version.test.mjs tests/updateManifest.test.mjs` | `0` — 8 testes |

Não foram executados nesta baseline: E2E CLI, E2E extensão (host VS Code), E2E desktop (WebDriver), build NSIS e instalação Windows. Eles pertencem ao fechamento da 8.7.

## Projetos de referência

| Papel | Projeto | Motivo |
|---|---|---|
| Simples / correto | `tests/fixtures/projects/clean` | 3 módulos, 3 pacotes, 3 arestas permitidas, 0 achados |
| Problemas intencionais | `tests/fixtures/projects/dependencies` | Dependência proibida, ciclo, destino não resolvido e arquivo fora de módulo |
| Estrutura parcial | `tests/fixtures/projects/partial`, `partial_coverage` | Ambiguidades, código sem analisador e módulos sem arquivos |
| Criado com auxílio de IA | `tests/fixtures/projects/ai_assisted` (novo) | Sem contrato, três arquivos TypeScript, ciclo entre arquivos, duas linhas longas repetidas, dependência npm declarada sem uso aparente e sem testes/lint; serve também para medir falsos positivos na 8.4 |
| Mais de uma linguagem | `tests/fixtures/projects/typescript`, `python`, `discovery_manifest_mixed` | Analisadores diferentes e manifestos reconhecidos sem analisador de Go |

`ai_assisted` foi adicionado sem `auditor.toml` para representar o primeiro contato do usuário. Nenhuma fixture existente foi alterada.

## Resultados observados (`audit <fixture> --format json`)

| Fixture | Modo | Achados | Erros | Avisos | Revisões | Arestas | Limitações | Arquivos de código incluídos/analisados | Saída |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| `clean` | conformidade | 0 | 0 | 0 | 0 | 3 | 0 | 3/3 | 0 |
| `dependencies` | conformidade | 5 | 2 | 1 | 2 | 6 | 1 | 9/8 | 1 |
| `partial` | conformidade | 5 | 0 | 1 | 4 | 2 | 1 | 5/4 | 1 |
| `partial_coverage` | conformidade | 0 | 0 | 0 | 0 | 1 | 1 | 4/2 | 0 |
| `typescript` | conformidade | 4 | 2 | 0 | 2 | 8 | 1 | 9/9 | 1 |
| `python` | conformidade | 3 | 2 | 0 | 1 | 4 | 1 | 7/7 | 1 |
| `duplication` | conformidade | 1 | 0 | 0 | 1 | 1 | 0 | 2/2 | 1 |
| `concentration` | conformidade | 1 | 0 | 0 | 1 | 3 | 0 | 4/4 | 1 |
| `unreferenced` | conformidade | 1 | 0 | 0 | 1 | 1 | 0 | 3/3 | 1 |
| `contract_v3` | conformidade | 0 | 0 | 0 | 0 | 2 | 2 | 4/4 | 0 |
| `discovery_no_contract` | descoberta | 0 | — | — | — | — | 0 | — | 0 |
| `discovery_manifest_mixed` | descoberta | 0 | — | — | — | — | 0 | — | 0 |
| `ai_assisted` | descoberta | 0 | 0 | 0 | 0 | 3 observadas | 3 | 3/3 | 0 |

Leitura da baseline: a descoberta sem contrato gera **zero achados classificados**, mesmo em `ai_assisted`, onde há ciclo e linhas repetidas visíveis nas observações. Essa é a lacuna de valor que a 8.4 precisa tratar sem transformar observação em violação de contrato.

## Falsos positivos e ambiguidades conhecidos

- `module.unreferenced` é proxy por módulo: módulos sem arestas podem ter código usado por caminho dinâmico; nunca deve ser descrito como "código morto".
- `code.duplicated` compara apenas linhas idênticas com 40+ caracteres; trechos semanticamente iguais com nomes diferentes não aparecem, e linhas de bootstrap repetidas podem aparecer sem indicar problema.
- `module.concentration` usa limite fixo de 3; um hub legítimo pode ser sinalizado e precisa de revisão humana.
- Ciclos são componentes do grafo resolvido; podem ser intencionais e não provam falha.
- `dep.unresolved`, `file.unmapped` e `file.ambiguous_module` são revisões: ausência de evidência não é ausência de problema.
- Assets de Go, Java, C#, C++ e Ruby entram no inventário sem analisador de código; `partial_coverage` registra 2 de 4 arquivos de código analisados.
- `ai_assisted` tem `lodash` declarado e não referenciado, mas a resolução de pacotes npm não é suficientemente confiável para virar achado nesta baseline; a decisão sobre essa verificação fica para a 8.4.

## Tempo para compreensão

Não medido: não houve participantes iniciantes nesta baseline. A métrica de compreensão fica pendente para a 8.7, conforme decisão registrada pelo usuário; nenhum percentual é presumido aqui.
