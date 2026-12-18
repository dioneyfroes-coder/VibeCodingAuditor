# Baseline — Etapa 11 (Fase 11.0)

Data: 2026-12-17
Fase: **11.0 (baseline, auditoria do estado atual e decisões de escopo)** — sem alteração de código de produção.

## 1. Ambiente e estado do repositório

- Branch: `main` (tracking `origin/main`).
- Commit HEAD: `4095f08 docs: registra limpeza e refatoracao pos-etapa 10`.
- Commits recentes relevantes:
  - `4095f08` docs: registra limpeza e refatoracao pos-etapa 10
  - `d0bc345` refactor: nomes mais explicitos na analise
  - `9a10873` refactor: agrupa argumentos dos analisadores do nucleo
  - `f9354cd` chore: remove codigo morto e reforca checagem TypeScript
  - `02ed2d7` fix(desktop): mostra onde corrigir erros de validacao do Builder
- Working tree no início: `D PLANO_ETAPA_8_AUDITORIA_UTIL_E_EXPERIENCIA_ACESSIVEL.md` (exclusão pré-existente, preservada) e `?? PLANO_ETAPA_11_INTERPRETACAO_CONTEXTUAL_IA_E_PADROES_ARQUITETURAIS.md` (plano da etapa, não rastreado).
- OS: Windows (`win32`), workspace em OneDrive.

## 2. Versão e status de publicação

- `node scripts/check-version.mjs` => `0.6.0-rc.4` (código 0).
- Manifestos alinhados: `Cargo.toml` (workspace), `apps/desktop/src-tauri/tauri.conf.json`, `apps/desktop/src-tauri/Cargo.toml`, `extensions/vscode/package.json` (confirmado pelo script).
- Estado de publicação: **candidata preparada localmente, sem publicação oficial** (consistente com `E10.8`/`E9.8.2` e fechamento da Etapa 10). Nenhum bump/tag/release feito nesta fase.

## 3. Baseline de testes (executados nesta sessão)

| Comando | Código | Resultado |
|---|---:|---|
| `node scripts/check-version.mjs` | 0 | `0.6.0-rc.4` |
| `cargo test --workspace` | 0 | **422 passed, 0 failed** (14 CLI unit + 13 CLI integração + 6 fixtures + 359 core + 6 stage9_matrix + 24 desktop; 0 doc-tests) |
| `cargo fmt --all -- --check` | 0 | sem diferenças |
| `cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings` | 0 | `Finished dev profile` |
| `node --test tests/version.test.mjs tests/updateManifest.test.mjs` | 0 | **8 passed, 0 failed** |
| `node --test tests/e2e/cli/cli.e2e.test.mjs` | 0 | **15 passed, 0 failed** (executado antes do restart da sessão; resultado registrado no terminal desta mesma sessão) |
| `npm --prefix apps/desktop test` | 0 | **70 passed, 0 failed** (executado antes do restart da sessão) |
| `npm --prefix extensions/vscode test` | 0 | **30 passed, 0 failed** (executado antes do restart da sessão) |

Limitações da verificação:
- `npm --prefix apps/desktop run build` e E2E desktop em janela real/Tauri driver não foram reexecutados nesta fase 11.0.
- Build/instalação NSIS não foi reexecutada.
- Não houve smoke manual em app instalado nesta fase (ver item 6).

## 4. Revalidação do check-up (baseline factual)

Comando: `cargo run -q -p auditor-cli -- checkup <alvo> --format json` (resumo extraído do JSON).

| Alvo | files_included | edges | findings | needs_review | Checks (status) |
|---|---:|---:|---:|---:|---|
| Repositório próprio (`.`) | 308 | 419 | 141 | 141 | cycle/duplicated/concentration/unresolved_local_import/component_boundary = needs_review |
| `discovery_matrix_02_react_express_split` | 3 | 2 | 0 | 0 | 5 checks = no_findings |
| `layer_boundaries` (fixture com camadas, contrato v2) | 5 | 5 | 0 | 0 | 5 checks = no_findings |
| `discovery_matrix_09_custom_names` (ambígua/nomes personalizados) | 3 | 0 | 0 | 0 | 5 checks = no_findings |
| `discovery_ambiguous` | 2 | 1 | 0 | 0 | 5 checks = no_findings |

