# Modelo de padrões arquiteturais — Etapa 11

Este documento define o que o Auditor pode afirmar sobre padrões arquiteturais antes de qualquer interpretação por IA. Ele é a base das fases 11.3 e 11.4 do plano da Etapa 11.

## Princípios

- Padrão reconhecido é **hipótese com evidência**, não selo de qualidade nem aprovação de contrato.
- A fonte de fatos continua sendo a análise determinística: inventário, manifestos, responsabilidades sugeridas, componentes e arestas com arquivo/linha.
- Nome de diretório isolado nunca produz confiança alta.
- Nenhuma observação de padrão cria `Finding`, altera `rule_id`, severidade, check-up ou `auditor.toml`.
- Quando a evidência é insuficiente, o resultado é `not_enough_evidence`, não uma classificação forçada.
- Documentação declarada e estrutura observada são fontes separadas; a comparação entre elas pertence a fase posterior e não altera este modelo.

## Estados e confiança

### Estados

| Estado | Sentido |
|---|---|
| `observed` | Mais de um tipo de evidência convergiu, incluindo pelo menos uma aresta entre responsabilidades quando o padrão exige direção. |
| `possible` | Sinais compatíveis, porém baseados principalmente em nomes/responsabilidade fraca ou em subconjunto do padrão. |
| `not_enough_evidence` | Não há sinais suficientes; nenhuma conclusão é tirada. |

### Confiança qualitativa

| Confiança | Critério |
|---|---|
| `alta` | Reservada para declaração explícita **e** sinais independentes de código. Não é atribuída por reconhecedor somente de código nesta versão. |
| `média` | Nomes convencionais corroborados por conteúdo e por arestas na direção esperada. |
| `baixa` | Apenas nomes convencionais, ou responsabilidades fracas sem grafo que sustente a direção. |
| `não determinada` | Sem evidência utilizável. |

A confiança descreve a força da hipótese, não a qualidade da arquitetura.

## Vocabulário de evidência

Origens distintas são contadas separadamente:

1. **Manifesto:** pacote declarado, caminho do manifesto e ecossistema.
2. **Responsabilidade:** diretório com candidato canônico (`domínio`, `aplicação`, `infraestrutura`, `apresentação`, `tipos`, `funcionalidades`, `backend`, `modelos`, `compartilhado`) e confiança já calculada pelo módulo `responsibilities`.
3. **Conteúdo:** palavras-chave locais que corroboram a responsabilidade (por exemplo `entity`, `usecase`, `repository`, `component`).
4. **Grafo:** aresta do analisador com arquivo de origem e linha, ligando duas responsabilidades ou dois componentes.

Cada observação registrada deve permitir verificar caminho relativo e, quando existir, linha. Trechos de arquivo não são copiados para o relatório. Por limite de tamanho, cada padrão guarda no máximo 24 evidências ordenadas de forma determinística; a limitação aparece no relatório. Projetos de exemplo sob `tests/fixtures` ou `validation/targets` são dados de teste e não entram na hipótese sobre a arquitetura do projeto auditado.

## Padrões iniciais

### 1. `pattern.layered_monolith` — arquitetura em camadas

**Definição em linguagem comum:** o código separa apresentação, regras de aplicação e acesso a dados/domínio em grupos diferentes, com dependências fluindo predominantemente de fora para dentro.

- **Sinais fortes:** pelo menos três responsabilidades distintas entre `apresentação`, `aplicação`, `domínio` e `infraestrutura`, com conteúdo que corrobora pelo menos uma delas; arestas entre esses grupos na direção apresentação → aplicação → domínio/infraestrutura.
- **Sinais fracos:** apenas nomes de diretórios convencionais; duas responsabilidades sem arestas entre elas.
- **Sinais contraditórios:** arestas de `domínio` para `apresentação` ou de `aplicação` para `infraestrutura` quando a direção oposta é a esperada. São listadas como contradição, não como violação.
- **Evidência mínima para `observed`:** dois tipos de evidência (responsabilidade + conteúdo) e pelo menos uma aresta entre grupos.
- **Falsos positivos conhecidos:** pastas `controllers`, `services` ou `repositories` criadas por convenção de framework sem separação real de dependências.
- **`not_enough_evidence`:** menos de duas responsabilidades reconhecidas, ou nenhuma aresta entre elas quando só há nomes.

