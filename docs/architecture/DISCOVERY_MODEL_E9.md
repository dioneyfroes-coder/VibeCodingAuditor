# Modelo de descoberta estrutural — especificação da Etapa 9

Status: **especificação congelada na subfase 9.0**. Os tipos e campos descritos são alvo das fases 9.1–9.4; nenhum deles está implementado neste documento. Estado corrente e comandos executados: `docs/validation/etapa-9/baseline.md`. Decisão: `E9.0` em `docs/DECISIONS.md`.

Data: 30/11/2026. Base: `236d0fa7dbc965bc7dd07eb44b71c3f9bbc342ef`, versão `0.6.0-rc.2`.

## 1. Princípios

1. **Descoberta não é aprovação.** O resultado é uma leitura provável, explicável e revisável da estrutura; a arquitetura desejada continua pertencendo ao contrato aprovado pelo usuário.
2. **Nenhuma regra determinística depende de IA.** Manifestos, configurações, nomes convencionais, imports e padrões estáticos são lidos por regras locais. IA, se um dia existir, interpretará documentação e ambiguidades — nunca substituirá estas regras.
3. **Somente leitura.** Não executar scripts, builds, testes, servidores ou instaladores do projeto auditado; não instalar dependências; não acessar rede; não seguir links simbólicos; não modificar `auditor.toml`.
4. **Toda inferência rastreia sua origem.** Nenhuma classificação aparece sem elemento, caminho, sinais observados, regra que a sustentou, nível qualitativo e ressalva quando a evidência for fraca ou conflitante.
5. **Nome de pasta é indício, nunca prova.** Uma pasta `domain/` pode sugerir domínio; não autoriza dizer que o projeto implementa Domain-Driven Design ou uma arquitetura em camadas.
6. **Separar quatro conceitos.** Ecossistema, componente, responsabilidade provável e relação não são sinônimos e não devem ser contados como a mesma coisa.

## 2. Quatro conceitos

| Conceito | Definição | Dados mínimos planejados |
|---|---|---|
| **Ecossistema** | Tecnologia ou ferramenta identificada por declaração ou configuração: React, Node.js, Vite, Express, Fastify, NestJS, Next.js, Python, Rust etc. | nome normalizado, origem (manifesto/configuração/arquivo), caminho e trecho curto de evidência |
| **Componente** | Aplicação, pacote, biblioteca, serviço, CLI, worker ou parte independente encontrada no repositório | identificador estável, nome, caminhos, manifestos, linguagens, tecnologias, papéis sugeridos, evidências, limitações |
| **Responsabilidade provável** | Papel sugerido para um componente ou diretório: frontend, backend, domínio, infraestrutura, modelos, tipos, persistência, interface etc. | alvo classificado, papel, sinais, regra determinística, confiança, ressalva |
| **Relação** | Import, dependência declarada, chamada HTTP, comando Tauri ou outra conexão observada entre partes | origem, destino bruto, estado, arquivo/linha/evidência, regra aplicada, ressalva |

Regras de identidade e agregação:

- **Pacote declarado ≠ unidade funcional inferida.** Um `package.json` define um pacote; a inferência pode sugerir que ele é uma aplicação frontend, mas são registros distintos.
- **Pasta ≠ pacote ≠ aplicação.** Um diretório pode conter vários manifestos, e um componente pode ocupar vários diretórios. Não somar os três como se fossem um único elemento.
- **Componentes aninhados são permitidos.** Um monorepo pode ter um componente raiz e pacotes filhos; a hierarquia deve ser derivada de caminhos e manifests, nunca dos nomes `apps`, `crates` ou `extensions`.
- **Ausência de evidência não é erro inventado.** Componente sem sinais suficientes permanece `unknown`, com limitação explícita.

## 3. Vocabulário inicial

### 3.1 Papéis de componente

`frontend`, `backend`, `api`, `full_stack`, `library`, `cli`, `desktop_app`, `worker`, `shared`, `unknown`.

Um componente pode ter mais de um papel quando as evidências justificarem — por exemplo, um framework full-stack com código de interface e de servidor no mesmo pacote. Não dividir um pacote em dois componentes apenas porque possui dependências de frontend e de backend.

