# Baseline — Etapa 10 (nova fase)

Data: 2026-12-12 15:59:18 -03:00
Fase: 10.0 (baseline, escopo e critérios de utilidade) — **sem alteração de código de produção**.

## 1. Ambiente e estado do repositório

- Branch: `main` (tracking `origin/main`)
- Commit: `5372f9d` (`docs: alinha status da etapa 9.5 no roadmap`)
- Remote: `https://github.com/dioneyfroes-coder/VibeCodingAuditor.git`
- Working tree no início: `PLANO_ETAPA_8_AUDITORIA_UTIL_E_EXPERIENCIA_ACESSIVEL.md` deletado (pré-existente), `PLANO_ETAPA_10_AUDITORIA_ESTRUTURAL_APROFUNDADA.md` não rastreado (plano desta fase).
- Ferramentas: Node `v24.19.0`, cargo `1.100.1`, rustc `1.100.1`.
- OS: Windows (`win32`), workspace em OneDrive.

## 2. Versão e status de publicação

- Manifestos (fonte: `node scripts/check-version.mjs`): `0.6.0-rc.4`.
- `Cargo.toml` workspace version: `0.6.0-rc.4`.
- `apps/desktop/src-tauri/tauri.conf.json` version: `0.6.0-rc.4`.
- Tags locais/remotas visíveis: `v0.6.0-rc.1`, `v0.6.0-rc.2`, `v0.6.0-rc.3` (nenhuma tag `v0.6.0-rc.4`).
- `gh release list` não pôde ser consultado (GitHub CLI não autenticado neste ambiente).
- Evidência documental: `CHANGELOG.md` registra `0.6.0-rc.4` como “candidata não publicada, preparada localmente em 08/12/2026 e reconstruída em 09/12/2026”; `docs/DECISIONS.md` (`E9.8.1`/`E9.8.2`/`E9.9`) e `docs/validation/etapa-9/fechamento.md` confirmam artefato local não publicado e pré-release publicada ainda em `0.6.0-rc.3`.
- **Conclusão:** `0.6.0-rc.4` está preparada localmente/nos manifestos, **sem evidência de publicação**. Não se presume que versão em manifesto equivale a release distribuída.

## 3. Baseline de testes (executados)

| Comando | Resultado |
|---|---:|
| `cargo fmt --all -- --check` | código 0 |
| `cargo test --workspace` | código 0; **411 passed, 0 failed** (14 CLI unit + 13 CLI integração + 6 fixtures + 348 core + 6 stage9_matrix + 24 desktop; 0 doc-tests) |
| `cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings` | código 0 (`Finished dev profile`) |
| `cargo build --release -p auditor-cli` | código 0 (1m 21s; binário release recompilado neste ambiente) |
| `node --test tests/e2e/cli/cli.e2e.test.mjs` | código 0; **15 passed, 0 failed** |
| `npm --prefix apps/desktop test` | código 0; **68 passed, 0 failed** |
| `npm --prefix apps/desktop run build` | código 0 (`vite build`, 547ms) |
| `npm --prefix extensions/vscode test` | código 0; **30 passed, 0 failed** |
| `node scripts/check-version.mjs` | código 0 (`0.6.0-rc.4`) |
| `node --test tests/version.test.mjs tests/updateManifest.test.mjs` | código 0; **8 passed, 0 failed** |
| `git diff --check` | código 0 (sem erros) |

### Não executados nesta baseline (limitação)

- E2E desktop em janela real (`tauri-driver` / fluxo WebDriver): não executado; requer driver/app empacotado e ambiente gráfico dedicado. Seletores/fluxos permanecem cobertos por testes de renderização/hook no desktop e pelos E2E anteriores registrados nas validações da Etapa 9.
- E2E da extensão em host VS Code real: não executado nesta rodada; testes puros do modelo da extensão passaram (30).
- Instalação/upgrade NSIS: não executado (fase 10.0 não altera código de produção nem publica artefatos).

## 4. Check-up do próprio repositório (baseline)

Comando: `cargo run -p auditor-cli -- checkup . --format json --output docs/validation/etapa-10/baseline-self-checkup.json` (também salvo em `.txt` e `.md`).

- Tempo medido (debug build, incluindo execução): ~31,7s para o repositório completo (`ms=31728`).
- Resumo: `files_included=295`, `edges=408`, `findings=129` (todos `needs_review`).
- Checks: 3 (`checkup.cycle`, `checkup.duplicated_block`, `checkup.concentration`) — todos com `needs_review` no auto-checkup.
- Observação: o auto-checkup inclui o próprio código-fonte do auditor, fixtures e artefatos de teste; o volume de achados reflete o repositório inteiro, não um sinal de regressão. Serve como baseline de desempenho/forma, não como meta de “zerar”.

## 5. Check-up nas fixtures (baseline)

