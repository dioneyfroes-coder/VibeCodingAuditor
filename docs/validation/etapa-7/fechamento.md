# Etapa 7 — Fechamento e publicação da pré-release `0.6.0-rc.2`

Registro do fechamento em 29/11/2026 no Windows 11 local. As fases 7.1 a 7.7 foram cometidas e enviadas separadamente em 28/11/2026; a fase 7.8 corrigiu o pipeline de release e republicou a candidata em 29/11/2026. Nenhuma regra de auditoria, `auditor.toml` de projeto auditado, dependência de runtime ou chave privada foi versionada. A tag estável `v0.6.0` não foi criada.

## Commits das fases

| Fase | Commit | Assunto |
|---|---|---|
| 7.1 | `af10d3b` | `fix: estabiliza janela e prepara candidata 0.6.0-rc.2` |
| 7.2 | `c2dce50` | `fix: apaga dados registrados ao desinstalar` |
| 7.3 | `1313652` | `feat: assina instalador no workflow de release` |
| 7.4 | `23df079` | `feat: adiciona atualizador manual assinado` |
| 7.5 | `93f4681` | `docs: fecha etapa 7 com candidata 0.6.0-rc.2` |
| 7.6 | `52c4bf9` | `feat: assina release com certificado autoassinado` |
| 7.7 | `2f050bb` | `fix: verifica assinatura pela impressao digital fixada` |
| 7.7 (E2E) | `81fbb32` | `fix: repassa variaveis do E2E ao processo de integridade media` |
| 7.7 (E2E) | `a90107e` | `fix: propaga PATH e variaveis do driver ao E2E no CI` |
| 7.8 | `42b388a` | `fix: normaliza nomes dos assets no manifesto da release` |
| 7.8 | `e044ce8` | `fix: aguarda montagem da interface no E2E desktop` |

`HEAD` e `origin/main` estão em `e044ce8`. A tag `v0.6.0-rc.1` permanece em `04b4b7447ef6381e82a1ec985f9120e62dcf3099`; `v0.6.0-rc.2` aponta para `e044ce83ed77932960526f4caa174e9253a1febe`. `v0.6.0` não existe.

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
| `git diff --check` | `0` |

O E2E desktop da candidata instalada foi executado com o binário em `%LOCALAPPDATA%\Vibe Coding Auditor\auditor-desktop.exe`, `TAURI_DRIVER_PATH` apontando para o `tauri-driver` local e `VCA_EDGEDRIVER_DIR` apontando para o `msedgedriver` 158. O comando foi envolvido por `scripts/windows/run-deelevated.ps1` para evitar a limitação do WebView2 com integridade alta. Resultado: `npm --prefix apps/desktop run test:e2e` = `0` (`3 passed, 3 total`, `7 passing`, WebView2 `158.0.4370.45`). Os três arquivos cobriram Builder, fluxos reais do desktop e persistência do histórico após reinício.

## Diagnóstico do E2E no CI

O CI do commit corrigido pela `E7.7` (`2f050bb`) falhou no E2E desktop: `runas.exe` iniciava o filho com um ambiente novo e não repassava `VCA_EDGEDRIVER_DIR`, `VCA_APP_BINARY` ou `TAURI_DRIVER_PATH`. A correção propagou essas variáveis, mas o CI `46217539322` ainda falhou: o `tauri-driver` não encontrava o `msedgedriver` 157 instalado pelo workflow e tentava baixá-lo, com erro de overload do `ExtractToDirectory` no PowerShell 5.1 do runner.

O ambiente passado ao serviço continha apenas `PATH`, e o PATH do processo de integridade média não era propagado. A correção final repassa `PATH` em `scripts/windows/run-deelevated.ps1` e usa o ambiente completo em `apps/desktop/e2e/wdio.conf.mjs`, com o diretório do driver na frente. O CI `46263631760` terminou com `0` no commit `a90107e`.

