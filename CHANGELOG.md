# Changelog

A numeração acompanha os quatro manifestos verificados por `node scripts/check-version.mjs`.

A primeira versão publicada é a pré-release `0.6.0-rc.1`, disponível em `https://github.com/dioneyfroes-coder/VibeCodingAuditor/releases/tag/v0.6.0-rc.1`. A pré-release `0.6.0-rc.2` foi publicada em 29/11/2026 em `https://github.com/dioneyfroes-coder/VibeCodingAuditor/releases/tag/v0.6.0-rc.2`. A pré-release `0.6.0-rc.3` foi publicada em 07/12/2026 em `https://github.com/dioneyfroes-coder/VibeCodingAuditor/releases/tag/v0.6.0-rc.3`. A candidata `0.6.0-rc.4` foi preparada localmente em 08/12/2026 e reconstruída em 09/12/2026 com correções de experiência, mantendo o número e sem publicação. A candidata local `0.6.0-rc.5` foi preparada em 25/12/2026 com as mudanças da Etapa 11 e instalador NSIS local, também sem publicação.

## Não publicado — mudanças após a candidata local 0.6.0-rc.5

Mudanças presentes apenas no código-fonte de `main` após a preparação da candidata local `0.6.0-rc.5`. **Não** geraram bump de versão (os quatro manifestos continuam em `0.6.0-rc.5`), tag, release, `.sig`, `latest.json` ou publicação; **não** houve rebuild nem reinstalação do instalador NSIS ou do app instalado. A pré-release pública mais recente continua sendo `0.6.0-rc.3`.

### Etapa 12 — fases determinísticas (escopo congelado em `E11.18`: 12.1–12.9; 12.10 IA fora)

- **12.0 — Baseline, gate da Etapa 11 e escopo (`E12.0`, `E11.18`, commits `cac0669` e `5e47371`):** registrado baseline do repositório e da suíte (`505 passed / 0 failed / 3 ignored`), inventário de fontes para snapshot e gate da Etapa 11 verificado inicialmente como bloqueado. Por decisão explícita do responsável, o gate foi encerrado por **adiamento formal nomeado** das pendências da 11.8 (incluindo revisão semântica humana pendente, contexto sem `code:*` em 2 fixtures, rótulo `(externa)` de `src/domain.rs -> infra` sob investigação, fingerprint sem `response_format`/`system_prompt`, app instalado com `prompt v1`, timeout de UI de 15 s, `ai_analyze` síncrono sem cancelamento e piloto/monorepo pendente), com risco aceito item a item, **sem** declarar a 11.8 validada nem reescrever registros históricos. Escopo funcional congelado nas fases determinísticas 12.1–12.9. Documentação e matriz de capacidades atualizadas; nenhuma alteração de produção na 12.0.
- **12.1 — Modelo versionado e determinístico de snapshot estrutural (`E12.1`):** novo módulo `auditor_core::snapshot` na biblioteca do núcleo (`crates/auditor-core/src/snapshot/`) com `StructuralSnapshot` schema JSON v1 (`SNAPSHOT_SCHEMA_VERSION = 1`), `content_hash` (SHA-256 hex de `serde_json::to_vec(&content)`) sobre apenas o conteúdo arquitetural canônico (`content`, 16 campos) e metadados fora do hash (`schema_version`, `engine`, `project`, `captured_at`, `provenance`, `limitations`). Inclui IDs estáveis independentes de linha e ordem de enumeração, caminhos relativos validados (`PathKind`), ausência por construção de `line`/conteúdo bruto/`documentation`/`duplicate_lines`/prompt de IA e mascaramento heurístico de segredos e raiz absoluta, política epistêmica (`observed`/`probable`/`unknown` e `needs_confirmation = true` em módulos candidatos) revalidada em `validate()`, leitura JSON estrita em 5 etapas (`from_json`) rejeitando versões incompatíveis (`UnsupportedSchemaVersion`), campos desconhecidos (inclusive em variantes unitárias de enums com tag interna, cuja lacuna do `serde` é fechada por pré-checagem explícita), invariantes/FKs violadas e hash divergente (`ContentHashMismatch`), compatibilidade conservadora (`compatibility_with`/`ensure_compatible_with` com bloqueios de schema/motor/projeto/modo/contrato e avisos de cobertura), consulta conservadora de cobertura por linguagem (`can_assert_language_unchanged`), proveniência Git opcional (`commit` vs `working_tree` `clean`/`dirty` staged/unstaged/untracked) separada do hash e sem atribuir alterações não commitadas ao último commit, e fallback explícito `unclassified` quando `DiscoveryCandidates` está ausente.
  - Dependência adicionada: `sha2 = { version = "0.10.9", default-features = false }` em `auditor-core` (pacote já existente no grafo; `Cargo.lock` adicionou apenas `"sha2 0.10.9"` às dependências de `auditor-core`).
  - **Limites desta entrega:** existe somente como API Rust em `auditor_core::snapshot`. **Não** persiste em SQLite (12.2), **não** lê `.git` (12.3 — proveniência é dado de entrada, não verificado contra objetos Git nesta fase), **não** compara topologia entre snapshots (12.4) e **não** tem comando de CLI, tela desktop ou integração com a extensão VS Code (12.8). Regras determinísticas de auditoria, `rule_id`s, contrato (`auditor.toml`), SQLite do usuário e `auditor-ai` inalterados. O item adiado em `E11.18` sobre o rótulo `(externa)` de `src/domain.rs -> infra` permanece pendente e não mascarado (o snapshot não usa o texto de contexto de IA e preserva `ObservedResolution`/`ExternalPackageState` sem converter não resolvido em externo).
  - Verificação local registrada em `docs/validation/etapa-12/12.1.md`: 44 testes novos de snapshot, suíte completa do workspace **549 passed / 0 failed / 3 ignored**, clippy `-D warnings` e `cargo fmt --check` = 0, testes de versão Node = 8 pass. Documentação do modelo em `docs/architecture/STRUCTURAL_SNAPSHOT_E12.md`.

