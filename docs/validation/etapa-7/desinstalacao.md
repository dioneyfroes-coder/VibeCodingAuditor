# Etapa 7.2 — Limpeza de dados no desinstalar

Registro da implementação validada em 28/11/2026 no Windows 11 local. O objetivo é remover dados do aplicativo somente após confirmação explícita e apagar contratos apenas das raízes registradas pelo aplicativo.

## Comportamento implementado

- O comando Tauri `register_project` grava a raiz canonicalizada em `%APPDATA%\com.vibecodingauditor.desktop\registered-projects.txt`, sem duplicatas e sem quebras de linha no caminho. O arquivo é UTF-8 sem BOM, com uma raiz por linha.
- `App.tsx` registra a raiz antes de `history_record`; `BuilderWizard.tsx` registra depois da gravação aprovada do contrato. Nenhuma varredura de disco é feita.
- O hook NSIS `NSIS_HOOK_PREUNINSTALL` lê esse manifesto, mostra a lista de `auditor.toml` que serão removidos e pede confirmação `Sim/Não` na desinstalação interativa.
- Em desinstalação silenciosa, `/DELETEAPPDATA` é aceito como confirmação não interativa. `/S` sem essa opção preserva os dados, e atualizações também preservam.
- Confirmada a remoção, o próprio template do Tauri apaga `%APPDATA%\<identifier>` e `%LOCALAPPDATA%\<identifier>`; o hook remove somente os `auditor.toml` das raízes do manifesto antes dessa limpeza.

## Investigação do bloqueio

O primeiro build com hook falhou na validação: o diretório de dados não era removido. O isolamento do template mostrou que a remoção padrão funcionava quando `DeleteAppDataCheckboxState` era `1`; portanto o hook não estava configurando essa variável. A causa foi o uso invertido dos argumentos de `FileRead` no hook (`FileRead $VcaLine $VcaHandle` em vez de `FileRead $VcaHandle $VcaLine`). Com a ordem correta, o manifesto é lido, os contratos listados são removidos e a confirmação chega ao template. Nenhum caminho de raiz não registrado é consultado.

## Verificação

| Comando | Resultado |
|---|---|
| `cargo fmt --all --check` | `0` |
| `cargo check --workspace --all-targets` | `0` |
| `cargo test -p auditor-desktop` | `0` (20 testes) |
| `cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings` | `0` |
| `npm --prefix apps/desktop test` | `0` (43 testes) |
| `npm --prefix apps/desktop run build` | `0` |
| `npm --prefix apps/desktop run tauri -- build` | `0`; instalador `Vibe Coding Auditor_0.6.0-rc.2_x64-setup.exe` |
| `Select-String -Path target\release\nsis\x64\installer.nsi -Pattern 'uninstall-hooks.nsh'` | include absoluto do hook presente na linha 32 |
| `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/check-uninstall-cleanup.ps1` | `0` (12 asserções PASS) |

Cenários automatizados pelo script, com instalação e registros isolados e restaurados ao final:

1. `/S /DELETEAPPDATA`: código `0`; diretório de dados removido; `auditor.toml` da raiz registrado removido; `auditor.toml` de raiz não registrada preservado.
2. `/S`: código `0`; diretório de dados, `auditor.db` e `auditor.toml` registrado preservados.

## Limitações

- A confirmação interativa com `MessageBox` não é automatizada: o WebdriverIO/Tauri Driver não cobre o desinstalador. O diálogo foi revisado por código e os dois caminhos silenciosos foram exercitados no instalador real.
- Somente o diretório de dados padrão do Tauri é removido. Se o usuário escolheu um banco fora de `%APPDATA%\com.vibecodingauditor.desktop`, esse arquivo não é apagado automaticamente; a lista no diálogo continua limitada aos contratos registrados.
- Projetos nunca registrados pelo aplicativo não têm contrato removido; isso evita varredura irrestrita.
- A remoção apaga o arquivo `auditor.toml`, não diretórios do projeto nem outro arquivo do usuário.
- O manifesto é apagado junto com o diretório de dados. Se ele for removido manualmente antes da desinstalação, nenhum contrato será apagado, mas os dados do aplicativo ainda podem ser removidos após confirmação.
