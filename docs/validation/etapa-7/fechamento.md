# Etapa 7.5 — Fechamento da Etapa 7 e candidata `0.6.0-rc.2`

Registro do fechamento em 28/11/2026 no Windows 11 local. As fases 7.1 a 7.4 foram cometidas e enviadas separadamente; nesta fase final não houve mudança de regra de auditoria, contrato de projeto auditado ou artefato de release oficial.

## Commits das fases

| Fase | Commit | Assunto |
|---|---|---|
| 7.1 | `af10d3b` | `fix: estabiliza janela e prepara candidata 0.6.0-rc.2` |
| 7.2 | `c2dce50` | `fix: apaga dados registrados ao desinstalar` |
| 7.3 | `1313652` | `feat: assina instalador no workflow de release` |
| 7.4 | `23df079` | `feat: adiciona atualizador manual assinado` |

`HEAD` e `origin/main` estavam em `23df079` no início do fechamento. A tag `v0.6.0-rc.1` permanece em `04b4b7447ef6381e82a1ec985f9120e62dcf3099`; `v0.6.0-rc.2` e `v0.6.0` não foram criadas.

## Suíte completa

Todos os comandos abaixo foram executados nesta máquina e terminaram com código `0`.

| Comando | Resultado |
|---|---|
| `cargo fmt --all --check` | `0` |
| `cargo check --workspace --all-targets` | `0` |
| `cargo test --workspace` | `0` — 331 testes (núcleo 285, CLI 26, desktop 20) |
| `cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings` | `0` |
| `node scripts/check-version.mjs` | `0` — `0.6.0-rc.2` |
| `node --test tests/version.test.mjs tests/updateManifest.test.mjs` | `0` — 8 testes |
| `node --test tests/e2e/cli/cli.e2e.test.mjs` | `0` — 10 testes |
| `npm --prefix apps/desktop test` | `0` — 44 testes |
| `npm --prefix extensions/vscode test` | `0` — 21 testes |
| `npm --prefix extensions/vscode run test:e2e` | `0` — host real do VS Code `1.146.0` |
| `npx --yes js-yaml .github/workflows/release.yml > $null` | `0` |

O E2E desktop da candidata instalada foi executado com o binário em `%LOCALAPPDATA%\Vibe Coding Auditor\auditor-desktop.exe`, `TAURI_DRIVER_PATH` apontando para o `tauri-driver` local e `VCA_EDGEDRIVER_DIR` apontando para o `msedgedriver` 158. O comando foi envolvido por `scripts/windows/run-deelevated.ps1` para evitar a limitação do WebView2 com integridade alta. Resultado: `npm --prefix apps/desktop run test:e2e` = `0` (`3 passed, 3 total`, `7 passing`, WebView2 `158.0.4370.45`). Os três arquivos cobriram Builder, fluxos reais do desktop e persistência do histórico após reinício.

## Diagnóstico do E2E no CI

O CI do commit corrigido pela `E7.7` (`2f050bb`) falhou no E2E desktop: `runas.exe` iniciava o filho com um ambiente novo e não repassava `VCA_EDGEDRIVER_DIR`, `VCA_APP_BINARY` ou `TAURI_DRIVER_PATH`. A correção propagou essas variáveis, mas o CI `46217539322` ainda falhou: o `tauri-driver` não encontrava o `msedgedriver` 157 instalado pelo workflow e tentava baixá-lo, com erro de overload do `ExtractToDirectory` no PowerShell 5.1 do runner.

O ambiente passado ao serviço continha apenas `PATH`, e o PATH do processo de integridade média não era propagado. A correção final repassa `PATH` em `scripts/windows/run-deelevated.ps1` e usa o ambiente completo em `apps/desktop/e2e/wdio.conf.mjs`, com o diretório do driver na frente. Validação local: `npm --prefix apps/desktop run test:e2e` = `0` (`3 passed, 3 total`, `7 testes`, WebView2 `158.0.4370.45`); `npm --prefix apps/desktop test` = `0` (44); parser do PowerShell = `0` erro; `git diff --check` = `0`. A verificação em CI com a correção ainda está pendente.

## Artefatos locais

- Build Tauri com `TAURI_SIGNING_PRIVATE_KEY` fora do repositório: `0`; gerou `target\release\bundle\nsis\Vibe Coding Auditor_0.6.0-rc.2_x64-setup.exe` e o `.sig` correspondente.
- `node scripts/build-update-manifest.mjs ... --output <temp>\vca-updater-latest.json`: `0`; manifesto com `version`, `notes`, `pub_date` e somente `platforms.windows-x86_64`.
- Instalação silenciosa do NSIS `0.6.0-rc.2`: `0`; E2E executado sobre o aplicativo instalado, não sobre `target\release\auditor-desktop.exe`.
- A chave privada do atualizador ficou em `C:\Users\dratz\AppData\Local\Temp\opencode\vca-updater-keys\vca.key` e o segredo `TAURI_SIGNING_PRIVATE_KEY` foi cadastrado no repositório. Nenhum PFX, senha ou chave privada foi versionado.

## Documentação

- `README.md`: distribuição, segredos, atualizador manual, limpeza no desinstalar e limitações da assinatura autoassinada.
- `CHANGELOG.md`: entrada da pré-release `0.6.0-rc.2`, ainda sem publicação oficial.
- `docs/DECISIONS.md`: decisões `E7.5` de fechamento sem tag, `E7.6` de assinatura autoassinada gratuita e `E7.7` de verificação por impressão digital fixada.
- `docs/ROADMAP.md`: Etapa 7 marcada como concluída com as ressalvas abaixo.

## Estado da release

A candidata `0.6.0-rc.2` está pronta no código e validada localmente, mas **não foi publicada**. As decisões `E7.6`/`E7.7` configuraram uma credencial autoassinada gratuita nos segredos `WINDOWS_CERTIFICATE` e `WINDOWS_CERTIFICATE_PASSWORD` e trocaram a confiança na raiz do runner pela fixação da impressão digital do signatário.

O CI do commit `52c4bf9` foi aprovado e a tag `v0.6.0-rc.2` foi criada. A primeira execução do workflow de release (#46204119285) travou por `1h32m58s` na importação do certificado e foi cancelada sem publicar artefatos; a tag será recriada no commit corrigido pela `E7.7`. Faltam:

1. novo CI aprovado no commit corrigido;
2. workflow de release gerando instalador assinado, `.sig` e `latest.json`;
3. publicação da tag `v0.6.0-rc.2` como pré-release.

Até que esses itens ocorram, builds locais continuam sem assinatura de código e não devem ser distribuídos como release oficial. Usuários finais podem ver “Publicador desconhecido”.

## Limitações remanescentes

- Assinatura Authenticode real no GitHub Actions e download/confirmação do atualizador contra `latest.json` publicado não foram exercitados; a credencial autoassinada não estabelece publicador confiável no Windows do usuário (`E7.6`/`E7.7`).
- O repaint claro inicial da janela não foi eliminado neste host; a decisão `E7.1` manteve `backgroundColor` e o seletor nativo ancorado, mas a inspeção visual final da candidata instalada continua pendente.
- Diálogo interativo do desinstalador não foi automatizado; a validação cobriu os caminhos silenciosos no instalador real (`E7.2`).
- Somente Windows 11 x64 local foi validado; host limpo, VM, Docker, Linux e matriz multiplataforma permanecem fora de escopo (`E6.9`).
- A exclusão pré-existente de `PLANO_ETAPA_3_MODIFICACOES_E_EXECUCOES.md` foi preservada fora dos commits.
