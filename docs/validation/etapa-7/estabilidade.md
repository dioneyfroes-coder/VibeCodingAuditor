# Etapa 7.1 — Estabilidade visual do desktop

Registro da investigação do comportamento relatado pelo usuário em 28/11/2026: a janela “parece fechar/reabrir” ao abrir o aplicativo e ao clicar em “Selecionar pasta”.

## Investigação

| Ação | Resultado |
|---|---|
| Amostragem de `MainWindowHandle`, visibilidade e título a cada 50 ms durante 2 s no instalado `0.6.0-rc.1` | Um único handle (`1114760`), sempre visível e responsivo após ~100 ms; nenhum fechamento/reabertura de janela |
| Leitura do código | `App.tsx` não chama `location.reload()` nem recria janelas; `tauri.conf.json` define apenas a janela `main`; o seletor usava `open()` do plugin JS sem pai explícito |
| Tentativa de iniciar com `visible: false` e mostrar após 120 ms | O `tauri-driver` não conseguiu criar sessão (`POST /session` expirou); a janela oculta é incompatível com o E2E. A alteração foi revertida |
| Depuração com build feito apenas por `cargo build` | A janela abria `http://localhost:5173/` (página de erro do Edge), não o bundle; por isso o E2E via nenhum `<input>`. O mesmo ocorre ao apontar `VCA_APP_BINARY` para `target\release\auditor-desktop.exe` obtido só com Cargo. O teste válido exige `npm --prefix apps/desktop run tauri -- build` e apontar para o app instalado |
| Captura de 40 quadros a cada 50 ms na abertura do binário release | Um único processo/janela; quadros 00–13 mostram fundo claro `#e1d4ce`, quadros 14–36 mostram a interface escura `#2d1e18` e 37–39 mostram outra janela na frente. Ou seja: há repaint tardio do WebView2, não fechamento/reabertura |

## Correções aplicadas

- `select_project_folder` é agora um comando Tauri que usa `DialogExt::file().set_parent(&window)`; o dialog nativo passa a ser filho da janela principal, em vez de janela independente na barra de tarefas.
- `tauri.conf.json` define `backgroundColor: #0f1724`, o mesmo fundo do CSS; a captura quadro a quadro, porém, ainda registrou ~700 ms de fundo claro antes da primeira pintura do conteúdo, portanto a configuração sozinha não elimina o efeito no WebView2/Windows 11 deste host.
- O campo de seleção continua no estadoReact e o fluxo E2E usa o campo de texto; nenhuma regra de auditoria ou contrato foi alterado.

## Verificação

| Comando | Resultado |
|---|---|
| `cargo fmt --all --check` | `0` |
| `cargo check --workspace --all-targets` | `0` |
| `cargo test -p auditor-desktop` | `0` (17 testes) |
| `npm --prefix apps/desktop run build` | `0` |
| `npm --prefix apps/desktop run tauri -- build` | `0`; instalador `Vibe Coding Auditor_0.6.0-rc.2_x64-setup.exe` |
| Instalação silenciosa em `%TEMP%\vca-instalacao-teste` | código `0` |
| `npm --prefix apps/desktop run test:e2e`, com `TAURI_DRIVER_PATH`, `VCA_EDGEDRIVER_DIR` e `VCA_APP_BINARY` apontando para o app instalado | `0`; `3 passed, 3 total`; `7 passing`; WebView2 `158.0.4370.45` |

## Limitação

A telemetria não reproduziu recriação da janela na abertura: a amostragem de handle e a captura de quadros mostram um único processo, com troca de fundo claro/escuro por ~700 ms antes da interface. O relato de “fechar/reabrir” pode corresponder a esse repaint tardio e à troca de foco do dialog nativo. `backgroundColor` e o dialog ancorado não eliminaram o repaint neste host; esconder a janela e exibi-la depois quebrou o E2E e foi revertido. Não há prova automatizada de ausência de flicker — WebdriverIO não mede repaints. O usuário deve conferir visualmente a candidata `0.6.0-rc.2`; uma correção mais profunda exigiria nova decisão (por exemplo, splash nativa), fora do escopo desta etapa.