## 0.6.0-rc.5 — 25/12/2026 (candidata local, não publicada)

Candidata local que reúne as mudanças da Etapa 11 e substitui a base local `0.6.0-rc.4` para distribuição de teste. Quatro manifestos, `Cargo.lock`, os dois lockfiles npm e o endpoint fixo do atualizador passaram a `0.6.0-rc.5`; `scripts/check-uninstall-cleanup.ps1` passou a apontar para o instalador `0.6.0-rc.5`. Nenhuma regra determinística, `rule_id`, severidade, check-up, contrato, `auditor.toml` de projeto auditado, `report_schema_version`, SQLite ou comportamento de IA foi alterado. Nenhuma tag, release, publicação ou atualizador automático foi criado.

### Instalador, assinatura e validação

- Instalador NSIS local `Vibe Coding Auditor_0.6.0-rc.5_x64-setup.exe` (**7.390.860 bytes**) gerado com `npm --prefix apps/desktop run tauri -- build` e override temporário fora do repositório com `createUpdaterArtifacts: false` (sem chave privada do atualizador no ambiente local).
- CLI incluída em `resources/cli/` recompilada em `0.6.0-rc.5` (confirmado por `--version`).
- Assinado localmente com o certificado autoassinado `CN=Vibe Coding Auditor (autoassinado)` e carimbo de tempo RFC3161: `Authenticode Status = Valid`, thumbprint `DA8DAE5452137945074F86DF85846E7F11893960`, SHA256 `0E98F684B8135651A807024776958F47CB0A756DBA07E0C3A7C1A58D56C459DF`. A assinatura prova integridade, não confiança pública da cadeia.
- Desinstalador embutido validado por `scripts/check-uninstall-cleanup.ps1` = **12 PASS, código 0**, com restauração de registro e dados locais.
- Sem `.sig` nem `latest.json`, a verificação de atualização do app instalado tende a falhar com `404`; comportamento esperado para candidata local não publicada.

### Reconstrução local do mesmo número `0.6.0-rc.5` em 28/12/2026 (`E11.12` + `E11.13`, sem publicação)

