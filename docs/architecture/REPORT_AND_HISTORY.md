# Relatório e histórico

Este documento descreve os formatos internos consumidos por CLI, desktop e extensão. Nenhuma interface reavalia regras: elas apenas apresentam o que o núcleo serializou.

## Relatório

Formatos disponíveis: `text` (padrão), `json` e `markdown`. Sem `--output`, a saída vai para o terminal; com `--output <arquivo>`, o arquivo é gravado e sobrescrito se existir. O projeto auditado nunca é modificado.

Campos atuais do `AuditReport`:

- `project`: nome do projeto.
- `schema_version`: versão do **contrato** (`0` em descoberta; `1`, `2` ou `3` em conformidade).
- `report_schema_version`: versão do **formato do relatório**; `2` em conformidade e descoberta, `3` somente em check-up. Relatórios antigos sem este campo devem ser lidos como versão `1`.
- `summary`: contagens de arquivos, módulos, pacotes, arestas e achados por severidade.
- `skip_summary`: motivos de exclusão com rótulo, contagem e exemplos limitados.
- `findings`: lista de achados.
- `exceptions_applied`: exceções do v3 que suprimiram achados.
- `limitations`: limitações da execução, incluindo exceções aplicadas.
- `coverage`: cobertura estruturada de arquivos de código.
- `external_packages`: relações com pacotes externos, separadas das arestas internas.
- `mode`: `checkup`, `discovery` ou `compliance`, explícito em todos os resultados serializados.
- `contract`: status real do contrato. No check-up, o status é sempre `missing`, o `schema_version` do relatório é `0` e o contrato não é lido nem usado, mesmo que exista um `auditor.toml`.
- `checkup`: seção opcional, presente somente no modo `checkup`. Relatórios antigos e de conformidade/descoberta não têm o campo e continuam válidos.

Quando `coverage.partial` é `true` ou `coverage.code_files_not_analyzed` é maior que zero, a renderização em texto, Markdown e saída legível da CLI inclui um aviso curto antes dos números: a cobertura é parcial e “nenhum problema encontrado” vale somente para os arquivos analisados. A desktop deriva o mesmo aviso dos campos já recebidos. Essa frase é apenas apresentação: JSON, SQLite, contrato e `report_schema_version` não mudam.

Cada achado contém `id`, `rule_id`, `severity`, `title`, `message`, `path`, `line_start`, `line_end`, `evidence`, `expected`, `suggestion`, `confidence` e `explanation`. `confidence` é sempre nulo nas regras determinísticas: o Auditor não inventa precisão numérica.

`explanation` é um campo opcional produzido pelo núcleo. Em relatórios antigos ele está ausente, e as interfaces devem usar `title` e `severity`. Quando presente, contém:

| Campo | Conteúdo |
|---|---|
| `plain_title` | título sem jargão, exibido antes do título técnico |
| `kind` | `confirmed`, `attention`, `needs_review` ou `info`, derivado da severidade sem criar pontuação |
| `observed` | fato resumido, sem substituir a evidência |
| `meaning` | interpretação em linguagem comum |
| `why_it_matters` | consequência possível, sem afirmar impacto não demonstrado |
| `next_steps` | lista de ações curtas; nenhuma é aplicada automaticamente |
| `review_before_changing` | situações em que o comportamento pode ser intencional |
| `scope` | fronteira do que foi e do que não foi verificado |

As 12 regras atuais têm explicação catalogada no núcleo. Regras de versões mais novas sem catálogo recebem explicação neutra, preservando `rule_id`, severidade e identidade. A interface não reconstrói nenhum desses textos.

