# Changelog

A numeração acompanha os quatro manifestos verificados por `node scripts/check-version.mjs`.

A primeira versão publicada é a pré-release `0.6.0-rc.1`, disponível em `https://github.com/dioneyfroes-coder/VibeCodingAuditor/releases/tag/v0.6.0-rc.1`.

## 0.6.0-rc.1 — 28/11/2026 (pré-release)

Primeira candidata de release pública. Reúne o núcleo de auditoria determinístico, a CLI, a aplicação desktop Tauri, a extensão VS Code, o histórico SQLite e o empacotamento Windows. Nenhuma regra de auditoria ou `auditor.toml` de projeto auditado foi alterado nesta versão em relação à Etapa 6.7. A candidata foi aceita pelo usuário em 28/11/2026, encerrando a Etapa 6; a versão estável `0.6.0` depende de nova decisão e tag.

### Distribuição

- Instalador NSIS por usuário atual, sem elevação e sem alteração do `PATH`.
- CLI incluída em `resources/cli/` do instalador e publicada também em ZIP separado.
- Extensão VS Code publicada como `.vsix`, com detecção determinística da CLI instalada.
- Banco da desktop em `%APPDATA%\com.vibecodingauditor.desktop\auditor.db`; CLI isolada continua em `data/auditor.db`.
- Release por tag `vX.Y.Z` com `SHA256SUMS.txt` e notas; tags com `-rc.N` são marcadas como pré-release.

### Consistência e correções desta candidata

- Versão unificada em `0.6.0-rc.1` em `Cargo.toml`, `tauri.conf.json` e nos dois `package.json`, com lockfiles atualizados.
- Novo teste cobrindo versão candidata com sufixo `-rc.1` no verificador de manifestos.
- E2E da CLI passou a derivar a versão esperada de `Cargo.toml` em vez de manter `0.1.0` fixo.
- Script de empacotamento da extensão deixou de fixar o nome do `.vsix`.
- Leitura de check-runs no workflow de release passou a usar saída TSV, estável para o parsing no PowerShell.
- CI corrigido para preparar a CLI antes da compilação Rust e para normalizar CRLF na fixture v3 usada pelos testes; ambas as falhas só apareciam em checkout limpo do runner.

### Limitações conhecidas

- Instalador não assinado; o Windows pode exibir SmartScreen.
- Sem atualizador automático; reinstalação preserva o banco e os contratos dos projetos auditados.
- Inspeção visual manual do desktop instalado e remoção explícita de dados pelo desinstalador permanecem pendentes; host limpo, VM, Docker e Linux estão fora de escopo (`E6.9`).
- 27 alertas de dependências de desenvolvimento permanecem documentados; `npm audit --omit=dev` retorna `0`.

### Validações após a aceitação

Executadas em 28/11/2026 sem nova release, decisão `E6.11`:

- Builder: gravação de `auditor.toml` no app instalado somente após exibir o diff e receber confirmação separada, com E2E dedicado.
- Histórico: execução registrada permanece listada após encerrar e reiniciar a sessão Tauri, com E2E dedicado.
- Atualização: `scripts/check-upgrade.ps1` instala `0.1.0` e depois `0.6.0-rc.1`, preservando histórico, identidade do contrato e marcador de configuração.
- Suíte completa reexecutada sem falhas; tag `v0.6.0-rc.1` e artefatos publicados permanecem inalterados.

Relatório completo: `docs/validation/etapa-6/fechamento.md`.

## 0.6.0 — planejada

Release estável após a validação manual pendente e a aceitação da candidata. A próxima correção, se necessária, será `0.6.0-rc.2`, sem alterar o intervalo de versão.