Observações:
- O auto-checkup do próprio repositório aumentou em relação ao baseline registrado na Etapa 10 (295/408/129). Diferença provável: evolução do working tree (ex.: plano 11 não rastreado e outros arquivos presentes), não interpretada como regressão funcional sem investigação dedicada. Serve como referência, não como meta de "zerar".
- `layer_boundaries` é fixture de conformidade/contrato (camadas declaradas), não fixture de descoberta de padrão arquitetural; o check-up sem contrato não acusa achados, o que é esperado. Não existe ainda fixture dedicada "Clean/Hexagonal candidato" para descoberta de padrão (lacuna para 11.2/11.3).
- `discovery_matrix_09_custom_names` e `discovery_matrix_08_misleading_names` continuam úteis como casos ambíguos/negativos para não inferir arquitetura por nome.

## 5. Cobertura e limites confirmados no código (não alterados)

- Análise de dependências de código: Rust, TypeScript/JavaScript, Python (`crates/auditor-core/src/analysis/*`).
- Manifestos reconhecidos incluem `Cargo.toml`, `package.json`, `pyproject.toml`, `go.mod`; `go.mod` é lido como manifesto, mas código Go não é analisado.
- Check-up atual (5): `checkup.cycle`, `checkup.duplicated_block`, `checkup.concentration`, `checkup.unresolved_local_import`, `checkup.component_boundary` (`crates/auditor-core/src/checkup/mod.rs`).
- Conformidade por contrato: 12 regras, IDs/severidades estáveis (não alteradas).
- Descoberta estrutural existente: `discovery/components.rs`, `ecosystems.rs`, `responsibilities.rs`, `manifests.rs`, `candidates.rs`, `integrations.rs`.
- Contexto manual para IA: `crates/auditor-core/src/ai_context.rs` — local, sem rede, sem chamar modelo, com mascaramento conservador de padrões óbvios; não lê documentação do projeto nem faz interpretação contextual.

## 6. Auditoria dos pontos do piloto da Etapa 10 (código x relato)

Fonte do piloto: `docs/validation/etapa-10/piloto-humano.md` (execução humana em 2026-12-13, build local `0.6.0-rc.4`).

| Ponto do piloto | Estado no código atual (confirmado) | Estado no app instalado | Classificação |
|---|---|---|---|
| 1. Reconhecer padrões de programação/arquitetura ("arquitetura octogonal") | Não implementado. Não há reconhecedor de padrões arquiteturais nem comparação documentação x código. | Não validado nesta fase (não seria esperado). | **Não implementado / pendente de produto (escopo Etapa 11).** Tratar "octogonal" como provável referência à arquitetura hexagonal (portas e adaptadores). |
| 2. Rascunho rejeitado com mensagem citando `eslint`, local de validação pouco claro | Não há regra/validação de `eslint` em `builder.rs` nem `contract.rs` (busca por `eslint` sem ocorrência). `BuilderWizard.tsx` mostra aviso: "A validação do rascunho acontece na etapa Revisão (botão \"Validar rascunho\")" e exibe links de validação por `validationIssueLink()` para etapa provável. `eslint` aparece no núcleo apenas como nome de arquivo de config em limitação do check-up (`checkup/mod.rs`), sem relação com validação do Builder. | **Não reproduzido** nesta fase (sem acesso ao projeto/rascunho original e sem execução GUI). | **Não reproduzido; causa não confirmada.** Pode ter sido texto vindo de módulo/caminho/dependência observada contendo `eslint`, mas isso é hipótese, não evidência. |
| 3. Lista de dependências muito longa | `BuilderWizard.tsx` já tem filtro textual (`dependencyFilter`), contador "X de Y com decisão registrada" e contagem de exibidas quando filtrado. Não há agrupamento por módulo/componente, colapso/expansão por grupo, nem filtro por estado (pendentes/permitidas/rejeitadas). | Não validado visualmente nesta fase. | **Parcialmente tratado no código; UX ainda insuficiente para listas grandes.** |
| 4. Botões Permitir/Rejeitar sem efeito percebido | `BuilderWizard.tsx` mostra `Decisão atual: pendente/permitida/rejeitada` (`dependencyDecisionLabel`), aplica `aria-pressed` e classe `ativo` no botão selecionado; estado é calculado por `dependencyDecisionState()` em `builderFlow.ts`. Teste existe (`apps/desktop/tests/builderFlow.test.mjs`: "estado da decisão observada reflete permitir/rejeitar no rascunho"). | Não validado visualmente nesta fase. | **Parcialmente/tecnicamente tratado no código; confirmação visual/E2E de componente ainda faltante.** Não reimplementar sem reproduzir no app atual. |