O CI `46268372834` do commit `42b388a` voltou a falhar no E2E desktop. O driver 157 estava instalado e no PATH; o aviso do `@wdio/tauri-service` sobre o formato `Microsoft Edge WebDriver` não era fatal. A asserção falhou porque a janela Tauri abriu antes da primeira pintura do React em um host mais lento, deixando o campo de raiz ausente quando o helper tentou usá-lo. `apps/desktop/e2e/helpers.mjs` agora espera os elementos com `browser.waitUntil` antes de interagir. Localmente, um `tauri-driver` órfão na porta `4444` também produziu instabilidade; após encerrar apenas esse processo de teste e definir `TAURI_DRIVER_PATH`/`VCA_EDGEDRIVER_DIR`, `npm --prefix apps/desktop run test:e2e` = `0` (`3 passed`, `7 testes`). O CI final `46270504521` terminou com `0` (`verify` 6m23s, `E2E Windows` 9m18s).

## Bug do manifesto da release

A release `v0.6.0-rc.2` chegou a ser publicada pelo run `46265206318` depois que um `504 Gateway Timeout` no `gh release create` foi resolvido com `gh run rerun ... --failed`. A verificação dos artefatos baixados encontrou um problema real: `latest.json` apontava para `.../Vibe%20Coding%20Auditor_0.6.0-rc.2_x64-setup.exe`, que retornava `404`, enquanto o GitHub publicou o asset como `Vibe.Coding.Auditor_0.6.0-rc.2_x64-setup.exe`. `SHA256SUMS.txt` também usava os nomes com espaços.

A causa é que o `gh CLI` substitui espaços por pontos no nome do asset publicado, mas o workflow gerava o manifesto e os checksums a partir do nome local do arquivo. `.github/workflows/release.yml` agora normaliza `$installer.Name` e `$signature.Name` com `.Replace(' ', '.')` antes de copiar para o staging, montar a URL e calcular os hashes. A release com manifesto quebrado foi apagada; a tag foi removida no remoto e no local, recriada em `e044ce8` e enviada novamente. Esse ciclo preservou a rastreabilidade tag → CI aprovado → release.

## Execuções remotas

| Run | Workflow | Commit/tag | Resultado |
|---|---|---|---|
| `46202920057` | CI Windows | `52c4bf9` | `0` — aprovado antes da primeira tag |
| `46204119285` | Release Windows | `v0.6.0-rc.2` em `52c4bf9` | cancelado após travar `1h32m58s` na importação do certificado; sem artefatos |
| `46216141764` | CI Windows | `2f050bb` | falha no E2E por variáveis perdidas no `runas` |
| `46217539322` | CI Windows | `81fbb32` | falha no E2E por `msedgedriver` não encontrado |
| `46263631760` | CI Windows | `a90107e` | `0` — `verify` 8m18s, `E2E Windows` 9m53s |
| `46265206318` | Release Windows | `v0.6.0-rc.2` em `a90107e` | publicação com `latest.json` quebrado; substituída |
| `46268372834` | CI Windows | `42b388a` | falha intermitente no E2E desktop |
| `46270504521` | CI Windows | `e044ce8` | `0` — `verify` 6m23s, `E2E Windows` 9m18s |
| `46272079145` | Release Windows | `v0.6.0-rc.2` em `e044ce8` | `0` — preflight 19s, build/publish 9m28s |

A última execução gerou apenas a anotação não bloqueante `LICENSE, LICENSE.md, or LICENSE.txt not found` do GitHub. Nenhum PFX, senha ou chave privada apareceu em log ou foi versionado.

## Validação da release final

`gh release download v0.6.0-rc.2 --repo dioneyfroes-coder/VibeCodingAuditor --dir <temp>\vca-release-final-rc2 --clobber` = `0`. A release está marcada como `isPrerelease=true`. Seis assets foram publicados:

| Asset | Verificação |
|---|---|
| `Vibe.Coding.Auditor_0.6.0-rc.2_x64-setup.exe` | hash confere; `Authenticode Status: Valid` |
| `Vibe.Coding.Auditor_0.6.0-rc.2_x64-setup.exe.sig` | hash confere; assinatura igual à do `latest.json` |
| `latest.json` | hash confere; `version = 0.6.0-rc.2`; `platforms.windows-x86_64` |
| `vibe-coding-auditor-cli-0.6.0-rc.2-windows-x64.zip` | hash confere |
| `vibe-coding-auditor-0.6.0-rc.2.vsix` | hash confere |
| `SHA256SUMS.txt` | seis linhas; nomes normalizados |

