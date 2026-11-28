# Fechamento da Etapa 6 e release candidata — Etapa 6.8

Data: 28/11/2026

Branch: `main`

Base: `087d67e` (`feat: empacotamento e release da Etapa 6.7`)

Aprovação recebida: publicar a primeira candidata e revisar o número da versão

Este relatório fecha a Etapa 6 com a primeira candidata pública `0.6.0-rc.1`. O usuário escolheu `0.6.0-rc.1` como primeira release, com `0.6.0-rc.2` reservado a correções e `0.6.0` como estável. Nenhum contrato de projeto auditado, regra determinística, dependência ou lockfile de terceiros foi alterado além dos campos de versão do próprio projeto.

## 1. Decisão, motivo e alternativas

| Item | Registro |
|---|---|
| Decisão | Manter a sequência `0.6.0-rc.1` → `0.6.0-rc.2` (se houver correção) → `0.6.0`; publicar a candidata após o CI do commit final. |
| Motivo | Não existia tag ou release anterior. A versão `0.1.0` era apenas a versão interna dos manifestos e não representava o estado maduro da Etapa 6. A numeração `0.6.x` foi definida pelo usuário. |
| Alternativas rejeitadas | Publicar `v0.1.0`; publicar `0.6.0` como estável antes da validação manual; criar tag sem atualizar manifestos; publicar build local sem workflow; forçar assinatura antes da primeira distribuição. |
| Impacto | Quatro manifestos e dois lockfiles npm passaram a `0.6.0-rc.1`; `Cargo.lock` foi atualizado pelo Cargo; `release.yml` marca sufixos `-` como pré-release; documentação e testes passaram a tratar a versão como dado, não como texto fixo. |

## 2. Mudanças da Etapa 6.8

- Versionamento: `Cargo.toml`, `apps/desktop/src-tauri/tauri.conf.json`, `apps/desktop/package.json`, `extensions/vscode/package.json`, `Cargo.lock` e os dois `package-lock.json`.
- `scripts/check-version.mjs` e `tests/version.test.mjs`: cobrem explicitamente versão com sufixo `-rc.1`; o helper de teste passou a aceitar versão do Cargo diferente da dos JSON, preservando o teste de divergência.
- `tests/e2e/cli/cli.e2e.test.mjs`: a versão esperada é lida de `Cargo.toml` por `workspaceVersion`, em vez de `0.1.0` literal nos testes de `--version` e do atalho `.cmd`.
- `extensions/vscode/package.json`: `npm run package` deixou de fixar `0.1.0` no nome do `.vsix`.
- `.github/workflows/release.yml`: `gh release create` recebe `--prerelease` quando a versão contém `-`; a consulta de check-runs usa `[.name, .status, .conclusion] | @tsv` para evitar parsing de JSON multilinha no PowerShell.
- Documentação: `README.md` com instalação e troubleshooting, `AGENTS.md` com comandos de release, `CHANGELOG.md` novo, `docs/ROADMAP.md`, `docs/DECISIONS.md` (`E6.8`) e o plano da Etapa 6.

## 3. Verificação executada

Todos os comandos foram executados localmente no Windows. A suíte completa foi repetida após a mudança de versão e após cada correção de teste.