Texto e Markdown começam pelo resumo, por **Por onde começar** e por **Próximo passo**. A ordem dos primeiros itens vem da severidade já serializada e da posição no relatório, com a ressalva explícita de que não é nota de prioridade; nenhuma frase nova entra no JSON, no SQLite ou no contrato. Na extensão VS Code, o diagnóstico do Problems mostra `id`, título legível e significado curto, enquanto o comando **Ver detalhes do achado...** monta um documento Markdown temporário com explicação, regra, local, evidência, encaminhamento e limitações. Regra, severidade, arquivo e linha continuam nos campos do diagnóstico; a extensão não calcula ordem, regra ou severidade.

Identidade: `dep.not_allowed` usa `rule_id`, origem, destino e arquivo; `dep.unresolved` usa `rule_id`, destino e arquivo. Inserir linhas ou mudar evidência não cria outro achado. Alterar origem, destino ou regra cria identidade diferente. Renomear arquivo também altera a identidade, porque o caminho participa do vínculo. Atributos legados que terminavam em `:<linha>` são normalizados apenas em `history compare`; `history show` devolve o ID gravado.

## Descoberta

`discover <raiz>` força o modo `discovery`, mesmo com contrato válido. O relatório continua informando `contract.status` e `schema_version` reais.

Sem contrato, `audit <raiz>` produz `mode: "discovery"`, `contract.status: "missing"` e `findings: []`; texto e Markdown começam com `Modo: descoberta (sem contrato)` e informam `Formato do relatório: v2`. Com `--diff`, a descoberta valida o patch, mas não filtra achados e registra essa limitação explicitamente.

`analyze` mostra arestas **observadas**, sem rótulos de permitidas ou proibidas, além de candidatos a módulo, relações classificadas por evidência, ambiguidades e limitações. Candidatos têm `needs_confirmation: true`; nenhuma dependência observada é convertida em permissão sem decisão do usuário.

## Check-up

`checkup <raiz>` sempre produz `mode: "checkup"`, `report_schema_version = 3` e a seção aditiva `checkup`. Ele não lê `auditor.toml`; textos e Markdown começam com `Modo: check-up rápido (sem usar contrato)`. Havendo itens de revisão, o código de saída continua `0`, pois não há regra de contrato violada.

A seção `checkup` distingue três resultados por verificação:

| `status` | Rótulo | Sentido |
|---|---|---|
| `no_findings` | não encontrou | A verificação foi executada e não encontrou o sinal procurado. |
| `needs_review` | precisa de revisão | Encontrou algo que exige decisão humana. Não é erro confirmado. |
| `not_verified` | não conseguiu verificar | Não havia informação suficiente para executar a verificação. |

Cada item de `checkup.checks` contém `id`, `label`, `status`, `detail` e `finding_count`; `checkup.limitations` registra fronteiras específicas da verificação e também é replicado em `report.limitations` para que a interface mostre as lacunas sem reavaliar regras. A ordem fixa é `checkup.cycle`, `checkup.duplicated_block` e `checkup.concentration`. O ciclo usa arquivos com analisador e arestas `Observed` associadas de forma inequívoca a arquivo incluído, com até oito arestas em `evidence`. O bloco repetido usa quatro linhas consecutivas normalizadas, doze caracteres por linha e até três localizações na evidência. A concentração usa três ou mais origens ou destinos distintos no grafo resolvido e até cinco exemplos por lado. Todos os achados usam `Severity::NeedsReview`; `dep.cycle`, `code.duplicated` e `module.concentration` permanecem regras de conformidade distintas, com contrato válido e suas severidades atuais.

## Contexto para IA

`context <raiz> [--finding <id>] [--checkup]` produz texto Markdown em stdout a partir de um `AuditReport` recalculado no momento da chamada. O comando Tauri `ai_context(path, finding, checkup)` delega à mesma função do núcleo; nenhuma das duas superfícies reavalia regras, gravam arquivo ou acessam rede. Em `mode: "discovery"`, a CLI informa que não há achado para compartilhar e o adaptador devolve erro explícito.

