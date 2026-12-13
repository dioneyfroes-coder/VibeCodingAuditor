# Fechamento — Etapa 10 (nova fase) — parcial

Data: 2026-12-12 (atualizado em 2026-12-13 com a 10.2.1 e o piloto humano)
Status: **técnico concluído e piloto humano validado; release adiada por decisão (`0.6.0-rc.4` mantida, sem bump/tag/publicação)**

## Baseline

- Registrada em [baseline.md](baseline.md), com relatórios de `checkup` no próprio repositório (`baseline-self-checkup.*`) e na fixture `discovery_matrix_02_react_express_split` (`baseline-matrix02-checkup.*`).
- Referência: 295 arquivos inventariados, 408 arestas e 129 achados no auto-checkup (~31,7 s em debug); fixture matrix02 em ~1039 ms.
- Contagens usadas para detectar regressão silenciosa nas fases seguintes.

## Entregue

- 10.0: baseline registrada (`E10.0`).
- 10.1: modelo interno confirmado sem mudança pública (`E10.1`).
- 10.2: base de topologia por componente preparada (`E10.2`).
- 10.2.1: `checkup.component_boundary` conservador — import estático resolvido entre componentes distintos, papel único e confiança alta, excluindo compartilhados e HTTP (`E10.2.1`).
- 10.3: `checkup.unresolved_local_import` (needs_review, imports relativos literais TS/JS/Python) com fixtures e explicação (`E10.3`).
- 10.4: mapeamento conservador TS ESM `.js/.jsx/.mjs/.cjs` -> fonte TS/JS no inventário (`E10.4`).
- 10.5: texto acionável no núcleo (`E10.5`).
- 10.6: integração CLI/desktop/VS Code sem lógica de regra na UI (`E10.6`).
- 10.7: validação técnica automatizada verde e piloto humano validado pelo responsável em 2026-12-13 (`E10.7`/`E10.9`), com feedback em [piloto-humano.md](piloto-humano.md).
- 10.8: documentação de produto/usuário, changelog e este fechamento atualizados com o estado real; sem bump, tag ou publicação.

## Verificação final

- `cargo fmt --all -- --check`: OK.
- `cargo test --workspace`: 9 suítes, **422 passed, 0 failed** (359 no núcleo).
- `cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings`: OK.
- `cargo build --release -p auditor-cli`: OK.
- CLI E2E: **15 passed**; desktop: **68 passed**; desktop build: OK; VS Code: **30 passed**; versão: **8 passed**.
- Smoke: `checkup_component_boundary` gera 1 achado com evidência rastreável; `checkup_boundary_cross` (confiança média) gera 0 achados.

## Piloto humano

- Executado e validado pelo responsável em 2026-12-13 no app desktop instalado a partir da build local `0.6.0-rc.4`.
- Registro completo em [piloto-humano.md](piloto-humano.md).
- Pontos observados: sugestão futura de reconhecer padrões de programação/arquitetura (incluindo a ideia citada como “arquitetura octogonal”); Builder considerado mais fácil, mas rascunho rejeitado com mensagem citando `eslint` e local de validação pouco claro; lista de dependências longa; botões Permitir/Rejeitar sem feedback visual.
- Nenhuma correção foi feita neste registro; os pontos ficam como candidatos para decisão posterior.

## Decisões

`E10.0`, `E10.1`, `E10.2`, `E10.2.1`, `E10.3`, `E10.4`, `E10.5`, `E10.6`, `E10.7`, `E10.8`, `E10.9` em [DECISIONS.md](../../DECISIONS.md). Nenhuma decisão histórica foi removida ou renomeada.

## Não entregue / pendente

- Bump de versão / tag / release / publicação: não realizados nesta rodada por decisão explícita (`E10.8`). Manifestos permanecem em `0.6.0-rc.4`.
- Feedback do piloto humano registrado como candidato, sem implementação nesta etapa: estado visual de Permitir/Rejeitar, lista de dependências longa, local da validação do rascunho, reprodução do caso `eslint` e reconhecimento futuro de padrões.
- Sem medição formal de memória/desempenho além da baseline.

## Compatibilidade

- Sem quebra de contrato v1/v2/v3.
- Sem mudança de IDs/severidades das 12 regras de conformidade.
- `report_schema_version` do check-up permanece 3 (adição aditiva de check; agora 5 verificações).
- Sem dependências novas.
- `checkup.component_boundary` é aditivo e `needs_review`; confiança média/baixa continua apenas observação (preserva `E9.5.1`).
- `checkup.unresolved_local_import` também é aditivo e `needs_review`; importação não resolvida nunca vira violação.

## Limitações

- A fronteira não cobre caminho indireto via componente compartilhado, import dinâmico, alias não resolvido, resolução por bundler/runtime nem relação HTTP.
- O import não resolvido cobre apenas alvos relativos literais em arquivos com analisador; não cobre pacotes externos nem diretórios fora da raiz em todos os modos.
- Papel/confiança vêm da descoberta determinística, não de declaração em contrato.