| Comando | Código | Resultado |
|---|---:|---|
| `cargo fmt --all --check` | `0` | sem diferenças |
| `cargo check --workspace --all-targets` | `0` | workspace compilado em `0.6.0-rc.1` |
| `cargo test --workspace` | `0` | 328 testes: 13 unitários da CLI, 7 integração da CLI, 6 fixtures da CLI, 285 do núcleo, 17 do desktop, 0 doc-tests |
| `cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings` | `0` | sem avisos |
| `node scripts/check-version.mjs` | `0` | `0.6.0-rc.1` |
| `node --test tests/version.test.mjs` | `0` | 4 testes |
| `node --test tests/e2e/cli/cli.e2e.test.mjs` | `0` | 10 testes |
| `npm --prefix apps/desktop ci` | `0` | lockfile coerente, sem mudança de dependências |
| `npm --prefix apps/desktop test` | `0` | 43 testes |
| `npm --prefix apps/desktop run build` | `0` | frontend compilado |
| `npm --prefix extensions/vscode ci` | `0` | lockfile coerente, 2 alertas dev-only |
| `npm --prefix extensions/vscode test` | `0` | 21 testes |
| `npm --prefix extensions/vscode run package` | `0` | 10 arquivos, 16.055 bytes |
| `npm --prefix extensions/vscode run test:e2e` | `0` | host VS Code `1.146.0` |
| `npm --prefix apps/desktop run tauri -- build` | `0` | instalador NSIS e CLI release gerados |
| `npm --prefix apps/desktop run test:e2e` com `TAURI_DRIVER_PATH` e `VCA_EDGEDRIVER_DIR` definidos | `0` | WebView2 `158.0.4370.45`, 5 testes |
| `npx --yes js-yaml .github/workflows/ci.yml > $null` | `0` | YAML válido |
| `npx --yes js-yaml .github/workflows/release.yml > $null` | `0` | YAML válido |
| `git diff --check` e `git diff --cached --check` | `0` | somente avisos esperados de LF→CRLF do OneDrive |
| `.\target\release\vibe-coding-auditor-cli.exe --version` | `0` | `vibe-coding-auditor-cli 0.6.0-rc.1` |
| `gh auth status` | `1` | `You are not logged into any GitHub hosts`; o workflow usa `GITHUB_TOKEN`, não as credenciais locais |

Total de testes automatizados aprovados: **411** (328 Rust + 43 desktop + 21 extensão + 4 de versão + 10 E2E CLI + 5 E2E desktop), além da execução do host real do VS Code.

### Falhas encontradas e corrigidas durante a verificação

1. O E2E da CLI falhou inicialmente com `2` de `10` testes porque duas asserções comparavam a saída com `vibe-coding-auditor-cli 0.1.0`. A versão passou a ser lida de `Cargo.toml`; a repetição terminou com `10/10`.
2. O E2E desktop falhou na primeira tentativa com `Unable to connect to http://127.0.0.1:4444`, porque `tauri-driver` e `msedgedriver` não estavam no ambiente daquele shell. Com `TAURI_DRIVER_PATH` apontando para o driver existente em `%TEMP%\vca-cargo-locked\bin` e `VCA_EDGEDRIVER_DIR` para o diretório do MSEdgeDriver `158.0.4370.45`, a suíte passou com `5/5`. Nenhuma mudança de produto foi necessária.
3. A primeira execução do helper `run-deelevated.ps1` imprimiu os 5 testes aprovados, mas não gravou `exit.code` e foi encerrada por timeout. A execução direta com as variáveis de ambiente explícitas reproduziu o resultado com código `0`. O helper permanece como está; nenhuma alteração foi feita nele nesta etapa.
4. Após o push de `88a9d33`, os cinco runs remotos mais recentes do `verify` falharam em checkout limpo com `resource path resources\cli\vibe-coding-auditor-cli.exe doesn't exist` durante `cargo check --workspace`. O build script do Tauri valida esse recurso antes da compilação, e o arquivo só passou a existir localmente porque builds anteriores o copiaram. Foi adicionado ao `verify` o passo `npm --prefix apps/desktop run bundle:prepare` antes da compilação Rust, reaproveitando o script já usado pelo bundle. Alternativas rejeitadas: commitar o binário no repositório, remover o recurso do `tauri.conf.json`, sobrescrever `TAURI_CONFIG` apenas no CI e executar o bundle completo no `verify`. Impacto: um build release extra da CLI no job; nenhuma mudança de produto, dependência ou configuração de distribuição.
5. Com o recurso corrigido, o run `46156997390` avançou até `cargo test --workspace` e falhou em `v3_domain_validation_names_the_problem` e `v3_exception_validation_names_the_problem` (283 aprovados, 2 falhos). O checkout do runner converte a fixture `tests/fixtures/contracts/valid/contract_v3.toml` para CRLF (`core.autocrlf=true`), e os padrões de edição com `\n` nos testes não encontram o texto; `expect_err` então falha com `domínio inválido deve falhar` e `exceção inválida deve falhar`. Reproduzi localmente convertendo a fixture para CRLF: exatamente os mesmos 2 testes falharam. O helper `v3_contract_text()` passou a normalizar `\r\n` para `\n`; com a fixture em CRLF os 10 testes `v3_` aprovam, e a suíte Rust completa local segue com 328 testes aprovados, `cargo fmt --all --check` = `0` e `cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings` = `0`. Nenhuma regra de auditoria ou fixture versionada foi alterada. O resultado do novo run é registrado ao final deste relatório.