O texto é determinístico para o mesmo relatório e o mesmo `finding`: identificação do achado, título legível, regra, localização, explicação do catálogo (ou mensagem do núcleo quando não há explicação), evidência limitada a oito linhas e 1.200 caracteres, limitações, cobertura e instruções de uso responsável. Antes de copiar, evidência, esperado e sugestão passam por mascaramento conservador de segredos. O resultado **não é campo de JSON, não é coluna SQLite e não é gravado no histórico**: a única persistência possível é a cópia manual feita pela pessoa, após revisão.

## Histórico SQLite

Banco padrão da CLI: `data/auditor.db`, relativo ao diretório de execução. `--database <arquivo>` escolhe outro local. A desktop usa por padrão `%APPDATA%\com.vibecodingauditor.desktop\auditor.db`.

Comandos:

| Comando | Finalidade |
|---|---|
| `history record <raiz>` | executa no modo determinado pelo núcleo e salva uma nova execução |
| `history record <raiz> --checkup` | executa o check-up rápido e salva uma nova execução, sem ler contrato |
| `history list` | lista da mais recente para a mais antiga |
| `history list --project <nome> --limit <n>` | filtra por nome e limita a quantidade |
| `history show <id>` | mostra execução com achados, limitações e cobertura |
| `history compare <antes> <depois>` | classifica achados como novos, resolvidos ou persistentes |

São gravados data/hora UTC, raiz canonicalizada, modo, identidade do contrato quando conhecida, nome e versão do contrato, resumo, achados, limitações e cobertura agregada. **Conteúdo integral de arquivos não é gravado**: de cada achado ficam metadados e a linha de evidência já apresentada no relatório; motivos de exclusão não guardam exemplos de caminho.

Tabelas: `audit_runs`, `audit_findings`, `audit_limitations`, `audit_run_coverage`, `audit_coverage_unsupported_extensions`, `audit_coverage_skip_reasons` e `schema_migrations`. A versão atual do schema é `4`: as migrações v2 e v3 acrescentaram cobertura estruturada, `execution_mode` e `contract_identity`; a v4 acrescentou oito colunas anuláveis em `audit_findings` para a explicação (`explanation_kind`, `explanation_plain_title`, `explanation_observed`, `explanation_meaning`, `explanation_why_it_matters`, `explanation_next_steps`, `explanation_review_before_changing` e `explanation_scope`). `explanation_next_steps` guarda uma lista JSON de textos curtos; nenhuma coluna recebe conteúdo integral de arquivo.

Linhas legadas ficam com modo `compliance` e identidade desconhecida; nenhum contrato é inventado para elas. Achados gravados antes da v4 mantêm todas as colunas de explicação em `NULL` e voltam sem `explanation` em `history show`. Bancos com versão superior à suportada são rejeitados com mensagem explícita, sem downgrade ou exclusão automática. Se uma migração falhar, a versão anterior permanece registrada.

Descoberta entra com `schema_version = 0`, modo `discovery`, zero achados e identidade ausente. Check-up entra com `schema_version = 0`, modo `checkup`, identidade ausente e os achados `needs_review` da verificação; a seção `checkup` não ganha coluna nova, e `history show` continua devolvendo os campos já gravados. `history compare` recusa modos diferentes, duas descobertas, dois check-ups e conformidades com identidade diferente ou desconhecida. Exceções aplicadas ficam nas limitações e aparecem como `before_waivers` / `after_waivers` na comparação, para que um achado dispensado não pareça resolvido.

Não há comando de limpeza: o banco cresce com novas execuções e deve ser gerenciado pelo usuário.

Propostas históricas: [HISTORY_COVERAGE_V2_PROPOSAL.md](HISTORY_COVERAGE_V2_PROPOSAL.md), [HISTORY_SCHEMA_V3_PROPOSAL.md](HISTORY_SCHEMA_V3_PROPOSAL.md) e [DISCOVERY_MODE_PROPOSAL.md](DISCOVERY_MODE_PROPOSAL.md).