- O instalador e o app local de 25/12 (hashes acima, mantidos como registro histórico) foram **substituídos na máquina local** por nova compilação do mesmo número `0.6.0-rc.5` contendo a correção de `LoopbackTransport` de `E11.12` (commit `81a3e2e`, CI Windows `#116` verde): provedor criptográfico `ring` do `rustls` instalado condicionalmente antes de `reqwest::blocking::Client::builder()` (corrige abort total do processo) e extração de `choices[0].message.content` do envelope OpenAI (corrige falha em todo servidor compatível OpenAI).
- Novo instalador NSIS local `Vibe Coding Auditor_0.6.0-rc.5_x64-setup.exe` (**7.401.760 bytes**), gerado com override temporário fora do repositório (`createUpdaterArtifacts: false`, sem `.sig` nem `latest.json`), assinado offline (sem `/tr` externo) com o mesmo certificado autoassinado (`Authenticode Status = Valid`, thumbprint `DA8DAE5452137945074F86DF85846E7F11893960`): SHA256 **`7869EE1FCE0A19EF67B6D2B73B8584635A6689DE70905B8A32FCBBD8D4221167`**.
- Instalado por cima localmente (`/S`) preservando `auditor.db` (SHA256 `FF31910718AB46BF06CFE90848E72D983DC59B0A8C025A7CD9DA34EFB20FCC55`, 225.280 bytes, inalterado). Executável instalado `auditor-desktop.exe` SHA256 `50B8487A9E171CD0CDE71BA836A6B4A86F49C3014896156CCBDE6DDBF768CDC5` (diferença de 3 bytes em relação ao exe de `target/` apenas no marcador `UNK`→`NSS` do bundler Tauri).
- Com transporte corrigido, a avaliação real em loopback no LM Studio Bionic com Gemma 4 E2B (`gemma-4-e2b-uncensored-hauhaucs-aggressive`, mediante consentimento) mediu **0/3 respostas válidas** no schema estrito (cerca Markdown, tipos divergentes, `"schema_version": "v1"`, vírgula ausente). Prompt, schemas, validadores e regras determinísticas **não** foram alterados: o ajuste de `prompt v2` está apenas **proposto** (`docs/validation/etapa-11/proposta-prompt-v2.md`), aguardando aprovação explícita.
- Limitações adicionais verificadas: `ai_analyze` continua síncrono, portanto a janela não atende UIA/interação durante a espera HTTP (~32 s no Gemma), recuperando o botão e exibindo o erro ao final sem crash; modelo `vca-eval-local` removido do cache Ollama a pedido do usuário. Relatórios em `docs/validation/etapa-11/11.8.md` e decisões `E11.12`/`E11.13`. Continuam **sem tag, release, publicação ou atualizador automático**; pré-release pública continua `0.6.0-rc.3`.
- **Atualização posterior no mesmo dia (`E11.14`, commit `69fdf10`):** após aprovação explícita do usuário (“Aprovar o diff exato como proposto”), o `prompt v2` foi aplicado verbatim no código-fonte de `main` (`AI_PROMPT_VERSION=2` em `request.rs`, exportado em `lib.rs`; schemas continuam `1` e validadores/`chat_body`/regras intactos). Suíte completa passou no `main` (**500 passed / 0 failed / 3 ignored** em Rust, **83** no desktop). **Ainda não houve envio de `prompt v2` a modelo nenhum** (aguarda revisão de prévia e consentimento explícito) e **o instalador/app local reinstalado acima continua com prompt v1**, pois não foi gerado novo NSIS para esta mudança. Decisão `E11.14` e detalhes em `docs/validation/etapa-11/11.8.md` e `proposta-prompt-v2.md`.
- **Medição real do `prompt v2` (`E11.15`, consentida em 28/12/2026 e registrada em 29/12/2026) — resultado oficial `0/3` e manutenção da candidata local:** com consentimento explícito (`question_15`, **consumido**) para 1 envio de cada uma das 3 fixtures em loopback (`http://127.0.0.1:1235/v1/chat/completions`, `gemma-4-e2b-uncensored-hauhaucs-aggressive`, Bionic `1.2.2+3` em execução na hora), o validador estrito (`parse_and_validate_analysis`) rejeitou as 3 respostas: `coherent` em `column 2139` (`]` em vez de `}` no último `AiClaim` de `risks`), `incomplete` em `column 3681` (`quote` com JSON inteiro escapado de `fact:report`) e `contradictory` em `column 1995` (`next_steps` com objetos em vez de strings). Avanços em relação a v1: 0 cercas Markdown, `"schema_version": 1` inteiro nas 3 e 14/14 chaves presentes; permanecem falhas em `Vec<String>` e `quote`. Latências `42 615`/`43 493`/`69 661 ms` (soma `155 769 ms` vs `110 798 ms` em v1, +40,6%) e `prompt_tokens` `+603`/fixture. Não houve amostra válida para revisão semântica nem para o caminho feliz real na UI com modelo real. O código-fonte não foi alterado em `E11.15` (commit somente de documentação; schemas `1`, validadores, `chat_body` e regras determinísticas intactos). Registramos com transparência os pré-POSTs fora do loop (`31428`, `12948`, `24545`) que não fizeram parte das 3 chamadas medidas nem originaram suas respostas (provas monotônicas e forenses completas em `docs/validation/etapa-11/11.8.md`), cuja origem externa não foi determinada. A pedido do usuário em 29/12/2026, foram apagados **2 519 928 791 bytes** de instaladores/caches antigos já substituídos ou já instalados (NSIS `rc.4`, cache Ollama `updates_v2`, `~nsu1.tmp` e `lm-studio-updater` — cache do update para **`1.2.9+2`** que o próprio Bionic já havia instalado ao fechar em 28/12 às `19:59:21`), preservando o NSIS `rc.5` (`7869EE1F…`), o app instalado (`50B8487A…`, ambos ainda com `prompt v1`), `auditor.db` (`FF319107…`), o `auditor.toml` rastreado e os pesos do Gemma. O Bionic está **atualmente fechado** (porta `1235` desligada), instalado em `1.2.9+2`; nova medição exige reabrir o Bionic, prévia revisada e novo consentimento explícito. **11.8 continua parcial, Etapa 11 não concluída**, sem tag, release, `.sig`, `latest.json` ou publicação: pré-release pública continua **`0.6.0-rc.3`** e `0.6.0-rc.5` continua apenas candidata local.