### 3.2 Responsabilidades sugeridas por diretório

| Grupo | Nomes reconhecidos |
|---|---|
| Organização e domínio | `domain`, `core`, `application`, `business`, `features`, `modules`, `models`, `entities`, `value-objects`, `types`, `interfaces`, `schemas`, `dto` |
| Infraestrutura e integração | `infrastructure`, `infra`, `adapters`, `ports`, `repositories`, `persistence`, `database`, `db`, `integrations` |
| Aplicação e apresentação | `frontend`, `web`, `client`, `ui`, `components`, `pages`, `views`, `layouts`, `hooks`, `styles`, `assets`, `backend`, `server`, `api`, `routes`, `controllers`, `handlers`, `middleware`, `services` |
| Código transversal | `shared`, `common`, `utils`, `helpers`, `config`, `constants`, `lib` |

A tabela é configurável no código. A comparação normaliza caixa, separadores (`-`, `_`, caixa camel) e variações plural/singular comuns. Cada nome mapeia para uma ou mais responsabilidades candidatas; nenhum mapa é uma regra rígida de arquitetura. Diretórios personalizados continuam permitidos e simplesmente não recebem sugestão por nome.

Requisitos de implementação nas fases seguintes:

- analisar nomes em **qualquer profundidade**, não somente o primeiro segmento;
- usar arquivos internos, extensões, imports, manifests e dependências para corroborar ou enfraquecer a hipótese;
- distinguir `types/` com declarações TypeScript de `types/` usado como agrupamento genérico;
- distinguir `models/` de frontend, backend, ORM e domínio conforme o conteúdo disponível;
- registrar os caminhos e evidências de cada sugestão, preservando ambiguidade quando os sinais conflitam.

## 4. Evidência e confiança qualitativa

Níveis permitidos: `alta`, `média`, `baixa`, `não determinada`. Não usar porcentagens, notas ou precisão estatística: os limiares abaixo são critérios determinísticos documentados, não probabilidades calibradas.

### 4.1 Categorias de sinal

| Categoria | Exemplos |
|---|---|
| **Declaração explícita** | `package.json` com `react`/`react-dom` em runtime, `vite.config.*`, `next.config.*`, script executável declarado, `generate_handler!`, workspace npm declarado |
| **Estrutura e código** | arquivos `.tsx` com JSX, arquivo de inicialização de Express/Fastify, diretórios `routes`/`controllers`, imports estáticos com arquivo/linha/evidência |
| **Nome convencional** | `domain/`, `services/`, `api/` sem corroboração de conteúdo |
| **Conflito ou ausência** | dois papéis sustentados por sinais equivalentes, manifesto ilegível, dependência sem uso observável |

### 4.2 Critérios mínimos

| Nível | Critério determinístico | Ressalva obrigatória na saída |
|---|---|---|
| `alta` | Pelo menos **uma declaração explícita legível** e **um sinal independente de estrutura/código** coerentes com o mesmo papel; nenhum sinal conflitante; regra nomeada | "Provável: classificação apoiada por evidências convergentes; não é uma decisão arquitetural aprovada." |
| `média` | Uma declaração explícita **sem confirmação no código**, ou dois ou mais sinais de estrutura/código coerentes sem declaração | Quando não há uso observado: "Framework declarado; uso no código não confirmado." |
| `baixa` | Apenas nome de diretório/arquivo convencional, ou apenas uma dependência isolada | "Sugestão fraca, baseada em nome ou dependência isolada; exige revisão." |
| `não determinada` | Sinais conflitantes, ausência de sinais mínimos ou extração dinâmica que não pôde ser resolvida | "Não foi possível determinar; evidências insuficientes ou conflitantes." |

Uma pasta sozinha **nunca** sustenta `alta`. Uma dependência React sozinha **nunca** prova aplicação frontend; um diretório `api/` sozinho **nunca** prova backend. `alta` significa apenas que os sinais estáticos convergiram dentro do subconjunto suportado.

### 4.3 Registro obrigatório de cada classificação