Comando (por fixture): `cargo run -q -p auditor-cli -- checkup tests/fixtures/projects/<fixture> --format json`.

| Fixture | files | edges | findings | needs_review | not_verified | no_findings |
|---|---:|---:|---:|---:|---:|---:|
| discovery_matrix_01_react_vite_single | 2 | 3 | 0 | 0 | 0 | 3 |
| discovery_matrix_02_react_express_split | 3 | 2 | 0 | 0 | 0 | 3 |
| discovery_matrix_03_react_fastify_monorepo | 3 | 2 | 0 | 0 | 0 | 3 |
| discovery_matrix_04_react_python_split | 3 | 2 | 0 | 0 | 0 | 3 |
| discovery_matrix_05_nextjs_fullstack | 2 | 0 | 0 | 0 | 0 | 3 |
| discovery_matrix_06_multiple_manifests_no_workspaces | 3 | 2 | 0 | 0 | 0 | 3 |
| discovery_matrix_07_conventional_dirs | 4 | 0 | 0 | 0 | 0 | 3 |
| discovery_matrix_08_misleading_names | 3 | 0 | 0 | 0 | 0 | 3 |
| discovery_matrix_09_custom_names | 3 | 0 | 0 | 0 | 0 | 3 |
| discovery_matrix_10_declared_only | 0 | 0 | 0 | 0 | 3 | 0 |
| discovery_matrix_11_external_url | 2 | 1 | 0 | 0 | 0 | 3 |
| discovery_matrix_12_dynamic_http | 3 | 2 | 0 | 0 | 0 | 3 |
| checkup_cycle | 2 | 2 | 1 | 1 | 0 | 2 |
| checkup_no_cycle | 2 | 1 | 0 | 0 | 0 | 3 |
| checkup_duplicated_block | 2 | 0 | 1 | 1 | 0 | 2 |
| checkup_duplicated_block_no | 2 | 0 | 0 | 0 | 0 | 3 |
| checkup_concentration | 4 | 3 | 1 | 1 | 0 | 2 |
| checkup_concentration_no | 3 | 2 | 0 | 0 | 0 | 3 |
| checkup_boundary_cross | 2 | 1 | 0 | 0 | 0 | 3 |
| checkup_declared_boundary_cross | 3 | 2 | 0 | 0 | 0 | 3 |
| clean | 3 | 3 | 0 | 0 | 0 | 3 |
| dependencies | 9 | 7 | 0 | 0 | 0 | 3 |
| partial | 5 | 2 | 0 | 0 | 0 | 3 |
| ai_assisted | 3 | 3 | 1 | 1 | 0 | 2 |
| discovery_no_contract | 5 | 5 | 0 | 0 | 0 | 3 |

Leitura: as 12 fixtures da matriz 9.7 continuam sem achados de check-up (descoberta estrutural não vira achado); as fixtures de check-up positivo/negativo se comportam como esperado; `discovery_matrix_10_declared_only` fica `not_verified` nos 3 checks por não ter arquivos analisáveis.

## 6. Medições de tempo (referência)

Medições locais (Windows, OneDrive, debug build do CLI já compilado; inclui overhead de processo):

| Alvo | Tempo (ms) | files | edges |
|---|---:|---:|---:|
| clean | 1047 | 3 | 3 |
| discovery_no_contract | 1042 | 5 | 5 |
| ai_assisted | 1013 | 3 | 3 |
| discovery_matrix_02_react_express_split | 1039 | 3 | 2 |
| auto-checkup (repositório próprio) | 31728 | 295 | 408 |

Esses números são baseline local, não SLA. A medição do repositório próprio inclui fixtures/docs/node_modules ignorados pelo inventário? (verificar pelo inventário em execuções futuras); usar como comparação relativa nas fases seguintes.

## 7. Inventário de capacidades e limites (estado atual)

### Check-up sem contrato (3 verificações, `needs_review`/`no_findings`/`not_verified`)
- `checkup.cycle`: ciclos em importações estáticas resolvidas (limite: não vê dinâmico/gerado/não resolvido).
- `checkup.duplicated_block`: blocos de 4+ linhas normalizadas repetidos (limite: não entende semântica/renomeação/reordenação).
- `checkup.concentration`: arquivo com 3+ origens ou destinos distintos (limite: pode ser hub legítimo; limiar fixo).

### Descoberta estrutural (observações, não achados)
- Topologia de componentes por manifesto/diretório, papéis prováveis (frontend/backend/full_stack/unknown), ecossistemas/frameworks, responsabilidades por diretório, relações HTTP observadas conservadoras.
- Observações de fronteira no check-up: importação resolvida cruzando frontend/backend e dependência local declarada (`workspace:`/`replace`) cruzando papéis complementares — apenas quando há evidência determinística e papéis não ambíguos.