### 2. `pattern.clean_hexagonal` — Clean/Hexagonal (portas e adaptadores)

**Definição em linguagem comum:** existe um núcleo de domínio/aplicação relativamente independente, com portas/interfaces e adaptadores nas bordas; as dependências observadas apontam para dentro.

- **Sinais fortes:** presença simultânea de `domínio`, `aplicação`, `tipos` (portas/interfaces) e `infraestrutura`/adaptadores, com arestas de adaptadores para aplicação/domínio.
- **Sinais fracos:** apenas uma pasta `domain`, `ports` ou `adapters`; arquivos chamados `Entity`, `Service` ou `Repository` sem relação entre si.
- **Sinais contraditórios:** arestas de `domínio` para `infraestrutura` ou para `apresentação` sugerem dependência externa no núcleo.
- **Evidência mínima para `observed`:** quatro responsabilidades compatíveis, conteúdo corroborando domínio e adaptadores, e pelo menos duas arestas apontando para dentro.
- **Falsos positivos conhecidos:** DDD inferido por `domain` + `Entity`; hexagonal inferido por `adapters` isolado; portas inferidas por qualquer arquivo `types.ts`.
- **`not_enough_evidence`:** ausência de domínio **ou** de aplicação **ou** ausência total de arestas entre o núcleo e as bordas.

### 3. `pattern.modular_monolith` — monólito modular

**Definição em linguagem comum:** uma única unidade de implantação contém vários módulos internos com fronteiras e dependências observáveis.

- **Sinais fortes:** um único pacote declarado ou um único componente principal, duas ou mais responsabilidades `funcionalidades` internas, e arestas entre elas.
- **Sinais fracos:** muitos diretórios dentro de `src` sem manifesto único ou sem relações observadas.
- **Sinais contraditórios:** múltiplos manifestos com papéis complementares (por exemplo frontend e backend separados) indicam mais de uma unidade de implantação.
- **Evidência mínima para `observed`:** manifesto único + duas responsabilidades de funcionalidade com conteúdo + aresta entre elas.
- **Falsos positivos conhecidos:** monorepo com vários pacotes; diretórios chamados `modules` sem divisão real.
- **`not_enough_evidence`:** nenhum manifesto reconhecido, ou ausência de responsabilidades `funcionalidades`.

## Fixtures de aceite

| Fixture | Objetivo | Resultado esperado |
|---|---|---|
| `tests/fixtures/projects/discovery_architecture_positive` | camadas + Clean/Hexagonal com arestas internas | `layered_monolith` e `clean_hexagonal` com estado `observed` e confiança `média`; `modular_monolith` não é forçado. |
| `tests/fixtures/projects/discovery_architecture_negative` | estrutura plana sem convenções | nenhum padrão com confiança acima de `não determinada`. |
| `tests/fixtures/projects/discovery_architecture_ambiguous` | apenas diretório `domain` com conteúdo fraco | Clean/Hexagonal no máximo `possible` com confiança `baixa`; nenhum `observed`. |

## Representação

Cada padrão é devolvido em `candidates.architecture_patterns`, campo aditivo com `#[serde(default)]`:

- `id`: identificador estável;
- `name`: nome legível;
- `state`: `observed`, `possible` ou `not_enough_evidence`;
- `confidence`: `alta`, `média`, `baixa` ou `não determinada`;
- `evidence`: lista de `{ path, line, detail }`;
- `contradictions`: sinais contrários verificáveis;
- `limitations`: o que a análise não cobre.

O campo é aditivo: relatórios antigos e clientes que não o conhecem continuam válidos. Não há mudança de `report_schema_version`, contrato, SQLite ou regras nesta fase.

## Fora de escopo nesta versão

- Comparar documentação declarada com estrutura observada.
- Enviar padrões ou código a provedor de IA.
- Reconhecer DDD, MVC, microsserviços, event-driven ou outros padrões além dos três acima.
- Atribuir nota, ranking ou selo de qualidade.