1. elemento classificado e caminho relativo;
2. papel ou responsabilidade sugerida;
3. evidências com arquivo, linha quando disponível e trecho curto;
4. regra determinística que sustentou a sugestão (identificador estável);
5. nível qualitativo;
6. ressalva quando a evidência for insuficiente, declarada mas não confirmada, ou conflitante.

## 5. Estados das relações

| Estado | Critério |
|---|---|
| `matched` | Chamada e destino local foram extraídos como literais e correspondem por método e caminho comparáveis. |
| `probable` | Os sinais indicam relação, mas um detalhe (por exemplo, configuração parcial) não pôde ser resolvido. |
| `external` | Destino externo identificável; não é relação entre componentes locais. |
| `unresolved` | Chamada ou destino encontrado sem par local comprovável. |
| `ambiguous` | Mais de um destino local possível; a escolha fica para revisão humana. |

Regras de extração:

- associar chamada a rota somente quando método e caminho puderem ser comparados de forma determinística;
- tratar `/api/...` relativo separadamente de URL externa;
- quando `baseURL`, variável de ambiente, proxy ou composição dinâmica impedir a associação, registrar a chamada e declarar que o destino não foi confirmado — nunca inventar URL ou rota por aproximação;
- preservar arquivo, linha e trecho de evidência de cada observação;
- manter `invoke`/`generate_handler!` e a ligação extensão → CLI como detectores especializados sobre o modelo genérico, não como regra global de componentes.

Nenhum estado de relação gera `rule_id` de conformidade ou violação sem contrato aprovado.

## 6. Compatibilidade e impacto estrutural

- Preferir campos **aditivos** em `DiscoveryCandidates` com `serde(default)`, preservando todos os consumidores atuais. Nenhum campo existente muda de nome, tipo ou significado.
- `report_schema_version = 3` já identifica check-up; não reutilizá-lo para descoberta. Se uma versão nova for necessária, isso exige decisão explícita e testes de leitura de relatórios antigos.
- Schema SQLite atual é v4. Colunas ou tabelas novas só entram por migração versionada, com testes de banco legado, sem gravar conteúdo integral de arquivos.
- Os 12 `rule_id`s de conformidade e os 3 `rule_id`s do check-up permanecem estáveis. Nenhuma regra nova é criada apenas para aumentar a quantidade de itens exibidos.
- Descoberta continua com `findings: []`, ausência de contrato não é erro, e nenhuma observação antiga é reclassificada como violação.
- Architecture Builder e `auditor.toml` só mudam após diff visível e confirmação separada, conforme regra do projeto. A descoberta apenas fornece sugestões editáveis.

## 7. Critérios de validação das fases seguintes

- **Determinismo:** mesma árvore e mesmos arquivos produzem resultado ordenado idêntico.
- **Evidência:** toda classificação aponta os sinais que a justificam; nenhuma frase é preenchida por suposição.
- **Falsos positivos:** nenhuma classificação `alta` sem os sinais mínimos de §4.2; fixtures negativas devem permanecer sem papel forte.
- **Falsos negativos:** estruturas positivas explícitas das fixtures previstas na 9.7 devem ser reconhecidas dentro do escopo declarado.
- **Ambiguidade:** casos incompletos ou conflitantes não são forçados a uma resposta definitiva.
- **Segurança:** nenhuma execução de código, script, instalação, rede ou escrita no projeto auditado.
- **Compatibilidade:** contratos v1/v2/v3, histórico v4, CLI, desktop, extensão e fluxo de atualização não regredem.
- **Validação humana:** deve ser feita por participantes reais, com dúvidas e interpretações equivocadas registradas. Enquanto não houver participantes, a pendência permanece explícita; nenhuma métrica de compreensão é afirmada.

## 8. Escopo declarado

A matriz de projetos-alvo, com o que é reconhecido, parcialmente reconhecido e não suportado, está em `docs/product/DISCOVERY_RECOGNITION_MATRIX.md`. A implementação começa pela 9.1 (topologia e componentes genéricos), antes de reconhecedores de framework, diretórios ou relações, para que a interface consuma um modelo estável e não invente classificações próprias.