### Conformidade com contrato (12 regras estáveis)
- `dep.not_allowed`, `dep.layer_not_allowed`, `dep.domain_not_allowed`, `dep.custom_not_allowed`, `dep.unresolved`, `file.unmapped`, `file.ambiguous_module`, `dep.cycle`, `module.no_files`, `module.concentration`, `code.duplicated`, `module.unreferenced`.
- Contratos v1/v2/v3 preservados; precedência módulo→camada→domínio→regra personalizada.

### Cobertura de análise de código (relações)
- Rust (`.rs`): alta no subconjunto (mod/use/caminhos).
- TypeScript/JavaScript (`.ts/.tsx/.js/.jsx`): alta no subconjunto (import/export/require/import() literal; tsconfig local básico).
- Python (`.py`): alta no subconjunto (import/from, relativo).
- Manifestos lidos: Cargo.toml, package.json, pyproject.toml (PEP 621 subset), go.mod. Go `.go` e demais linguagens: sem analisador de relações.
- Descoberta/check-up inventariam apenas extensões com analisador conhecido (limitação declarada).

### Limites estruturais relevantes para a Etapa 10
- Check-up não agrega dependências por componente; só por arquivo/aresta resolvida.
- Não existe sinal para import local não resolvido (`./`/`../`) como revisão orientada (hoje pode aparecer como observação de resolução, não como check-up acionável).
- Não existe verificação de fronteira componente→componente como `checkup.*` (há observações textuais no check-up, mas sem ID de check/evidência estruturada de regra).
- Concentração é por arquivo; concentração por componente pode ou não agregar valor (avaliar antes de implementar).
- Sem ponto de entrada confiável, “não usado/inalcançável” é arriscado.
- Nomes de pastas não provam arquitetura; `shared/common/contracts/types` devem ser tratados como exceção plausível.

## 8. Propostas priorizadas (para aprovação antes de 10.1)

### Escopo obrigatório proposto (congelado após aprovação)

- **10.1** — Modelo interno de diagnóstico/evidência (sem mudar JSON público sem necessidade; manter schema v3 do check-up enquanto compatível). Sem nova regra.
- **10.2** — Grafo/agregação por componente (reuso de arestas resolvidas + componentes já descobertos). Expor topologia observada e preparar evidência arquivo/linha para fronteiras. Novo check conservador **apenas se evidência for suficiente**: `checkup.component_boundary` (`needs_review`), somente para import estático resolvido, componentes com confiança suficiente, papéis distintos não ambíguos, excluindo `shared/common`/componentes ambíguos/mesmo componente.
- **10.3** — No máximo 2 novas verificações de alto valor (além da agregação de 10.2): (A) `checkup.unresolved_local_import` para imports relativos literais (`./../`) não resolvidos, com distinção conservadora de “não encontrado” vs “não suportado/ambíguo”; e (B) `checkup.component_boundary` (se não entrar em 10.2). `checkup.component_concentration` só entra se prova valor distinto do `checkup.concentration` por arquivo (decisão na 10.3). `checkup.unreachable_from_entrypoints` fica **fora** desta rodada (alto risco de falso positivo; exige detecção confiável de entrypoints).
- **10.4** — Melhorar resolução TS/JS/Python apenas onde reduz falso negativo/falso positivo dos checks 10.2/10.3 (tsconfig paths/baseUrl/extends locais já parcialmente cobertos; avaliar lacunas reais antes de ampliar). Não anunciar Go.
- **10.5** — Linguagem acessível/relatório orientado a decisão para checks existentes e novos (núcleo como fonte do texto).
- **10.6** — Integração CLI/desktop/VS Code consumindo o mesmo modelo (sem lógica de regra na UI).
- **10.7** — Fixtures positivas/negativas/ambíguas, determinismo, medição antes/depois, piloto humano (ou pendência explícita).
- **10.8** — Docs/matriz/capability/fechamento; bump/release só com autorização explícita.

### Fora de escopo (nesta etapa)
- Nota/score geral, ranking, selo de qualidade.
- IA/LLM no núcleo, envio externo, execução de scripts do projeto.
- Novas linguagens por vaidade (Go/Ruby/Java/C# etc.) sem analisador+fixtures.
- “Código morto” por ausência de importador.
- Complexidade ciclomática textual.
- Scanner de vulnerabilidades/CVEs.
- Duplicar regras existentes com novo nome.

### Riscos principais
- Falso positivo de fronteira por papel inferido/nome de pasta.
- Confundir import não resolvido por limitação do analisador com arquivo ausente.
- Regressão de desempenho ao agregar grafo por componente.
- Quebra de compatibilidade do JSON do check-up/CLI/extensão.

## 9. Critério de saída da 10.0

- Baseline reproduzível registrada: **sim**.
- Contagens das fixtures: **sim**.
- Cobertura/limites registrados: **sim**.
- Tempo de referência: **sim**.
- Nenhum código de produção alterado: **sim**.
- Decisão `E10.0` e atualização de roadmap: registradas nesta fase (docs).
