# Auditoria: sem-contrato

- Modo: check-up rápido (sem usar contrato)
- Schema do contrato: v0
- Formato do relatório: v3
- Arquivos incluídos: 295
- Arquivos não incluídos: 345
- Cobertura do código: 293 de 295 arquivo(s) analisados (parcial)
- **Cobertura parcial: nem todo o código foi analisado. "Nenhum problema encontrado" vale somente para os arquivos analisados.**
- Módulos: 0
- Pacotes Cargo: 3
- Arestas: 408
- Achados: 129 (0 erros, 0 avisos, 0 informações, 129 revisões)

## Check-up rápido

### O que foi identificado
- Componentes identificados: 66 — vibe-coding-auditor-desktop em apps/desktop (npm), auditor-desktop em apps/desktop/src-tauri (cargo), auditor-cli em crates/auditor-cli (cargo), auditor-core em crates/auditor-core (cargo), vibe-coding-auditor em extensions/vscode (npm), tests em tests, … e mais 60. 65 pacotes declarados em manifestos. Com base em manifestos e estrutura observada.
- Papéis prováveis observados: backend, cli, frontend, full_stack, library, unknown. Confirmação humana necessária.
- Tecnologias reconhecidas: @nestjs/core (framework), biblioteca-npm (metadado do pacote), commander (biblioteca), express (framework), fastify (framework), next (framework), node (runtime), node-executavel (metadado do pacote), … e mais 4. Sinais vêm de manifestos, configurações e código já inventariado; não provam uso em execução.
- Responsabilidades sugeridas por diretório: aplicação em tests/fixtures/projects/ambiguous_mapping_a/src/application (média), domínio em tests/fixtures/projects/ambiguous_mapping_a/src/domain (média), infraestrutura em tests/fixtures/projects/ambiguous_mapping_a/src/infrastructure (média), aplicação em tests/fixtures/projects/ambiguous_mapping_b/src/application (média), domínio em tests/fixtures/projects/ambiguous_mapping_b/src/domain (média), infraestrutura em tests/fixtures/projects/ambiguous_mapping_b/src/infrastructure (média), … e mais 109. São indícios por nome e conteúdo; não comprovam camadas nem arquitetura.
- Pontos para revisão: 1 importação(ões) interna(s) cruzam componentes com papéis prováveis diferentes. Isso não é violação; confirme se a fronteira é pretendida.
- Exemplo: tests/fixtures/projects/checkup_boundary_cross/frontend/src/app.ts importa tests/fixtures/projects/checkup_boundary_cross/backend/src/service.ts (frontend → backend/api; evidência: import { getUser } from "../../backend/src/service";)

### Verificações
- **precisa de revisão:** Ciclos entre arquivos — 34 ligação(ões) interna(s) resolvida(s) em 293 arquivo(s) analisado(s); ligações dinâmicas e sem analisador não entram nesta verificação. — 2 achado(s)
- **precisa de revisão:** Blocos repetidos — 125 bloco(s) repetido(s) em 295 arquivo(s) lido(s); cada bloco tem 4+ linhas com 12+ caracteres por linha após normalização. — 125 achado(s)
- **precisa de revisão:** Concentração de ligações — 2 arquivo(s) com 3+ origens ou destinos distintos entre 34 ligação(ões) interna(s) resolvida(s); funções não são medidas. — 2 achado(s)
- **Limite:** Blocos repetidos comparam texto normalizado: espaços, comentários, importações e linhas curtas ficam de fora; renomeações e semântica não são detectadas.
- **Limite:** Ciclos do check-up usam somente importações estáticas resolvidas para arquivos incluídos; carregamento dinâmico e código gerado podem não aparecer.
- **Limite:** Não foram encontrados arquivos de formatação reconhecidos na raiz (`rustfmt.toml`, `.editorconfig`, `.prettierrc*`, `biome.json`); isso não prova ausência de formatação automática.
- **Limite:** Não foram encontrados arquivos de lint reconhecidos na raiz (`clippy.toml`, `eslint.config.*`, `.eslintrc*`, `biome.json`, `ruff.toml`); isso não prova ausência de lint.
- Motivos dos não incluídos: 345 (345 intencionais, 0 reduzem cobertura)
  - padrão ignorado: 20 (intencional); exemplos: .git, apps/desktop/dist, apps/desktop/e2e/artifacts; +17 outros
  - fora do include: 325 (intencional); exemplos: .github/workflows/ci.yml, .github/workflows/release.yml, .gitignore; +322 outros

## Por onde começar

Primeiros itens na ordem da classificação recebida do núcleo; não é nota de prioridade.

1. **Alguns arquivos formam um ciclo de ligações** — O check-up viu uma relação circular, mas não há contrato para dizer se ela é proibida.
2. **Alguns arquivos formam um ciclo de ligações** — O check-up viu uma relação circular, mas não há contrato para dizer se ela é proibida.
3. **Um bloco de código aparece em mais de um arquivo** — Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.

**Próximo passo:** Abra um item, leia o que ele significa e decida se o ciclo precisa mudar. Verifique também o que não pôde ser analisado.

## Achados

### [precisa de revisão] Alguns arquivos formam um ciclo de ligações

- **classificação:** precisa de revisão
- **título simples:** Alguns arquivos formam um ciclo de ligações
- **o que encontramos:** Importações observadas entre arquivos formam um caminho que volta ao ponto de partida.
- **o que isso significa:** O check-up viu uma relação circular, mas não há contrato para dizer se ela é proibida.
- **por que merece atenção:** Mudar um desses arquivos pode propagar efeitos aos outros; o ciclo pode ser intencional.
- **o que fazer agora:** 1) Confira as ligações indicadas na evidência. 2) Se o ciclo for indesejado, ajuste o código; se for intencional, registre a decisão.
- **quando revisar antes de mudar:** Não trate este item como violação: sem contrato aprovado não há regra declarada para comparar.
- **o que foi verificado:** Usa somente importações estáticas resolvidas para arquivos incluídos; código dinâmico e linguagens sem analisador podem não aparecer.
- **Detalhes técnicos:** regra `checkup.cycle`; título técnico: Ciclo entre arquivos observados: tests/fixtures/projects/ai_assisted/src/app.ts, tests/fixtures/projects/ai_assisted/src/gateway.ts, tests/fixtures/projects/ai_assisted/src/service.ts
- **Severidade:** revisão necessária
- **Regra:** `checkup.cycle`
- **ID:** `checkup.cycle:tests/fixtures/projects/ai_assisted/src/app.ts->tests/fixtures/projects/ai_assisted/src/gateway.ts->tests/fixtures/projects/ai_assisted/src/service.ts`
- **Local:** `tests/fixtures/projects/ai_assisted/src/app.ts:1`
- **Mensagem técnica:** As ligações observadas entre arquivos formam um caminho que volta ao ponto de partida: tests/fixtures/projects/ai_assisted/src/app.ts, tests/fixtures/projects/ai_assisted/src/gateway.ts, tests/fixtures/projects/ai_assisted/src/service.ts.
- **Evidência:** `tests/fixtures/projects/ai_assisted/src/app.ts:1 -> tests/fixtures/projects/ai_assisted/src/service.ts [import { loadConfiguration } from "./service";]; tests/fixtures/projects/ai_assisted/src/gateway.ts:1 -> tests/fixtures/projects/ai_assisted/src/app.ts [import { startApplication } from "./app";]; tests/fixtures/projects/ai_assisted/src/service.ts:1 -> tests/fixtures/projects/ai_assisted/src/gateway.ts [import { registerGateway } from "./gateway";]`
- **Esperado:** Sem contrato, o check-up não decide se o ciclo é permitido; ele mostra o que foi observado.
- **Sugestão:** Revise as ligações indicadas. Se o ciclo for indesejado, ajuste o código; se for intencional, registre a decisão antes de mudar.

### [precisa de revisão] Alguns arquivos formam um ciclo de ligações