Evidências de código/commits:
- `725b052` (2026-12-14) `fix(desktop): melhora feedback das dependencias no Builder`.
- `02ed2d7` (2026-12-14) `fix(desktop): mostra onde corrigir erros de validacao do Builder`.
- `f9354cd` (2026-12-16) limpeza TS/refatoração (sem mudança funcional).
- Instalador local existente: `target/release/bundle/nsis/Vibe Coding Auditor_0.6.0-rc.4_x64-setup.exe` (2026-12-14 17:58:52) — potencialmente contém 725b052/02ed2d7, mas **não há evidência de que o app instalado testado no piloto era esse instalador**.

## 7. Lacunas confirmadas (base da Etapa 11)

- Não existe reconhecimento determinístico de padrões arquiteturais (camadas/Clean-Hexagonal/monólito modular) como saída estruturada.
- Não existe indexação segura de documentação do projeto para contexto.
- Não existe integração opcional com provedor de IA; apenas contexto manual copiável.
- Não existe comparação "arquitetura declarada em documentação" x "estrutura observada".
- Builder: falta agrupamento/estado de filtro para listas grandes; falta modelo estruturado de erro de validação (usa regex por mensagem); falta teste de UI/componente para Permitir/Rejeitar.
- Fixtures faltantes para Etapa 11: candidato Clean/Hexagonal positivo, negativo, ambíguo; documentação coerente/contraditória (para fases 11.4+).

## 8. Provedor de IA (viabilidade inicial — sem decisão)

Teste mínimo realizado:
- Ollama: instalado localmente (`C:\Users\dratz\AppData\Local\Programs\Ollama` presente), mas endpoint `http://localhost:11434/api/tags` não respondeu (timeout nesta sessão). Nenhum teste de qualidade/latência/modelo foi possível.

Conclusão 11.0:
- **Nenhum provedor escolhido.** Seleção adiada para decisão após teste controlado com o mesmo conjunto de perguntas/documentos.
- Recomendação para avaliação (11.5): começar por **1 adaptador compatível com API de chat local (OpenAI-compatible/Ollama-like)** para MVP privado/offline, mantendo fallback manual de contexto; avaliar também 1 endpoint remoto autenticado apenas como comparação de qualidade/custo/latência. Critérios: qualidade em PT-BR, citações/referências, privacidade, latência, custo, configuração, tamanho de contexto.
- Restrições já fixas: sem dependência de rede no `auditor-core`; sem envio sem consentimento; sem credencial em arquivo do projeto/log.

## 9. Arquivos candidatos para Fase 11.1 (somente após aprovação da 11.0)

- `apps/desktop/src/BuilderWizard.tsx` — UX de dependências (agrupamento/colapso/filtro por estado/contadores) e apresentação de erros.
- `apps/desktop/src/builderFlow.ts` — modelo de estado/filtro/agrupamento e eventual consumo de erro estruturado.
- `apps/desktop/tests/builderFlow.test.mjs` (e/ou novo teste de componente/UI) — cobrir estado visível/fluxo.
- `crates/auditor-core/src/builder.rs` (ou módulo de validação associado) — avaliar modelo estruturado de erro de validação com compatibilidade.
- `apps/desktop/src-tauri/src/lib.rs` / contrato Tauri — apenas se necessário para transportar erro estruturado.
- `docs/DECISIONS.md` e `docs/validation/etapa-11/` — registro da decisão/relatório.

Nenhum desses arquivos foi alterado na 11.0.

## 10. Riscos remanescentes

- Causa do `eslint` no piloto segue desconhecida (risco de regressão invisível).
- Sem reprodução visual no app instalado, o item Permitir/Rejeitar pode ainda confundir usuários apesar do estado técnico existir.
- Auto-checkup do próprio repo maior que baseline anterior; pode ser ruído do working tree ou acúmulo real — não investigado nesta fase.
- Ollama instalado mas não responsivo; ambiente local de IA não está pronto para teste de viabilidade.
- Qualquer integração de IA antes de 11.2-11.5 pode violar privacidade/isolamento do núcleo se feita no lugar errado.

## 11. Definição de pronto da 11.0

- [x] Versão/manifestos confirmados.
- [x] Estado Git/commits registrados.
- [x] Suítes disponíveis executadas e registradas com resultados reais.
- [x] Check-up revalidado no repo e em 4 fixtures representativas.
- [x] Pontos do piloto comparados com código atual; itens não reproduzidos marcados como tal.
- [x] Provedor não escolhido; viabilidade inicial registrada.
- [x] Nenhuma mudança de produção.

**Próximo passo (aguardando aprovação):** Fase 11.1 — reproduzir/fechar pendências do Builder (sem reimplementar o que já existe), começando por reprodução visual do fluxo Permitir/Rejeitar e lista de dependências no app atual.