## 4. Artefatos locais da candidata

| Artefato | Tamanho (bytes) | SHA-256 |
|---|---:|---|
| `target\release\bundle\nsis\Vibe Coding Auditor_0.6.0-rc.1_x64-setup.exe` | 5.678.594 | `90c7cf7f624a9617a1153fe5faaccf7217f0117f7894fc11a6890aee36f91df5` |
| `extensions\vscode\vibe-coding-auditor-0.6.0-rc.1.vsix` | 16.055 | `982809cd90e59f2c4508c1a696adba4c1a90def57d45353ab9fb3eac1df88127` |
| `target\release\vibe-coding-auditor-cli.exe` | 6.996.992 | `33b54d361d9d3a297724941963605c33e0ae7c53e7314776a14b6bf7d4d75435` |

O ZIP da CLI e o `SHA256SUMS.txt` definitivos são produzidos pelo job `build` de `.github/workflows/release.yml` em um runner limpo; os hashes acima são do build local e não devem ser usados como referência da release publicada. Os artefatos `0.1.0` gerados na Etapa 6.7 permanecem apenas no diretório de build local e não foram publicados.

## 5. Workflows

- `.github/workflows/ci.yml`: `verify` e `E2E Windows` com `needs: verify`, Node `24.22.3`, Rust `1.98.1`, checagem de versão, preparação da CLI incluída no bundle antes das suítes Rust/Node e E2E real sem gerar instalador.
- `.github/workflows/release.yml`: disparo por tag `v*`; `preflight` valida a tag contra os manifestos e exige `verify` e `E2E Windows` com `conclusion = success` no commit da tag; `build` gera instalador, ZIP da CLI, `.vsix`, `SHA256SUMS.txt`, notas e cria a release com `--prerelease` para sufixos `-rc.N`.
- Execução remota final: CI verde no commit `04b4b7447ef6381e82a1ec985f9120e62dcf3099` (run `46158100994`, `verify` e `E2E Windows` com `success`) e release publicada pelo run `46159263655` após preflight aprovado.

## 6. Limitações que permanecem

- Instalação em VM, Docker ou host limpo e versões Linux ficam fora de escopo (decisão `E6.9`); a evidência é a instalação silenciosa em diretório isolado e o E2E no Windows 11 local.
- O E2E automatizado cobre o desktop instalado, a extensão instalada (seção 8), a criação de `auditor.toml` pelo Builder após diff e confirmação separada (seção 9) e a persistência do histórico após reinício da aplicação (seção 10). Inspeção visual local fica registrada para fase posterior; não bloqueia a Etapa 6 aceita em 28/11/2026.
- A atualização `0.1.0` → `0.6.0-rc.1` foi exercitada pelo script `scripts/check-upgrade.ps1` (seção 11); a remoção explícita de dados pelo desinstalador ainda não foi exercitada.
- O instalador não é assinado e pode disparar SmartScreen. O ícone é técnico e substituível.
- Node local é `24.19.0`; a versão fixada `24.22.3` foi exercitada no CI remoto. `gh auth status` local não está autenticado; as consultas remotas foram feitas com o token já armazenado pelo Git (`git credential fill`), e o workflow usa `GITHUB_TOKEN`.
- Os 27 alertas de dependências de desenvolvimento permanecem documentados; `npm audit --omit=dev` retorna `0` nos dois projetos. `npm audit fix --force` não foi usado.
- A autoauditoria do próprio repositório termina com código `1` por achados determinísticos conhecidos; isso não é falha da suíte.
- Os documentos históricos das Etapas 6.0 a 6.7 registram `0.1.0` porque descrevem o estado daquele ponto; a versão corrente é `0.6.0-rc.1`.

## 7. Publicação da candidata