- **classificação:** precisa de revisão
- **título simples:** Alguns arquivos formam um ciclo de ligações
- **o que encontramos:** Importações observadas entre arquivos formam um caminho que volta ao ponto de partida.
- **o que isso significa:** O check-up viu uma relação circular, mas não há contrato para dizer se ela é proibida.
- **por que merece atenção:** Mudar um desses arquivos pode propagar efeitos aos outros; o ciclo pode ser intencional.
- **o que fazer agora:** 1) Confira as ligações indicadas na evidência. 2) Se o ciclo for indesejado, ajuste o código; se for intencional, registre a decisão.
- **quando revisar antes de mudar:** Não trate este item como violação: sem contrato aprovado não há regra declarada para comparar.
- **o que foi verificado:** Usa somente importações estáticas resolvidas para arquivos incluídos; código dinâmico e linguagens sem analisador podem não aparecer.
- **Detalhes técnicos:** regra `checkup.cycle`; título técnico: Ciclo entre arquivos observados: tests/fixtures/projects/checkup_cycle/src/a.ts, tests/fixtures/projects/checkup_cycle/src/b.ts
- **Severidade:** revisão necessária
- **Regra:** `checkup.cycle`
- **ID:** `checkup.cycle:tests/fixtures/projects/checkup_cycle/src/a.ts->tests/fixtures/projects/checkup_cycle/src/b.ts`
- **Local:** `tests/fixtures/projects/checkup_cycle/src/a.ts:1`
- **Mensagem técnica:** As ligações observadas entre arquivos formam um caminho que volta ao ponto de partida: tests/fixtures/projects/checkup_cycle/src/a.ts, tests/fixtures/projects/checkup_cycle/src/b.ts.
- **Evidência:** `tests/fixtures/projects/checkup_cycle/src/a.ts:1 -> tests/fixtures/projects/checkup_cycle/src/b.ts [import { fromB } from "./b";]; tests/fixtures/projects/checkup_cycle/src/b.ts:1 -> tests/fixtures/projects/checkup_cycle/src/a.ts [import { fromA } from "./a";]`
- **Esperado:** Sem contrato, o check-up não decide se o ciclo é permitido; ele mostra o que foi observado.
- **Sugestão:** Revise as ligações indicadas. Se o ciclo for indesejado, ajuste o código; se for intencional, registre a decisão antes de mudar.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:0212c2697295b87f`
- **Local:** `apps/desktop/src/builderFlow.ts:1047-1050`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 0212c2697295b87f em apps/desktop/src/builderFlow.ts:1047-1050, extensions/vscode/src/model.ts:447-450`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:06fe1be230408891`
- **Local:** `crates/auditor-core/src/analysis/python.rs:335-338`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 06fe1be230408891 em crates/auditor-core/src/analysis/python.rs:335-338, crates/auditor-core/src/analysis/python.rs:386-389, crates/auditor-core/src/analysis/typescript.rs:569-572`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:0cd94b750dc74c13`
- **Local:** `crates/auditor-core/src/history/mod.rs:1360-1363`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 0cd94b750dc74c13 em crates/auditor-core/src/history/mod.rs:1360-1363, crates/auditor-core/src/report/mod.rs:1683-1686`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:0de3da45e8ede1ed`
- **Local:** `apps/desktop/src/model.ts:65-68`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 0de3da45e8ede1ed em apps/desktop/src/model.ts:65-68, extensions/vscode/src/model.ts:88-91`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:0e167f1e73918877`
- **Local:** `crates/auditor-core/src/checkup/mod.rs:281-284`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 0e167f1e73918877 em crates/auditor-core/src/checkup/mod.rs:281-284, crates/auditor-core/src/rules/mod.rs:1076-1079`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:1023d86714f58ad0`
- **Local:** `crates/auditor-cli/src/main.rs:369-372`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 1023d86714f58ad0 em crates/auditor-cli/src/main.rs:369-372, crates/auditor-core/src/report/mod.rs:948-951`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:11405326db735e51`
- **Local:** `tests/fixtures/projects/checkup_duplicated_block/src/a.ts:2-5`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 3 arquivos incluídos.
- **Evidência:** `bloco normalizado 11405326db735e51 em tests/fixtures/projects/checkup_duplicated_block/src/a.ts:2-5, tests/fixtures/projects/checkup_duplicated_block/src/b.ts:2-5, tests/fixtures/projects/checkup_duplicated_block_no/src/a.ts:2-5`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:116a339ce6acb2f1`
- **Local:** `crates/auditor-core/src/checkup/mod.rs:312-315`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 116a339ce6acb2f1 em crates/auditor-core/src/checkup/mod.rs:312-315, crates/auditor-core/src/rules/mod.rs:1108-1111`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:14ae1866ae41fbd3`
- **Local:** `crates/auditor-core/src/discovery/components.rs:642-645`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 14ae1866ae41fbd3 em crates/auditor-core/src/discovery/components.rs:642-645, crates/auditor-core/src/discovery/integrations.rs:1299-1302, crates/auditor-core/src/discovery/integrations.rs:1329-1332, +1 localização(ões) adicional(is)`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:170b2f834003f97e`
- **Local:** `apps/desktop/src/model.ts:43-46`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 170b2f834003f97e em apps/desktop/src/model.ts:43-46, extensions/vscode/src/model.ts:64-67`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:1755cabb8ff1698c`
- **Local:** `apps/desktop/src/reportView.ts:14-17`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 1755cabb8ff1698c em apps/desktop/src/reportView.ts:14-17, extensions/vscode/src/model.ts:28-31`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:181b182ad57b71e0`
- **Local:** `crates/auditor-core/src/discovery/candidates.rs:670-673`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 181b182ad57b71e0 em crates/auditor-core/src/discovery/candidates.rs:670-673, crates/auditor-core/src/discovery/manifests.rs:1225-1228`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:187a40167517e882`
- **Local:** `crates/auditor-core/src/analysis/python.rs:283-286`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 187a40167517e882 em crates/auditor-core/src/analysis/python.rs:283-286, crates/auditor-core/src/analysis/typescript.rs:419-422`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:18ef68b451d11ec5`
- **Local:** `apps/desktop/src/builderFlow.ts:174-177`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 18ef68b451d11ec5 em apps/desktop/src/builderFlow.ts:174-177, extensions/vscode/src/model.ts:80-83`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:198b7d884e05dac6`
- **Local:** `apps/desktop/src/reportView.ts:12-15`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 198b7d884e05dac6 em apps/desktop/src/reportView.ts:12-15, extensions/vscode/src/model.ts:26-29`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:1aeded91665ef934`
- **Local:** `apps/desktop/src/builderFlow.ts:1017-1020`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 1aeded91665ef934 em apps/desktop/src/builderFlow.ts:1017-1020, extensions/vscode/src/model.ts:425-428`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:1c1768bdde3629fc`
- **Local:** `crates/auditor-cli/src/main.rs:865-868`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 1c1768bdde3629fc em crates/auditor-cli/src/main.rs:865-868, crates/auditor-core/src/diff.rs:457-460, crates/auditor-core/src/diff.rs:510-513, +1 localização(ões) adicional(is)`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:2384f7ab5406bcb7`
- **Local:** `apps/desktop/src/builderFlow.ts:221-224`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 2384f7ab5406bcb7 em apps/desktop/src/builderFlow.ts:221-224, extensions/vscode/src/model.ts:161-164`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:239410258faa43ca`
- **Local:** `apps/desktop/src/model.ts:40-43`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 239410258faa43ca em apps/desktop/src/model.ts:40-43, extensions/vscode/src/model.ts:61-64`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:24b943c9be17f931`
- **Local:** `crates/auditor-core/src/history/mod.rs:1359-1362`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 24b943c9be17f931 em crates/auditor-core/src/history/mod.rs:1359-1362, crates/auditor-core/src/report/mod.rs:1682-1685`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:2595f801e7589679`
- **Local:** `crates/auditor-core/src/analysis/mod.rs:2292-2295`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 2595f801e7589679 em crates/auditor-core/src/analysis/mod.rs:2292-2295, crates/auditor-core/src/analysis/python.rs:652-655`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:262afabb3cd4d41c`
- **Local:** `apps/desktop/src/builderFlow.ts:1018-1021`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 262afabb3cd4d41c em apps/desktop/src/builderFlow.ts:1018-1021, extensions/vscode/src/model.ts:426-429`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:29a3d24ca25f5cd2`
- **Local:** `crates/auditor-core/src/findings/explanations.rs:502-505`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 29a3d24ca25f5cd2 em crates/auditor-core/src/findings/explanations.rs:502-505, crates/auditor-core/src/report/mod.rs:2153-2156`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:2a861fb8c17da518`
- **Local:** `crates/auditor-core/src/analysis/mod.rs:2382-2385`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 2a861fb8c17da518 em crates/auditor-core/src/analysis/mod.rs:2382-2385, crates/auditor-core/src/audit.rs:1580-1583`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:2bf1c22145eb142c`
- **Local:** `apps/desktop/src/model.ts:44-47`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 2bf1c22145eb142c em apps/desktop/src/model.ts:44-47, extensions/vscode/src/model.ts:65-68`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:2e759cb3e05008e9`
- **Local:** `apps/desktop/src-tauri/src/lib.rs:503-506`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 2e759cb3e05008e9 em apps/desktop/src-tauri/src/lib.rs:503-506, crates/auditor-core/src/builder.rs:1748-1751`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:2e96f0a26d8e35e9`
- **Local:** `apps/desktop/src/model.ts:78-81`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 2e96f0a26d8e35e9 em apps/desktop/src/model.ts:78-81, extensions/vscode/src/model.ts:111-114`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:30abdcde3ce32582`
- **Local:** `crates/auditor-cli/tests/fixtures.rs:42-45`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 3 arquivos incluídos.
- **Evidência:** `bloco normalizado 30abdcde3ce32582 em crates/auditor-cli/tests/fixtures.rs:42-45, crates/auditor-core/src/builder.rs:1765-1768, crates/auditor-core/tests/stage9_matrix.rs:76-79`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:318e9588173146c2`
- **Local:** `apps/desktop/src/builderFlow.ts:1025-1028`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 318e9588173146c2 em apps/desktop/src/builderFlow.ts:1025-1028, extensions/vscode/src/model.ts:433-436`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:32e4a7c148af1470`
- **Local:** `apps/desktop/src/reportView.ts:15-18`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 32e4a7c148af1470 em apps/desktop/src/reportView.ts:15-18, extensions/vscode/src/model.ts:29-32`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:36fcc13eaac43ee3`
- **Local:** `crates/auditor-core/src/analysis/python.rs:469-472`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 36fcc13eaac43ee3 em crates/auditor-core/src/analysis/python.rs:469-472, crates/auditor-core/src/analysis/typescript.rs:701-704`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:3772141a765f8c4a`
- **Local:** `apps/desktop/src/reportView.ts:13-16`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 3772141a765f8c4a em apps/desktop/src/reportView.ts:13-16, extensions/vscode/src/model.ts:27-30`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:377b8fe6984743f1`
- **Local:** `crates/auditor-core/src/checkup/mod.rs:259-262`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 377b8fe6984743f1 em crates/auditor-core/src/checkup/mod.rs:259-262, crates/auditor-core/src/rules/mod.rs:1053-1056`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:393fa3b5eb4a3979`
- **Local:** `crates/auditor-cli/src/main.rs:868-871`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 3 arquivos incluídos.
- **Evidência:** `bloco normalizado 393fa3b5eb4a3979 em crates/auditor-cli/src/main.rs:868-871, crates/auditor-core/src/diff.rs:460-463, crates/auditor-core/src/diff.rs:513-516, +2 localização(ões) adicional(is)`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:3ac3b4460e90899b`
- **Local:** `crates/auditor-core/src/builder.rs:376-379`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 3ac3b4460e90899b em crates/auditor-core/src/builder.rs:376-379, crates/auditor-core/src/builder.rs:560-563, crates/auditor-core/src/rules/mod.rs:586-589`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:3e2d520a3497c521`
- **Local:** `apps/desktop/src/model.ts:66-69`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 3e2d520a3497c521 em apps/desktop/src/model.ts:66-69, extensions/vscode/src/model.ts:89-92`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:3f0ffcd831048c44`
- **Local:** `crates/auditor-core/src/analysis/python.rs:384-387`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 3f0ffcd831048c44 em crates/auditor-core/src/analysis/python.rs:384-387, crates/auditor-core/src/analysis/typescript.rs:567-570`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:43338055b61963ee`
- **Local:** `crates/auditor-core/src/findings/explanations.rs:505-508`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 43338055b61963ee em crates/auditor-core/src/findings/explanations.rs:505-508, crates/auditor-core/src/report/mod.rs:2156-2159`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:45fbb4c22583df97`
- **Local:** `apps/desktop/src/model.ts:68-71`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 45fbb4c22583df97 em apps/desktop/src/model.ts:68-71, extensions/vscode/src/model.ts:91-94`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:4a247d03c84cad2d`
- **Local:** `apps/desktop/src-tauri/src/lib.rs:478-481`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 4a247d03c84cad2d em apps/desktop/src-tauri/src/lib.rs:478-481, crates/auditor-core/src/builder.rs:1723-1726`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:4be8083ac3a8a241`
- **Local:** `apps/desktop/src/model.ts:37-40`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 4be8083ac3a8a241 em apps/desktop/src/model.ts:37-40, extensions/vscode/src/model.ts:58-61`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:4d9562b3cf7fc5e7`
- **Local:** `crates/auditor-cli/tests/fixtures.rs:45-48`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 4d9562b3cf7fc5e7 em crates/auditor-cli/tests/fixtures.rs:45-48, crates/auditor-core/src/builder.rs:1768-1771`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:503589c4737aa702`
- **Local:** `apps/desktop/src-tauri/src/lib.rs:476-479`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 503589c4737aa702 em apps/desktop/src-tauri/src/lib.rs:476-479, crates/auditor-core/src/builder.rs:1721-1724`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:5111a5993bc40f70`
- **Local:** `crates/auditor-core/src/checkup/mod.rs:311-314`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 5111a5993bc40f70 em crates/auditor-core/src/checkup/mod.rs:311-314, crates/auditor-core/src/rules/mod.rs:1107-1110`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:52a3a4e582267716`
- **Local:** `crates/auditor-cli/src/main.rs:867-870`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 52a3a4e582267716 em crates/auditor-cli/src/main.rs:867-870, crates/auditor-core/src/diff.rs:459-462, crates/auditor-core/src/diff.rs:512-515, +1 localização(ões) adicional(is)`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:5f1d9a8f798fecfc`
- **Local:** `apps/desktop/src/builderFlow.ts:228-231`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 5f1d9a8f798fecfc em apps/desktop/src/builderFlow.ts:228-231, extensions/vscode/src/model.ts:169-172`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:60cc03c15c826eb9`
- **Local:** `crates/auditor-core/src/analysis/python.rs:334-337`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 60cc03c15c826eb9 em crates/auditor-core/src/analysis/python.rs:334-337, crates/auditor-core/src/analysis/python.rs:347-350, crates/auditor-core/src/analysis/python.rs:385-388, +2 localização(ões) adicional(is)`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:613e0da20ab5d115`
- **Local:** `crates/auditor-core/src/contract/mod.rs:1255-1258`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 613e0da20ab5d115 em crates/auditor-core/src/contract/mod.rs:1255-1258, crates/auditor-core/src/contract/mod.rs:1451-1454, crates/auditor-core/src/rules/mod.rs:1320-1323`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:62aa7dd55be311fc`
- **Local:** `crates/auditor-core/src/checkup/mod.rs:297-300`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 62aa7dd55be311fc em crates/auditor-core/src/checkup/mod.rs:297-300, crates/auditor-core/src/rules/mod.rs:1093-1096`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:6bd3166b8c813ec1`
- **Local:** `crates/auditor-core/src/analysis/mod.rs:2284-2287`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 3 arquivos incluídos.
- **Evidência:** `bloco normalizado 6bd3166b8c813ec1 em crates/auditor-core/src/analysis/mod.rs:2284-2287, crates/auditor-core/src/analysis/python.rs:636-639, crates/auditor-core/src/builder.rs:232-235`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:6c0cb989f0144b8d`
- **Local:** `apps/desktop/src/model.ts:69-72`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 6c0cb989f0144b8d em apps/desktop/src/model.ts:69-72, extensions/vscode/src/model.ts:92-95`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:715b114684582bde`
- **Local:** `crates/auditor-cli/tests/fixtures.rs:43-46`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 3 arquivos incluídos.
- **Evidência:** `bloco normalizado 715b114684582bde em crates/auditor-cli/tests/fixtures.rs:43-46, crates/auditor-core/src/builder.rs:1766-1769, crates/auditor-core/tests/stage9_matrix.rs:77-80`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:724ba93ca1e44ed1`
- **Local:** `crates/auditor-core/src/checkup/mod.rs:324-327`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 724ba93ca1e44ed1 em crates/auditor-core/src/checkup/mod.rs:324-327, crates/auditor-core/src/rules/mod.rs:1120-1123`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:752ccfb9ada0fca0`
- **Local:** `apps/desktop/src/model.ts:70-73`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 3 arquivos incluídos.
- **Evidência:** `bloco normalizado 752ccfb9ada0fca0 em apps/desktop/src/model.ts:70-73, apps/desktop/src/reportView.ts:27-30, extensions/vscode/src/model.ts:93-96`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:762204a8317312ff`
- **Local:** `crates/auditor-core/src/builder.rs:1630-1633`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 3 arquivos incluídos.
- **Evidência:** `bloco normalizado 762204a8317312ff em crates/auditor-core/src/builder.rs:1630-1633, crates/auditor-core/src/contract/mod.rs:1250-1253, crates/auditor-core/src/contract/mod.rs:1446-1449, +1 localização(ões) adicional(is)`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:767286f0e2614047`
- **Local:** `apps/desktop/src/model.ts:41-44`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 767286f0e2614047 em apps/desktop/src/model.ts:41-44, extensions/vscode/src/model.ts:62-65`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:76edacd42104c18d`
- **Local:** `crates/auditor-core/src/checkup/mod.rs:344-347`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 76edacd42104c18d em crates/auditor-core/src/checkup/mod.rs:344-347, crates/auditor-core/src/rules/mod.rs:1023-1026`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:79d280c2eb7fcbd3`
- **Local:** `crates/auditor-core/src/discovery/manifests.rs:340-343`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 79d280c2eb7fcbd3 em crates/auditor-core/src/discovery/manifests.rs:340-343, crates/auditor-core/src/resolution.rs:553-556`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:7b7367725632eecb`
- **Local:** `crates/auditor-core/src/discovery/manifests.rs:403-406`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 7b7367725632eecb em crates/auditor-core/src/discovery/manifests.rs:403-406, crates/auditor-core/src/resolution.rs:827-830`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:7eb9c642c169af97`
- **Local:** `crates/auditor-core/src/builder.rs:1625-1628`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 3 arquivos incluídos.
- **Evidência:** `bloco normalizado 7eb9c642c169af97 em crates/auditor-core/src/builder.rs:1625-1628, crates/auditor-core/src/contract/mod.rs:1239-1242, crates/auditor-core/src/contract/mod.rs:1435-1438, +1 localização(ões) adicional(is)`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:7f550f22e6b6d1c5`
- **Local:** `crates/auditor-cli/tests/fixtures.rs:41-44`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 3 arquivos incluídos.
- **Evidência:** `bloco normalizado 7f550f22e6b6d1c5 em crates/auditor-cli/tests/fixtures.rs:41-44, crates/auditor-core/src/builder.rs:1764-1767, crates/auditor-core/tests/stage9_matrix.rs:75-78`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:8218be595ec5d01e`
- **Local:** `crates/auditor-core/src/contract/mod.rs:437-440`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 8218be595ec5d01e em crates/auditor-core/src/contract/mod.rs:437-440, crates/auditor-core/src/rules/mod.rs:855-858`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:87093c12c00fdd6a`
- **Local:** `apps/desktop/src/builderFlow.ts:1016-1019`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 87093c12c00fdd6a em apps/desktop/src/builderFlow.ts:1016-1019, extensions/vscode/src/model.ts:424-427`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:89f434c1bb2b94d5`
- **Local:** `crates/auditor-core/src/analysis/mod.rs:2293-2296`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 89f434c1bb2b94d5 em crates/auditor-core/src/analysis/mod.rs:2293-2296, crates/auditor-core/src/analysis/python.rs:653-656`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:8f94fcd2ac718714`
- **Local:** `crates/auditor-core/src/analysis/python.rs:387-390`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 8f94fcd2ac718714 em crates/auditor-core/src/analysis/python.rs:387-390, crates/auditor-core/src/analysis/typescript.rs:570-573`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:926797ffbbd32d91`
- **Local:** `crates/auditor-cli/tests/fixtures.rs:44-47`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 926797ffbbd32d91 em crates/auditor-cli/tests/fixtures.rs:44-47, crates/auditor-core/src/builder.rs:1767-1770`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:94a15d75c7b8e5d0`
- **Local:** `apps/desktop/src-tauri/src/lib.rs:501-504`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 94a15d75c7b8e5d0 em apps/desktop/src-tauri/src/lib.rs:501-504, crates/auditor-core/src/builder.rs:1746-1749`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:94e7f9fbcf847840`
- **Local:** `apps/desktop/src/model.ts:38-41`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 94e7f9fbcf847840 em apps/desktop/src/model.ts:38-41, extensions/vscode/src/model.ts:59-62`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:97ba57c19c129908`
- **Local:** `extensions/vscode/src/extension.ts:26-29`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 97ba57c19c129908 em extensions/vscode/src/extension.ts:26-29, extensions/vscode/src/model.test.ts:20-23`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:9aa4438672d8c666`
- **Local:** `crates/auditor-core/src/analysis/python.rs:276-279`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 9aa4438672d8c666 em crates/auditor-core/src/analysis/python.rs:276-279, crates/auditor-core/src/analysis/typescript.rs:411-414`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:9e1ae35c772a7ec6`
- **Local:** `crates/auditor-core/src/analysis/python.rs:470-473`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado 9e1ae35c772a7ec6 em crates/auditor-core/src/analysis/python.rs:470-473, crates/auditor-core/src/analysis/typescript.rs:702-705`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:a0084197253fb74d`
- **Local:** `crates/auditor-core/src/analysis/mod.rs:450-453`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado a0084197253fb74d em crates/auditor-core/src/analysis/mod.rs:450-453, crates/auditor-core/src/analysis/mod.rs:2294-2297, crates/auditor-core/src/analysis/python.rs:654-657`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:a1039456450abb69`
- **Local:** `apps/desktop/src/model.ts:45-48`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado a1039456450abb69 em apps/desktop/src/model.ts:45-48, extensions/vscode/src/model.ts:66-69`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:a12114d927ba9e30`
- **Local:** `apps/desktop/src/model.ts:42-45`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado a12114d927ba9e30 em apps/desktop/src/model.ts:42-45, extensions/vscode/src/model.ts:63-66`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:a16f18299165ed28`
- **Local:** `apps/desktop/src/builderFlow.ts:219-222`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado a16f18299165ed28 em apps/desktop/src/builderFlow.ts:219-222, extensions/vscode/src/model.ts:159-162`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:a42f669c17b83ba7`
- **Local:** `apps/desktop/src/model.ts:17-20`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado a42f669c17b83ba7 em apps/desktop/src/model.ts:17-20, extensions/vscode/src/model.ts:42-45`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:a76fcd545a7c307a`
- **Local:** `crates/auditor-core/src/analysis/mod.rs:2297-2300`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado a76fcd545a7c307a em crates/auditor-core/src/analysis/mod.rs:2297-2300, crates/auditor-core/src/analysis/python.rs:657-660`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:a8d73698f8a955c7`
- **Local:** `crates/auditor-core/src/audit.rs:1536-1539`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado a8d73698f8a955c7 em crates/auditor-core/src/audit.rs:1536-1539, crates/auditor-core/src/history/mod.rs:2006-2009`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:aa5505c8a0c901d2`
- **Local:** `crates/auditor-core/src/analysis/mod.rs:2296-2299`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado aa5505c8a0c901d2 em crates/auditor-core/src/analysis/mod.rs:2296-2299, crates/auditor-core/src/analysis/python.rs:656-659`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:abf4fb88e164a00f`
- **Local:** `crates/auditor-core/src/findings/explanations.rs:504-507`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado abf4fb88e164a00f em crates/auditor-core/src/findings/explanations.rs:504-507, crates/auditor-core/src/report/mod.rs:2155-2158`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:ad3ab03fd613a3cf`
- **Local:** `apps/desktop/src/builderFlow.ts:1026-1029`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado ad3ab03fd613a3cf em apps/desktop/src/builderFlow.ts:1026-1029, extensions/vscode/src/model.ts:434-437`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:b07c3ccef3a7d34d`
- **Local:** `crates/auditor-core/src/contract/mod.rs:1244-1247`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado b07c3ccef3a7d34d em crates/auditor-core/src/contract/mod.rs:1244-1247, crates/auditor-core/src/contract/mod.rs:1440-1443, crates/auditor-core/src/rules/mod.rs:1297-1300`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:b0acad6b30e07299`
- **Local:** `crates/auditor-core/src/discovery/manifests.rs:402-405`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado b0acad6b30e07299 em crates/auditor-core/src/discovery/manifests.rs:402-405, crates/auditor-core/src/resolution.rs:826-829`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:b4ac48de2da0f857`
- **Local:** `crates/auditor-core/src/findings/explanations.rs:503-506`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado b4ac48de2da0f857 em crates/auditor-core/src/findings/explanations.rs:503-506, crates/auditor-core/src/report/mod.rs:2154-2157`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:b5a372e2d674c973`
- **Local:** `crates/auditor-core/src/analysis/typescript.rs:37-40`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado b5a372e2d674c973 em crates/auditor-core/src/analysis/typescript.rs:37-40, crates/auditor-core/src/resolution.rs:30-33`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:b8c8134fe0de0fe6`
- **Local:** `crates/auditor-core/src/discovery/manifests.rs:736-739`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado b8c8134fe0de0fe6 em crates/auditor-core/src/discovery/manifests.rs:736-739, crates/auditor-core/src/resolution.rs:599-602`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:bb69b3123064bae6`
- **Local:** `apps/desktop/src/builderFlow.ts:220-223`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado bb69b3123064bae6 em apps/desktop/src/builderFlow.ts:220-223, extensions/vscode/src/model.ts:160-163`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:bb9332f984e7c765`
- **Local:** `crates/auditor-core/src/builder.rs:450-453`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado bb9332f984e7c765 em crates/auditor-core/src/builder.rs:450-453, crates/auditor-core/src/findings/explanations.rs:399-402`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:bd78068cfa777dd7`
- **Local:** `apps/desktop/src/builderFlow.ts:95-98`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado bd78068cfa777dd7 em apps/desktop/src/builderFlow.ts:95-98, extensions/vscode/src/model.ts:132-135`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:bead491702ed213a`
- **Local:** `crates/auditor-core/src/checkup/mod.rs:323-326`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado bead491702ed213a em crates/auditor-core/src/checkup/mod.rs:323-326, crates/auditor-core/src/rules/mod.rs:1119-1122`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:c2d7b177012c49ee`
- **Local:** `crates/auditor-cli/tests/fixtures.rs:40-43`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado c2d7b177012c49ee em crates/auditor-cli/tests/fixtures.rs:40-43, crates/auditor-core/src/builder.rs:1763-1766`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:c59852cdfae4381d`
- **Local:** `crates/auditor-core/src/checkup/mod.rs:296-299`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado c59852cdfae4381d em crates/auditor-core/src/checkup/mod.rs:296-299, crates/auditor-core/src/rules/mod.rs:1092-1095`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:c5e9a83a61815ab6`
- **Local:** `apps/desktop/src/builderFlow.ts:1019-1022`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado c5e9a83a61815ab6 em apps/desktop/src/builderFlow.ts:1019-1022, extensions/vscode/src/model.ts:427-430`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:c89f75c8f3d8e9ba`
- **Local:** `crates/auditor-core/src/checkup/mod.rs:261-264`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado c89f75c8f3d8e9ba em crates/auditor-core/src/checkup/mod.rs:261-264, crates/auditor-core/src/rules/mod.rs:1055-1058`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:cae8fa210baa2f49`
- **Local:** `crates/auditor-core/src/analysis/typescript.rs:36-39`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado cae8fa210baa2f49 em crates/auditor-core/src/analysis/typescript.rs:36-39, crates/auditor-core/src/resolution.rs:29-32`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:caf7424599b2382d`
- **Local:** `crates/auditor-core/src/analysis/python.rs:284-287`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado caf7424599b2382d em crates/auditor-core/src/analysis/python.rs:284-287, crates/auditor-core/src/analysis/typescript.rs:420-423`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:cafd79646a10ab45`
- **Local:** `apps/desktop/src-tauri/src/lib.rs:502-505`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado cafd79646a10ab45 em apps/desktop/src-tauri/src/lib.rs:502-505, crates/auditor-core/src/builder.rs:1747-1750`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:ce52f1652183492e`
- **Local:** `crates/auditor-core/src/contract/mod.rs:1245-1248`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado ce52f1652183492e em crates/auditor-core/src/contract/mod.rs:1245-1248, crates/auditor-core/src/contract/mod.rs:1441-1444, crates/auditor-core/src/rules/mod.rs:1298-1301`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:d04448003a7a20f0`
- **Local:** `crates/auditor-core/src/analysis/mod.rs:2295-2298`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado d04448003a7a20f0 em crates/auditor-core/src/analysis/mod.rs:2295-2298, crates/auditor-core/src/analysis/python.rs:655-658`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:d1e382f6c0992e7c`
- **Local:** `crates/auditor-core/src/checkup/mod.rs:326-329`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado d1e382f6c0992e7c em crates/auditor-core/src/checkup/mod.rs:326-329, crates/auditor-core/src/rules/mod.rs:1122-1125`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:d47b73243283bf54`
- **Local:** `apps/desktop/src/builderFlow.ts:1048-1051`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado d47b73243283bf54 em apps/desktop/src/builderFlow.ts:1048-1051, extensions/vscode/src/model.ts:448-451`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:d5a36b17fd12fa6e`
- **Local:** `crates/auditor-core/src/checkup/mod.rs:260-263`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado d5a36b17fd12fa6e em crates/auditor-core/src/checkup/mod.rs:260-263, crates/auditor-core/src/rules/mod.rs:1054-1057`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:d6cf27923f280ee4`
- **Local:** `crates/auditor-cli/src/main.rs:354-357`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado d6cf27923f280ee4 em crates/auditor-cli/src/main.rs:354-357, crates/auditor-core/src/report/mod.rs:925-928`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:db71db063ce84859`
- **Local:** `crates/auditor-core/src/checkup/mod.rs:325-328`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado db71db063ce84859 em crates/auditor-core/src/checkup/mod.rs:325-328, crates/auditor-core/src/rules/mod.rs:1121-1124`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:dcaff5e18a8b0c8c`
- **Local:** `crates/auditor-core/src/analysis/mod.rs:2381-2384`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado dcaff5e18a8b0c8c em crates/auditor-core/src/analysis/mod.rs:2381-2384, crates/auditor-core/src/audit.rs:1579-1582`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:dde1d8a41b2793bf`
- **Local:** `crates/auditor-core/src/checkup/mod.rs:295-298`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado dde1d8a41b2793bf em crates/auditor-core/src/checkup/mod.rs:295-298, crates/auditor-core/src/rules/mod.rs:1091-1094`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:dec3194286bf9dd4`
- **Local:** `apps/desktop/src/model.ts:71-74`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 3 arquivos incluídos.
- **Evidência:** `bloco normalizado dec3194286bf9dd4 em apps/desktop/src/model.ts:71-74, apps/desktop/src/reportView.ts:28-31, extensions/vscode/src/model.ts:94-97`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:e0966648928842a6`
- **Local:** `apps/desktop/src-tauri/src/lib.rs:477-480`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado e0966648928842a6 em apps/desktop/src-tauri/src/lib.rs:477-480, crates/auditor-core/src/builder.rs:1722-1725`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:e24387e1635095b9`
- **Local:** `apps/desktop/src/builderFlow.ts:160-163`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 3 arquivos incluídos.
- **Evidência:** `bloco normalizado e24387e1635095b9 em apps/desktop/src/builderFlow.ts:160-163, apps/desktop/src/model.ts:39-42, extensions/vscode/src/model.ts:60-63`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:e301b60f8624bb1e`
- **Local:** `apps/desktop/src-tauri/src/lib.rs:504-507`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado e301b60f8624bb1e em apps/desktop/src-tauri/src/lib.rs:504-507, crates/auditor-core/src/builder.rs:1749-1752`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:e31804c19b882a87`
- **Local:** `apps/desktop/src/builderFlow.ts:172-175`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado e31804c19b882a87 em apps/desktop/src/builderFlow.ts:172-175, extensions/vscode/src/model.ts:78-81`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:e9cf67309e15c985`
- **Local:** `apps/desktop/src/reportView.ts:16-19`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado e9cf67309e15c985 em apps/desktop/src/reportView.ts:16-19, extensions/vscode/src/model.ts:30-33`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:eac30e1c5eb0cb2f`
- **Local:** `crates/auditor-core/src/findings/explanations.rs:501-504`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado eac30e1c5eb0cb2f em crates/auditor-core/src/findings/explanations.rs:501-504, crates/auditor-core/src/report/mod.rs:2152-2155`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:eb1ef554145cedf2`
- **Local:** `crates/auditor-core/src/checkup/mod.rs:280-283`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado eb1ef554145cedf2 em crates/auditor-core/src/checkup/mod.rs:280-283, crates/auditor-core/src/rules/mod.rs:1075-1078`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:eb655a57cd40689f`
- **Local:** `crates/auditor-core/src/checkup/mod.rs:294-297`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado eb655a57cd40689f em crates/auditor-core/src/checkup/mod.rs:294-297, crates/auditor-core/src/rules/mod.rs:1090-1093`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:ebda8a801142c58c`
- **Local:** `apps/desktop/src/builderFlow.ts:173-176`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado ebda8a801142c58c em apps/desktop/src/builderFlow.ts:173-176, extensions/vscode/src/model.ts:79-82`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:ec51d9478323a460`
- **Local:** `crates/auditor-cli/src/main.rs:848-851`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado ec51d9478323a460 em crates/auditor-cli/src/main.rs:848-851, crates/auditor-core/src/diff.rs:432-435, crates/auditor-core/src/diff.rs:490-493, +1 localização(ões) adicional(is)`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:ed4d2d62e796d694`
- **Local:** `crates/auditor-cli/src/main.rs:866-869`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado ed4d2d62e796d694 em crates/auditor-cli/src/main.rs:866-869, crates/auditor-core/src/diff.rs:458-461, crates/auditor-core/src/diff.rs:511-514, +1 localização(ões) adicional(is)`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:efe4aa6c10c78af5`
- **Local:** `apps/desktop/src/builderFlow.ts:241-244`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado efe4aa6c10c78af5 em apps/desktop/src/builderFlow.ts:241-244, extensions/vscode/src/model.ts:181-184`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:f2bcc286b4e2a90f`
- **Local:** `crates/auditor-core/src/builder.rs:377-380`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado f2bcc286b4e2a90f em crates/auditor-core/src/builder.rs:377-380, crates/auditor-core/src/builder.rs:561-564, crates/auditor-core/src/rules/mod.rs:587-590`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:f72a79df2f204ae1`
- **Local:** `apps/desktop/src/model.ts:67-70`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado f72a79df2f204ae1 em apps/desktop/src/model.ts:67-70, extensions/vscode/src/model.ts:90-93`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:f81c07f9a49dd973`
- **Local:** `apps/desktop/src/builderFlow.ts:272-275`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado f81c07f9a49dd973 em apps/desktop/src/builderFlow.ts:272-275, extensions/vscode/src/model.ts:200-203`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:f99e1ff500cb4524`
- **Local:** `crates/auditor-core/src/builder.rs:1624-1627`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 3 arquivos incluídos.
- **Evidência:** `bloco normalizado f99e1ff500cb4524 em crates/auditor-core/src/builder.rs:1624-1627, crates/auditor-core/src/contract/mod.rs:1238-1241, crates/auditor-core/src/contract/mod.rs:1434-1437, +1 localização(ões) adicional(is)`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:fe33f65673f4ea19`
- **Local:** `apps/desktop/src/builderFlow.ts:1046-1049`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado fe33f65673f4ea19 em apps/desktop/src/builderFlow.ts:1046-1049, extensions/vscode/src/model.ts:446-449`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um bloco de código aparece em mais de um arquivo