### Mudanças incluídas da Etapa 11 e limitações

- Diagnósticos e correções de inicialização/UTF-8/mapa de dependências no Builder; modelo determinístico de três padrões arquiteturais em descoberta; inventário local de documentação com allowlist, exclusões sensíveis e mascaramento heurístico; crate `auditor-ai` com adaptador apenas loopback e schema fechado de análise contextual; aba opcional **Análise assistida** e sugestão de perfil existente no Builder com prévia completa e consentimento explícito; documentação e política de privacidade/segurança (11.9).
- A Fase 11.8 permanece **parcial** e a Etapa 11 **não** é declarada concluída: faltam avaliação semântica com modelo real (com consentimento explícito), medições em projetos reais grandes/monorepo, piloto humano com números reais e reteste visual da aba assistida em janela real com provedor ativo. Smoke offline na janela real confirmou inicialização e presença da aba assistida; nenhum envio de rede ou consulta a modelo ocorreu.
- Verificação: `cargo fmt --all -- --check`=0; `cargo check --workspace --config 'build.incremental=false' -q`=0; `cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings`=0; `cargo test --workspace --config 'build.incremental=false' -q`=0 (**494 passed / 1 ignored**); CLI E2E=0 (**15**); desktop=0 (**83**) e build Vite=0; extensão=0 (**30**); versão/testes=0 (**8**). CI Windows `#113` no commit `d1c183c` concluído com sucesso (verify + E2E). Relatório em `docs/validation/etapa-11/11.10.md` e decisão `E11.10`.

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

## 0.6.0-rc.2 — 29/11/2026 (pré-release publicada)

Candidata de correção da Etapa 7. Reúne a estabilização visual da janela, a limpeza explícita de dados no desinstalar, a assinatura Windows no workflow de release e o atualizador manual com manifesto assinado. Nenhuma regra de auditoria, `auditor.toml` de projeto auditado, schema do histórico ou dependência de runtime foi alterada além dos plugins oficiais do atualizador. A versão estável `0.6.0` continua dependente de nova decisão.

### Correções e recursos

