# Desenvolvimento

Este documento reúne ambiente, comandos de compilação e verificações internas. Para usar o produto, comece pelo [guia do usuário](../user/USER_GUIDE.md).

## Arquitetura

- Núcleo de auditoria em Rust (`crates/auditor-core`), sem dependência de Tauri, React ou CLI.
- CLI Rust (`crates/auditor-cli`) e adaptador Tauri (`apps/desktop/src-tauri`) reutilizam o mesmo núcleo.
- Interface desktop em Tauri 2, React e TypeScript (`apps/desktop`).
- Extensão VS Code (`extensions/vscode`) consome a interface JSON da CLI, sem daemon e sem regras locais.
- Histórico local em SQLite; contrato dos projetos auditados em TOML.
- Monólito modular. O processamento é local e a auditoria é somente leitura por padrão.

Regras de mudança em [AGENTS.md](../../AGENTS.md), decisões em [DECISIONS.md](../DECISIONS.md) e estado em [ROADMAP.md](../ROADMAP.md).

## Ambiente verificado

| Ferramenta | Versão observada |
|---|---|
| Rust / Cargo | `1.98.1` (`rust-version` do workspace) |
| Node | `24.19.0` local; CI fixa `24.22.3` |
| npm | `11.17.0` |
| WebView2 | `158.0.4370.45` |
| MSVC | `14.44.35207` (Visual Studio 2022 Community) |

Para reproduzir o verificador: `rustup toolchain install 1.98.1 --profile minimal --component rustfmt --component clippy`. Instale as dependências com `npm ci` em `apps/desktop` e `extensions/vscode`. Nenhuma ferramenta do sistema é instalada, atualizada ou removida pelo projeto.

## Comandos

```sh
cargo check
cargo test
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p auditor-cli -- --help
cargo run -p auditor-cli -- --version
cargo run -p auditor-cli -- init <diretorio>
cargo run -p auditor-cli -- scan <raiz>
cargo run -p auditor-cli -- analyze <raiz>
cargo run -p auditor-cli -- discover <raiz>
cargo run -p auditor-cli -- audit <raiz>
cargo run -p auditor-cli -- audit <raiz> --format json
cargo run -p auditor-cli -- audit <raiz> --format markdown --output relatorio.md
git diff > alteracoes.patch
cargo run -p auditor-cli -- audit <raiz> --diff alteracoes.patch
cargo run -p auditor-cli -- history record <raiz>
cargo run -p auditor-cli -- history list
cargo run -p auditor-cli -- history show <id>
cargo run -p auditor-cli -- history compare <id-anterior> <id-posterior>
cargo run -p auditor-cli -- history list --database /caminho/historico.db
node scripts/check-version.mjs
node --test tests/version.test.mjs tests/updateManifest.test.mjs
node --test tests/e2e/cli/cli.e2e.test.mjs
npm --prefix apps/desktop test
npm --prefix apps/desktop run build
npm --prefix extensions/vscode test
npm --prefix extensions/vscode run package
```

Modo automático: presença de `auditor.toml` válido seleciona `compliance`; ausência seleciona `discovery`; TOML existente e inválido é erro explícito com código `2`, sem fallback. `history record` segue o modo devolvido pelo núcleo.

No Windows com OneDrive, sessões incrementais do Cargo podem emitir avisos de acesso negado. Se isso acontecer:

```sh
cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings
```

Auditoria de dependências de produção:

```sh
npm --prefix apps/desktop audit --omit=dev
npm --prefix extensions/vscode audit --omit=dev
```

Os alertas `npm audit` de ferramentas de desenvolvimento estão classificados em [seguranca-ci.md](../validation/etapa-6/seguranca-ci.md). Não foi usado `npm audit fix --force`.

## Bundles e testes de interface

```sh
npm --prefix apps/desktop run tauri -- build
npm --prefix apps/desktop run tauri -- build --no-bundle
npm --prefix apps/desktop run test:e2e
npm --prefix extensions/vscode run test:e2e
```

`apps/desktop/scripts/prepare-bundle.mjs` compila a CLI release e a copia para `resources/cli/vibe-coding-auditor-cli.exe` antes do build Tauri. O instalador fica em `target/release/bundle/nsis/`. Artefatos oficiais são gerados somente pelo workflow de release a partir de uma tag.

O job `verify` do CI valida versões, Rust e testes rápidos; o job `E2E Windows` depende dele e executa CLI, extensão em host real e desktop em janela Tauri real. IDs de run e contagens históricas pertencem aos relatórios de validação, não a este documento.

## Release e assinatura

Releases são disparadas por tags `vX.Y.Z`; sufixo `-rc.N` marca pré-release. O workflow exige CI verde no commit da tag e publica instalador assinado, assinatura, `latest.json`, ZIP da CLI, `.vsix` e `SHA256SUMS.txt`.

A credencial Windows é um PFX autoassinado guardado somente nos segredos `WINDOWS_CERTIFICATE` e `WINDOWS_CERTIFICATE_PASSWORD`. `scripts/import-windows-certificate.ps1` devolve a impressão digital ao workflow, que a fixa e exige carimbo de tempo RFC3161. A chave do atualizador fica apenas em `TAURI_SIGNING_PRIVATE_KEY`. Nada disso é versionado. Para rotacionar a credencial, gere outro PFX fora do repositório e atualize os segredos com `gh secret set`.

Builds locais não são assinados e não devem ser publicados como release oficial. A versão estável `0.6.0` depende de nova decisão.

## Formatos internos

- Contrato: [CONTRACT_FORMAT.md](../architecture/CONTRACT_FORMAT.md) e proposta [v3](../architecture/CONTRACT_V3_PROPOSAL.md).
- Relatório e histórico: [REPORT_AND_HISTORY.md](../architecture/REPORT_AND_HISTORY.md).
- Descoberta: [DISCOVERY_MODE_PROPOSAL.md](../architecture/DISCOVERY_MODE_PROPOSAL.md).
- Validações: [docs/validation/](../validation/).
