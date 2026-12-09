# Fechamento da Etapa 9 — Descoberta estrutural genérica

Data: 06/12/2026 (preparação) / 07/12/2026 (publicação) / 08/12/2026 (encerramento da 9.5). Base: `main` em `d344d41`/`f14d759`. Candidata `0.6.0-rc.3` preparada e depois publicada como pré-release em 07/12/2026 (CI Windows #76 verde no `f14d759`, tag `v0.6.0-rc.3`, Release Windows #5 com assets validados). Decisão desta subfase: `E9.8` em `docs/DECISIONS.md`; o encerramento da 9.5 está em `E9.5.2`.

## 1. Escopo fechado

- 9.0: baseline, matriz e modelo congelados (`E9.0`).
- 9.1: topologia genérica de componentes (`E9.1`).
- 9.2: reconhecimento de ecossistemas, frameworks e papéis prováveis (`E9.2`).
- 9.3: responsabilidades prováveis por diretório (`E9.3`).
- 9.4: relações HTTP frontend/backend observadas de forma conservadora (`E9.4`).
- 9.5: correção de comunicação da atualização, observações factuais e sinais conservadores no check-up (`E9.5`/`E9.5.1`/`E9.5.2`, **concluída em 08/12/2026**).
- 9.6: apresentação acessível na desktop e mensagens aditivas na extensão (`E9.6`).
- 9.7: matriz técnica de 12 fixtures, com 6 testes de integração no núcleo (`E9.7`, validação humana **pendente**).
- 9.8: documentação, compatibilidade e preparação/publicação da candidata `0.6.0-rc.3` (**publicada em 07/12/2026** como pré-release).

## 2. Capacidade real após a Etapa 9

- A descoberta sem contrato identifica componentes por manifests e agrupamentos de diretório, sem depender de nomes fixos.
- Papéis prováveis (`frontend`, `backend`, `full_stack`, `unknown`) usam confiança qualitativa e evidência; `specialized_label` não aumenta confiança.
- Responsabilidades por diretório são sugestões de baixa/média confiança; conflito interno vira ressalva.
- Relações HTTP literais podem ficar `matched`; URL externa, rota/chamada dinâmica, ambiguidade e ausência de destino permanecem explícitas.
- O check-up resume componentes nomeados (com caminho e ecossistema), pacotes declarados, papéis prováveis, tecnologias reconhecidas, responsabilidades sugeridas (com caminho e confiança) e relação HTTP agregada, sempre como observação; os dois sinais de fronteira continuam conservadores.
- A desktop mostra tipo provável, partes, conexões, confirmado/hipótese e detalhes técnicos; a extensão mostra as mesmas partes no canal de saída; a CLI mantém texto/Markdown/JSON compatíveis.
- Nenhum dado novo cria `rule_id`, achado, aprovação arquitetural ou gravação de `auditor.toml`.

## 3. Compatibilidade preservada

- Sem alteração de regras de conformidade: 12 `rule_id`s estáveis.
- Sem alteração de check-up estrutural: 3 verificações estáveis (`checkup.cycle`, `checkup.duplicated_block`, `checkup.concentration`).
- Sem alteração de contrato: leitura de v1/v2/v3 preservada; nenhuma conversão automática.
- Sem alteração de persistência: SQLite v4 preservado; `report_schema_version` 2 (descoberta/conformidade) e 3 (check-up) preservados.
- Sem dependências novas, sem workflows novos, sem tag, sem release e sem publicação.

## 4. Versão

- Publicada: `0.6.0-rc.3` (`v0.6.0-rc.3`) em 07/12/2026 como pré-release; `0.6.0-rc.2` permanece publicada como release anterior.
- Justificativa para bump: Etapas 8 e 9 adicionaram check-up, contexto para IA, topologia/papéis/responsabilidades/relações HTTP e apresentação acessível, com mudança visível para usuário e sem mudança de regras/schemas.
- Não publicado após `0.6.0-rc.3`: o complemento `E9.5.1` (dependência local declarada) e o encerramento `E9.5.2` (resumo de tecnologias/responsabilidades) estão no `main`, mas não em release; exigem nova candidata `0.6.0-rc.4` se forem distribuídos.
- **Publicação confirmada (07/12/2026):** CI Windows #76 verde no `f14d759`; tag `v0.6.0-rc.3` enviada com confirmação explícita; Release Windows #5 (run 47805078619) concluído com sucesso (8m 38s; warning não bloqueante: licença ausente); assets validados por HTTP 200 (`Vibe.Coding.Auditor_0.6.0-rc.3_x64-setup.exe`, `.sig`, `latest.json`, `SHA256SUMS.txt`, `vibe-coding-auditor-cli-0.6.0-rc.3-windows-x64.zip`, `vibe-coding-auditor-0.6.0-rc.3.vsix`); `latest.json` com versão/URL/assinatura coerentes e `SHA256SUMS.txt` com 6 entradas.

## 5. Comandos executados e resultados

### Após o bump para `0.6.0-rc.3`

| Comando | Resultado |
|---|---|
| `node scripts/check-version.mjs` | Código `0`; `0.6.0-rc.3` |
| `node --test tests/version.test.mjs tests/updateManifest.test.mjs` | **8 passed, 0 failed** |
| `node -e "JSON.parse(require('fs').readFileSync('apps/desktop/src-tauri/tauri.conf.json','utf8')); console.log('tauri.conf.json valid')"` | Código `0`; `tauri.conf.json valid` |
| `cargo fmt --all --check` | Código `0` |
| `cargo check --workspace` | Código `0` |
| `cargo test --workspace` | **407 passed, 0 failed** (14 CLI unit, 13 integração, 6 fixtures, 344 núcleo, 6 matriz 9.7, 24 desktop, 0 doc-tests) |
| `cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings` | Código `0` |
| `npm --prefix apps/desktop test` | **66 passed, 0 failed** |
| `npm --prefix apps/desktop run build` | Código `0` |
| `npm --prefix extensions/vscode test` | **30 passed, 0 failed** |
| `cargo build --release -p auditor-cli` | **Falhou**: `link.exe` não encontrado no ambiente (MSVC linker ausente no PATH/instalação detectada) |
| `node --test tests/e2e/cli/cli.e2e.test.mjs` | **12 passed, 2 failed** porque o binário de release existente ainda é `0.6.0-rc.2`; as falhas são de versão esperada (`rc.3`) vs binário antigo, não de comportamento funcional |

### Encerramento da 9.5 em 08/12/2026

| Comando | Resultado |
|---|---|
| `cargo fmt --all -- --check` | Código `0` |
| `cargo test -p auditor-core audit::tests::checkup_ --lib` | **9 passed, 0 failed** |
| `cargo test --workspace` | **411 passed, 0 failed** (14 CLI unit, 13 CLI integração, 6 fixtures, 348 núcleo, 6 matriz 9.7, 24 desktop, 0 doc-tests) |
| `cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings` | Código `0` |
| `npm --prefix apps/desktop test` | **67 passed, 0 failed** |
| `npm --prefix extensions/vscode test` | **30 passed, 0 failed** |
| `node scripts/check-version.mjs` | Código `0`, versão `0.6.0-rc.3` |
| `node --test tests/version.test.mjs tests/updateManifest.test.mjs` | **8 passed, 0 failed** |

Nenhuma tag, release ou publicação foi feita nesta rodada. As mudanças desde `v0.6.0-rc.3` permanecem registradas em `CHANGELOG.md` como não publicadas; a próxima candidata, se necessária, continua `0.6.0-rc.4`.

### Validações já registradas e não reexecutadas (sem mudança de produção)

- E2E da CLI contra binário release `0.6.0-rc.2`: **14 passed** em 9.7 (`docs/validation/etapa-9/9.7.md`).
- E2E desktop em janela real, extensão em host real VS Code `1.146.0`, instalador NSIS local e VSIX local: validados na rodada de 9.6/builds de 01/12/2026, sem reexecução nesta preparação.

## 6. Limitações honestas

- **Cobertura da 9.5:** encerrada sem novos alertas; o resumo de tecnologias/responsabilidades é informativo e os sinais de fronteira continuam limitados a importação resolvida e dependência local declarada com papéis não ambíguos. Casos dinâmicos/não resolvidos, políticas declaradas e camadas internas permanecem fora.
- **Validação humana concluída administrativamente:** o piloto foi concluído em 09/12/2026 conforme confirmação do responsável (`E9.7.2`). Os formulários anonimizados e as métricas detalhadas não foram anexados ao repositório nesta atualização, portanto nenhum percentual de compreensão, tempo ou acerto é afirmado. Registro em `docs/validation/etapa-9/9.7-piloto-resultados.md`; protocolo em `docs/validation/etapa-9/9.7-piloto.md`.
- **Cobertura de descoberta limitada:** papéis Python não são inferidos por nome de distribuição; chamadas/rotas HTTP dinâmicas, templates complexos, baseURL/proxy/env e associação entre linguagens diferentes sem equivalência determinística permanecem como revisão/limitação.
- **Build de release da CLI não reproduzido neste ambiente (naquela data):** o linker MSVC (`link.exe`) não estava no `PATH`, então o executável `target/release/vibe-coding-auditor-cli.exe` não foi recompilado localmente para `0.6.0-rc.3`. O artefato publicado da CLI veio do CI. Isso foi resolvido em 08/12/2026 com `Launch-VsDevShell.ps1` na candidata `rc.4`; ver seção 9.

## 7. Status de publicação (atualizado em 07/12/2026)

- [x] Commit da preparação publicado: `f14d759`.
- [x] CI verde no commit: CI Windows #76 (sucesso).
- [x] Tag `v0.6.0-rc.3` criada/enviada com confirmação explícita.
- [x] Release Windows #5 concluído com sucesso (8m 38s; warning não bloqueante: licença ausente).
- [x] Assets validados (HTTP 200): setup, `.sig`, `latest.json` (version `0.6.0-rc.3`), `SHA256SUMS.txt` (6 entradas), ZIP da CLI, VSIX.

## 8. Próximos passos recomendados (sem executar automaticamente)

1. Em ambiente com MSVC/Build Tools, recompilar a CLI release (`cargo build --release -p auditor-cli`) e rerodar `node --test tests/e2e/cli/cli.e2e.test.mjs` (concluído em 08/12/2026 para a `rc.4`; ver seção 9).
2. [x] Piloto humano da 9.7 concluído em 09/12/2026 conforme confirmação do responsável (`E9.7.2`). Manter o protocolo em `docs/validation/etapa-9/9.7-piloto.md` para rodadas futuras e anexar os formulários anonimizados, se disponíveis, sem inventar métricas.
3. Se as mudanças não publicadas forem distribuídas, preparar e publicar uma nova candidata `0.6.0-rc.4` somente por tag e após CI verde, com confirmação explícita. A preparação local foi feita em 08/12/2026 (`E9.8.1`) e o instalador foi reconstruído com correções de experiência em 09/12/2026 (`E9.8.2`); a publicação continua pendente.

## 9. Candidata `0.6.0-rc.4` e instalador local (08/12/2026, reconstruído em 09/12/2026)

- Decisão `E9.8.1`: quatro manifestos, `Cargo.lock`, os dois lockfiles npm e o endpoint do atualizador passaram a `0.6.0-rc.4`; nada foi publicado.
- Decisão `E9.8.2`: correções de experiência do assistente; por decisão do usuário, o instalador `0.6.0-rc.4` foi reconstruído em 09/12/2026 com o mesmo número, substituindo o artefato local anterior.
- CLI release e instalador NSIS recompilados com MSVC via `Launch-VsDevShell.ps1`; o binário incluído responde `0.6.0-rc.4`.
- Instalador assinado localmente com o certificado autoassinado (`Authenticode Status = Valid`, thumbprint `DA8DAE5452137945074F86DF85846E7F11893960`, SHA256 `B875CC1AE7843419649EA896783A93E2764997E79E81399BD99E74A9A2B40DDB`).
- Desinstalador embutido validado com `scripts/check-uninstall-cleanup.ps1` = **12 PASS, código 0**; o script foi corrigido para não abortar a restauração do registro por causa do stderr do `reg.exe`.
- Relatório completo: `docs/validation/etapa-9/instalador-0.6.0-rc.4.md`.
- Limitação: sem a chave privada do atualizador, o build local não gerou `.sig` nem `latest.json`; a assinatura é autoassinada e o artefato não é release oficial.

## 10. Fechamento da Etapa 9 (09/12/2026)

- Decisão `E9.9`: a Etapa 9 é declarada concluída após as subfases 9.0–9.8, as correções de experiência do assistente (`E9.8.2`) e a confirmação de conclusão do piloto humano (`E9.7.2`).
- A candidata `0.6.0-rc.4` continua **local e não publicada**; a pré-release publicada permanece `0.6.0-rc.3`. Nenhuma tag ou release foi criada por este fechamento.
- Formulários e métricas detalhadas do piloto não estão anexados ao repositório; nenhum percentual ou resultado numérico é afirmado. O registro está em `docs/validation/etapa-9/9.7-piloto-resultados.md`.
- As limitações técnicas da descoberta permanecem as registradas em `docs/validation/etapa-9/9.7.md`.
- Promover uma versão estável `0.6.0` continua dependendo de decisão explícita, CI verde e tag.