`SHA256SUMS.txt` também contém uma linha para `release-notes.md`, que é o corpo da release e não é um asset separado. Os cinco assets verificáveis listados no arquivo tiveram `Get-FileHash ... -Algorithm SHA256` igual ao valor publicado. A URL em `latest.json` é `https://github.com/dioneyfroes-coder/VibeCodingAuditor/releases/download/v0.6.0-rc.2/Vibe.Coding.Auditor_0.6.0-rc.2_x64-setup.exe`, correspondente ao instalador baixado.

A assinatura do instalador foi lida com `Get-AuthenticodeSignature`: status `Valid`, signatário `CN=Vibe Coding Auditor (autoassinado), O=Vibe Coding Auditor`, impressão digital `DA8DAE5452137945074F86DF85846E7F11893960` e `TimeStamperCertificate=True`. Essa é a mesma credencial fixada no workflow (`E7.7`).

## Artefatos locais

- Build Tauri com `TAURI_SIGNING_PRIVATE_KEY` fora do repositório: `0`; gerou `target\release\bundle\nsis\Vibe Coding Auditor_0.6.0-rc.2_x64-setup.exe` e o `.sig` correspondente.
- `node scripts/build-update-manifest.mjs ... --output <temp>\vca-updater-latest.json`: `0`; manifesto com `version`, `notes`, `pub_date` e somente `platforms.windows-x86_64`.
- Instalação silenciosa do NSIS `0.6.0-rc.2`: `0`; E2E executado sobre o aplicativo instalado, não sobre `target\release\auditor-desktop.exe`.
- A chave privada do atualizador ficou em `C:\Users\dratz\AppData\Local\Temp\opencode\vca-updater-keys\vca.key` e o segredo `TAURI_SIGNING_PRIVATE_KEY` foi cadastrado no repositório. Nenhum PFX, senha ou chave privada foi versionado.

## Documentação

- `README.md`: distribuição, assets normalizados, segredos, atualizador manual, limpeza no desinstalar e limitações da assinatura autoassinada.
- `CHANGELOG.md`: entrada da pré-release `0.6.0-rc.2` como publicada, com correções e validações da release.
- `docs/DECISIONS.md`: decisões `E7.5` de fechamento sem tag, `E7.6` de assinatura autoassinada gratuita, `E7.7` de verificação por impressão digital fixada e `E7.8` de correção e republicação.
- `docs/ROADMAP.md`: Etapa 7 marcada como concluída com a release publicada.

## Estado da release

A pré-release `0.6.0-rc.2` está publicada em `https://github.com/dioneyfroes-coder/VibeCodingAuditor/releases/tag/v0.6.0-rc.2`, com tag no commit `e044ce8`. A versão estável `0.6.0` depende de nova decisão e tag. Builds locais continuam sem assinatura de código e não devem ser distribuídos como release oficial.

## Limitações remanescentes

- O download e a confirmação do atualizador pela interface não foram exercitados em um Windows de usuário fora desta máquina; a URL, a assinatura do manifesto e o `.sig` publicados foram validados diretamente.
- A credencial é autoassinada: a assinatura prova integridade e o CI fixa o signatário/carimbo de tempo, mas não estabelece identidade pública. Usuários finais podem ver “Publicador desconhecido” e SmartScreen (`E7.6`/`E7.7`).
- O repaint claro inicial da janela não foi eliminado neste host; a decisão `E7.1` manteve `backgroundColor` e o seletor nativo ancorado, mas a inspeção visual final da candidata instalada continua pendente.
- Diálogo interativo do desinstalador não foi automatizado; a validação cobriu os caminhos silenciosos no instalador real (`E7.2`).
- Somente Windows 11 x64 local foi validado; host limpo, VM, Docker, Linux e matriz multiplataforma permanecem fora de escopo (`E6.9`).
- A exclusão pré-existente de `PLANO_ETAPA_3_MODIFICACOES_E_EXECUCOES.md` foi preservada fora dos commits.