- Seletor de pasta nativo ancorado à janela principal e cor de fundo do WebView2 alinhada ao CSS; a janela permanece visível desde a criação.
- Desinstalador remove o diretório de dados do aplicativo e os `auditor.toml` das raízes registradas somente após confirmação explícita; `/S` exige `/DELETEAPPDATA`, e atualizações preservam dados.
- Workflow de release exige `WINDOWS_CERTIFICATE` e `WINDOWS_CERTIFICATE_PASSWORD`, importa um PFX autoassinado gerado pelo projeto, fixa a impressão digital do signatário e exige carimbo de tempo RFC3161 (`E7.7`).
- Atualizador manual verifica `latest.json` assinado por chave pública Tauri; download e instalação só começam após confirmação, sem reinício automático. A chave privada está apenas no segredo `TAURI_SIGNING_PRIVATE_KEY`.

### Validação e publicação

Suíte completa verde: 331 testes Rust, 44 testes desktop, 8 testes de versão/manifesto, 10 testes CLI E2E, 21 testes da extensão, E2E da extensão em host real e E2E desktop no app instalado (`3 passed`, `7 passing`). Build Tauri com `.sig`, geração do `latest.json` e instalação silenciosa do NSIS terminaram com código `0`. O CI final no commit `e044ce8` terminou com `0` (`verify` 6m23s, `E2E Windows` 9m18s, run `46270504521`); a release no run `46272079145` publicou seis assets e terminou com `0`. Os hashes dos assets baixados conferem com `SHA256SUMS.txt`, o instalador tem `Authenticode Status: Valid` com o thumbprint fixado e carimbo de tempo, e `latest.json` aponta para o asset existente com a assinatura igual ao `.sig`. Detalhes e comandos em `docs/validation/etapa-7/fechamento.md`.

### Correções durante a publicação

- A primeira execução da release travou na importação do certificado e foi cancelada sem artefatos; a verificação passou a fixar o thumbprint devolvido pelo importador, sem tocar a loja raiz do runner (`E7.7`).
- A primeira publicação bem-sucedida gerou `latest.json` e `SHA256SUMS.txt` com espaços no nome do instalador, enquanto o GitHub publicou o asset com pontos; a URL retornava `404`. O workflow agora normaliza os nomes antes de gerar o manifesto e os checksums.
- O E2E desktop falhou de forma intermitente em checkout limpo porque a interface ainda não estava montada aos primeiros acessos ao campo de raiz; os helpers agora esperam os elementos antes de interagir. O `PATH` do driver também é propagado ao processo de integridade média.
- A release com manifesto quebrado foi apagada e a tag `v0.6.0-rc.2` foi reposicionada no commit com CI aprovado, preservando a cadeia tag → CI → release.

### Limitações

- A assinatura é autoassinada: o CI fixa o signatário e o timestamp, mas o Windows dos usuários não confia na raiz do projeto, então o instalador pode mostrar “Publicador desconhecido” e SmartScreen.
- O download e a confirmação do atualizador pela interface não foram exercitados em um Windows de usuário fora desta máquina; a URL, a assinatura do manifesto e o `.sig` publicados foram validados diretamente.
- O repaint claro inicial da janela, o diálogo interativo do desinstalador e a validação fora do Windows 11 local permanecem pendentes.

## Etapa 8 — 29/11/2026 (concluída com ressalva)

A Etapa 8 de auditoria útil e experiência acessível foi encerrada nas fases 8.0 a 8.7, sem mudança de versão: os quatro manifestos continuam em `0.6.0-rc.2`. A CLI passou a oferecer check-up sem contrato, contexto copiável para IA e apresentação inicial consistente com a desktop e a extensão; a extensão passou a separar diagnóstico curto de explicação completa. Nenhum `rule_id`, contrato de projeto auditado, JSON, SQLite, dependência, workflow, tag ou release foi alterado.

A validação manual foi feita somente pelo desenvolvedor. **Não houve participantes iniciantes**, portanto as metas de 80% de compreensão do plano não foram medidas e não são afirmadas; o piloto com o público pretendido segue como pendência registrada. O instalador NSIS local foi gerado, mas é não assinado e não é release oficial. Detalhes em `docs/validation/etapa-8/8.7.md` e decisão `E8.7` em `docs/DECISIONS.md`.

## 0.6.0-rc.3 — 07/12/2026 (pré-release publicada)

