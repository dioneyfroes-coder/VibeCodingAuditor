# Empacotamento e estratégia de instalação — Etapa 6.7

Data: 28/11/2026

Branch: `main`

Base: `475b481` (`feat: segurança, dependências e consistência do CI — Etapa 6.6`)

Aprovação recebida: **Aprovar pacote (Recommended)**

Nota: este relatório descreve o estado da Etapa 6.7, quando a versão corrente era `0.1.0`. A Etapa 6.8 definiu `0.6.0-rc.1` como primeira candidata pública; o fechamento está em `docs/validation/etapa-6/fechamento.md`.

Este relatório registra a Etapa 6.7 sobre o próprio Vibe Coding Auditor. A estratégia aprovada combina instalador NSIS para o usuário atual, CLI incluída como recurso do instalador e publicada também em ZIP separado, banco da desktop no diretório de dados do aplicativo e releases por tag com checksums. Nenhum `auditor.toml`, contrato, regra determinística, dependência, lockfile ou projeto auditado foi alterado.

## 1. Decisão aprovada

| Tema | Decisão |
|---|---|
| Formato Windows | NSIS, `installMode: currentUser` |
| CLI | Incluída em `resources/cli/`; ZIP separado para uso fora do instalador; sem alteração do `PATH` |
| Extensão VS Code | Candidato adicional em `%LOCALAPPDATA%\Vibe Coding Auditor\resources\cli\`; configuração `vibeCodingAuditor.cliPath` pela UI do VS Code |
| SQLite da desktop | `%APPDATA%\com.vibecodingauditor.desktop\auditor.db`, devolvido pelo comando Tauri `default_database` |
| CLI isolada | Continua em `data/auditor.db`, relativa ao diretório de execução, com `--database` disponível |
| Atualização | Sem atualizador automático; reinstalação preserva banco e contratos dos projetos auditados |
| Desinstalação | Padrão preserva dados do usuário; remoção depende de opção explícita do desinstalador |
| Assinatura | Não adotada na primeira release; aviso do SmartScreen documentado |
| Alternativas rejeitadas | MSI/WiX, CLI no `PATH`, apenas documentar o empacotamento sem gerar artefatos |

## 2. Mudanças implementadas

### 2.1 Bundle e dados locais

- `apps/desktop/src-tauri/tauri.conf.json`: `bundle.active = true`, `targets = ["nsis"]`, metadados de produto, ícone técnico, idiomas `PortugueseBR`/`English`, `installMode: currentUser` e mapeamento determinístico de `resources/cli/vibe-coding-auditor-cli.exe`.
- `build.beforeBuildCommand`: `npm run build && npm run bundle:prepare`. O comando `beforeBundleCommand` foi removido porque não é executado no caminho usado pelo build; a preparação precisa acontecer antes da compilação do crate.
- `apps/desktop/scripts/prepare-bundle.mjs`: executa `cargo build --release -p auditor-cli` e copia apenas o executável para o recurso do Tauri. Falha de compilação interrompe o bundle.
- `apps/desktop/src-tauri/src/lib.rs`: comando `default_database` e helper puro `database_in` com teste unitário. Nenhuma regra de auditoria foi movida para o adaptador.
- `apps/desktop/src/App.tsx`: carrega o caminho padrão via `invoke('default_database')` com fallback explícito para `data/auditor.db` se o comando falhar.
- `.gitignore`: exclui a cópia gerada em `apps/desktop/src-tauri/resources/cli/`.
- CSP e permissões Tauri permanecem inalteradas: `core:default` e `dialog:allow-open`.

### 2.2 Descoberta da CLI instalada

- `extensions/vscode/src/cliPath.ts`: novo candidato no Windows, calculado a partir de `LOCALAPPDATA`; nenhuma varredura recursiva ou execução de arquivos arbitrários.
- `extensions/vscode/tests/cliPath.test.mjs`: cobre o caminho instalado, preserva o teste dos caminhos de desenvolvimento e confirma que um caminho configurado continua sendo o único candidato.
- A assinatura recebe `string | null` explícito nos testes para evitar leitura acidental do `LOCALAPPDATA` da máquina de teste.

### 2.3 Release e consistência de versão

- `scripts/check-version.mjs` e `tests/version.test.mjs`: leem e comparam as versões de `Cargo.toml`, `tauri.conf.json`, `apps/desktop/package.json` e `extensions/vscode/package.json`.
- `.github/workflows/ci.yml`: executa a checagem de versão e troca o build E2E para `tauri -- build --no-bundle`, evitando gerar instalador no CI comum.
- `.github/workflows/release.yml`: disparo por tag `vX.Y.Z`, preflight de versão e de checks `verify`/`E2E Windows` no commit da tag, build do instalador, ZIP da CLI, `.vsix`, `SHA256SUMS.txt` e notas de release.

## 3. Comandos executados e resultados

Todos os comandos foram executados no Windows local, na raiz do repositório, salvo indicação em contrário.

| Comando | Código | Resultado |
|---|---:|---|
| `cargo fmt --all` | `0` | formatação aplicada |
| `cargo fmt --all --check` | `0` | sem diferenças |
| `cargo check --workspace --all-targets` | `0` | workspace compilado |
| `cargo test --workspace` | `0` | 328 testes Rust aprovados, 0 falhas |
| `cargo test -p auditor-desktop database_is_kept_inside_the_application_data_directory` | `0` | 1 aprovado |
| `cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings` | `0` | sem avisos |
| `cargo build --release -p auditor-cli` | `0` | CLI release gerada |
| `node scripts/check-version.mjs` | `0` | `0.1.0` |
| `node --test tests/version.test.mjs` | `0` | 3 aprovados |
| `node --test tests/e2e/cli/cli.e2e.test.mjs` | `0` | 10 aprovados |
| `npm --prefix apps/desktop test` | `0` | 43 aprovados |
| `npm --prefix apps/desktop run build` | `0` | frontend compilado |
| `npm --prefix apps/desktop run test:e2e` | `0` | 5 fluxos aprovados com WebView2 `158.0.4370.45` |
| `npm --prefix extensions/vscode test` | `0` | 21 aprovados |
| `npm --prefix extensions/vscode run test:e2e` | `0` | host VS Code `1.146.0`, sem falha |
| `npm --prefix extensions/vscode run package` | `0` | 10 arquivos, 15,68 kB |
| `npx --yes js-yaml .github/workflows/ci.yml > $null` | `0` | YAML válido |
| `npx --yes js-yaml .github/workflows/release.yml > $null` | `0` | YAML válido |
| `npm --prefix apps/desktop run tauri -- build` | `0` | instalador NSIS e CLI incluída gerados |
| `git diff --check` | `0` | sem erros; avisos de normalização LF→CRLF nos arquivos modificados |
| `cargo run -p auditor-cli -- audit . --format text` | `1` | código normal da CLI porque existem achados conhecidos no próprio repositório; não é falha técnica |

## 4. Validação do instalador

Instalador gerado:

`target\release\bundle\nsis\Vibe Coding Auditor_0.1.0_x64-setup.exe`

Instalação silenciosa em diretório isolado (`%TEMP%\vca-instalacao-teste`) com `/S /D=...`:

| Arquivo | Tamanho (bytes) |
|---|---:|
| `auditor-desktop.exe` | 15.639.040 |
| `uninstall.exe` | 80.195 |
| `resources\cli\vibe-coding-auditor-cli.exe` | 6.996.992 |

Comandos executados com a CLI instalada:

- `--version` → `vibe-coding-auditor-cli 0.1.0`.
- `--help` → comandos `init`, `scan`, `analyze`, `discover`, `audit` e `history` disponíveis.
- `audit tests/fixtures/projects/clean` → modo conformidade, 0 achados.
- `audit tests/fixtures/projects/discovery_no_contract` → modo descoberta, observações e sugestões sem diagnósticos de violação.

Foi criado o marcador `%APPDATA%\com.vibecodingauditor.desktop\marcador-teste.txt` antes de executar `uninstall.exe /S`. O arquivo permaneceu após a desinstalação, confirmando que a remoção padrão não apaga dados do usuário.

O build do instalador falhou na primeira tentativa porque `beforeBundleCommand` não era executado antes da etapa que consome o recurso da CLI. A configuração foi consolidada em `beforeBuildCommand`; a segunda execução gerou o instalador corretamente. O mapeamento inicial para `binaries/` também foi corrigido para `resources/cli/`, alinhando o instalador ao candidato da extensão e ao ZIP separado.

## 5. Pipeline de release

O workflow `Release Windows` ainda não foi exercitado por uma tag real. Quando disparado com `vX.Y.Z`, ele:

1. Confere que a tag equivale à versão comum dos quatro manifestos.
2. Consulta os check-runs do commit da tag e exige `verify` e `E2E Windows` com `conclusion = success`.
3. Compila o instalador com `npm --prefix apps/desktop run tauri -- build`.
4. Gera `vibe-coding-auditor-cli-<versão>-windows-x64.zip` a partir de `target/release/vibe-coding-auditor-cli.exe`.
5. Gera o `.vsix` e copia os três artefatos para um diretório de staging.
6. Calcula SHA-256 em `SHA256SUMS.txt` e escreve notas com instalação, limitações e instruções de atualização.
7. Publica a release com `gh release create`, usando `contents: write` somente no job que publica.

Nenhum artefato de build local foi publicado como release oficial.

## 6. Limitações e pendências

- A validação foi feita na máquina de desenvolvimento; não houve VM limpa sem repositório, Rust ou Node.
- O fluxo completo do desktop instalado foi exercitado pelo E2E; a gravação pelo Builder após diff e confirmação separada foi validada em 28/11/2026 (seção 9 de `fechamento.md`). A persistência após reinício permanece no checklist local.
- A resolução da CLI instalada pela extensão foi validada por teste determinístico e pelo E2E da extensão, mas não em host limpo com apenas o `.vsix` e o instalador NSIS.
- Atualização entre versões e remoção explícita de dados do usuário não foram exercitadas; somente a preservação padrão foi confirmada.
- O workflow de release não foi executado remotamente; sua sintaxe YAML foi validada, mas a geração e publicação por tag ainda dependem da Etapa 6.8.
- O instalador não é assinado digitalmente. O Windows pode exibir SmartScreen.
- O ícone é técnico e substituível.
- Os 27 alertas de dependências de desenvolvimento permanecem documentados; `npm audit --omit=dev` continua limpo nos dois projetos.
- O OneDrive pode causar avisos de sessão incremental no Clippy; por isso foi usada a configuração `build.incremental=false`.
- A auditoria do próprio repositório retorna códigos de saída `1` por achados determinísticos conhecidos; isso não invalida os testes funcionais.

## 7. Estado

Etapas 6.7.0 aprovada, 6.7.1 e 6.7.2 implementadas e validadas localmente. Etapa 6.7.3 parcial: instalação isolada, CLI instalada e desinstalação preservando dados foram comprovadas; o restante do checklist depende da Etapa 6.8. A Etapa 6 não deve ser marcada como concluída antes dessa validação final.