- **classificação:** precisa de revisão
- **título simples:** Um bloco de código aparece em mais de um arquivo
- **o que encontramos:** Quatro ou mais linhas consecutivas, após normalização simples, aparecem em pelo menos dois arquivos incluídos.
- **o que isso significa:** Há repetição textual que pode indicar código copiado; o check-up não avalia se ela é prejudicial.
- **por que merece atenção:** Trechos repetidos podem divergir com o tempo, mas bootstrap, configuração e código gerado também podem ser iguais.
- **o que fazer agora:** 1) Compare as localizações indicadas na evidência. 2) Se a repetição não for intencional, extraia uma parte comum; caso contrário, registre a decisão.
- **quando revisar antes de mudar:** Não altere os arquivos somente por causa deste aviso: a evidência mostra texto normalizado, não semântica.
- **o que foi verificado:** Compara blocos de quatro linhas com 12 ou mais caracteres por linha após remover espaços; ignora comentários, importações e linhas curtas.
- **Detalhes técnicos:** regra `checkup.duplicated_block`; título técnico: Bloco de código repetido em mais de um arquivo
- **Severidade:** revisão necessária
- **Regra:** `checkup.duplicated_block`
- **ID:** `checkup.duplicated_block:fed0cc8cba71d912`
- **Local:** `crates/auditor-core/src/checkup/mod.rs:343-346`
- **Mensagem técnica:** Um bloco com 4 ou mais linhas semelhantes após normalização aparece em 2 arquivos incluídos.
- **Evidência:** `bloco normalizado fed0cc8cba71d912 em crates/auditor-core/src/checkup/mod.rs:343-346, crates/auditor-core/src/rules/mod.rs:1022-1025`
- **Esperado:** Repetição de código deve ser revisada antes de ser aceita como intencional.
- **Sugestão:** Compare os trechos indicados; se a repetição não for intencional, extraia uma função compartilhada.

### [precisa de revisão] Um arquivo concentra muitas ligações observadas

- **classificação:** precisa de revisão
- **título simples:** Um arquivo concentra muitas ligações observadas
- **o que encontramos:** O mesmo arquivo aparece como destino de três origens ou como origem de três destinos distintos.
- **o que isso significa:** O check-up encontrou um ponto de concentração no grafo observado, mas não sabe se ele é intencional.
- **por que merece atenção:** Mudanças nesse arquivo podem alcançar várias partes; um hub de integração também pode ser uma escolha legítima.
- **o que fazer agora:** 1) Veja as origens e os destinos indicados na evidência. 2) Se a concentração for deliberada, registre a decisão; se não for, revise o desenho antes de mexer no código.
- **quando revisar antes de mudar:** Não conclua que há acoplamento indevido apenas pelo número de ligações.
- **o que foi verificado:** Mede arquivos no grafo de importações estáticas resolvidas; funções, chamadas dinâmicas e pacotes externos não entram.
- **Detalhes técnicos:** regra `checkup.concentration`; título técnico: Arquivo com muitas ligações observadas
- **Severidade:** revisão necessária
- **Regra:** `checkup.concentration`
- **ID:** `checkup.concentration:tests/fixtures/projects/checkup_concentration/src/hub.ts`
- **Local:** `tests/fixtures/projects/checkup_concentration/src/hub.ts:1`
- **Mensagem técnica:** O arquivo tests/fixtures/projects/checkup_concentration/src/hub.ts aparece como destino de 3 origem(ns) e origem de 0 destino(s) distinto(s).
- **Evidência:** `recebe de tests/fixtures/projects/checkup_concentration/src/a.ts:1, tests/fixtures/projects/checkup_concentration/src/b.ts:1, tests/fixtures/projects/checkup_concentration/src/c.ts:1 (3 origem/ns)`
- **Esperado:** Concentração deve ser revisada no contexto do projeto, sem presunção de acoplamento indevido.
- **Sugestão:** Confira se o arquivo é um ponto de integração legítimo antes de mudar a estrutura.

