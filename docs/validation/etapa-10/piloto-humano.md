# Piloto humano — Etapa 10 (nova fase)

Data: 2026-12-13
Responsável pela execução: usuário do projeto (execução humana, não automatizada).
Status: **execução humana validada; feedback registrado para evolução posterior.**

## Contexto

A validação humana foi executada no aplicativo desktop instalado a partir da build local `0.6.0-rc.4` (instalador NSIS não assinado, gerado em 13/12/2026). O piloto anterior da Etapa 10 estava registrado como pendente em `10.7.md` e no fechamento; esta execução encerra essa pendência.

O objetivo foi usar o produto como usuário, não repetir os testes automatizados. Não houve gravação de sessão, formulário anexado, métricas de tempo ou comparação entre participantes. O registro é qualitativo e não deve ser lido como estudo formal de usabilidade.

## Resultado geral

O responsável considerou a aplicação em evolução e validou a execução. Nenhum bloqueio de instalação, abertura ou uso geral foi relatado. Os pontos abaixo são observações de uso e candidatos a evolução; não alteram o resultado técnico já fechado.

## Pontos registrados

### 1. Identificação de padrões de programação e arquitetura

O responsável acredita que a aplicação poderia, no futuro, identificar padrões de programação — como objetos — e padrões de arquitetura. O termo citado foi “arquitetura octogonal”.

Registro fiel: é uma sugestão de capacidade futura, não uma funcionalidade existente. O MVP continua determinístico e não promete reconhecer estilo arquitetural, padrões de projeto ou uso de orientação a objetos. Qualquer implementação exigiria decisão de escopo, critério conservador, fixtures e limites explícitos; não faz parte da Etapa 10.

### 2. Architecture Builder: rejeição de rascunho e local da validação

O responsável achou o Architecture Builder mais fácil de usar, mas um rascunho foi rejeitado com mensagem relacionada a `eslint` e não ficou claro onde validá-lo.

Investigação no código nesta data:

- A validação do rascunho acontece somente na última etapa (**Revisão**), pelo botão **Validar rascunho**; os erros retornados pelo núcleo aparecem nessa etapa.
- Não existe regra específica de `eslint` no validador do Builder. A mensagem provavelmente veio de um módulo, caminho ou dependência observada cujo texto contém `eslint`, mas a causa exata não foi reproduzida e não deve ser tratada como confirmada.
- O caso precisa ser reproduzido com o mesmo projeto/rascunho para distinguir entre: dependência observada sem decisão, módulo ainda não confirmado, ambiguidade não resolvida ou outro erro de contrato.

Encaminhamento: tornar a validação e as pendências mais visíveis antes da etapa final e permitir localizar o item que originou o erro. Registrar a reprodução antes de qualquer correção.

### 3. Aba/etapa Dependências muito longa

Com muitas relações observadas, a lista de dependências fica extensa e difícil de percorrer. Hoje não há agrupamento, colapso, filtro, busca ou paginação nessa lista.

Encaminhamento: avaliar agrupamento por módulo/arquivo e recursos de filtro/colapso, preservando a leitura simples para projetos pequenos.

### 4. Botões Permitir/Rejeitar sem efeito percebido

Os botões **Permitir** e **Rejeitar** atualizam, no rascunho, as listas `allowed_dependencies`/`rejected_dependencies` do módulo escolhido. Porém, a lista de dependências é renderizada a partir das pendências e ambiguidades da descoberta e não exibe o estado já decidido. O item continua visualmente igual após o clique, o que explica a percepção de que os botões não têm efeito.

A decisão pode refletir na validação posterior, mas falta confirmação visual imediata (estado “permitida/rejeitada”, destaque, contagem ou mensagem). Antes de corrigir, reproduzir o fluxo completo e verificar se a decisão é preservada ao navegar entre etapas e ao validar/gravar.

## Itens adiados (candidatos, sem compromisso de fase)

- Melhorar o feedback e o estado visual das decisões de dependência.
- Exibir pendências/erros de validação antes da etapa final e ligar cada erro ao item correspondente.
- Reduzir o comprimento percebido da lista de dependências.
- Investigar e reproduzir a rejeição de rascunho com mensagem citando `eslint`.
- Estudar, em fase futura, reconhecimento conservador de padrões de programação/arquitetura, incluindo a ideia citada como “arquitetura octogonal”. Isso não entra no MVP determinístico sem decisão explícita.

## Limitações

- Feedback de uma única pessoa, sem métricas, gravação ou formulário formal.
- Os pontos 2 e 4 foram analisados por leitura de código; a reprodução com o projeto original não foi anexada.
- Nenhuma correção de código foi feita neste registro.
- A build usada é local e não assinada; não é release oficial.