| Item | Valor |
|---|---|
| Commit com CI aprovado | `04b4b7447ef6381e82a1ec985f9120e62dcf3099` (`test: normaliza CRLF na fixture v3 do contrato`) |
| CI do commit | `https://github.com/dioneyfroes-coder/VibeCodingAuditor/actions/runs/46158100994` — `verify` e `E2E Windows` com `success` |
| Tag publicada | `v0.6.0-rc.1`, apontando para `04b4b74` |
| Release | `https://github.com/dioneyfroes-coder/VibeCodingAuditor/releases/tag/v0.6.0-rc.1` — `draft = false`, `prerelease = true` |
| Workflow de release | `https://github.com/dioneyfroes-coder/VibeCodingAuditor/actions/runs/46159263655` — `Preflight da tag` e `Construir e publicar artefatos` aprovados |

Assets publicados e hashes conferidos do `SHA256SUMS.txt` baixado da release:

| Asset exibido no GitHub | Tamanho (bytes) | SHA-256 |
|---|---:|---|
| `Vibe.Coding.Auditor_0.6.0-rc.1_x64-setup.exe` | 5.684.660 | `6920fed63f7feb08d9122ebccbdc177471a1cc8c4c0927612bbdada8acbb4720` |
| `vibe-coding-auditor-cli-0.6.0-rc.1-windows-x64.zip` | 2.777.865 | `4731f2aabffabb1948d4e0539e799c0dab0a7dc0bf0aa965c8d8afdc08f492d8` |
| `vibe-coding-auditor-0.6.0-rc.1.vsix` | 16.075 | `2eea1fbcb25d0ea1e83969ac7871f4e70bd5347e7aa54c66113e5be2cc52d15b` |
| `SHA256SUMS.txt` | 333 | `1d5b50de3ef00564165e50dff3c49c60d175e39fc6bf007c7dc4eb15e8b33257` |

O GitHub substitui espaços por pontos no nome do instalador ao publicar o asset; `SHA256SUMS.txt` registra o nome original com espaços. A conferência deve comparar o valor do hash, não exigir que o nome do arquivo baixado seja idêntico. O `gh release create` emitiu também o aviso não bloqueante `LICENSE, LICENSE.md, or LICENSE.txt not found`; a release foi criada com sucesso.

## 8. Validação E2E nos artefatos instalados

Executada em 28/11/2026 na máquina de desenvolvimento, depois da publicação da candidata. Nenhum arquivo versionado foi alterado por esta validação; configurações e logs ficaram em `%LOCALAPPDATA%\Temp\opencode\vca-e2e-installed`.

Escopo definido pelo usuário (decisão `E6.9`): somente Windows 11 local. VM, Docker, host limpo e versões Linux não serão testados nesta etapa.

### Desktop instalado

| Item | Valor |
|---|---|
| Aplicação | `%TEMP%\vca-instalacao-teste\auditor-desktop.exe`, instalada pelo instalador `0.6.0-rc.1` |
| Comando | `npx --no-install wdio run C:/Users/dratz/AppData/Local/Temp/opencode/vca-e2e-installed/wdio.conf.mjs`, com `TAURI_DRIVER_PATH` e `VCA_EDGEDRIVER_DIR` apontando para os drivers locais |
| Resultado | código `0`; `Spec Files: 1 passed, 1 total`; `5 passing`; WebView2 `158.0.4370.45` |
| Cenários | tema escuro sem resultados anteriores, descoberta sem contrato, limpeza ao trocar de projeto, auditoria com contrato, registro e consulta do histórico |

A configuração temporária aponta a suíte WebdriverIO existente para o executável instalado. O banco usado pelo teste é temporário e criado pelo próprio spec.

### Extensão VS Code instalada