### [precisa de revisão] Um arquivo concentra muitas ligações observadas

- **classificação:** precisa de revisão
- **título simples:** Um arquivo concentra muitas ligações observadas
- **o que encontramos:** O mesmo arquivo aparece como destino de três origens ou como origem de três destinos distintos.
- **o que isso significa:** O check-up encontrou um ponto de concentração no grafo observado, mas não sabe se ele é intencional.
- **por que merece atenção:** Mudanças nesse arquivo podem alcançar várias partes; um hub de integração também pode ser uma escolha legítima.
- **o que fazer agora:** 1) Veja as origens e os destinos indicados na evidência. 2) Se a concentração for deliberada, registre a decisão; se não for, revise o desenho antes de mexer no código.
- **quando revisar antes de mudar:** Não conclua que há acoplamento indevido apenas pelo número de ligações.
- **o que foi verificado:** Mede arquivos no grafo de importações estáticas resolvidas; funções, chamadas dinâmicas e pacotes externos não entram.
- **Detalhes técnicos:** regra `checkup.concentration`; título técnico: Arquivo com muitas ligações observadas
- **Severidade:** revisão necessária
- **Regra:** `checkup.concentration`
- **ID:** `checkup.concentration:tests/fixtures/projects/typescript/src/domain/entity.ts`
- **Local:** `tests/fixtures/projects/typescript/src/domain/entity.ts:2`
- **Mensagem técnica:** O arquivo tests/fixtures/projects/typescript/src/domain/entity.ts aparece como destino de 5 origem(ns) e origem de 0 destino(s) distinto(s).
- **Evidência:** `recebe de tests/fixtures/projects/typescript/src/application/dynamic.ts:2, tests/fixtures/projects/typescript/src/application/legacy.js:3, tests/fixtures/projects/typescript/src/application/use-case.ts:1, tests/fixtures/projects/typescript/src/infrastructure/client.ts:1, tests/fixtures/projects/typescript/src/infrastructure/component.tsx:1 (5 origem/ns)`
- **Esperado:** Concentração deve ser revisada no contexto do projeto, sem presunção de acoplamento indevido.
- **Sugestão:** Confira se o arquivo é um ponto de integração legítimo antes de mudar a estrutura.

## Pacotes observados
- `./aiContextView.js` — externa não confirmada (apps/desktop/src/AiContextPanel.tsx:6)
  - Origem: sem declaração verificável
  - Evidência: import { CONTEXT_PRIVACY_NOTICE, contextFeedback } from './aiContextView.js';
- `@tauri-apps/api/core` — externa declarada (apps/desktop/src/App.tsx:6)
  - Origem: manifesto apps/desktop/package.json (runtime)
  - Evidência: import { invoke } from '@tauri-apps/api/core';
- `@tauri-apps/plugin-dialog` — externa declarada (apps/desktop/src/App.tsx:7)
  - Origem: manifesto apps/desktop/package.json (runtime)
  - Evidência: import { ask } from '@tauri-apps/plugin-dialog';
- `@tauri-apps/plugin-updater` — externa declarada (apps/desktop/src/App.tsx:8)
  - Origem: manifesto apps/desktop/package.json (runtime)
  - Evidência: import { check, type Update } from '@tauri-apps/plugin-updater';
- `react` — externa declarada (apps/desktop/src/App.tsx:9)
  - Origem: manifesto apps/desktop/package.json (runtime)
  - Evidência: import { useCallback, useEffect, useState } from 'react';
- `./AiContextPanel.js` — externa não confirmada (apps/desktop/src/App.tsx:11)
  - Origem: sem declaração verificável
  - Evidência: import AiContextPanel from './AiContextPanel.js';
- `./aiContextView.js` — externa não confirmada (apps/desktop/src/App.tsx:12)
  - Origem: sem declaração verificável
  - Evidência: import { contextTargetLabel, copyText } from './aiContextView.js';
- `./BuilderWizard.js` — externa não confirmada (apps/desktop/src/App.tsx:13)
  - Origem: sem declaração verificável
  - Evidência: import BuilderWizard from './BuilderWizard.js';
- `./builderFlow.js` — externa não confirmada (apps/desktop/src/App.tsx:14)
  - Origem: sem declaração verificável
  - Evidência: import { detectedStatus, runModeLabel, type DiscoveryReport, type ProjectRunStatus, } from './builderFlow.js';
- `./CheckupPanel.js` — externa não confirmada (apps/desktop/src/App.tsx:20)
  - Origem: sem declaração verificável
  - Evidência: import CheckupPanel from './CheckupPanel.js';
- `./checkupView.js` — externa não confirmada (apps/desktop/src/App.tsx:21)
  - Origem: sem declaração verificável
  - Evidência: import { coverageGapLines, nextActionLine } from './checkupView.js';
- `./DetailPanels.js` — externa não confirmada (apps/desktop/src/App.tsx:22)
  - Origem: sem declaração verificável
  - Evidência: import { ContractPanel, DiscoveryPanel, GraphPanel, HistoryPanel, } from './DetailPanels.js';
- `./model.js` — externa não confirmada (apps/desktop/src/App.tsx:28)
  - Origem: sem declaração verificável
  - Evidência: import type { Analysis, AuditReport, RunSummary, UpdateAvailability } from './model.js';
- `./reportView.js` — externa não confirmada (apps/desktop/src/App.tsx:29)
  - Origem: sem declaração verificável
  - Evidência: import { reportSummaryPhrase } from './reportView.js';
- `./status.js` — externa não confirmada (apps/desktop/src/App.tsx:30)
  - Origem: sem declaração verificável
  - Evidência: import { auditStatus, builderStatus, cancelledSelectionStatus, contractStatus, contextStatus, errorStatus, graphStatus, historyStatus, recordStatus, selectionStatus, updateCancelledStatus, updateFoundStatus, updateInstalledStatus, updateNoneStatus, type ActionName, type ActionStatus, } from './status.js';
- `./ProjectPanel.js` — externa não confirmada (apps/desktop/src/App.tsx:48)
  - Origem: sem declaração verificável
  - Evidência: import ProjectPanel from './ProjectPanel.js';
- `./viewState.js` — externa não confirmada (apps/desktop/src/App.tsx:49)
  - Origem: sem declaração verificável
  - Evidência: import { isProjectChange, projectViewReset } from './viewState.js';
- `./builderFlow.js` — externa não confirmada (apps/desktop/src/BuilderChoices.tsx:6)
  - Origem: sem declaração verificável
  - Evidência: import { BUILDER_CHOICES, type BuilderChoiceId } from './builderFlow.js';
- `@tauri-apps/api/core` — externa declarada (apps/desktop/src/BuilderWizard.tsx:1)
  - Origem: manifesto apps/desktop/package.json (runtime)
  - Evidência: import { invoke } from '@tauri-apps/api/core';
- `react` — externa declarada (apps/desktop/src/BuilderWizard.tsx:2)
  - Origem: manifesto apps/desktop/package.json (runtime)
  - Evidência: import { useEffect, useState, type ReactNode } from 'react';
- `./BuilderChoices.js` — externa não confirmada (apps/desktop/src/BuilderWizard.tsx:4)
  - Origem: sem declaração verificável
  - Evidência: import BuilderChoices from './BuilderChoices.js';
- `./builderFlow.js` — externa não confirmada (apps/desktop/src/BuilderWizard.tsx:5)
  - Origem: sem declaração verificável
  - Evidência: import { addDraftDomain, addDraftException, addDraftLayer, addDraftModule, addDraftRule, choiceForProfile, complianceLines, decideObservedDependency, detectedStatus, diffLinePrefix, diffSummary, effectsLine, evidenceLine, exceptionLines, nextStep, observationLines, observedDecisionItems, previousStep, profileForChoice, removeDraftDomain, removeDraftException, removeDraftModule, removeDraftRule, renameDraftLayer, renameDraftModule, saveAuthorization, saveConfirmationText, savedOutcomeLine, setProfile, setResolution, stepsForProfile, toggleLayerModule, updateDraftDomain, updateDraftException, updateDraftLayer, updateDraftModule, updateDraftRule, validationMessage, warningText, type BuilderChoiceId, type ContractDiff, type ContractDraft, type DiscoveryReport, type DraftEffects, type DraftLayer, type ProjectRunStatus, type SaveOutcome, type ValidationResult, } from './builderFlow.js';
- `./status.js` — externa não confirmada (apps/desktop/src/BuilderWizard.tsx:55)
  - Origem: sem declaração verificável
  - Evidência: import { builderStatus, type ActionStatus } from './status.js';