Candidata que reúne as Etapas 8 e 9 já presentes no `main`, publicada em 07/12/2026 após CI verde e confirmação explícita. Nenhuma regra de auditoria, `rule_id`, `auditor.toml` de projeto auditado, SQLite, `report_schema_version`, analisador, dependência ou workflow de CI/release foi alterado. Quatro manifestos, `Cargo.lock` e os dois lockfiles npm passaram a `0.6.0-rc.3`; o endpoint fixo do atualizador aponta para a release `v0.6.0-rc.3`, mantendo a verificação manual e a confirmação antes de qualquer download.

### Mudanças desde a release `0.6.0-rc.2`

- Etapa 8: check-up rápido com três verificações (`checkup.cycle`, `checkup.duplicated_block`, `checkup.concentration`), explicações determinísticas dos achados, contexto copiável para IA gerado no núcleo e apresentação alinhada entre CLI, desktop e extensão.
- Etapa 9: topologia genérica de componentes, reconhecimento determinístico de ecossistemas e papéis prováveis, responsabilidades por diretório, relações HTTP frontend/backend em subconjunto literal e apresentação acessível da estrutura na desktop e na extensão.
- Validação: doze fixtures de referência e seis testes de matriz cobrem determinismo, imutabilidade, evidência, grupo de controle e ambiguidades, sem ajustar heurísticas para satisfazer fixtures.

### Estado e limitações

Suíte local completa verde antes do bump e repetida após o bump; detalhes em `docs/validation/etapa-9/fechamento.md`. O piloto com pessoas iniciantes não foi realizado e nenhuma métrica de compreensão foi inventada. A associação entre linguagens diferentes e chamadas/rotas dinâmicas permanece limitada; 9.5 segue parcial. O instalador e o `.vsix` desta versão, quando gerados localmente, continuam sem assinatura de código e não são release oficial.

Publicação: CI Windows #76 verde no commit `f14d759`, tag `v0.6.0-rc.3` enviada com confirmação explícita, workflow **Release Windows #5** concluído com sucesso e release publicada com assets validados (`setup.exe`, `.sig`, `latest.json`, `SHA256SUMS.txt`, ZIP da CLI, `.vsix`).

## 0.6.0-rc.4 — 08/12/2026, reconstruída em 09/12/2026 (candidata não publicada)

Candidata preparada localmente para reunir as mudanças não publicadas desde a `0.6.0-rc.3` e gerar instalador/desinstalador atualizados. Quatro manifestos, `Cargo.lock` e os dois lockfiles npm passaram a `0.6.0-rc.4`; o endpoint fixo do atualizador aponta para `v0.6.0-rc.4`. Nenhuma regra de auditoria, `rule_id`, `auditor.toml` de projeto auditado, SQLite, `report_schema_version` ou contrato foi alterado. Nada foi tagueado ou publicado.

### Instalador e desinstalador

- Instalador NSIS compilado com `npm --prefix apps/desktop run tauri -- build`, usando MSVC `link.exe` do Visual Studio 2022 via `Launch-VsDevShell.ps1`.
- CLI incluída em `resources/cli/` recompilada em `0.6.0-rc.4` (confirmado por `--version`).
- Instalador assinado localmente com o certificado autoassinado `CN=Vibe Coding Auditor (autoassinado)` e carimbo de tempo RFC3161; `Authenticode Status = Valid`, thumbprint `DA8DAE5452137945074F86DF85846E7F11893960`, SHA256 `B875CC1AE7843419649EA896783A93E2764997E79E81399BD99E74A9A2B40DDB`.
- Desinstalador embutido validado por `scripts/check-uninstall-cleanup.ps1` = **12 PASS, código 0**: remove dados e contrato registrado com `/DELETEAPPDATA`, preserva dados sem confirmação e não apaga contrato de raiz não registrada.
- `scripts/check-uninstall-cleanup.ps1` corrigido para restaurar o registro com `Start-Process reg.exe`, evitando que a mensagem de sucesso no stderr aborte o bloco `finally` com `$ErrorActionPreference = Stop`; o caminho padrão do instalador passou a `0.6.0-rc.4`.
- Sem chave privada do atualizador neste ambiente, o build local foi feito sem `createUpdaterArtifacts`; `.sig` e `latest.json` continuam dependendo do CI. A verificação de atualização desta candidata local tende a falhar com `404` até existir uma release publicada. A assinatura local prova integridade, não confiança pública da cadeia.

### Mudanças não publicadas incluídas

