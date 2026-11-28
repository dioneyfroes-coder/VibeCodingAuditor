# Instruções do projeto: Vibe Coding Auditor

## Objetivo
Construir uma aplicação desktop local para comparar a arquitetura pretendida de projetos com a arquitetura implementada. O usuário mantém a decisão final.

## Arquitetura definida
- Núcleo de auditoria em Rust.
- Aplicação desktop em Tauri 2 com React e TypeScript.
- CLI Rust para validar o núcleo antes da interface desktop.
- SQLite para histórico local.
- Contrato arquitetural dos projetos analisados em `auditor.toml`, opcional: ausência significa descoberta, não erro.
- Extensão VS Code somente depois que o núcleo e a aplicação desktop estiverem estáveis.
- Começar como monólito modular. Não criar microserviços.

## Limites
- O núcleo não depende de Tauri, React ou da CLI.
- CLI e desktop reutilizam o mesmo núcleo.
- A interface não implementa regras de auditoria.
- A auditoria e a descoberta são somente leitura por padrão.
- Nunca modificar código-fonte ou contrato silenciosamente.
- Nunca criar ou alterar `auditor.toml` sem aprovação humana explícita; o Architecture Builder só grava depois de exibir o diff e receber confirmação separada.
- Descoberta produz observações e sugestões, nunca aprovação de dependências nem violações.
- Não depender de IA para as regras determinísticas do MVP.
- Publicar release somente por tag `vX.Y.Z` após o CI do commit correspondente; sufixo `-rc.N` indica pré-release.
- Não publicar builds locais como release oficial; não adicionar atualizador automático sem nova decisão.

## Processo de trabalho
- Implementar uma etapa do ROADMAP por vez.
- Antes de mudanças arquiteturais, explicar motivo, alternativas e impacto.
- Não adicionar dependências sem justificativa.
- Não criar abstrações preventivas ou funcionalidades fora do escopo atual.
- Não ocultar limitações ou falsos positivos conhecidos.
- Registrar decisões relevantes em `docs/DECISIONS.md`.
- Manter `docs/ROADMAP.md` atualizado conforme etapas realmente concluídas.

## Verificação
- Executar testes focados após cada mudança.
- Executar a suíte completa antes de concluir uma etapa.
- Usar `cargo fmt` e `cargo clippy` para Rust.
- Revisar paradigma, nomes descritivos, documentação de código e testes dos helpers após cada mudança.
- Não declarar uma etapa concluída se os testes relevantes falharem.
- Relatar exatamente os comandos executados e seus resultados.

## Segurança e privacidade
- Processamento local por padrão.
- Não enviar código-fonte para serviços externos.
- Não executar arquivos do projeto durante a varredura normal.
- Não seguir links simbólicos para fora da raiz sem autorização explícita.
- Não armazenar conteúdo integral dos arquivos no histórico.

## Comandos de desenvolvimento
- `cargo check`
- `cargo test`
- `cargo fmt --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo run -p auditor-cli -- --help` e `cargo run -p auditor-cli -- --version`
- `cargo run -p auditor-cli -- init <diretorio>` (cria modelo de contrato; nunca sobrescreve `auditor.toml`)
- `cargo run -p auditor-cli -- scan <raiz>` (inventaria arquivos; somente leitura)
- `cargo run -p auditor-cli -- analyze <raiz>` (grafo inicial de dependências; somente leitura)
- `cargo run -p auditor-cli -- audit <raiz>` (contrato presente e válido = conformidade; ausência = descoberta; TOML inválido = erro explícito; somente leitura)
- `cargo run -p auditor-cli -- audit <raiz> --diff <patch>` (filtra achados por diff salvo do Git; somente leitura)
- `cargo run -p auditor-cli -- history record <raiz>` (grava a execução no SQLite local no modo devolvido pelo núcleo)
- `cargo run -p auditor-cli -- history list|show|compare` (consulta e comparação; somente leitura do banco)
- `node scripts/check-version.mjs` e `node --test tests/version.test.mjs` (versão comum dos quatro manifestos)
- `npm --prefix apps/desktop run tauri -- build` (gera o instalador NSIS e prepara a CLI em `resources/cli/`)
- `npm --prefix extensions/vscode run package` (gera o `.vsix` com a versão do manifesto)
- Se o OneDrive causar avisos de sessão incremental: `cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings`

## Referências
- O estado corrente está em `docs/ROADMAP.md` e as decisões em `docs/DECISIONS.md`. O plano inicial foi removido após o fechamento da primeira fase, por decisão explícita (`R8`).