- `error` — externa não confirmada (apps/desktop/src/BuilderWizard.tsx:78)
  - Origem: sem declaração verificável
  - Evidência: export default function BuilderWizard({ root, onStatus, onClose, onSaved }: BuilderWizardProps) { const [draft, setDraft] = useState<ContractDraft \| null>(null); const [report, setReport] = useState<DiscoveryReport \| null>(null); const [step, setStep] = useState(0); const [choiceId, setChoiceId] = useState<BuilderChoiceId>('basico'); const [validation, setValidation] = useState<ValidationResult \| null>(null); const [preview, setPreview] = useState<string \| null>(null); const [effects, setEffects] = useState<DraftEffects \| null>(null); const [diff, setDiff] = useState<ContractDiff \| null>(null); const [confirming, setConfirming] = useState(false); const [saveOutcome, setSaveOutcome] = useState<SaveOutcome \| null>(null); const [saveError, setSaveError] = useState<string \| null>(null); const [busy, setBusy] = useState(true); const [error, setError] = useState<string \| null>(null);  useEffect(() => { let active = true; setBusy(true); (async () => { try { const mode = await invoke<ProjectRunStatus>('load_project', { path: root }); const [initialDraft, discovery] = await Promise.all([ invoke<ContractDraft>('start_draft', { path: root }), mode.mode === 'discovery' ? invoke<DiscoveryReport>('discover_project', { path: root }) : Promise.resolve(null), ]); if (!active) { return; } setDraft(initialDraft); setChoiceId(choiceForProfile(initialDraft.profile)); setReport(discovery); onStatus(builderStatus(detectedStatus(mode), 'success')); } catch (failure) { if (active) { setError(String(failure)); onStatus(builderStatus(String(failure), 'error')); } } finally { if (active) { setBusy(false); } } })(); return () => { active = false; }; }, [root, onStatus]);  /// Toda edição invalida a prévia e qualquer confirmação anterior. const mutate = (change: (current: ContractDraft) => ContractDraft) => { setDraft((current) => (current ? change(current) : current)); setValidation(null); setPreview(null); setEffects(null); setDiff(null); setConfirming(false); setSaveOutcome(null); setSaveError(null); };  /// O preset de camadas vem do núcleo; a interface não repete direções permitidas. const chooseProfile = async (profile: ContractDraft['profile']) => { try { const preset = await invoke<DraftLayer[]>('preset_layers', { profile }); mutate((current) => setProfile(current, profile, preset)); } catch (failure) { onStatus(builderStatus(String(failure), 'error')); } };  /// Primeira pergunta: escolhe um perfil já suportado pelo núcleo, sem gravar nada. const chooseSimple = (id: BuilderChoiceId) => { setChoiceId(id); void chooseProfile(profileForChoice(id)); };  const review = async () => { if (!draft) { return; } setBusy(true); try { const result = await invoke<ValidationResult>('validate_contract_draft', { draft }); setValidation(result); const nextPreview = result.valid ? await invoke<string>('preview_contract', { draft }) : null; setPreview(nextPreview); setEffects(await invoke<DraftEffects>('draft_effects', { draft })); setDiff( nextPreview === null ? null : await invoke<ContractDiff>('contract_diff', { path: root, draft }), ); setSaveOutcome(null); setSaveError(null); setConfirming(false); onStatus( builderStatus(validationMessage(result), result.valid ? 'success' : 'error'), ); } catch (failure) { setDiff(null); onStatus(builderStatus(String(failure), 'error')); } finally { setBusy(false); } };  /// Gravação acontece somente depois da segunda confirmação explícita. const confirmSave = async () => { if (!draft \|\| !diff \|\| !validation?.valid) { return; } setBusy(true); try { const outcome = await invoke<SaveOutcome>('save_contract', { path: root, draft, authorization: saveAuthorization(diff), }); await invoke<void>('register_project', { path: root }); const observations = await invoke<DiscoveryReport>('discover_project', { path: root }); setSaveOutcome(outcome); setReport(observations); setConfirming(false); setSaveError(null); onStatus( builderStatus( `${savedOutcomeLine(outcome)} · ${outcome.replaced ? 'contrato substituído' : 'contrato criado'}`, 'success', ), ); try { await onSaved?.(); } catch (refreshFailure) { onStatus( builderStatus( `Contrato gravado; falha ao atualizar a interface: ${String(refreshFailure)}`, 'error', ), ); } } catch (failure) { setSaveError(String(failure)); onStatus(builderStatus(String(failure), 'error')); } finally { setBusy(false); } };  if (busy && draft === null) { return ( <section className="panel" id="painel-builder"> <h2>Architecture Builder</h2> <p className="detail">Raiz: {root}</p> <p className="detail">Carregando descoberta e rascunho…</p> </section> ); }  if (error !== null && draft === null) { return ( <section className="panel" id="painel-builder"> <h2>Architecture Builder</h2> <p className="status-error">{error}</p> <button type="button" onClick={onClose}> Fechar </button> </section> ); }  if (draft === null) { return null; }  const steps = stepsForProfile(draft.profile); const stepIndex = Math.min(step, steps.length - 1); const current = steps[stepIndex]; const keyFor = (source: string, target: string) => `${source}->${target}`;  const discoveryStep = () => { const candidates = report?.candidates; const moduleCount = candidates?.candidate_modules.length ?? 0; const dependencyCount = candidates?.observed_dependencies.length ?? 0; const languageCount = candidates?.languages.length ?? 0; const attentionCount = (candidates?.ambiguities.length ?? 0) + (candidates?.limitations.length ?? 0); return ( <> <p className="detail"> Esta aba mostra apenas o que o programa encontrou. Nada aqui vira regra ou aprovação automaticamente; as decisões ficam nas próximas etapas. </p> <ul className="builder-summary"> <li> <strong>{moduleCount}</strong> módulo(s) candidato(s) </li> <li> <strong>{dependencyCount}</strong> relação(ões) observada(s) </li> <li> <strong>{languageCount}</strong> linguagem(ns) com analisador </li> <li> <strong>{attentionCount}</strong> ponto(s) de atenção </li> </ul> <details className="builder-details"> <summary>Módulos candidatos ({moduleCount})</summary> {moduleCount > 0 ? ( <ul className="builder-list"> {candidates?.candidate_modules.map((candidate) => ( <li key={`${candidate.name}-${candidate.path}`}> <strong>{candidate.name}</strong> [{candidate.category}] <code>{candidate.path}</code> <ul className="detail"> {candidate.evidence.map((evidence) => ( <li key={evidence}>{evidenceLine(evidence)}</li> ))} </ul> </li> ))} </ul> ) : ( <p className="detail">Nenhum módulo candidato; é possível configurar manualmente.</p> )} </details> <details className="builder-details"> <summary>Relações observadas ({dependencyCount})</summary> {dependencyCount > 0 ? ( <ul className="builder-list"> {candidates?.observed_dependencies.map((dependency) => ( <li key={keyFor(dependency.source, dependency.target)}> <code>{dependency.source}</code> → <code>{dependency.target}</code> [ {dependency.resolution}] <div className="detail">{dependency.detail}</div> {dependency.evidence && ( <div className="detail">evidência: {evidenceLine(dependency.evidence)}</div> )} </li> ))} </ul> ) : ( <p className="detail">Nenhuma relação observada nos analisadores disponíveis.</p> )} </details> <details className="builder-details"> <summary>Cobertura por linguagem ({languageCount})</summary> {languageCount > 0 ? ( <ul className="detail"> {candidates?.languages.map((language) => ( <li key={language.extension}> {language.extension}: {language.files} arquivo(s) ·{' '} {language.analyzer ?? 'sem analisador'} </li> ))} </ul> ) : ( <p className="detail">Nenhum arquivo com analisador conhecido.</p> )} </details> <details className="builder-details"> <summary>Ambiguidades e limitações ({attentionCount})</summary> <ul className="detail"> {(candidates?.ambiguities ?? []).map((ambiguity) => ( <li key={`${ambiguity.subject}-${ambiguity.detail}`}> {ambiguity.subject}: {ambiguity.detail} </li> ))} {(candidates?.limitations ?? []).map((limitation) => ( <li key={limitation}>{limitation}</li> ))} </ul> </details> {draft.pending_decisions.length > 0 && ( <p className="detail"> {draft.pending_decisions.length} decisão(ões) pendente(s) registrada(s) no rascunho. </p> )} </> ); };  const scopeStep = () => ( <> <label> Nome do projeto <input value={draft.project_name} onChange={(event) => mutate((currentDraft) => ({ ...currentDraft, project_name: event.target.value, }))} /> </label> <label> Inclusões (um padrão por linha) <textarea rows={4} value={patternText(draft.include)} onChange={(event) => mutate((currentDraft) => ({ ...currentDraft, include: patternLines(event.target.value), }))} /> </label> <label> Exclusões (um padrão por linha) <textarea rows={4} value={patternText(draft.exclude)} onChange={(event) => mutate((currentDraft) => ({ ...currentDraft, exclude: patternLines(event.target.value), }))} /> </label> <p className="detail">O contrato gerado será v3, mesmo ao revisar um contrato v1 ou v2.</p> </> );  const organizationStep = () => ( <> <p className="detail"> Escolha como o projeto será dividido. A opção define a proposta inicial de camadas; nada é gravado até a confirmação final. </p> <BuilderChoices selected={choiceId} onSelect={chooseSimple} /> <section className="builder-explain"> <h4>Módulo e camada: qual é a diferença?</h4> <p> <strong>Módulo</strong> é uma parte do projeto, como uma pasta ou pacote com uma responsabilidade própria. <strong>Camada</strong> é um grupo de módulos que obedece à mesma direção de dependência. </p> <p> Um exemplo comum é <code>interface</code> → <code>aplicação</code> →{' '} <code>núcleo</code>: a interface pode usar a aplicação, que pode usar o núcleo, mas o núcleo não deve depender da interface. </p> </section> <p className="detail"> Estilo atual: <code>{draft.style}</code>. Perfis em camadas gravam{' '} <code>architecture.layers</code>; a estrutura básica não cria camadas obrigatórias. </p> </> );  const modulesStep = () => ( <> <p className="detail"> Módulos são as partes do projeto. Cada um tem um nome, um caminho de arquivos e uma responsabilidade em texto livre. Confirme os módulos sugeridos pela descoberta ou ajuste os que não representam uma parte real. </p> {draft.profile !== 'modular_monolith' && ( <p className="detail"> Na próxima aba, estes módulos serão agrupados em camadas. </p> )} {draft.modules.length === 0 ? ( <div className="builder-empty"> <p className="detail">Nenhum módulo no rascunho.</p> <button type="button" onClick={() => setStep(0)}> Ir para a descoberta </button> </div> ) : ( <ul className="builder-list"> {draft.modules.map((module) => ( <li key={module.name} className="builder-card"> <div className="builder-grid"> <label> Nome <input value={module.name} onChange={(event) => mutate((currentDraft) => renameDraftModule(currentDraft, module.name, event.target.value), )} /> </label> <label> Caminho dos arquivos (path) <input value={module.path} onChange={(event) => mutate((currentDraft) => updateDraftModule(currentDraft, module.name, { path: event.target.value }), )} /> </label> </div> <label> Responsabilidade (texto livre) <input value={module.responsibility} onChange={(event) => mutate((currentDraft) => updateDraftModule(currentDraft, module.name, { responsibility: event.target.value, }), )} /> </label> <label className="choice"> <input type="checkbox" checked={!module.needs_confirmation} onChange={(event) => mutate((currentDraft) => updateDraftModule(currentDraft, module.name, { needs_confirmation: !event.target.checked, }), )} /> Confirmar que este módulo faz parte da arquitetura </label> {module.evidence.length > 0 && ( <ul className="detail"> {module.evidence.map((evidence) => ( <li key={evidence}>evidência: {evidenceLine(evidence)}</li> ))} </ul> )} <button type="button" onClick={() => mutate((currentDraft) => removeDraftModule(currentDraft, module.name))}> Remover </button> </li> ))} </ul> )} <button type="button" onClick={() => mutate(addDraftModule)}> Adicionar módulo </button> </> );  const layersStep = () => { if (draft.profile === 'modular_monolith') { return null; } return ( <> <p className="detail"> Camadas agrupam módulos e definem quais grupos podem depender de quais. Exemplo:{' '} <code>interface</code> pode usar <code>aplicação</code>, que pode usar{' '} <code>núcleo</code>. Um módulo pode ficar em uma camada e uma dependência fora das permissões vira um achado na auditoria. </p> {draft.modules.length === 0 && ( <p className="detail">Nenhum módulo para agrupar. Volte à aba Módulos.</p> )} {draft.layers.length === 0 && <p className="detail">Nenhuma camada declarada.</p>} <ul className="builder-list"> {draft.layers.map((layer) => ( <li key={layer.name} className="builder-card"> <label> Nome da camada <input value={layer.name} onChange={(event) => mutate((currentDraft) => renameDraftLayer(currentDraft, layer.name, event.target.value), )} /> </label> <fieldset> <legend>Módulos nesta camada</legend> <p className="detail"> Marque os módulos que pertencem a <strong>{layer.name}</strong>. </p> {draft.modules.length === 0 ? ( <p className="detail">Nenhum módulo disponível.</p> ) : ( draft.modules.map((module) => ( <label key={module.name} className="choice"> <input type="checkbox" checked={layer.modules.includes(module.name)} onChange={() => mutate((currentDraft) => toggleLayerModule(currentDraft, layer.name, module.name), )} /> {module.name} </label> )) )} </fieldset> <label> Esta camada pode usar (uma camada por linha) <textarea rows={2} value={patternText(layer.allowed_dependencies)} onChange={(event) => mutate((currentDraft) => updateDraftLayer(currentDraft, layer.name, { allowed_dependencies: patternLines(event.target.value), }), )} /> </label> <p className="detail"> Use os nomes exatos das camadas. Deixar em branco não libera dependências. </p> </li> ))} </ul> <button type="button" onClick={() => mutate(addDraftLayer)}> Adicionar camada </button> </> ); };  const domainsStep = () => ( <> <p className="detail"> Domínios são áreas de negócio opcionais, como <code>vendas</code> ou{' '} <code>catálogo</code>. Eles não substituem o núcleo técnico da aplicação: o núcleo é representado por módulos e camadas. Use domínios somente se quiser separar áreas e controlar dependências entre elas. </p> <p className="detail"> Um módulo pertence a no máximo um domínio. Se não precisar desse recorte, pode deixar a lista vazia e seguir. </p> {draft.domains.length === 0 && <p className="detail">Nenhum domínio declarado.</p>} <ul className="builder-list"> {draft.domains.map((domain) => ( <li key={domain.name} className="builder-card"> <label> Nome do domínio <input value={domain.name} onChange={(event) => mutate((current) => updateDraftDomain(current, domain.name, { name: event.target.value }), )} /> </label> <label> Módulos do domínio (separados por vírgula) <input value={domain.modules.join(', ')} onChange={(event) => mutate((current) => updateDraftDomain(current, domain.name, { modules: patternLines(event.target.value.replace(/,/g, '\\n')), }), )} /> </label> <label> Domínios que este pode usar (separados por vírgula) <input value={domain.allowed_dependencies.join(', ')} onChange={(event) => mutate((current) => updateDraftDomain(current, domain.name, { allowed_dependencies: patternLines(event.target.value.replace(/,/g, '\\n')), }), )} /> </label> <button type="button" onClick={() => mutate((current) => removeDraftDomain(current, domain.name))}> Remover </button> </li> ))} </ul> <button type="button" onClick={() => mutate(addDraftDomain)}> Adicionar domínio </button> </> );  const rulesStep = () => ( <> <p className="detail"> Regras são declarativas: apenas escopo, origem, destino e severidade. Nenhum texto livre é executado. </p> {draft.rules.length === 0 && <p className="detail">Nenhuma regra personalizada.</p>} <ul className="builder-list"> {draft.rules.map((rule) => ( <li key={rule.id} className="builder-card"> <div className="builder-grid"> <label> ID <input value={rule.id} onChange={(event) => mutate((current) => updateDraftRule(current, rule.id, { id: event.target.value }), )} /> </label> <label> Escopo <select value={rule.scope} onChange={(event) => mutate((current) => updateDraftRule(current, rule.id, { scope: event.target.value as typeof rule.scope, }), )} > <option value="module">módulo</option> <option value="layer">camada</option> <option value="domain">domínio</option> </select> </label> <label> Origem <input value={rule.from} onChange={(event) => mutate((current) => updateDraftRule(current, rule.id, { from: event.target.value }), )} /> </label> <label> Destino <input value={rule.to} onChange={(event) => mutate((current) => updateDraftRule(current, rule.id, { to: event.target.value }), )} /> </label> <label> Severidade <select value={rule.severity} onChange={(event) => mutate((current) => updateDraftRule(current, rule.id, { severity: event.target.value as typeof rule.severity, }), )} > <option value="error">erro</option> <option value="needs_review">precisa de revisão</option> </select> </label> </div> <label> Justificativa <input value={rule.justification} onChange={(event) => mutate((current) => updateDraftRule(current, rule.id, { justification: event.target.value }), )} /> </label> <button type="button" onClick={() => mutate((current) => removeDraftRule(current, rule.id))}> Remover </button> </li> ))} </ul> <button type="button" onClick={() => mutate(addDraftRule)}> Adicionar regra </button> </> );  const exceptionsStep = () => ( <> <p className="detail"> Cada exceção precisa de justificativa. Ela suprime o achado, mas permanece visível no relatório e no histórico; <code>expires_on</code> é só data de revisão humana. </p> {draft.exceptions.length === 0 && <p className="detail">Nenhuma exceção declarada.</p>} <ul className="builder-list"> {draft.exceptions.map((exception, index) => ( <li key={`${exception.rule}-${exception.from}-${exception.to}-${index}`} className="builder-card"> <div className="builder-grid"> <label> Regra <input value={exception.rule} onChange={(event) => mutate((current) => updateDraftException(current, index, { rule: event.target.value }), )} /> </label> <label> Origem <input value={exception.from} onChange={(event) => mutate((current) => updateDraftException(current, index, { from: event.target.value }), )} /> </label> <label> Destino <input value={exception.to} onChange={(event) => mutate((current) => updateDraftException(current, index, { to: event.target.value }), )} /> </label> <label> Arquivo exato (opcional) <input value={exception.path ?? ''} onChange={(event) => mutate((current) => updateDraftException(current, index, { path: event.target.value \|\| undefined }), )} /> </label> <label> Revisão em (opcional) <input value={exception.expires_on ?? ''} onChange={(event) => mutate((current) => updateDraftException(current, index, { expires_on: event.target.value \|\| undefined, }), )} /> </label> </div> <label> Justificativa <input value={exception.justification} onChange={(event) => mutate((current) => updateDraftException(current, index, { justification: event.target.value }), )} /> </label> <button type="button" onClick={() => mutate((current) => removeDraftException(current, index))}> Remover </button> </li> ))} </ul> <button type="button" onClick={() => mutate(addDraftException)}> Adicionar exceção </button> </> );  const dependenciesStep = () => ( <> <p className="hint">{warningText()}</p> {draft.observed_dependencies.length === 0 && ( <p className="detail">Nenhuma relação observada; dependências podem ser digitadas nos módulos.</p> )} <ul className="builder-list"> {observedDecisionItems(draft).map((item) => { const key = keyFor(item.source, item.target); const selected = item.selected ?? item.moduleName ?? ''; const decide = (allow: boolean) => mutate((currentDraft) => decideObservedDependency(currentDraft, item, selected, allow), ); return ( <li key={key} className="builder-card"> <div> <code>{item.source}</code> → <code>{item.target}</code> </div> <div className="detail">{item.detail}</div> {item.evidence && ( <div className="detail">evidência: {evidenceLine(item.evidence)}</div> )} {item.options.length > 0 ? ( <label> Origem ambígua — escolha o módulo <select value={selected} onChange={(event) => mutate((currentDraft) => setResolution( currentDraft, item.ambiguitySubject ?? '', item.ambiguityDetail ?? '', event.target.value \|\| null, ), )} > <option value="">sem escolha</option> {item.options.map((option) => ( <option key={option} value={option}> {option} </option> ))} </select> </label> ) : ( <div className="detail">Módulo de origem: {item.moduleName}</div> )} <div className="actions"> <button type="button" disabled={!selected} onClick={() => decide(true)}> Permitir </button> <button type="button" disabled={!selected} onClick={() => decide(false)}> Rejeitar </button> </div> </li> ); })} </ul> <h3>Ambiguidades</h3> {draft.discovered_ambiguities.length === 0 ? ( <p className="detail">Nenhuma ambiguidade registrada na descoberta.</p> ) : ( <ul className="builder-list"> {draft.discovered_ambiguities.map((ambiguity) => { const resolution = draft.resolved_ambiguities.find( (entry) => entry.subject === ambiguity.subject && entry.detail === ambiguity.detail, ); return ( <li key={`${ambiguity.subject}-${ambiguity.detail}`}> <div> {ambiguity.subject}: {ambiguity.detail} </div> <select value={resolution?.choice ?? ''} onChange={(event) => mutate((currentDraft) => setResolution( currentDraft, ambiguity.subject, ambiguity.detail, event.target.value \|\| null, ), )} > <option value="">sem escolha</option> {ambiguity.options.map((option) => ( <option key={option} value={option}> {option} </option> ))} </select> </li> ); })} </ul> )} </> );  const comparison = () => { if (!saveOutcome) { return null; } const observations = observationLines(report, 8); const compliance = complianceLines(saveOutcome, 8); const waivers = exceptionLines(saveOutcome, 8); return ( <section className="comparison" aria-label="Comparação entre descoberta e conformidade"> <h3>Depois da gravação</h3> <p className="status-success">{savedOutcomeLine(saveOutcome)}</p> <div className="comparison-columns"> <div> <h4>Observações da descoberta</h4> <p className="detail">Fatos observados, sem classificação de violação.</p> {observations.length === 0 ? ( <p className="detail">Nenhuma observação registrada.</p> ) : ( <ul className="detail"> {observations.map((line) => ( <li key={line}>{line}</li> ))} </ul> )} </div> <div> <h4>Violações e revisões da conformidade</h4> <p className="detail">Achados do contrato aprovado pelo usuário.</p> {compliance.length === 0 ? ( <p className="detail">Nenhum achado de conformidade.</p> ) : ( <ul className="detail"> {compliance.map((line) => ( <li key={line}>{line}</li> ))} </ul> )} </div> <div> <h4>Exceções aplicadas</h4> <p className="detail">Dispensas ficam visíveis; nenhum achado é ocultado em silêncio.</p> {waivers.length === 0 ? ( <p className="detail">Nenhuma exceção aplicada.</p> ) : ( <ul className="detail"> {waivers.map((line) => ( <li key={line}>{line}</li> ))} </ul> )} </div> </div> </section> ); };  const reviewStep = () => ( <> {validation === null ? ( <p className="detail">Valide o rascunho para ver a prévia e os efeitos das regras.</p> ) : ( <> <p className={validation.valid ? 'status-success' : 'status-error'}> {validationMessage(validation)} </p> {!validation.valid && ( <ul className="detail"> {validation.errors.map((message) => ( <li key={message}>{message}</li> ))} </ul> )} </> )} {effects !== null && ( <> <h3>Efeitos das regras</h3> <p className="detail">{effectsLine(effects)}</p> <ul className="detail"> {effects.notes.map((note) => ( <li key={note}>{note}</li> ))} </ul> </> )} <h3>Prévia do contrato</h3> {preview === null ? ( <p className="detail">Prévia indisponível enquanto houver decisões pendentes.</p> ) : ( <pre className="preview">{preview}</pre> )} {diff !== null && ( <> <h3>Diferenças em auditor.toml</h3> <p className="detail"> {diffSummary(diff)} · {diff.exists ? 'substituição' : 'criação'} </p> {diff.changed ? ( <pre className="preview diff"> {diff.lines .map( (line) => `${diffLinePrefix(line.kind)} ${line.text \|\| '(linha vazia)'}`, ) .join('\\n')} </pre> ) : ( <p className="detail">O contrato atual já corresponde ao rascunho aprovado.</p> )} </> )} {validation?.valid && diff !== null && saveOutcome === null && ( confirming ? ( <div className="confirmacao"> <p> <strong>{saveConfirmationText(diff)}</strong> </p> <p className="hint"> O núcleo revalidará o rascunho, reabrirá o arquivo gravado e executará a conformidade. </p> <div className="actions"> <button type="button" disabled={busy} onClick={confirmSave}> {busy ? 'Gravando…' : 'Confirmar gravação'} </button> <button type="button" disabled={busy} onClick={() => setConfirming(false)}> Voltar </button> </div> </div> ) : ( <button type="button" disabled={busy} onClick={() => setConfirming(true)}> {diff.exists ? 'Substituir contrato' : 'Criar contrato'} </button> ) )} {saveError !== null && <p className="status-error">{saveError}</p>} {comparison()} {saveOutcome === null && ( <p className="hint">Nenhum arquivo foi alterado até a confirmação final.</p> )} </> );  const stepContent: Record<string, () => ReactNode> = { descoberta: discoveryStep, escopo: scopeStep, organizacao: organizationStep, modulos: modulesStep, camadas: layersStep, dominios: domainsStep, regras: rulesStep, excecoes: exceptionsStep, dependencias: dependenciesStep, revisao: reviewStep, };  return ( <section className="panel wizard" id="painel-builder"> <h2>Architecture Builder</h2> <p className="detail">Raiz: {root}</p> <ol className="wizard-steps"> {steps.map((item, index) => ( <li key={item.id} className={index === stepIndex ? 'atual' : undefined} aria-current={index === stepIndex ? 'step' : undefined} > {item.label} </li> ))} </ol> <h3> Etapa {stepIndex + 1} de {steps.length} — {current.label} </h3> <p className="detail">{current.hint}</p> {stepContent[current.id]()} <div className="wizard-nav"> <div className="actions"> <button type="button" disabled={stepIndex === 0} onClick={() => setStep(previousStep(stepIndex))} > Voltar </button> {stepIndex < steps.length - 1 ? ( <button type="button" onClick={() => setStep(nextStep(stepIndex))}> Próxima </button> ) : ( <button type="button" disabled={busy} onClick={review}> {busy ? 'Validando…' : 'Validar rascunho'} </button> )} </div> <button type="button" className="wizard-close" onClick={onClose}> Fechar </button> </div> </section> ); }
- `./checkupView.js` — externa não confirmada (apps/desktop/src/CheckupPanel.tsx:6)
  - Origem: sem declaração verificável
  - Evidência: import { CHECKUP_STATUS_LABELS, FINDING_GROUP_LABELS, checkupHighlights, checkupStartItems, coverageGapLines, coverageScopeNotice, explanationLines, findingTitle, groupFindings, technicalLines, type FindingGroup, } from './checkupView.js';
- `./model.js` — externa não confirmada (apps/desktop/src/CheckupPanel.tsx:19)
  - Origem: sem declaração verificável
  - Evidência: import type { AuditReport, Finding } from './model.js';
- `./reportView.js` — externa não confirmada (apps/desktop/src/CheckupPanel.tsx:20)
  - Origem: sem declaração verificável
  - Evidência: import { availableRules, availableSeverities, coverageLabel, filterFindings, previewItems, reportSummaryPhrase, ruleLabel, type Severity, } from './reportView.js';
- `./skipSummary.js` — externa não confirmada (apps/desktop/src/CheckupPanel.tsx:30)
  - Origem: sem declaração verificável
  - Evidência: import { skipSummaryLine } from './skipSummary.js';
- `./builderFlow.js` — externa não confirmada (apps/desktop/src/DetailPanels.tsx:6)
  - Origem: sem declaração verificável
  - Evidência: import { discoveryComponentLines, discoveryConnectionLines, discoveryProjectKind, discoveryStatusGroups, observationLines, type DiscoveryReport, } from './builderFlow.js';
- `./checkupView.js` — externa não confirmada (apps/desktop/src/DetailPanels.tsx:14)
  - Origem: sem declaração verificável
  - Evidência: import { historyChangeLines } from './checkupView.js';
- `./model.js` — externa não confirmada (apps/desktop/src/DetailPanels.tsx:15)
  - Origem: sem declaração verificável
  - Evidência: import type { Analysis, DependencyKind, RunSummary } from './model.js';
- `./reportView.js` — externa não confirmada (apps/desktop/src/DetailPanels.tsx:16)
  - Origem: sem declaração verificável
  - Evidência: import { coverageLabel, dependencyListLabel, historyRunLine } from './reportView.js';
- `painel-grafo` — externa não confirmada (apps/desktop/src/DetailPanels.tsx:180)
  - Origem: sem declaração verificável
  - Evidência: export function GraphPanel({ analysis }: { analysis: Analysis }) { const graphNodes = Array.from( new Set([...analysis.modules, ...analysis.edges.map((edge) => edge.to)]), ).sort(); const nodeIndexOf = (name: string) => graphNodes.indexOf(name);  return ( <div id="painel-grafo"> <h2>Mapa de módulos</h2> <p className="detail">{coverageLabel(analysis.coverage)}</p> <ul className="legenda"> <li> <span className="linha-legenda" style={{ background: EDGE_COLORS.allowed }} /> permitida </li> <li> <span className="linha-legenda" style={{ background: EDGE_COLORS.forbidden }} /> bloqueada </li> <li> <span className="linha-legenda" style={{ background: EDGE_COLORS.unresolved }} /> não identificada </li> </ul> {graphNodes.length === 0 ? ( <p>Nenhum módulo declarado no contrato.</p> ) : ( <> <svg className="graph" viewBox={`0 0 ${GRAPH_WIDTH} ${GRAPH_HEIGHT}`} role="img" aria-label="Grafo de dependências entre módulos" > <defs> <marker id="seta" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto" > <path d="M0,0 L8,4 L0,8 Z" fill="#9fb0c9" /> </marker> </defs> {analysis.edges.map((edge) => { const source = nodePosition(nodeIndexOf(edge.from), graphNodes.length); const target = nodePosition(nodeIndexOf(edge.to), graphNodes.length); return ( <line key={`${edge.from}-${edge.to}-${edge.path}-${edge.line ?? 0}`} x1={source.x} y1={source.y} x2={target.x} y2={target.y} stroke={EDGE_COLORS[edge.kind]} strokeWidth="2" markerEnd="url(#seta)" /> ); })} {graphNodes.map((node, index) => { const position = nodePosition(index, graphNodes.length); const declared = analysis.modules.includes(node); return ( <g key={node}> <circle cx={position.x} cy={position.y} r="20" fill={declared ? '#1d3557' : '#3a2028'} stroke={declared ? '#7cc4ff' : '#ff7b7b'} strokeDasharray={declared ? undefined : '4 3'} /> <text x={position.x} y={position.y + 4} textAnchor="middle" fontSize="11" fill="#e6edf7" > {node} </text> </g> ); })} </svg> <details className="detalhe-bloco"> <summary>Ver as {analysis.edges.length} ligações</summary> <p className="detail">{dependencyListLabel(analysis.edges)}</p> </details> <p className="detail">Pontos tracejados ficam fora do contrato.</p> {analysis.limitations.length > 0 && ( <details className="detalhe-bloco"> <summary>O que este mapa não cobre ({analysis.limitations.length})</summary> <ul className="detail"> {analysis.limitations.map((limitation) => ( <li key={limitation}>{limitation}</li> ))} </ul> </details> )} </> )} </div> ); }
- `./builderFlow.js` — externa não confirmada (apps/desktop/src/ProjectPanel.tsx:6)
  - Origem: sem declaração verificável
  - Evidência: import type { ProjectRunStatus } from './builderFlow.js';
- `./model.js` — externa não confirmada (apps/desktop/src/ProjectPanel.tsx:7)
  - Origem: sem declaração verificável
  - Evidência: import type { UpdateAvailability } from './model.js';
- `./status.js` — externa não confirmada (apps/desktop/src/ProjectPanel.tsx:8)
  - Origem: sem declaração verificável
  - Evidência: import { statusKindLabel, statusLine, type ActionStatus } from './status.js';
- `error` — externa não confirmada (apps/desktop/src/builderFlow.ts:32)
  - Origem: sem declaração verificável
  - Evidência: export interface DraftRule { id: string; scope: 'module' \| 'layer' \| 'domain'; from: string; to: string; severity: 'error' \| 'needs_review'; justification: string; }
- `confirm_module` — externa não confirmada (apps/desktop/src/builderFlow.ts:457)
  - Origem: sem declaração verificável
  - Evidência: export function renameDraftModule( current: ContractDraft, oldName: string, newName: string, ): ContractDraft { if (oldName === newName) { return current; } const renamed = (name: string) => (name === oldName ? newName : name); return { ...current, modules: current.modules.map((module) => ({ ...module, name: renamed(module.name), allowed_dependencies: module.allowed_dependencies.map(renamed), rejected_dependencies: module.rejected_dependencies.map(renamed), })), layers: current.layers.map((layer) => ({ ...layer, modules: layer.modules.map(renamed), allowed_dependencies: layer.allowed_dependencies.map(renamed), })), domains: current.domains.map((domain) => ({ ...domain, modules: domain.modules.map(renamed), })), rules: current.rules.map((rule) => ({ ...rule, from: renamed(rule.from), to: renamed(rule.to), })), resolved_ambiguities: current.resolved_ambiguities.map((resolution) => ({ ...resolution, choice: resolution.choice === null ? null : renamed(resolution.choice), })), pending_decisions: current.pending_decisions.map((decision) => { const kind = decision.kind; if ('confirm_module' in kind) { return { ...decision, kind: { confirm_module: { name: renamed(kind.confirm_module.name) } }, }; } if ('resolve_ambiguity' in kind) { return { ...decision, kind: { resolve_ambiguity: { ...kind.resolve_ambiguity, options: kind.resolve_ambiguity.options.map(renamed), }, }, }; } return { ...decision, kind: { decide_dependency: { ...kind.decide_dependency, module: renamed(kind.decide_dependency.module), }, }, }; }), }; }
- `confirm_module` — externa não confirmada (apps/desktop/src/builderFlow.ts:525)
  - Origem: sem declaração verificável
  - Evidência: export function removeDraftModule(current: ContractDraft, name: string): ContractDraft { const kept = (candidate: string) => candidate !== name; return { ...current, modules: current.modules .filter((module) => module.name !== name) .map((module) => ({ ...module, allowed_dependencies: module.allowed_dependencies.filter(kept), rejected_dependencies: module.rejected_dependencies.filter(kept), })), layers: current.layers.map((layer) => ({ ...layer, modules: layer.modules.filter(kept), allowed_dependencies: layer.allowed_dependencies.filter(kept), })), domains: current.domains.map((domain) => ({ ...domain, modules: domain.modules.filter(kept), })), rules: current.rules.filter((rule) => rule.from !== name && rule.to !== name), resolved_ambiguities: current.resolved_ambiguities.map((resolution) => ({ ...resolution, choice: resolution.choice === null \|\| resolution.choice === name ? null : resolution.choice, })), pending_decisions: current.pending_decisions.flatMap((decision) => { const kind = decision.kind; if ('confirm_module' in kind) { return kind.confirm_module.name === name ? [] : [decision]; } if ('resolve_ambiguity' in kind) { return [ { ...decision, kind: { resolve_ambiguity: { ...kind.resolve_ambiguity, options: kind.resolve_ambiguity.options.filter(kept), }, }, }, ]; } return kind.decide_dependency.module === name ? [] : [decision]; }), }; }
- `` — externa não confirmada (apps/desktop/src/builderFlow.ts:726)
  - Origem: sem declaração verificável
  - Evidência: export function addDraftRule(current: ContractDraft): ContractDraft { return { ...current, rules: [ ...current.rules, { id: nextRuleName(current.rules), scope: 'module', from: '', to: '', severity: 'needs_review', justification: '', }, ], }; }
- `` — externa não confirmada (apps/desktop/src/builderFlow.ts:765)
  - Origem: sem declaração verificável
  - Evidência: export function addDraftException(current: ContractDraft): ContractDraft { return { ...current, exceptions: [ ...current.exceptions, { rule: '', from: '', to: '', justification: '' }, ], }; }
- `./model.js` — externa não confirmada (apps/desktop/src/checkupView.ts:6)
  - Origem: sem declaração verificável
  - Evidência: import type { AnalysisCoverage, CheckupStatus, Finding } from './model.js';
- `./reportView.js` — externa não confirmada (apps/desktop/src/checkupView.ts:7)
  - Origem: sem declaração verificável
  - Evidência: import { ruleLabel, type CountSummary, type FindingExplanation, type Severity, } from './reportView.js';
- `react` — externa declarada (apps/desktop/src/main.tsx:1)
  - Origem: manifesto apps/desktop/package.json (runtime)
  - Evidência: import { StrictMode } from 'react';
- `react-dom/client` — externa declarada (apps/desktop/src/main.tsx:2)
  - Origem: manifesto apps/desktop/package.json (runtime)
  - Evidência: import { createRoot } from 'react-dom/client';
- `./App` — externa não confirmada (apps/desktop/src/main.tsx:4)
  - Origem: sem declaração verificável
  - Evidência: import App from './App';
- `./styles.css` — externa não confirmada (apps/desktop/src/main.tsx:5)
  - Origem: sem declaração verificável
  - Evidência: import './styles.css';
- `./reportView.js` — externa não confirmada (apps/desktop/src/model.ts:6)
  - Origem: sem declaração verificável
  - Evidência: import type { FindingExplanation } from './reportView.js';
- `./skipSummary.js` — externa não confirmada (apps/desktop/src/model.ts:7)
  - Origem: sem declaração verificável
  - Evidência: import type { SkipReasonSummary } from './skipSummary.js';
- `vite` — externa declarada (apps/desktop/vite.config.ts:1)
  - Origem: manifesto apps/desktop/package.json (development)
  - Evidência: import { defineConfig } from 'vite';
- `@vitejs/plugin-react` — externa declarada (apps/desktop/vite.config.ts:2)
  - Origem: manifesto apps/desktop/package.json (development)
  - Evidência: import react from '@vitejs/plugin-react';
- `node:path` — embutida (extensions/vscode/src/cliPath.ts:6)
  - Origem: node embutido
  - Evidência: import { join, resolve } from 'node:path';
- `node:assert/strict` — embutida (extensions/vscode/src/e2e/runner.ts:6)
  - Origem: node embutido
  - Evidência: import assert from 'node:assert/strict';
- `node:fs` — embutida (extensions/vscode/src/e2e/runner.ts:7)
  - Origem: node embutido
  - Evidência: import { copyFileSync, existsSync } from 'node:fs';
- `node:path` — embutida (extensions/vscode/src/e2e/runner.ts:8)
  - Origem: node embutido
  - Evidência: import path from 'node:path';
- `vscode` — externa não confirmada (extensions/vscode/src/e2e/runner.ts:10)
  - Origem: sem declaração verificável
  - Evidência: import * as vscode from 'vscode';
- `../extension` — externa não confirmada (extensions/vscode/src/e2e/runner.ts:12)
  - Origem: sem declaração verificável
  - Evidência: import type { VcaExtensionApi } from '../extension';
- `node:path` — embutida (extensions/vscode/src/extension.ts:8)
  - Origem: node embutido
  - Evidência: import * as path from 'node:path';
- `node:fs` — embutida (extensions/vscode/src/extension.ts:9)
  - Origem: node embutido
  - Evidência: import { existsSync } from 'node:fs';
- `node:child_process` — embutida (extensions/vscode/src/extension.ts:10)
  - Origem: node embutido
  - Evidência: import { spawn } from 'node:child_process';
- `vscode` — externa não confirmada (extensions/vscode/src/extension.ts:12)
  - Origem: sem declaração verificável
  - Evidência: import * as vscode from 'vscode';
- `./cliPath` — externa não confirmada (extensions/vscode/src/extension.ts:14)
  - Origem: sem declaração verificável
  - Evidência: import { cliCandidates, cliFailureMessage, DEFAULT_CLI_NAME } from './cliPath';
- `./model` — externa não confirmada (extensions/vscode/src/extension.ts:15)
  - Origem: sem declaração verificável
  - Evidência: import { CheckupRun, CliRun, ComplianceRun, DiagnosticSeverityName, DiscoveryRun, Finding, buildDiagnostics, checkupMessages, coverageNotice, discoveryMessages, exceptionMessages, findingDetailMarkdown, findingPickLabel, hasViolationDiagnostics, modeLabel, parseCliRun, runSummaryMessage, } from './model';
- `node:assert/strict` — embutida (extensions/vscode/src/model.test.ts:1)
  - Origem: node embutido
  - Evidência: import assert from 'node:assert/strict';
- `node:test` — embutida (extensions/vscode/src/model.test.ts:2)
  - Origem: node embutido
  - Evidência: import test from 'node:test';
- `./model` — externa não confirmada (extensions/vscode/src/model.test.ts:4)
  - Origem: sem declaração verificável
  - Evidência: import { AuditReport, CheckupRun, ComplianceRun, DiagnosticSeverityName, DiscoveryRun, Finding, FindingExplanation, Severity, buildDiagnostics, checkupMessages, coverageNotice, diagnosticMessage, diagnosticRange, discoveryMessages, discoveryStructureLines, exceptionMessages, findingDetailMarkdown, findingPickLabel, hasViolationDiagnostics, modeLabel, parseCliRun, runSummaryMessage, severityToDiagnosticSeverity, } from './model';
- `./service` — externa não confirmada (tests/fixtures/projects/ai_assisted/src/app.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { loadConfiguration } from "./service";
- `./app` — externa não confirmada (tests/fixtures/projects/ai_assisted/src/gateway.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { startApplication } from "./app";
- `./gateway` — externa não confirmada (tests/fixtures/projects/ai_assisted/src/service.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { registerGateway } from "./gateway";
- `domain.entity` — externa não confirmada (tests/fixtures/projects/ambiguous_mapping_a/src/application/service.py:1)
  - Origem: sem mapeamento determinístico entre módulo e distribuição
  - Evidência: from domain.entity import Entity
- `domain.entity` — externa não confirmada (tests/fixtures/projects/ambiguous_mapping_b/src/application/service.py:1)
  - Origem: sem mapeamento determinístico entre módulo e distribuição
  - Evidência: from domain.entity import Entity
- `./util` — externa não confirmada (tests/fixtures/projects/builder_existing_project/web/app.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { helper } from "./util";
- `./absent` — externa não confirmada (tests/fixtures/projects/builder_existing_project/web/broken.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { absent } from "./absent";
- `../../backend/src/service` — externa não confirmada (tests/fixtures/projects/checkup_boundary_cross/frontend/src/app.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { getUser } from "../../backend/src/service";
- `./hub` — externa não confirmada (tests/fixtures/projects/checkup_concentration/src/a.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { hub } from "./hub";
- `./hub` — externa não confirmada (tests/fixtures/projects/checkup_concentration/src/b.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { hub } from "./hub";
- `./hub` — externa não confirmada (tests/fixtures/projects/checkup_concentration/src/c.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { hub } from "./hub";
- `./hub` — externa não confirmada (tests/fixtures/projects/checkup_concentration_no/src/a.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { hub } from "./hub";
- `./hub` — externa não confirmada (tests/fixtures/projects/checkup_concentration_no/src/b.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { hub } from "./hub";
- `./b` — externa não confirmada (tests/fixtures/projects/checkup_cycle/src/a.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { fromB } from "./b";
- `./a` — externa não confirmada (tests/fixtures/projects/checkup_cycle/src/b.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { fromA } from "./a";
- `fastify` — externa declarada (tests/fixtures/projects/checkup_declared_boundary_cross/packages/api/src/routes.ts:1)
  - Origem: manifesto tests/fixtures/projects/checkup_declared_boundary_cross/packages/api/package.json (runtime)
  - Evidência: import Fastify from 'fastify';
- `vite` — externa declarada (tests/fixtures/projects/checkup_declared_boundary_cross/packages/web/vite.config.ts:1)
  - Origem: manifesto apps/desktop/package.json (development)
  - Evidência: import { defineConfig } from 'vite';
- `./b` — externa não confirmada (tests/fixtures/projects/checkup_no_cycle/src/a.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { fromB } from "./b";
- `./util` — externa não confirmada (tests/fixtures/projects/discovery_candidates/web/app.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { helper } from "./util";
- `./absent` — externa não confirmada (tests/fixtures/projects/discovery_candidates/web/broken.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { absent } from "./absent";
- `fastify` — externa declarada (tests/fixtures/projects/discovery_ecosystem_signals/packages/api/src/routes.ts:1)
  - Origem: manifesto tests/fixtures/projects/checkup_declared_boundary_cross/packages/api/package.json (runtime)
  - Evidência: import Fastify from 'fastify';
- `commander` — externa declarada (tests/fixtures/projects/discovery_ecosystem_signals/packages/tool/bin/demo.ts:2)
  - Origem: manifesto tests/fixtures/projects/discovery_ecosystem_signals/packages/tool/package.json (runtime)
  - Evidência: import { Command } from 'commander';
- `react` — externa declarada (tests/fixtures/projects/discovery_ecosystem_signals/packages/web/src/App.tsx:1)
  - Origem: manifesto apps/desktop/package.json (runtime)
  - Evidência: import { StrictMode } from 'react';
- `react-dom/client` — externa declarada (tests/fixtures/projects/discovery_ecosystem_signals/packages/web/src/App.tsx:2)
  - Origem: manifesto apps/desktop/package.json (runtime)
  - Evidência: import { createRoot } from 'react-dom/client';
- `vite` — externa declarada (tests/fixtures/projects/discovery_ecosystem_signals/packages/web/vite.config.ts:1)
  - Origem: manifesto apps/desktop/package.json (development)
  - Evidência: import { defineConfig } from 'vite';
- `@tauri-apps/api/core` — externa declarada (tests/fixtures/projects/discovery_generic_topology/modulos/loja/src/tela.ts:1)
  - Origem: manifesto apps/desktop/package.json (runtime)
  - Evidência: import { invoke } from '@tauri-apps/api/core';
- `express` — externa declarada (tests/fixtures/projects/discovery_http_relations/backend/src/routes.ts:1)
  - Origem: manifesto tests/fixtures/projects/checkup_boundary_cross/backend/package.json (runtime)
  - Evidência: import express from 'express';
- `@demo/api` — local de workspace (tests/fixtures/projects/discovery_manifest_npm_workspace/packages/web/src/index.ts:1)
  - Origem: manifesto tests/fixtures/projects/checkup_declared_boundary_cross/packages/api/package.json
  - Evidência: import { api } from "@demo/api";
- `react` — externa declarada (tests/fixtures/projects/discovery_matrix_01_react_vite_single/src/App.tsx:1)
  - Origem: manifesto apps/desktop/package.json (runtime)
  - Evidência: import { StrictMode } from 'react';
- `react-dom/client` — externa declarada (tests/fixtures/projects/discovery_matrix_01_react_vite_single/src/App.tsx:2)
  - Origem: manifesto apps/desktop/package.json (runtime)
  - Evidência: import { createRoot } from 'react-dom/client';
- `vite` — externa declarada (tests/fixtures/projects/discovery_matrix_01_react_vite_single/vite.config.ts:1)
  - Origem: manifesto apps/desktop/package.json (development)
  - Evidência: import { defineConfig } from 'vite';
- `express` — externa declarada (tests/fixtures/projects/discovery_matrix_02_react_express_split/backend/src/routes.ts:1)
  - Origem: manifesto tests/fixtures/projects/checkup_boundary_cross/backend/package.json (runtime)
  - Evidência: import express from 'express';
- `vite` — externa declarada (tests/fixtures/projects/discovery_matrix_02_react_express_split/frontend/vite.config.ts:1)
  - Origem: manifesto apps/desktop/package.json (development)
  - Evidência: import { defineConfig } from 'vite';
- `fastify` — externa declarada (tests/fixtures/projects/discovery_matrix_03_react_fastify_monorepo/apps/api/src/routes.ts:1)
  - Origem: manifesto tests/fixtures/projects/checkup_declared_boundary_cross/packages/api/package.json (runtime)
  - Evidência: import Fastify from 'fastify';
- `vite` — externa declarada (tests/fixtures/projects/discovery_matrix_03_react_fastify_monorepo/apps/web/vite.config.ts:1)
  - Origem: manifesto apps/desktop/package.json (development)
  - Evidência: import { defineConfig } from 'vite';
- `fastapi` — externa declarada (tests/fixtures/projects/discovery_matrix_04_react_python_split/api/main.py:1)
  - Origem: distribuição `fastapi` declarada em manifesto Python
  - Evidência: from fastapi import FastAPI
- `vite` — externa declarada (tests/fixtures/projects/discovery_matrix_04_react_python_split/frontend/vite.config.ts:1)
  - Origem: manifesto apps/desktop/package.json (development)
  - Evidência: import { defineConfig } from 'vite';
- `express` — externa declarada (tests/fixtures/projects/discovery_matrix_06_multiple_manifests_no_workspaces/apps/api/src/routes.ts:1)
  - Origem: manifesto tests/fixtures/projects/checkup_boundary_cross/backend/package.json (runtime)
  - Evidência: import express from 'express';
- `vite` — externa declarada (tests/fixtures/projects/discovery_matrix_06_multiple_manifests_no_workspaces/apps/web/vite.config.ts:1)
  - Origem: manifesto apps/desktop/package.json (development)
  - Evidência: import { defineConfig } from 'vite';
- `vite` — externa declarada (tests/fixtures/projects/discovery_matrix_11_external_url/frontend/vite.config.ts:1)
  - Origem: manifesto apps/desktop/package.json (development)
  - Evidência: import { defineConfig } from 'vite';
- `express` — externa declarada (tests/fixtures/projects/discovery_matrix_12_dynamic_http/backend/src/routes.ts:1)
  - Origem: manifesto tests/fixtures/projects/checkup_boundary_cross/backend/package.json (runtime)
  - Evidência: import express from 'express';
- `vite` — externa declarada (tests/fixtures/projects/discovery_matrix_12_dynamic_http/frontend/vite.config.ts:1)
  - Origem: manifesto apps/desktop/package.json (development)
  - Evidência: import { defineConfig } from 'vite';
- `os` — embutida (tests/fixtures/projects/discovery_no_contract/script.py:1)
  - Origem: biblioteca padrão Python
  - Evidência: import os
- `src.domain` — externa não confirmada (tests/fixtures/projects/discovery_no_contract/script.py:2)
  - Origem: sem mapeamento determinístico entre módulo e distribuição
  - Evidência: from src.domain import Service
- `./util` — externa não confirmada (tests/fixtures/projects/discovery_no_contract/web/app.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { helper } from "./util";
- `helper` — externa não confirmada (tests/fixtures/projects/discovery_python_no_contract/script.py:1)
  - Origem: sem mapeamento determinístico entre módulo e distribuição
  - Evidência: from helper import build
- `typeorm` — externa não confirmada (tests/fixtures/projects/discovery_responsibility_dirs/src/models/Account.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { Entity } from 'typeorm';
- `./util` — externa não confirmada (tests/fixtures/projects/discovery_ts_no_contract/web/app.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { helper } from './util';
- `./util` — externa não confirmada (tests/fixtures/projects/discovery_workspace/web/app.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { helper } from "./util";
- `./absent` — externa não confirmada (tests/fixtures/projects/discovery_workspace/web/broken.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { absent } from "./absent";
- `@tauri-apps/api/core` — externa declarada (tests/fixtures/projects/integration_observations/apps/desktop/src/App.tsx:1)
  - Origem: manifesto apps/desktop/package.json (runtime)
  - Evidência: import { invoke } from '@tauri-apps/api/core';
- `node:fs` — embutida (tests/fixtures/projects/integration_observations/extensions/vscode/src/extension.ts:1)
  - Origem: node embutido
  - Evidência: import { existsSync } from 'node:fs';
- `node:child_process` — embutida (tests/fixtures/projects/integration_observations/extensions/vscode/src/extension.ts:2)
  - Origem: node embutido
  - Evidência: import { spawn } from 'node:child_process';
- `./cliPath` — externa não confirmada (tests/fixtures/projects/integration_observations/extensions/vscode/src/extension.ts:3)
  - Origem: sem declaração verificável
  - Evidência: import { DEFAULT_CLI_NAME, cliCandidates } from './cliPath';
- `domain.service` — externa não confirmada (tests/fixtures/projects/python/src/application/ambiguous.py:1)
  - Origem: sem mapeamento determinístico entre módulo e distribuição
  - Evidência: from domain.service import Service
- `domain.entity` — externa não confirmada (tests/fixtures/projects/python/src/application/legacy.py:1)
  - Origem: sem mapeamento determinístico entre módulo e distribuição
  - Evidência: import domain.entity
- `infrastructure.client` — externa não confirmada (tests/fixtures/projects/python/src/application/legacy.py:2)
  - Origem: sem mapeamento determinístico entre módulo e distribuição
  - Evidência: import infrastructure.client
- `os` — embutida (tests/fixtures/projects/python/src/application/noise.py:5)
  - Origem: biblioteca padrão Python
  - Evidência: import os
- `domain.entity` — externa não confirmada (tests/fixtures/projects/python/src/application/use_case.py:1)
  - Origem: sem mapeamento determinístico entre módulo e distribuição
  - Evidência: from domain.entity import Entity
- `infrastructure.client` — externa não confirmada (tests/fixtures/projects/python/src/application/use_case.py:2)
  - Origem: sem mapeamento determinístico entre módulo e distribuição
  - Evidência: from infrastructure.client import Client
- `httpx` — externa declarada (tests/fixtures/projects/resolution_python/src/application/use_case.py:1)
  - Origem: distribuição `httpx` declarada em manifesto Python
  - Evidência: import httpx
- `PIL.Image` — externa não confirmada (tests/fixtures/projects/resolution_python/src/application/use_case.py:2)
  - Origem: sem mapeamento determinístico entre módulo e distribuição
  - Evidência: import PIL.Image
- `sys` — embutida (tests/fixtures/projects/resolution_python/src/application/use_case.py:3)
  - Origem: biblioteca padrão Python
  - Evidência: import sys
- `domain.entity` — externa não confirmada (tests/fixtures/projects/resolution_python/src/application/use_case.py:4)
  - Origem: sem mapeamento determinístico entre módulo e distribuição
  - Evidência: from domain.entity import Entity
- `node:fs` — embutida (tests/fixtures/projects/resolution_typescript/src/application/service.ts:4)
  - Origem: node embutido
  - Evidência: import { readFileSync } from "node:fs";
- `react` — externa declarada (tests/fixtures/projects/resolution_typescript/src/application/service.ts:5)
  - Origem: manifesto apps/desktop/package.json (runtime)
  - Evidência: import React from "react";
- `desconhecido/nested` — externa não confirmada (tests/fixtures/projects/resolution_typescript/src/application/service.ts:6)
  - Origem: sem declaração verificável
  - Evidência: import desconhecido from "desconhecido/nested";
- `@demo/api` — local de workspace (tests/fixtures/projects/resolution_typescript/src/application/service.ts:7)
  - Origem: manifesto tests/fixtures/projects/checkup_declared_boundary_cross/packages/api/package.json
  - Evidência: import { Api } from "@demo/api";
- `domain` — embutida (tests/fixtures/projects/resolution_typescript/src/application/service.ts:8)
  - Origem: node embutido
  - Evidência: export { Entity as Dominio } from "domain";
- `react` — externa declarada (tests/fixtures/projects/typescript/src/application/ambiguous.ts:1)
  - Origem: manifesto apps/desktop/package.json (runtime)
  - Evidência: import "react";
- `domain` — embutida (tests/fixtures/projects/typescript/src/application/ambiguous.ts:2)
  - Origem: node embutido
  - Evidência: import "domain";
- `../domain/entity` — externa não confirmada (tests/fixtures/projects/typescript/src/application/dynamic.ts:2)
  - Origem: sem declaração verificável
  - Evidência: const module = await import("../domain/entity");
- `../domain/entity` — externa não confirmada (tests/fixtures/projects/typescript/src/application/legacy.js:3)
  - Origem: sem declaração verificável
  - Evidência: import("../domain/entity");
- `../infrastructure/client` — externa não confirmada (tests/fixtures/projects/typescript/src/application/legacy.js:1)
  - Origem: sem declaração verificável
  - Evidência: const client = require("../infrastructure/client");
- `../domain/entity` — externa não confirmada (tests/fixtures/projects/typescript/src/application/use-case.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { Entity } from "../domain/entity";
- `../infrastructure/client` — externa não confirmada (tests/fixtures/projects/typescript/src/application/use-case.ts:2)
  - Origem: sem declaração verificável
  - Evidência: import { Client } from "../infrastructure/client";
- `../domain/entity` — externa não confirmada (tests/fixtures/projects/typescript/src/infrastructure/client.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { Entity } from "../domain/entity";
- `../domain/entity` — externa não confirmada (tests/fixtures/projects/typescript/src/infrastructure/component.tsx:1)
  - Origem: sem declaração verificável
  - Evidência: export * from "../domain/entity";
- `../domain/entity` — externa não confirmada (tests/fixtures/projects/typescript_scanner/src/application/multiline.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { Entity, Repository } from "../domain/entity";
- `application` — externa não confirmada (validation/targets/fake-order-service/web/src/client.ts:1)
  - Origem: sem declaração verificável
  - Evidência: import { placeOrder } from 'application';

## Limitações
- 1 script(s) npm declarado(s) não foram executados
- 4 script(s) npm declarado(s) não foram executados
- 6 script(s) npm declarado(s) não foram executados
- @tauri-apps/cli declarado como development; não sustenta papel de produção por si só
- @types/node declarado como development; não sustenta papel de produção por si só
- @types/react declarado como development; não sustenta papel de produção por si só
- @types/react-dom declarado como development; não sustenta papel de produção por si só
- @types/vscode declarado como development; não sustenta papel de produção por si só
- @vitejs/plugin-react declarado como development; não sustenta papel de produção por si só
- @vscode/test-electron declarado como development; não sustenta papel de produção por si só
- @vscode/vsce declarado como development; não sustenta papel de produção por si só
- @wdio/cli declarado como development; não sustenta papel de produção por si só
- @wdio/local-runner declarado como development; não sustenta papel de produção por si só
- @wdio/mocha-framework declarado como development; não sustenta papel de produção por si só
- @wdio/spec-reporter declarado como development; não sustenta papel de produção por si só
- @wdio/tauri-service declarado como development; não sustenta papel de produção por si só
- Blocos repetidos comparam texto normalizado: espaços, comentários, importações e linhas curtas ficam de fora; renomeações e semântica não são detectadas.
- Ciclos do check-up usam somente importações estáticas resolvidas para arquivos incluídos; carregamento dinâmico e código gerado podem não aparecer.
- Não foram encontrados arquivos de formatação reconhecidos na raiz (`rustfmt.toml`, `.editorconfig`, `.prettierrc*`, `biome.json`); isso não prova ausência de formatação automática.
- Não foram encontrados arquivos de lint reconhecidos na raiz (`clippy.toml`, `eslint.config.*`, `.eslintrc*`, `biome.json`, `ruff.toml`); isso não prova ausência de lint.
- crates/auditor-core/src/discovery/ecosystems.rs:325 — rota HTTP dinâmica 'literal sem fechamento' não foi associada
- crates/auditor-core/src/discovery/ecosystems.rs:328 — rota HTTP dinâmica 'literal sem fechamento' não foi associada
- crates/auditor-core/src/discovery/ecosystems.rs:557 — rota HTTP dinâmica 'literal sem fechamento' não foi associada
- crates/auditor-core/src/discovery/ecosystems.rs:558 — rota HTTP dinâmica 'literal sem fechamento' não foi associada
- crates/auditor-core/src/discovery/ecosystems.rs:560 — rota HTTP dinâmica 'framework' não foi associada
- crates/auditor-core/src/discovery/ecosystems.rs:563 — rota HTTP dinâmica 'framework' não foi associada
- crates/auditor-core/src/discovery/ecosystems.rs:605 — rota HTTP dinâmica '*name' não foi associada
- crates/auditor-core/src/discovery/ecosystems.rs:741 — rota HTTP dinâmica '*field' não foi associada
- crates/auditor-core/src/discovery/ecosystems.rs:815 — rota HTTP dinâmica '*field' não foi associada
- crates/auditor-core/src/discovery/ecosystems.rs:889 — rota HTTP dinâmica 'name' não foi associada
- crates/auditor-core/src/discovery/integrations.rs:1005 — chamada HTTP dinâmica não foi associada a destino local
- crates/auditor-core/src/discovery/integrations.rs:1067 — rota HTTP dinâmica 'pos + 5' não foi associada
- crates/auditor-core/src/discovery/integrations.rs:303 — rota HTTP dinâmica 'cursor' não foi associada
- crates/auditor-core/src/discovery/integrations.rs:310 — rota HTTP dinâmica 'cursor' não foi associada
- crates/auditor-core/src/discovery/integrations.rs:412 — item do generate_handler! não é identificador simples: "
- crates/auditor-core/src/discovery/integrations.rs:413 — item do generate_handler! não é identificador simples: let segment = if in_handler {
- crates/auditor-core/src/discovery/integrations.rs:415 — item do generate_handler! não é identificador simples: } else if let Some(position) = line.find(marker) {
- crates/auditor-core/src/discovery/integrations.rs:455 — item do generate_handler! não é identificador simples: ... {name} ...]"
- crates/auditor-core/src/discovery/integrations.rs:468 — rota HTTP dinâmica 'name' não foi associada
- crates/auditor-core/src/discovery/integrations.rs:6 — item do generate_handler! não é identificador simples: ...]`
- crates/auditor-core/src/discovery/integrations.rs:6 — item do generate_handler! não é identificador simples: e a chamada
- crates/auditor-core/src/discovery/integrations.rs:603 — rota HTTP dinâmica 'cursor' não foi associada
- crates/auditor-core/src/discovery/integrations.rs:606 — rota HTTP dinâmica 'cursor' não foi associada
- crates/auditor-core/src/discovery/integrations.rs:618 — rota HTTP dinâmica 'cursor' não foi associada
- crates/auditor-core/src/discovery/integrations.rs:623 — rota HTTP dinâmica 'cursor + 1' não foi associada
- crates/auditor-core/src/discovery/integrations.rs:706 — rota HTTP dinâmica 'index + needle.len(' não foi associada
- crates/auditor-core/src/discovery/integrations.rs:730 — rota HTTP dinâmica 'index' não foi associada
- crates/auditor-core/src/discovery/integrations.rs:737 — rota HTTP dinâmica 'index + 1' não foi associada
- crates/auditor-core/src/discovery/integrations.rs:781 — rota HTTP dinâmica 'index + needle.len(' não foi associada
- crates/auditor-core/src/discovery/integrations.rs:994 — rota HTTP dinâmica 'literal sem fechamento' não foi associada
- crates/auditor-core/src/discovery/integrations.rs:995 — rota HTTP dinâmica 'literal sem fechamento' não foi associada
- crates/auditor-core/src/discovery/integrations.rs:996 — rota HTTP dinâmica 'literal sem fechamento' não foi associada
- crates/auditor-core/src/discovery/integrations.rs:997 — rota HTTP dinâmica 'literal sem fechamento' não foi associada
- crates/auditor-core/src/discovery/responsibilities.rs:257 — rota HTTP dinâmica 'file' não foi associada
- crates/auditor-core/src/discovery/responsibilities.rs:264 — rota HTTP dinâmica 'file' não foi associada
- crates/auditor-core/src/discovery/responsibilities.rs:267 — rota HTTP dinâmica 'file' não foi associada
- crates/auditor-core/src/discovery/responsibilities.rs:279 — rota HTTP dinâmica 'file' não foi associada
- crates/auditor-core/src/discovery/responsibilities.rs:287 — rota HTTP dinâmica 'file' não foi associada
- crates/auditor-core/src/discovery/responsibilities.rs:291 — rota HTTP dinâmica 'file' não foi associada
- crates/auditor-core/src/discovery/responsibilities.rs:417 — rota HTTP dinâmica 'literal sem fechamento' não foi associada
- crates/auditor-core/src/discovery/responsibilities.rs:418 — rota HTTP dinâmica 'literal sem fechamento' não foi associada
- descoberta sem contrato inventaria somente extensões com analisador conhecido; outras linguagens exigem scan.include explícito no contrato
- diretório tests/fixtures/projects/discovery_matrix_07_conventional_dirs/src/types: evidências conflitantes; responsabilidade mantida como sugestão ambígua
- diretório tests/fixtures/projects/discovery_responsibility_dirs/src/models: evidências conflitantes; responsabilidade mantida como sugestão ambígua
- diretório tests/fixtures/projects/discovery_responsibility_dirs/src/types: evidências conflitantes; responsabilidade mantida como sugestão ambígua
- extensions/vscode/src/extension.ts — spawn usa parâmetros dinâmicos; apenas a chamada wrapper runCli com literais foi confirmada
- extensions/vscode/src/extension.ts:308 — nome padrão: vibe-coding-auditor-cli; configuração: vibeCodingAuditor.cliPath; resolução automática: cliCandidates + existsSync reconhecidos; argumentos literais: argumentos dinâmicos ou ausentes; transporte: JSON no stdout
- fsevents declarado como optional; não sustenta papel de produção por si só
- manifesto apps/desktop/package.json: scripts declarados não foram executados
- manifesto extensions/vscode/package.json: scripts declarados não foram executados
- manifesto tests/fixtures/projects/ai_assisted/package.json: scripts declarados não foram executados
- manifesto tests/fixtures/projects/discovery_ecosystem_signals/packages/web/package.json: scripts declarados não foram executados
- manifesto tests/fixtures/projects/discovery_manifest_go/go.mod lido; arquivos .go continuam sem analisador determinístico
- manifesto tests/fixtures/projects/discovery_manifest_go/go.mod: diretiva go informativa não extraída na linha 3
- manifesto tests/fixtures/projects/discovery_manifest_go/go.mod: diretiva não suportada `toolchain` na linha 16
- manifesto tests/fixtures/projects/discovery_manifest_go/go.mod: relação workspace: sem pacote local correspondente
- manifesto tests/fixtures/projects/discovery_manifest_mixed/go.mod lido; arquivos .go continuam sem analisador determinístico
- manifesto tests/fixtures/projects/discovery_manifest_mixed/go.mod: diretiva go informativa não extraída na linha 3
- manifesto tests/fixtures/projects/discovery_manifest_mixed/services/api/pyproject.toml: nomes de distribuição sem equivalência determinística não são associados a imports
- manifesto tests/fixtures/projects/discovery_manifest_mixed/services/worker/go.mod lido; arquivos .go continuam sem analisador determinístico
- manifesto tests/fixtures/projects/discovery_manifest_npm/package.json: scripts declarados não foram executados
- manifesto tests/fixtures/projects/discovery_manifest_npm_invalid/package.json inválido: EOF while parsing an object at line 4 column 0
- manifesto tests/fixtures/projects/discovery_manifest_npm_workspace/package.json: padrão de workspace não suportado: packages/**/src/*
- manifesto tests/fixtures/projects/discovery_manifest_python/pyproject.toml: nomes de distribuição sem equivalência determinística não são associados a imports
- manifesto tests/fixtures/projects/discovery_manifest_python_unsupported/pyproject.toml: formato de gerenciador não suportado; apenas PEP 621 [project] é extraído
- manifesto tests/fixtures/projects/discovery_manifest_python_unsupported/pyproject.toml: nomes de distribuição sem equivalência determinística não são associados a imports
- manifesto tests/fixtures/projects/discovery_matrix_04_react_python_split/api/pyproject.toml: nomes de distribuição sem equivalência determinística não são associados a imports
- manifesto tests/fixtures/projects/resolution_python/pyproject.toml: nomes de distribuição sem equivalência determinística não são associados a imports
- pacotes Python são lidos de [project] sem consultar ambientes instalados; o contador estrutural continua referindo-se apenas ao Cargo
- pacotes npm são lidos de package.json sem instalação ou consulta a registry; o contador estrutural continua referindo-se apenas ao Cargo
- react declarado como peer; não sustenta papel de produção por si só
- react-dom declarado como peer; não sustenta papel de produção por si só
- tests agrupa arquivos sem manifesto declarado; não é uma aplicação confirmada
- tests/fixtures/projects/dependencies/crates/domain/src/broken.rs não pôde ser analisado: expected `!`
- tests/fixtures/projects/discovery_http_relations/frontend/src/api.ts:6 — chamada HTTP dinâmica não foi associada a destino local
- tests/fixtures/projects/discovery_http_relations/frontend/src/api.ts:6 — fetch com URL dinâmica 'path' não foi associado
- tests/fixtures/projects/discovery_manifest_mixed contém 2 manifestos; pacotes e unidade funcional são registros distintos
- tests/fixtures/projects/discovery_matrix_12_dynamic_http/backend/src/routes.ts:5 — rota HTTP dinâmica 'prefix + '/:id'' não foi associada
- tests/fixtures/projects/discovery_matrix_12_dynamic_http/backend/src/routes.ts:6 — rota HTTP dinâmica '/api/${prefix}' não foi associada
- tests/fixtures/projects/discovery_matrix_12_dynamic_http/frontend/src/api.ts:4 — chamada HTTP dinâmica não foi associada a destino local
- tests/fixtures/projects/discovery_matrix_12_dynamic_http/frontend/src/api.ts:4 — fetch com URL dinâmica '/api/${recurso}' não foi associado
- tests/fixtures/projects/integration_observations/apps/desktop/src-tauri/src/lib.rs:12 — comando Tauri declarado sem assinatura de função reconhecível
- tests/fixtures/projects/integration_observations/apps/desktop/src/App.tsx:6 — expressão 'dynamicName': chamada invoke fora do subconjunto literal
- tests/fixtures/projects/integration_observations/apps/desktop/src/App.tsx:7 — expressão 'template_${name}': chamada invoke fora do subconjunto literal
- tests/fixtures/projects/integration_observations/extensions/vscode/src/extension.ts — spawn usa parâmetros dinâmicos; apenas a chamada wrapper runCli com literais foi confirmada
- tests/fixtures/projects/partial/src/domain/broken.rs não pôde ser analisado: cannot parse string into token stream
- tests/fixtures/projects/typescript_scanner/src/application/dynamic_expression.ts:2 importação dinâmica sem literal estático não é resolvida
- tests/fixtures/projects/typescript_scanner/src/application/template_specifier.ts:1 especificador de template literal não é resolvido: ../domain/entity
- tsconfig tests/fixtures/projects/resolution_typescript/tsconfig.local.json: extends por pacote externo `@tsconfig/node18/tsconfig.json` não foi carregado
- typescript declarado como development; não sustenta papel de produção por si só
- validation agrupa arquivos sem manifesto declarado; não é uma aplicação confirmada
- validation/targets/fake-order-service/web/src/client.ts:3 importação dinâmica sem literal estático não é resolvida
- vite declarado como development; não sustenta papel de produção por si só
- webdriverio declarado como development; não sustenta papel de produção por si só
- zod declarado como development; não sustenta papel de produção por si só