- 9.7 (protocolo em 08/12/2026, `E9.7.1`; conclusão em 09/12/2026, `E9.7.2`): `docs/validation/etapa-9/9.7-piloto.md` descreve consentimento, anonimização, roteiro de sessão, perguntas neutras, formulário de registro e critérios para declarar a validação humana. O piloto humano foi concluído conforme confirmação do responsável em 09/12/2026; formulários, participantes e métricas detalhadas não foram anexados ao repositório, e nenhum número foi inventado. Nenhuma regra, schema, contrato, versão ou release foi alterada.
- 9.5 (concluída em 08/12/2026, complementos `E9.5.1`/`E9.5.2`): o check-up exibe “Pontos para revisão” quando uma dependência local declarada em manifesto (`workspace:`/`replace`) liga componentes com papéis frontend/backend prováveis e não ambíguos, e também quando uma importação resolvida cruza esses componentes. A declaração/importação é acoplamento observado, não violação nem achado. O check-up passa a resumir componentes nomeados (com caminho e ecossistema), pacotes declarados, tecnologias reconhecidas e responsabilidades sugeridas por diretório com caminho e confiança, explicitando que são indícios e não provam uso em execução, camadas ou arquitetura. `rule_id`, severidade, schema do relatório, contrato e SQLite permanecem iguais. Fixtures cobertas no núcleo incluem `checkup_boundary_cross`, `checkup_declared_boundary_cross`, `discovery_matrix_02_react_express_split` e `discovery_matrix_07_conventional_dirs`. Suíte: **411 passed, 0 failed**. Nenhuma tag ou release nova; a base da candidata local é `0.6.0-rc.4` e as correções posteriores foram incorporadas ao rebuild de 09/12/2026.

### Correções de experiência do assistente (incluídas no instalador `rc.4` reconstruído)

- A aba **Descoberta** passou a mostrar somente o que foi observado, com contagens e listas recolhíveis; a escolha do perfil saiu de lá e ficou apenas em **Organização**, eliminando a duplicação entre as duas abas.
- A etapa **Camadas** é omitida quando o perfil é a estrutura básica, porque esse perfil não grava `architecture.layers`.
- **Módulos**, **Camadas** e **Domínios** ganharam explicações em linguagem comum. Ficou explícito que módulo é uma parte do projeto, camada é um grupo de módulos com direções permitidas e domínio é um recorte opcional de negócio, não o núcleo técnico da aplicação.
- A navegação do assistente ficou fixa no rodapé, com **Próxima** sempre visível e **Validar rascunho** no lugar dela na última etapa.
- `textarea`, `input` e `select` passaram a compartilhar o mesmo estilo; caixas de seleção e de rádio deixaram de herdar largura e preenchimento de campo de texto.
- Verificação: `npm --prefix apps/desktop test` = **68 passed, 0 failed**; `npm --prefix apps/desktop run build` = código `0`; `cargo test --workspace` = **411 passed, 0 failed**. Por decisão explícita do usuário, o instalador `0.6.0-rc.4` foi reconstruído em 09/12/2026 mantendo o número e substituindo o artefato local; a assinatura e a validação do desinstalador foram refeitas (**12 PASS**).

## Não publicado — Etapa 10 (nova fase)

Mudanças posteriores à candidata `0.6.0-rc.4`, ainda sem bump, tag ou publicação. Os quatro manifestos permanecem em `0.6.0-rc.4`; a versão estável continua dependendo de decisão e CI. Não confundir com a Etapa 10 histórica (expansão de linguagens/recursos), encerrada em 25/11/2026.

### Check-up

- `checkup.unresolved_local_import` (`needs_review`): sinaliza importação relativa literal (`./`/`../`) que não resolveu para arquivo do inventário, com arquivo, linha, alvo e evidência. Não transforma o caso em violação.
- `checkup.component_boundary` (`needs_review`): sinaliza importação estática resolvida entre componentes distintos com papel único e confiança alta nos dois lados, no sentido apresentação ↔ servidor. Componentes compartilhados (`shared`, `common`, contratos, tipos, libs) e relações HTTP ficam fora; confiança média/baixa continua apenas observação. Um achado agregado por par, com até cinco importações de evidência.
- Resolução TS ESM: `.js/.jsx/.mjs/.cjs` passam a mapear para fonte TS/JS equivalente no inventário, reduzindo falso positivo de importação quebrada em projetos TypeScript com `"type": "module"`.
- O check-up passa a ter cinco verificações. `report_schema_version` do check-up permanece 3 (array `checks` aditivo); as 12 regras de conformidade, contratos v1/v2/v3 e SQLite permanecem inalterados.
- Textos de explicação/limitação são gerados no núcleo; CLI, desktop e extensão apenas consomem o modelo. O desktop recebeu rótulos amigáveis para as duas verificações novas, sem lógica de regra na interface.

