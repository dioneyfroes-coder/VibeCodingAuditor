# Etapa 7.4 — Atualizador manual com manifesto assinado

Registro da implementação validada em 28/11/2026 no Windows 11 local. O atualizador não verifica nem baixa nada em segundo plano: o usuário clica em “Verificar atualizações”, vê a versão e as notas, e confirma a instalação em diálogo nativo separado.

## Comportamento implementado

- O backend registra `tauri_plugin_updater::Builder::new().build()`; a interface usa `check()` e `downloadAndInstall()` do plugin oficial. As permissões da janela principal são limitadas a `updater:allow-check` e `updater:allow-download-and-install`, além de `dialog:allow-ask` para a confirmação.
- `bundle.createUpdaterArtifacts = true` faz o bundler gerar `<instalador>.sig` quando `TAURI_SIGNING_PRIVATE_KEY` está disponível. A chave pública gerada pela CLI do Tauri está em `plugins.updater.pubkey`; a chave privada não está versionada e foi cadastrada como segredo `TAURI_SIGNING_PRIVATE_KEY` do repositório.
- Endpoints, em ordem: `releases/download/v{{current_version}}/latest.json` e `releases/download/v0.6.0-rc.2/latest.json`. O primeiro atende cada versão publicada; o segundo dá migração explícita da `0.6.0-rc.1` instalada para a candidata `rc.2`, porque `/releases/latest` ignora pré-releases.
- O workflow de release valida a chave privada antes do build, verifica o `.sig`, gera `latest.json` com `scripts/build-update-manifest.mjs` e publica instalador, `.sig`, manifesto, CLI, extensão e `SHA256SUMS.txt`.
- `scripts/build-update-manifest.mjs` lê a assinatura do arquivo `.sig`, exige HTTPS e versão válida, e grava somente a plataforma `windows-x86_64`. A URL do instalador usa nome com espaços codificado.
- Na instalação, `restartAfterInstall: false` impede reabertura automática. No Windows o próprio instalador encerra o aplicativo; o usuário decide quando abri-lo novamente.

## Verificação

| Comando | Resultado |
|---|---|
| `npm --prefix apps/desktop install @tauri-apps/plugin-updater@2.14.1 --save-exact` | `0`; dependência de produção fixada na versão publicada |
| `cargo fmt --all --check` | `0` |
| `cargo check --workspace --all-targets` | `0` |
| `npm --prefix apps/desktop test` | `0` (44 testes) |
| `node --test tests/updateManifest.test.mjs` | `0` (4 testes) |
| `npx --yes js-yaml .github/workflows/release.yml > $null` | `0` |
| `TAURI_SIGNING_PRIVATE_KEY=<chave local fora do repositório> npm --prefix apps/desktop run tauri -- build` | `0`; instalador `Vibe Coding Auditor_0.6.0-rc.2_x64-setup.exe` e `.sig` gerados |
| `node scripts/build-update-manifest.mjs --version 0.6.0-rc.2 --signature <sig> --url <URL HTTPS> --output <temp>/latest.json --pub-date ...` | `0`; JSON com `version`, `notes`, `pub_date` e `platforms.windows-x86_64` |
| `gh secret set TAURI_SIGNING_PRIVATE_KEY --repo dioneyfroes-coder/VibeCodingAuditor` e `gh secret list` | `0`; segredo listado sem expor valor |

A chave foi gerada com `npm --prefix apps/desktop run tauri -- signer generate --ci -w <diretório temporário fora do repositório>`, sem senha. O arquivo privado local serviu somente para validar a geração do `.sig`; o valor versionado é apenas a chave pública. Nenhum PFX, senha ou chave privada foi adicionado ao Git.

## Limitações

- Nesta validação, a assinatura real do instalador no GitHub Actions dependia dos segredos `WINDOWS_CERTIFICATE` e `WINDOWS_CERTIFICATE_PASSWORD`; a release `v0.6.0-rc.2` ainda não existia. A assinatura no GitHub Actions e a publicação do manifesto foram exercitadas depois em `E7.8`, com run `46272079145`.
- O diálogo nativo de confirmação e o download da atualização não foram exercitados de ponta a ponta em um Windows de usuário fora desta máquina. A verificação local cobre o gerador, o build assinado e o armazenamento do segredo; a release final cobre a URL, o `.sig` e o `latest.json` publicados.
- A URL fixa da `rc.2` é um caminho de migração temporário; quando uma versão estável substituir a cadeia de pré-releases, os endpoints devem ser revisados com nova decisão.
- Somente Windows x64 é suportado no manifesto. macOS, Linux e outras arquiteturas permanecem fora do escopo (`E6.9`).
- A verificação não é automática por decisão de privacidade e para preservar a escolha do usuário; não há relógio, agendamento nem download silencioso.
