# Limpeza e refatoração pós-Etapa 10 — 16/12/2026

## Escopo

Trabalho de manutenção realizado depois do fechamento técnico e do piloto humano da Etapa 10 (nova fase), antes de iniciar qualquer etapa seguinte. Não houve mudança de regra, contrato, schema, SQLite, manifesto de versão, tag, release ou publicação.

Commits publicados em `main`:

- `f9354cd` — remove o helper `kept` não usado em `apps/desktop/src/builderFlow.ts` e habilita `noUnusedLocals`/`noUnusedParameters` nos `tsconfig` do desktop e da extensão.
- `9a10873` — agrupa os argumentos dos analisadores do núcleo em `FileAnalysisInput`, `AnalysisRecorder`, `EdgeLocation` e contextos por linguagem; elimina os sete `#[allow(clippy::too_many_arguments)]`.
- `d0bc345` — renomeia segmentos de caminho, chaves de deduplicação e coleções de candidatos/módulos correspondentes na análise.

## Verificação executada

| Comando | Resultado |
|---|---|
| `cargo fmt --all -- --check` | código `0` |
| `cargo test --workspace` | código `0` — **422 passed, 0 failed** |
| `cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings` | código `0` |
| `node --test tests/e2e/cli/cli.e2e.test.mjs` | código `0` — **15 passed, 0 failed** |
| `npm --prefix apps/desktop test` | código `0` — **70 passed, 0 failed** |
| `npm --prefix apps/desktop run build` | código `0` |
| `npm --prefix extensions/vscode test` | código `0` — **30 passed, 0 failed** |
| `node scripts/check-version.mjs` | código `0` — `0.6.0-rc.4` |
| `node --test tests/version.test.mjs tests/updateManifest.test.mjs` | código `0` — **8 passed, 0 failed** |
| `git diff --check` | código `0` (avisos LF/CRLF esperados do OneDrive) |

## Limitações e não mudanças

- O levantamento de código morto não encontrou outro caso de alta confiança. Exports TypeScript sem referência externa ao próprio arquivo foram mantidos: a maioria são DTOs ou superfície pública em potencial, e remover `export` sem consumidor confirmado não agregaria valor nesta rodada.
- A mensagem com `eslint` relatada no piloto continua sem reprodução; não existe regra de ESLint no validador do Builder. Nenhuma correção foi inventada.
- Nenhum instalador foi reconstruído nesta rodada. O instalador local de 14/12/2026 é anterior a estas refatorações; o aplicativo instalado continua na versão de 13/12/2026. Não houve tag, release, publicação ou atualização automática.
- A exclusão pré-existente de `PLANO_ETAPA_8_AUDITORIA_UTIL_E_EXPERIENCIA_ACESSIVEL.md` foi preservada fora dos commits.