### Validação

- `cargo test --workspace` = **422 passed, 0 failed**; `cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings` e `cargo build --release -p auditor-cli` verdes.
- CLI E2E = **15 passed**; desktop = **68 passed** + build; VS Code = **30 passed**; verificador de versão/testes = **8 passed**.
- Fixtures novas: `checkup_unresolved_local_import` e `checkup_unresolved_local_import_no`; `checkup_component_boundary` (positiva), `checkup_component_boundary_shared` e `checkup_component_boundary_ambiguous` (negativas). `checkup_boundary_cross` continua sem achado por ter confiança média.
- Baseline e registros por fase estão em `docs/validation/etapa-10/`.

### Pendências

- Piloto humano da Etapa 10 executado e validado pelo responsável em 13/12/2026; feedback qualitativo em `docs/validation/etapa-10/piloto-humano.md` (estado de Permitir/Rejeitar, lista de dependências longa, local da validação, reprodução do caso `eslint` e ideia futura de reconhecer padrões de arquitetura).
- Sem bump, tag ou release nesta rodada. Nenhum artefato local é release oficial.

## Não publicado — Etapa 11 (nova fase, em andamento)

Mudanças desenvolvidas após a candidata local `0.6.0-rc.4` (registro histórico, quando os quatro manifestos permaneciam em `0.6.0-rc.4`); posteriormente promovidas para a candidata local `0.6.0-rc.5` na decisão `E11.10`, sem tag, release ou atualizador automático. As 12 regras de conformidade, `rule_id`, severidades, check-ups, contrato, `auditor.toml`, `report_schema_version`, SQLite, CLI e extensão VS Code permanecem inalterados; nenhum envio de rede ou consulta a modelo ocorreu.

- 11.0–11.7: baseline; Builder com contadores/filtro/agrupamento e código estruturado de validação; correção de mojibake em UTF-8 e do mapa de dependências; hipóteses determinísticas de padrões arquiteturais; inventário local de documentação com allowlist, exclusões sensíveis, limites e mascaramento; crate `auditor-ai` com adaptador loopback, schema fechado, três tarefas contextuais e validação de citações; aba **Análise assistida** e sugestão opcional de perfil no Builder, ambas com prévia completa, consentimento explícito, impressão digital e fallback manual.
- 11.8 (parcial): prompt fixo reforçado contra instruções hostis; fixtures coerente/incompleta/contraditória e testes locais de citações, limitações, isolamento do check-up e ausência de segredo no pedido e no histórico; medições locais de tempo e variação aproximada de memória em fixtures pequenas e projeto sintético médio. Validação estrutural não prova veracidade semântica; faltam modelo real, projetos reais grandes/monorepo, piloto humano e reteste visual com provedor ativo.
- 11.9 (documentação): README, guia do usuário, “O que o Auditor verifica”, escopo do produto, matriz de capacidades por interface e provedor, e nova documentação de [Privacidade e segurança da análise assistida](docs/user/PRIVACY_ASSISTED_ANALYSIS.md), com o estado real das limitações e pendências.

Registros em `docs/validation/etapa-11/`, decisões `E11.0`–`E11.9` em `docs/DECISIONS.md` e estado em `docs/ROADMAP.md`.

## 0.6.0 — planejada

Release estável após nova decisão, validação manual e aceitação da candidata. A correção `0.6.0-rc.4` foi preparada localmente em 08/12/2026 e reconstruída em 09/12/2026 com correções de experiência, mantendo o número; permanece não publicada. A candidata local `0.6.0-rc.5` (25/12/2026) contém a Etapa 11 e seu instalador foi validado localmente, mas também não foi publicada; a estável continua dependendo de nova decisão, CI verde e tag.
