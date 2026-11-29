# Relatório e histórico

Este documento descreve os formatos internos consumidos por CLI, desktop e extensão. Nenhuma interface reavalia regras: elas apenas apresentam o que o núcleo serializou.

## Relatório

Formatos disponíveis: `text` (padrão), `json` e `markdown`. Sem `--output`, a saída vai para o terminal; com `--output <arquivo>`, o arquivo é gravado e sobrescrito se existir. O projeto auditado nunca é modificado.

Campos atuais do `AuditReport`:

- `project`: nome do projeto.
- `schema_version`: versão do **contrato** (`0` em descoberta; `1`, `2` ou `3` em conformidade).
- `summary`: contagens de arquivos, módulos, pacotes, arestas e achados por severidade.
- `skip_summary`: motivos de exclusão com rótulo, contagem e exemplos limitados.
- `findings`: lista de achados.
- `exceptions_applied`: exceções do v3 que suprimiram achados.
- `limitations`: limitações da execução, incluindo exceções aplicadas.
- `coverage`: cobertura estruturada de arquivos de código.
- `external_packages`: relações com pacotes externos, separadas das arestas internas.
- `mode`: `discovery` ou `compliance`, explícito em todos os resultados serializados.
- `contract`: status real do contrato e versão do schema.

Cada achado contém `id`, `rule_id`, `severity`, `title`, `message`, `path`, `line_start`, `line_end`, `evidence`, `expected`, `suggestion` e `confidence`. `confidence` é sempre nulo nas regras determinísticas: o Auditor não inventa precisão numérica.

Identidade: `dep.not_allowed` usa `rule_id`, origem, destino e arquivo; `dep.unresolved` usa `rule_id`, destino e arquivo. Inserir linhas ou mudar evidência não cria outro achado. Alterar origem, destino ou regra cria identidade diferente. Renomear arquivo também altera a identidade, porque o caminho participa do vínculo. Atributos legados que terminavam em `:<linha>` são normalizados apenas em `history compare`; `history show` devolve o ID gravado.

## Descoberta

`discover <raiz>` força o modo `discovery`, mesmo com contrato válido. O relatório continua informando `contract.status` e `schema_version` reais.

Sem contrato, `audit <raiz>` produz `mode: "discovery"`, `contract.status: "missing"` e `findings: []`; texto e Markdown começam com `Modo: descoberta (sem contrato)`. Com `--diff`, a descoberta valida o patch, mas não filtra achados e registra essa limitação explicitamente.

`analyze` mostra arestas **observadas**, sem rótulos de permitidas ou proibidas, além de candidatos a módulo, relações classificadas por evidência, ambiguidades e limitações. Candidatos têm `needs_confirmation: true`; nenhuma dependência observada é convertida em permissão sem decisão do usuário.

## Histórico SQLite

Banco padrão da CLI: `data/auditor.db`, relativo ao diretório de execução. `--database <arquivo>` escolhe outro local. A desktop usa por padrão `%APPDATA%\com.vibecodingauditor.desktop\auditor.db`.

Comandos:

| Comando | Finalidade |
|---|---|
| `history record <raiz>` | executa no modo determinado pelo núcleo e salva uma nova execução |
| `history list` | lista da mais recente para a mais antiga |
| `history list --project <nome> --limit <n>` | filtra por nome e limita a quantidade |
| `history show <id>` | mostra execução com achados, limitações e cobertura |
| `history compare <antes> <depois>` | classifica achados como novos, resolvidos ou persistentes |

São gravados data/hora UTC, raiz canonicalizada, modo, identidade do contrato quando conhecida, nome e versão do contrato, resumo, achados, limitações e cobertura agregada. **Conteúdo integral de arquivos não é gravado**: de cada achado ficam metadados e a linha de evidência já apresentada no relatório; motivos de exclusão não guardam exemplos de caminho.

Tabelas: `audit_runs`, `audit_findings`, `audit_limitations`, `audit_run_coverage`, `audit_coverage_unsupported_extensions`, `audit_coverage_skip_reasons` e `schema_migrations`. A versão atual do schema é `3`: a migração v2 acrescentou cobertura estruturada e a v3 acrescentou `execution_mode` e `contract_identity`.

Linhas legadas ficam com modo `compliance` e identidade desconhecida; nenhum contrato é inventado para elas. Bancos com versão superior à suportada são rejeitados com mensagem explícita, sem downgrade ou exclusão automática. Se uma migração falhar, a versão anterior permanece registrada.

Descoberta entra com `schema_version = 0`, modo `discovery`, zero achados e identidade ausente. `history compare` recusa modos diferentes, duas descobertas e conformidades com identidade diferente ou desconhecida. Exceções aplicadas ficam nas limitações e aparecem como `before_waivers` / `after_waivers` na comparação, para que um achado dispensado não pareça resolvido.

Não há comando de limpeza: o banco cresce com novas execuções e deve ser gerenciado pelo usuário.

Propostas históricas: [HISTORY_COVERAGE_V2_PROPOSAL.md](HISTORY_COVERAGE_V2_PROPOSAL.md), [HISTORY_SCHEMA_V3_PROPOSAL.md](HISTORY_SCHEMA_V3_PROPOSAL.md) e [DISCOVERY_MODE_PROPOSAL.md](DISCOVERY_MODE_PROPOSAL.md).