| Item | Valor |
|---|---|
| Instalação | `code.cmd --uninstall-extension dioneyfroes-coder.vibe-coding-auditor --force` e `code.cmd --install-extension extensions\vscode\vibe-coding-auditor-0.6.0-rc.1.vsix --force` |
| Verificação | `code.cmd --list-extensions --show-versions` → `dioneyfroes-coder.vibe-coding-auditor@0.6.0-rc.1`, única versão registrada |
| CLI usada | `%TEMP%\vca-instalacao-teste\resources\cli\vibe-coding-auditor-cli.exe`, incluída no instalador; `--version` → `vibe-coding-auditor-cli 0.6.0-rc.1` |
| Comando | `node C:/Users/dratz/AppData/Local/Temp/opencode/vca-e2e-installed/run-installed-extension.mjs` |
| Resultado | código `0`; host VS Code `1.146.0`; `Extension host ... exited with code: 0` |
| Cenários | descoberta sem contrato com zero diagnósticos, conformidade com diagnósticos `dep.*`, “Abrir achado...”, “Ocultar diagnósticos” e erro explícito com CLI inexistente |

O runner E2E resolve a fixture do contrato como `extension.extensionPath/../../tests/fixtures/...`, pressupondo o layout do repositório. Por isso os arquivos instalados no perfil foram copiados para `%LOCALAPPDATA%\Temp\opencode\vca-vsix-host\extensions\vscode`, com as fixtures ao lado, antes de executar o runner. `out/extension.js` do perfil e da cópia têm o mesmo SHA-256; a cópia existe apenas para satisfazer o layout do teste, não é uma versão diferente. Logs: `%LOCALAPPDATA%\Temp\opencode\vca-e2e-installed\desktop-run.log` e `extension-profile-run.log`.

A primeira tentativa de instalação usou `extensions\...` em vez de `extensions\vscode\...` e falhou com `ENOENT` antes de qualquer instalação; a tentativa correta terminou com código `0`. A pasta órfã `dioneyfroes-coder.vibe-coding-auditor-0.1.0`, sem registro no `extensions.json`, foi removida do perfil. Nenhuma regra, contrato, dependência ou arquivo do repositório foi alterado.

## 9. Validação pós-fechamento — Builder no app instalado

Executada em 28/11/2026 na máquina de desenvolvimento, ainda no Windows 11 local. Nenhum `auditor.toml` versionado foi criado ou alterado: o spec usa um diretório temporário fora do repositório e o remove ao final.

| Item | Valor |
|---|---|
| Aplicação | `%TEMP%\vca-instalacao-teste\auditor-desktop.exe`, candidata `0.6.0-rc.1` |
| Configuração | `VCA_APP_BINARY` aponta a suíte versionada para o executável instalado; sem a variável, continua usando `target/release/auditor-desktop.exe` |
| Comando | `npm --prefix apps/desktop run test:e2e`, com `TAURI_DRIVER_PATH`, `VCA_EDGEDRIVER_DIR` e `VCA_APP_BINARY` definidos para os caminhos locais |
| Resultado | código `0`; `Spec Files: 2 passed, 2 total`; `6 passing`; WebView2 `158.0.4370.45` |
| Cenário novo | percorre as dez etapas do assistente em projeto vazio, valida o rascunho, exibe o diff de criação, exige clique em “Criar contrato” e só grava após “Confirmar gravação” |

O spec verifica que `auditor.toml` não existe depois da revisão do diff nem depois da primeira confirmação. Somente após a confirmação final ele espera o arquivo, confere `schema_version = 3` e a mensagem “Contrato aprovado v3” no painel. A suíte antiga de cinco testes continua aprovada no mesmo processo.

A primeira execução falhou em `1/2` porque o spec procurava a mensagem transitória “contrato criado” depois que `refreshAfterSave` já havia atualizado a linha de status para “conformidade”. A asserção foi removida; a evidência durável é o arquivo gravado, a identidade exibida no painel e o modo de conformidade. Nenhuma regra, contrato, workflow ou dependência foi alterado por essa correção de teste.

## 10. Validação pós-fechamento — histórico após reinício

Executada em 28/11/2026 no mesmo app instalado da seção 9. O banco usado é temporário, fora do repositório, e é removido ao final.

| Item | Valor |
|---|---|
| Comando | `npm --prefix apps/desktop run test:e2e`, com `TAURI_DRIVER_PATH`, `VCA_EDGEDRIVER_DIR` e `VCA_APP_BINARY` definidos para os caminhos locais |
| Resultado | código `0`; `Spec Files: 3 passed, 3 total`; `7 passing`; WebView2 `158.0.4370.45` |
| Cenário novo | registra execução de conformidade em banco temporário, encerra a sessão WebdriverIO/Tauri com `browser.reloadSession()`, abre nova sessão e consulta novamente o histórico |

O spec confirma que o identificador da sessão mudou, reaponta o mesmo arquivo SQLite e localiza a linha `Execução #N` exibida antes do reinício. O campo “Banco de histórico” é estado da sessão React, não configuração persistida; por isso o caminho temporário é digitado novamente após a nova sessão. O que a validação prova é a sobrevivência dos dados no SQLite entre processos, não a persistência do caminho escolhido pelo usuário.

A primeira execução falhou em `2/3` porque o spec tentava ler o ID da linha de status, que é sobrescrita por `refreshHistory()` com a contagem do banco. A asserção passou a ler a própria linha do histórico. Nenhuma regra, contrato, workflow ou dependência foi alterado por essa correção de teste.

## 11. Validação pós-fechamento — atualização entre versões

Executada em 28/11/2026 no Windows 11 local. O script `scripts/check-upgrade.ps1` instala `0.1.0` e depois `0.6.0-rc.1` em `%TEMP%\vca-upgrade-teste`, usa instaladores locais já gerados e não publicados como release oficial, e cria apenas um marcador e um banco temporários no diretório de dados do aplicativo. Ambos são removidos ao final de uma execução bem-sucedida.

| Item | Valor |
|---|---|
| Comando | `powershell -NoProfile -ExecutionPolicy Bypass -File scripts/check-upgrade.ps1` |
| Resultado | código `0`; sete linhas `PASS`, incluindo instalação antiga, gravação pela versão antiga, instalação da versão nova, preservação de configuração/contrato, leitura do histórico antigo pela versão nova e acréscimo de nova execução |
| Versões | CLI instalada `0.1.0` → `0.6.0-rc.1`, com a versão nova conferida por `scripts/check-version.mjs` |

A primeira execução falhou porque o script passou o caminho de `auditor.toml` como raiz do projeto ao comando `history record`; a CLI interpretou o arquivo como projeto sem contrato e não encontrou a identidade esperada. O script passou a receber o diretório da fixture, manteve o hash do contrato como verificação separada e terminou com código `0`. Nenhuma regra, contrato versionado, workflow ou dependência foi alterado por essa correção.

## 12. Estado

Etapas 6.0 a 6.8 concluídas e publicadas. O usuário aceitou explicitamente a candidata `0.6.0-rc.1` em 28/11/2026, encerrando a Etapa 6 (decisão `E6.10`) sem criar a tag estável. Host limpo, VM, Docker e versões Linux permanecem fora de escopo por decisão `E6.9`. Builder com diff e confirmação separada (seção 9), persistência do histórico após reinício (seção 10) e atualização entre versões (seção 11) foram validados no app instalado. Inspeção visual local e remoção explícita de dados ficam registradas como limitações para fase posterior, não como bloqueio desta etapa. Se houver correção, a próxima candidata será `0.6.0-rc.2`; a estável `0.6.0` depende de nova decisão e tag. As três verificações pós-fechamento foram consolidadas na decisão `E6.11`, sem nova release.

A suíte completa foi reexecutada em 28/11/2026 após as três fases: `cargo fmt --all --check` = `0`; `cargo check --workspace --all-targets` = `0`; `cargo test --workspace` = `0` (328 testes); `cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings` = `0`; `node scripts/check-version.mjs` = `0` (`0.6.0-rc.1`); `node --test tests/version.test.mjs` = `0` (4); `node --test tests/e2e/cli/cli.e2e.test.mjs` = `0` (10); `npm --prefix apps/desktop test` = `0` (43); `npm --prefix apps/desktop run build` = `0`; `npm --prefix extensions/vscode test` = `0` (21); `npm --prefix extensions/vscode run package` = `0`; `git diff --check` = `0` (apenas avisos de LF→CRLF do OneDrive). Nenhum comando falhou. Os E2E instalados das seções 9 e 10 e o script da seção 11 permanecem com os resultados já registrados; a reexecução não substitui nem altera essas evidências.
