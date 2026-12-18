# Etapa 11 (nova fase) — Interpretação contextual por IA e reconhecimento de padrões arquiteturais

**Projeto:** Vibe Coding Auditor  
**Base analisada:** `VibeCodingAuditor-main(4).zip`  
**Data da análise:** 16/12/2026  
**Versão encontrada nos manifestos:** `0.6.0-rc.4`  
**Estado da candidata:** preparada localmente, sem publicação oficial; não fazer bump, tag ou release sem decisão explícita.

> Este documento propõe a Etapa 11 como continuação da nova sequência de fases. Não altera nem renumera as etapas históricas 0–10 ou as novas fases já registradas no roadmap.

---

# 0. Instruções para execução

## 0.1 Executar uma fase por vez

O OpenCode deve começar exclusivamente pela **Fase 11.0**. Não deve implementar todas as fases em uma única execução.

Ao concluir cada fase:

1. Registrar a decisão técnica em `docs/DECISIONS.md`.
2. Criar ou atualizar o relatório correspondente em `docs/validation/etapa-11/`.
3. Executar os testes aplicáveis e registrar comandos, códigos de saída e contagens reais.
4. Revisar compatibilidade com contratos, JSON, SQLite, histórico, CLI, desktop e extensão.
5. Mostrar arquivos alterados, limitações e riscos remanescentes.
6. Só avançar depois de a fase atual estar revisada.

Não declarar um teste executado se ele não foi executado. Não preencher métricas por inferência.

## 0.2 Preservar a separação entre análise determinística e IA

O núcleo atual deve continuar funcionando sem conexão, sem provedor de IA e sem `auditor.toml`.

A IA será uma camada opcional de interpretação. Ela não poderá:

- substituir os resultados determinísticos;
- transformar hipótese em violação;
- alterar severidade ou `rule_id`;
- aprovar automaticamente uma arquitetura;
- gravar ou modificar `auditor.toml` sem confirmação explícita;
- modificar código, executar comandos ou instalar dependências do projeto auditado.

Falha de conexão, ausência de modelo ou resposta inválida da IA não pode impedir o check-up ou a auditoria normal.

## 0.3 Não duplicar funcionalidades que já existem

Antes de implementar uma capacidade, verificar se ela já está no código atual. Em especial:

- o Architecture Builder já oferece os perfis `modular_monolith`, `layered_monolith` e `clean_hexagonal`;
- o núcleo já gera contexto textual local para compartilhar manualmente com uma IA;
- o Builder atual já possui filtro de relações, estado textual das decisões Permitir/Rejeitar, contador de decisões e links para etapas relacionadas a erros de validação.

A Etapa 11 deve evoluir essas capacidades, não recriá-las.

---

# 1. Diagnóstico da versão de partida

## 1.1 O que a Etapa 10 entregou

A Etapa 10 (nova fase) foi encerrada tecnicamente em 13/12/2026 e recebeu uma limpeza/refatoração posterior em 16/12/2026.

O check-up sem contrato possui cinco verificações:

| Identificador | O que observa | Limite conhecido |
|---|---|---|
| `checkup.cycle` | Ciclos entre arquivos com importações estáticas resolvidas | Não vê relações dinâmicas ou código fora da cobertura do analisador. |
| `checkup.duplicated_block` | Blocos de linhas repetidas em arquivos diferentes | Não compreende equivalência semântica ou blocos reorganizados. |
| `checkup.concentration` | Concentração de ligações em arquivos | Um arquivo central pode ser uma escolha legítima. |
| `checkup.unresolved_local_import` | Importações locais relativas literais sem destino resolvido | Não cobre aliases, resolução dinâmica ou todo comportamento de bundler/runtime. |
| `checkup.component_boundary` | Importações entre componentes com papéis complementares e confiança alta | Não cobre caminhos indiretos, componentes compartilhados, imports dinâmicos ou relações HTTP. |

Esses sinais são de revisão (`needs_review`), não violações arquiteturais. As 12 regras de conformidade continuam dependendo de contrato válido.

## 1.2 Descoberta estrutural existente

O núcleo já possui uma base considerável em `crates/auditor-core/src/discovery/`:

- `components.rs`: componentes, origens, papéis e topologia;
- `ecosystems.rs`: reconhecimento de ecossistemas e papéis prováveis;
- `responsibilities.rs`: hipóteses de responsabilidade para diretórios convencionais;
- `manifests.rs` e `candidates.rs`: manifestos, inventário e candidatos;
- `integrations.rs`: um subconjunto de relações e integrações específicas.

A análise de dependências de código cobre Rust, TypeScript/JavaScript e Python. `go.mod` é lido como manifesto, mas código Go ainda não é analisado.

Essa base informa **o que foi encontrado**. Ela ainda não consegue explicar, com contexto suficiente, **qual estilo arquitetural o projeto parece seguir**, **qual arquitetura está documentada** ou **se a implementação parece divergir da intenção registrada**.

## 1.3 O Architecture Builder já oferece perfis arquiteturais

O código e a documentação confirmam os perfis:

- `modular_monolith`;
- `layered_monolith`;
- `clean_hexagonal`.

O núcleo já cria presets e valida direções de dependência para o perfil Clean/Hexagonal. Portanto, não se deve tratar a criação desses presets como funcionalidade nova.

A lacuna é outra: o Auditor ainda não reconhece automaticamente que a estrutura encontrada pode se parecer com uma arquitetura em camadas ou Clean/Hexagonal. Também não compara de forma contextual o que a documentação declara com o que os imports e componentes observados sustentam.

A expressão “arquitetura octogonal” registrada no piloto deve ser tratada nesta etapa como referência provável à **arquitetura hexagonal (portas e adaptadores)**. O relatório deve usar a denominação técnica conhecida e explicá-la em linguagem comum.

## 1.4 A integração atual com IA é manual

`crates/auditor-core/src/ai_context.rs` monta texto local a partir de um relatório e seus achados. A pessoa revisa e copia esse contexto para uma IA externa de sua escolha.

O módulo:

- não chama modelo algum;
- não consulta documentação do projeto;
- não envia dados pela rede;
- aplica mascaramento de alguns padrões óbvios de segredo;
- limita trechos e avisa que o texto deve ser revisado.

Isso é uma boa base de privacidade, mas ainda não é integração contextual com IA.

A Etapa 11 deve acrescentar a capacidade de ler documentação selecionada, relacionar a intenção descrita com as evidências estáticas e pedir uma interpretação a um provedor de IA opcional.

## 1.5 Feedback do piloto humano e discrepâncias no código atual

O piloto registrado em `docs/validation/etapa-10/piloto-humano.md` anotou quatro pontos:

1. Interesse em reconhecer padrões de programação e arquitetura.
2. Rascunho do Builder rejeitado por uma mensagem que mencionava `eslint`, sem causa ou local de correção claros.
3. Lista longa de dependências observadas.
4. Botões Permitir/Rejeitar sem efeito visual percebido.

Na versão do código deste ZIP, já existem alguns elementos que parecem responder parcialmente aos itens 3 e 4:

- `BuilderWizard.tsx` possui filtro de relações;
- exibe a contagem de relações com decisão registrada;
- mostra “Decisão atual: permitida/rejeitada/pendente”;
- aplica `aria-pressed` e classe visual ao botão selecionado;
- a validação apresenta links para etapas que provavelmente contêm o problema;
- `builderFlow.ts` contém `validationIssueLink()` e testes de `dependencyDecisionState()`.

Isso cria uma divergência entre o relato do piloto e o código entregue no ZIP. Pode ser diferença entre a build testada e o código atual, ou uma indicação de que a solução técnica ainda não ficou suficientemente clara na interface.

**Não reimplementar esses itens sem antes reproduzir o fluxo no executável atual.** Os testes existentes de helpers não substituem a validação visual do Builder completo.

A mensagem com `eslint` continua sem reprodução documentada. Não inventar uma regra de ESLint nem corrigir uma causa presumida.

## 1.6 Baseline de testes e distribuição

O relatório de limpeza pós-Etapa 10 registra:

| Suíte / verificação | Resultado registrado em 16/12/2026 |
|---|---:|
| `cargo test --workspace` | 422 testes aprovados |
| CLI E2E | 15 testes aprovados |
| Desktop | 70 testes aprovados |
| Build desktop | aprovado |
| Extensão VS Code | 30 testes aprovados |
| Verificação de versão/atualização | 8 testes aprovados |
| `cargo clippy` com `-D warnings` | aprovado |
| `cargo fmt --check` | aprovado |

Esses números são os registros do repositório. Não foram reexecutados durante esta análise.

Os quatro manifestos permanecem em `0.6.0-rc.4`. A candidata não está publicada oficialmente. A Etapa 11 não deve promover a versão por conta própria.

---

# 2. Objetivo da Etapa 11

Transformar o Vibe Coding Auditor de uma ferramenta que identifica estrutura e aponta sinais estáticos em uma ferramenta capaz de **interpretar o contexto do projeto**, relacionar documentação e implementação, reconhecer padrões arquiteturais prováveis e explicar divergências de forma acessível.

O resultado esperado é que o usuário consiga perguntar:

- Que arquitetura este projeto diz que utiliza?
- Que estrutura o código realmente apresenta?
- Existem sinais de arquitetura em camadas ou Clean/Hexagonal?
- A documentação está coerente com a organização encontrada?
- Quais decisões parecem intencionais e quais merecem revisão?
- O que posso discutir com uma IA para melhorar o projeto sem sair alterando tudo?

O Auditor deverá responder com evidências e limites claros, não com uma nota genérica de qualidade.

## 2.1 Resultado de produto

Ao final da Etapa 11, o usuário deverá poder executar o check-up determinístico sem IA e, opcionalmente, solicitar uma análise contextual que:

1. leia documentos selecionados do projeto;
2. considere a topologia, tecnologias, relações e resultados do Auditor;
3. identifique padrões arquiteturais prováveis, separando documentação de implementação;
4. destaque divergências ou informações ausentes;
5. explique os resultados em linguagem comum;
6. apresente referências verificáveis para os documentos e evidências utilizados;
7. sugira perguntas ou próximos passos sem aplicar mudanças automaticamente.

---

# 3. Princípios obrigatórios

## 3.1 A análise determinística continua sendo a fonte de fatos

O núcleo informa fatos observáveis: arquivos, imports resolvidos, manifestos, componentes, papéis prováveis, cobertura e achados estáticos.

A IA pode interpretar esses fatos, resumir documentação e sugerir hipóteses. Não pode substituir ou reescrever o relatório determinístico.

## 3.2 Distinguir intenção documentada de estrutura observada

Cada afirmação deve pertencer a uma categoria clara:

- **Declarado na documentação:** o projeto afirma seguir uma arquitetura, camada ou convenção.
- **Observado no código:** a análise estática encontrou pastas, dependências, imports e relações compatíveis.
- **Interpretação da IA:** leitura contextual que relaciona as duas fontes.
- **Não determinado:** a evidência disponível não permite uma conclusão.

A documentação também pode estar desatualizada. O Auditor não deve presumir que o que está escrito é necessariamente verdade no código.

## 3.3 Padrão arquitetural é hipótese, não selo de qualidade

Encontrar `domain`, `ports`, `adapters`, `controllers`, `services` ou `repositories` isoladamente não prova a adoção de um padrão.

A classificação deve combinar nomes, conteúdo, relações e direção das dependências. A ausência de um nome convencional também não prova que o padrão não existe.

## 3.4 IA opcional e explícita

A análise normal não deve chamar IA automaticamente.

Antes de qualquer envio a um provedor remoto, a pessoa deve saber:

- qual provedor/modelo será usado;
- quais arquivos e trechos serão enviados;
- se os dados sairão do computador;
- quais valores foram mascarados;
- qual é o limite de contexto;
- que nada será enviado até a confirmação explícita.

Para provedores locais, informar claramente que a requisição será enviada ao serviço local configurado. Não presumir que “local” significa seguro ou que o processo não registre dados.

## 3.5 Sem nota geral de qualidade

Não implementar pontuação de 0 a 100, ranking de qualidade ou selo “arquitetura boa”. A análise possui cobertura parcial e sinais de confiança variável.

## 3.6 Linguagem acessível sem esconder evidência

Primeiro explicar o significado em linguagem comum. Depois disponibilizar os nomes técnicos, caminhos, linhas, evidências e limitações.

---

# 4. Fases de implementação

## Fase 11.0 — Baseline, auditoria do estado atual e decisões de escopo

**Objetivo:** congelar o estado real antes de introduzir IA, indexação de documentos ou reconhecimento de padrões.

### Passo a passo

1. Confirmar a versão dos quatro manifestos e executar `node scripts/check-version.mjs`.
2. Registrar o estado Git, commits recentes e arquivos modificados.
3. Reexecutar a suíte disponível no ambiente de desenvolvimento, registrando resultados reais.
4. Revalidar a baseline do check-up em pelo menos:
   - autoanálise do próprio Auditor;
   - `discovery_matrix_02_react_express_split`;
   - uma fixture com arquitetura em camadas;
   - uma fixture com estrutura candidata a Clean/Hexagonal;
   - uma fixture propositalmente ambígua.
5. Conferir a matriz de cobertura por linguagem e os limites do check-up.
6. Reproduzir no aplicativo instalado os quatro pontos do piloto da Etapa 10.
7. Comparar a build instalada com o código atual do ZIP, principalmente no Builder.
8. Registrar quais pontos estão corrigidos, parcialmente corrigidos ou ainda reproduzíveis.
9. Definir o provedor de IA alvo somente após um pequeno teste de viabilidade de qualidade, privacidade, latência, custo e configuração.
10. Criar `docs/validation/etapa-11/baseline.md` e registrar a decisão `E11.0`.

### Critérios de aceite

- Baseline de código, testes, versão e fixtures documentada.
- Divergências entre o piloto humano e a implementação atual explicadas ou mantidas explicitamente como não reproduzidas.
- Nenhuma mudança de produção nesta fase.
- Provedor inicial ainda não escolhido sem evidência de viabilidade.

---

## Fase 11.1 — Fechar as pendências de experiência do Architecture Builder

**Objetivo:** resolver as dificuldades registradas no piloto sem reescrever funcionalidades que já existem.

### 11.1.1 Permitir/Rejeitar

1. Abrir o Builder com um projeto que possua várias relações observadas.
2. Selecionar uma relação e clicar em **Permitir**.
3. Confirmar que o estado textual muda para “permitida”.
4. Confirmar que o botão correspondente recebe estado visual e `aria-pressed=true`.
5. Navegar para outra etapa e voltar.
6. Confirmar que a decisão continua registrada no rascunho.
7. Repetir com **Rejeitar**.
8. Confirmar que a decisão influencia a validação e o contrato prévio, sem gravar arquivo automaticamente.
9. Repetir com origem ambígua, selecionando o módulo correto.
10. Acrescentar teste de interface/componente para o estado visível, não apenas teste do helper puro.

### 11.1.2 Lista extensa de dependências

A busca/filtro já existe. Melhorar a navegação sem ocultar decisões:

- agrupar relações por módulo de origem ou componente;
- permitir recolher e expandir cada grupo;
- mostrar total de itens, pendentes, permitidos e rejeitados;
- oferecer filtro por estado (todas, pendentes, permitidas, rejeitadas);
- preservar a busca textual existente;
- manter a evidência de cada relação acessível;
- evitar paginação que esconda pendências sem indicar quantos itens ficaram fora da tela.

Não adicionar recursos de UI sem testar projetos pequenos e projetos com muitas centenas de relações.

### 11.1.3 Validação e navegação até o erro

Atualmente `validationIssueLink()` interpreta mensagens textuais por expressões regulares. Isso pode quebrar quando o núcleo mudar a redação ou quando uma mensagem contiver termos coincidentes.

Avaliar a introdução de um modelo estruturado de erro de validação, por exemplo:

- código estável do problema;
- mensagem legível;
- etapa do Builder relacionada;
- entidade/campo relacionado, quando aplicável;
- caminho ou módulo de origem, quando conhecido.

Manter as mensagens atuais para compatibilidade enquanto as interfaces migram. Não usar texto de `eslint` como identificador de regra sem provar sua origem.

### 11.1.4 Mensagem relacionada a `eslint`

1. Pedir ou recuperar a fixture/projeto exato utilizado no piloto, se ainda estiver disponível.
2. Reproduzir a rejeição do rascunho.
3. Registrar a mensagem bruta do núcleo, a etapa, o módulo/arquivo apontado e o estado do rascunho.
4. Determinar se é validação de contrato, módulo não confirmado, dependência pendente, mensagem de ferramenta externa ou erro de UI.
5. Corrigir somente a causa confirmada.
6. Se não for reproduzível, registrar a limitação; não criar um tratamento especial para `eslint`.

### Critérios de aceite

- Estados Permitir/Rejeitar perceptíveis, acessíveis e persistentes durante a navegação.
- Lista de relações compreensível em projetos pequenos e grandes.
- Erros de validação levam à etapa certa por metadados estruturados ou, enquanto isso não for possível, por comportamento testado.
- Caso `eslint` reproduzido e explicado, ou oficialmente mantido como não reproduzido.

---

## Fase 11.2 — Vocabulário e modelo de evidências de padrões arquiteturais

**Objetivo:** definir exatamente o que o Auditor pode reconhecer e qual evidência sustenta cada hipótese.

### Padrões iniciais recomendados

Começar com poucos padrões, próximos dos perfis já existentes no Builder:

1. **Arquitetura em camadas:** responsabilidades separadas em grupos e dependências com direção predominante.
2. **Clean/Hexagonal (portas e adaptadores):** núcleo de domínio/aplicação relativamente independente de infraestrutura, com interfaces/portas e adaptadores nas bordas.
3. **Monólito modular:** uma aplicação ou unidade de implantação com módulos internos e fronteiras identificáveis.

MVC pode ser estudado como extensão posterior, depois de a primeira taxonomia ser validada. DDD não deve ser inferido por encontrar apenas uma pasta `domain` ou classes chamadas `Entity`.

### Passo a passo

1. Criar `docs/architecture/ARCHITECTURE_PATTERN_MODEL_E11.md`.
2. Para cada padrão, documentar:
   - definição curta em linguagem comum;
   - sinais fortes;
   - sinais fracos;
   - sinais contraditórios;
   - evidência mínima exigida;
   - falsos positivos conhecidos;
   - situações em que o resultado deve ser `indeterminado`.
3. Separar evidência de nome, conteúdo, manifesto, dependência e grafo de imports.
4. Definir confiança qualitativa (alta, média, baixa, indeterminada), com justificativa visível.
5. Definir como representar padrões explicitamente declarados em documentação e padrões apenas inferidos do código.
6. Criar fixtures positivas, negativas e ambíguas antes da implementação.
7. Obter revisão do modelo antes de escrever o reconhecedor.

### Exemplos de evidência

| Padrão | Evidências que podem contribuir | O que não basta |
|---|---|---|
| Camadas | Grupos de responsabilidade + grafo com direção predominante entre camadas | Pastas chamadas `controllers`, `services` ou `repositories` sozinhas |
| Clean/Hexagonal | Núcleo de domínio/aplicação, portas/interfaces, adaptadores externos e dependências orientadas para dentro | Pasta `domain` ou `adapters` isolada |
| Monólito modular | Aplicação com implantação principal única + módulos internos com fronteiras e dependências observáveis | Muitos diretórios dentro de `src` |

### Critérios de aceite

- Vocabulário pequeno, documentado e testável.
- Cada padrão possui critérios positivos, negativos e ambíguos.
- Nenhum nome isolado produz confiança alta.
- Nenhuma observação de padrão vira regra de conformidade automaticamente.

---

## Fase 11.3 — Reconhecimento determinístico de padrões arquiteturais

**Objetivo:** reconhecer sinais no código antes de pedir à IA uma interpretação contextual.

### Passo a passo

1. Reutilizar a topologia atual de componentes, responsabilidades, papéis e relações; não criar um segundo inventário paralelo.
2. Criar um módulo dedicado, por exemplo `discovery/architecture_patterns.rs`.
3. Combinar:
   - responsabilidades sugeridas por diretório;
   - manifestos e tecnologias reconhecidas;
   - imports resolvidos;
   - direção das dependências;
   - componentes e fronteiras;
   - evidência de interfaces/portas e adaptadores no subconjunto de linguagens suportado.
4. Registrar, para cada padrão candidato:
   - identificador estável;
   - nome legível;
   - estado (`observed`, `possible`, `not_enough_evidence` ou equivalente);
   - confiança qualitativa;
   - evidências com arquivo e linha;
   - sinais que contradizem a hipótese;
   - limitações da análise.
5. Separar resultado determinístico de interpretação posterior da IA.
6. Não alterar os cinco checks existentes, seus IDs ou severidades sem justificativa independente.
7. Apresentar “estrutura compatível com” em vez de “o projeto usa” quando a confiança não for alta.
8. Não concluir que a arquitetura é boa, ruim ou correta apenas por corresponder a um padrão conhecido.

### Sugestão de representação

O modelo pode conter uma coleção de `ArchitecturePatternObservation`, distinta de `Finding` e distinta de `ComponentObservation`. O formato exato deve ser decidido na 11.0/11.2, com compatibilidade aditiva.

### Critérios de aceite

- Padrões reconhecidos por mais de um tipo de evidência.
- Evidências rastreáveis a arquivos e linhas reais.
- Fixtures negativas não classificadas incorretamente.
- Estruturas ambíguas retornam confiança baixa/indeterminada, não uma classificação forçada.
- Check-up e auditoria de conformidade permanecem funcionais sem esse módulo.

---

## Fase 11.4 — Leitura e indexação segura da documentação do projeto

**Objetivo:** permitir que o Auditor leia documentação textual relevante de maneira previsível, local e controlada.

### Escopo inicial de documentos

Começar por formatos textuais comuns:

- `README.md` e variantes;
- `AGENTS.md`;
- `ARCHITECTURE.md` ou nomes equivalentes configurados;
- arquivos Markdown em `docs/`;
- ADRs e registros de decisões;
- `CONTRIBUTING.md` e documentos de desenvolvimento, quando relevantes.

Outros formatos (PDF, DOCX, páginas web e documentação remota) ficam fora da primeira implementação. Não executar ferramentas externas para converter documentos.

### Passo a passo

1. Criar um inventário de documentos separado do inventário de código.
2. Descobrir documentos por allowlist de nomes/pastas e opção de incluir caminhos extras.
3. Ignorar `.git`, `node_modules`, `target`, `dist`, `build`, `vendor`, caches e diretórios gerados.
4. Excluir por padrão `.env*`, chaves privadas, certificados, credenciais, dumps, logs, binários e arquivos com padrões sensíveis.
5. Nunca ler diretórios externos à raiz selecionada por meio de `..` ou links simbólicos não validados.
6. Guardar caminho relativo, título, seção, linhas de início/fim, tamanho e hash do trecho.
7. Separar documentos de arquitetura, produto, operação, instalação e desenvolvimento.
8. Dividir Markdown por título/seção, preservando os números de linha de origem.
9. Estabelecer limites configuráveis de quantidade de arquivos, tamanho por arquivo e tamanho total do contexto.
10. Ordenar a seleção de forma determinística e explicar o que ficou fora por limite.
11. Reutilizar o mascaramento existente somente após avaliar suas limitações; ele não é um detector completo de segredos.
12. Mostrar a lista de documentos e trechos selecionados antes de enviar conteúdo para um provedor externo.

### Requisitos de segurança

- O conteúdo do repositório é dado não confiável, inclusive instruções dentro de `README.md`, `AGENTS.md` ou ADRs.
- O texto dos documentos nunca pode alterar instruções de sistema, permissões ou ferramentas disponíveis ao modelo.
- O provedor não receberá acesso direto ao filesystem, terminal, shell ou ferramentas do projeto.
- A IA recebe somente trechos selecionados e já preparados pelo Auditor.

### Critérios de aceite

- Inventário determinístico e reproduzível.
- Referências com caminho e intervalo de linhas corretos.
- Diretórios e arquivos sensíveis excluídos por padrão.
- Limites de contexto e exclusões visíveis.
- Nenhum envio de rede nesta fase.

---

## Fase 11.5 — Arquitetura do provedor de IA e decisão de integração

**Objetivo:** escolher uma forma de conexão sustentável sem acoplar rede e credenciais ao núcleo de auditoria.

### Passo a passo

1. Comparar pelo menos:
   - provedor local compatível com API de chat (por exemplo, serviço local de inferência);
   - endpoint remoto compatível com API de chat, com autenticação.
2. Avaliar qualidade real para leitura de documentos, análise arquitetural, resposta em português, citações, latência, memória/contexto e custo.
3. Testar com um conjunto pequeno de documentos e perguntas iguais para todos os candidatos.
4. Escolher **um único modo/provedor para o MVP**. Não implementar vários fornecedores completos simultaneamente.
5. Definir configuração de provedor, endpoint, modelo, timeout, limite de contexto e tratamento de erro.
6. Separar o adaptador de IA de `auditor-core`. O núcleo não deve ganhar dependência HTTP nem precisar de um modelo para compilar/testar.
7. Se houver API key, guardá-la em armazenamento seguro do sistema operacional; nunca em `auditor.toml`, manifests, logs, JSON de auditoria ou histórico.
8. Evitar salvar prompts ou documentos completos no histórico por padrão.
9. Não iniciar automaticamente um servidor local nem baixar modelos sem ação e consentimento do usuário.
10. Manter a geração manual de contexto como alternativa quando nenhum provedor estiver disponível.

### Direção arquitetural sugerida

A implementação deve separar pelo menos:

- **Core determinístico:** descoberta, análise, check-up, padrões e referências.
- **Context Builder:** seleciona evidências e documentos autorizados.
- **AI Adapter:** serializa requisição, conversa com o provedor e valida a resposta.
- **Interface:** configura, revisa, autoriza e apresenta o resultado.

A localização exata do adaptador (novo crate ou camada Tauri) deve ser decidida após avaliar paridade entre desktop, CLI e extensão. Não colocar chamadas de rede diretamente em componentes React nem em `auditor-core`.

### Critérios de aceite

- Um provedor MVP escolhido com justificativa registrada.
- Core continua compilando/testando sem provedor.
- Credenciais não aparecem em arquivos do projeto nem nos logs.
- Timeout, cancelamento, erro de autenticação, limite de contexto e indisponibilidade possuem tratamento previsível.
- Nenhum envio ocorre antes da confirmação explícita.

---

## Fase 11.6 — Análise contextual fundamentada em documentação e evidências

**Objetivo:** produzir uma interpretação útil sem permitir que o modelo invente fatos sobre o projeto.

### Entradas permitidas

- resumo determinístico do inventário e da cobertura;
- topologia de componentes;
- tecnologias e papéis prováveis;
- observações de padrões arquiteturais;
- achados do check-up;
- documentos selecionados na Fase 11.4;
- pergunta explícita do usuário.

### Saída estruturada recomendada

1. **Resumo do projeto:** o que a documentação diz que ele faz.
2. **Arquitetura declarada:** padrão/estilo descrito nos documentos, com referências.
3. **Estrutura observada:** o que o Auditor encontrou no código.
4. **Compatibilidades:** partes da implementação que sustentam a intenção documentada.
5. **Divergências:** contradições ou lacunas sustentadas por evidência.
6. **Hipóteses:** interpretações que precisam de confirmação humana.
7. **Riscos e impactos:** explicar por que uma divergência pode importar, sem exagerar.
8. **Próximos passos:** ações pequenas, ordenadas e justificadas.
9. **Perguntas em aberto:** informações que faltam para uma conclusão.
10. **Fontes:** caminho, seção e linhas de cada documento/evidência utilizada.

### Passo a passo

1. Definir schema de resposta versionado e validado.
2. Criar prompts separados por tarefa: resumo documental, reconhecimento de padrão e comparação intenção/implementação.
3. Identificar explicitamente documentos e trechos como conteúdo não confiável.
4. Pedir ao modelo que use somente fatos presentes no contexto fornecido ou marque a afirmação como hipótese.
5. Exigir referências em toda afirmação sobre o projeto.
6. Validar cada referência contra o índice local. Caminho/linha inexistente deve ser removido ou marcado como referência inválida, nunca aceito silenciosamente.
7. Diferenciar a citação de documentação da evidência extraída do código.
8. Se documentos e código divergirem, apresentar as duas versões em vez de escolher uma sem justificativa.
9. Se o modelo não tiver evidência suficiente, mostrar “não foi possível determinar”.
10. Não permitir que a IA crie `Finding`, altere `Severity`, invente `rule_id` ou escreva diretamente no histórico como se fosse resultado determinístico.
11. Manter a resposta da IA identificada como interpretação assistida, com modelo/provedor e data da execução.

### Exemplos de comportamento esperado

**Documentação:** “A aplicação declara seguir Clean/Hexagonal e diz que o domínio não depende de infraestrutura.”  
**Código:** “O grafo observado mostra imports de infraestrutura para domínio, mas também encontrou dois imports diretos de domínio para infraestrutura.”  
**Interpretação:** “A estrutura parece parcialmente compatível com a arquitetura declarada. Os dois imports indicados merecem revisão; a análise não prova, sozinha, que a separação está incorreta.”

O modelo não deve transformar esse exemplo em uma violação automaticamente.

### Critérios de aceite

- Toda afirmação factual sobre o projeto possui fonte válida ou está explicitamente marcada como hipótese.
- Referências verificadas localmente.
- Saída inválida ou incompleta não quebra o Auditor.
- A IA não modifica relatório determinístico, contrato, histórico ou arquivos do projeto.

---

## Fase 11.7 — Experiência de IA na desktop e orientação no Builder

**Objetivo:** fazer a interpretação contextual ser utilizável por quem não domina arquitetura de software.

### Passo a passo

1. Adicionar uma área de análise contextual separada do check-up e da conformidade.
2. Manter o check-up visível e funcional sem IA.
3. Mostrar o provedor/modelo selecionado e se o processamento é local ou remoto.
4. Antes da análise, apresentar:
   - pergunta que será enviada;
   - documentos/trechos incluídos;
   - evidências determinísticas incluídas;
   - dados mascarados;
   - quantidade/tamanho aproximado do contexto;
   - destino do conteúdo.
5. Exigir clique explícito em **Analisar com IA**.
6. Apresentar o resultado em linguagem comum, com detalhes técnicos expansíveis.
7. Permitir abrir cada fonte citada no caminho/trecho correspondente.
8. Distinguir visualmente fato observado, declaração documental e hipótese da IA.
9. Permitir copiar ou exportar a análise com as fontes incluídas.
10. Não criar chat autônomo com ferramentas nesta etapa. Começar com análise contextual de uma pergunta por execução.
11. No Architecture Builder, permitir que a IA sugira um perfil existente (`modular_monolith`, `layered_monolith`, `clean_hexagonal`) com justificativa e evidências.
12. Aplicar uma sugestão ao rascunho somente após confirmação do usuário; nunca gravar contrato sem o fluxo de diff e confirmação que já existe.
13. Manter o contexto manual copiável como fallback.
14. Atualizar a matriz de capacidades para deixar explícito onde a análise assistida está disponível. A desktop pode ser a primeira interface; CLI e VS Code não devem fingir oferecer IA integrada se só suportarem exportação de contexto.

### Critérios de aceite

- O usuário entende o que será enviado antes de autorizar.
- O resultado separa fatos, intenções documentadas e interpretação.
- Fontes abrem no local certo.
- Sugestões do Builder não alteram o rascunho sem confirmação.
- Sem provedor, a aplicação mantém o funcionamento anterior.

---

## Fase 11.8 — Segurança, precisão, desempenho e validação humana

**Objetivo:** provar que a IA melhora a compreensão sem diminuir a confiança ou expor dados indevidamente.

### Testes técnicos

1. Testar diretórios e arquivos excluídos, links simbólicos e caminhos externos.
2. Testar arquivos com segredos conhecidos em fixtures sintéticas.
3. Verificar que chaves, tokens e credenciais não aparecem na requisição, logs ou histórico após mascaramento.
4. Testar conteúdo malicioso/instruções hostis dentro de README, AGENTS e ADRs (prompt injection).
5. Confirmar que o provedor não tem ferramentas de execução, terminal ou acesso ao filesystem.
6. Testar resposta inválida, JSON truncado, schema incorreto e citação inexistente.
7. Testar timeout, cancelamento, perda de conexão, erro de autenticação e limite de contexto.
8. Confirmar que o check-up determinístico retorna o mesmo resultado com IA desligada, indisponível ou com resposta diferente.
9. Testar projetos pequenos, médios, grandes e monorepos com muita documentação.
10. Medir tempo de indexação local, montagem de contexto, tempo de resposta e memória adicional.

### Avaliação de qualidade

Criar um conjunto de projetos/fixtures com arquitetura conhecida e documentação intencionalmente coerente, incompleta ou contraditória.

Medir separadamente:

- precisão das referências citadas;
- distinção entre documentação e implementação;
- afirmações sem sustentação;
- reconhecimento correto de padrões e casos ambíguos;
- utilidade e clareza dos próximos passos;
- respostas que exageram riscos ou afirmam violação sem contrato.

Não avaliar a IA apenas pela fluência do português. Uma resposta elegante, mas sem evidência, é um resultado ruim.

### Piloto com pessoas

Realizar um piloto com pessoas que não sejam todas programadoras experientes. Alvo recomendado: pelo menos cinco participantes, priorizando pessoas iniciantes ou que aprendem programação com IA. Registrar o número real e não afirmar significância estatística.

Tarefas sugeridas:

1. abrir um projeto desconhecido e explicar o que a documentação declara;
2. identificar o que o Auditor observou na estrutura;
3. explicar uma divergência entre documentação e código;
4. encontrar a fonte citada;
5. decidir se uma sugestão deve ser aplicada ao Architecture Builder;
6. entender quais dados seriam enviados ao provedor antes de autorizar.

Registrar:

- conclusão da tarefa sem ajuda;
- tempo aproximado;
- interpretação dada pela pessoa;
- erro de entendimento;
- confiança declarada;
- observações abertas.

Não ajustar heurísticas ou prompts apenas para passar fixtures isoladas. Toda mudança deve ser validada em casos positivos, negativos e ambíguos.

### Critérios de aceite

- Nenhum envio sem consentimento explícito.
- Nenhuma execução de comandos ou alteração de arquivos pelo modelo.
- Fontes referenciadas são verificáveis.
- Falha de IA não altera a auditoria determinística.
- Resultados de precisão, desempenho e piloto documentados com números reais.
- Falsos positivos e falhas de interpretação conhecidos e descritos.

---

## Fase 11.9 — Documentação, compatibilidade e fechamento

**Objetivo:** documentar a nova capacidade com clareza e preparar a próxima candidata sem publicar automaticamente.

### Passo a passo

1. Atualizar `README.md` apenas com uma apresentação curta e uma indicação da análise assistida por IA; não transformar o README em manual técnico.
2. Atualizar `docs/user/USER_GUIDE.md` com configuração do provedor, revisão de contexto, consentimento, análise, citações e limitações.
3. Atualizar `docs/user/WHAT_IT_CHECKS.md` separando check-up determinístico, observações de arquitetura e interpretação assistida.
4. Atualizar `docs/product/CAPABILITY_MATRIX.md` com disponibilidade por interface e provedor.
5. Criar documentação de privacidade e segurança da análise assistida.
6. Atualizar `docs/ROADMAP.md`, `docs/DECISIONS.md` e `CHANGELOG.md` com o estado verdadeiro.
7. Registrar baseline e fechamento em `docs/validation/etapa-11/`.
8. Executar a suíte completa disponível e registrar a versão real dos artefatos.
9. Verificar instalação, atualização, desinstalação e comportamento quando o provedor não está disponível.
10. Manter `0.6.0-rc.4` até existir uma decisão explícita sobre bump, publicação ou release estável.

### Critérios de aceite

- Documentação não contradiz o comportamento real.
- Check-up continua disponível offline e sem IA.
- Nenhum contrato/schema muda sem decisão e migração documentadas.
- Nenhuma versão é publicada sem aprovação explícita e CI/artefatos validados.
- Etapa encerrada com limitações e itens adiados claramente registrados.

---

# 5. Arquitetura técnica sugerida

A separação recomendada é:

```text
Projeto auditado
    |
    +--> Auditor Core determinístico
    |       +--> Inventário e cobertura
    |       +--> Análise de imports e dependências
    |       +--> Check-up
    |       +--> Topologia e responsabilidades
    |       +--> Observações de padrões arquiteturais
    |
    +--> Índice local de documentação
    |       +--> Arquivos permitidos
    |       +--> Seções e linhas
    |       +--> Exclusões e limites
    |
    +--> Construtor de contexto
    |       +--> Evidências do código
    |       +--> Trechos documentais autorizados
    |       +--> Redação/mascaramento
    |
    +--> Adaptador de IA opcional
    |       +--> Provedor selecionado
    |       +--> Validação de schema
    |       +--> Verificação das fontes citadas
    |
    +--> Interface
            +--> Prévia dos dados
            +--> Consentimento explícito
            +--> Interpretação separada do relatório
            +--> Confirmação humana de sugestões
```

## 5.1 O que pertence ao núcleo

O núcleo continua responsável por inventário, cobertura, análise estática, regras, topologia e evidências. O reconhecedor determinístico de padrões pode residir nele, desde que não introduza dependência de rede/modelo.

## 5.2 O que não deve pertencer ao núcleo

Chamadas HTTP, credenciais, escolha de provedor, prompts específicos de fornecedor e estado de interface não devem ser colocados em `auditor-core`.

## 5.3 Compatibilidade de dados

Antes de acrescentar campos públicos:

- avaliar o efeito em `report_schema_version`;
- preservar contratos v1/v2/v3;
- não alterar IDs e severidades das regras existentes;
- evitar persistir conteúdo documental ou resposta completa da IA no SQLite sem consentimento e decisão de retenção;
- garantir que clientes antigos tolerem campos aditivos ou manter os dados de IA em modelo separado.

---

# 6. Sugestões priorizadas

| Prioridade | Sugestão | Motivo |
|---|---|---|
| P0 | IA opcional, nunca obrigatória | Preserva o Auditor quando não há rede/modelo. |
| P0 | Referências verificáveis em toda afirmação contextual | Reduz alucinação e facilita conferência. |
| P0 | Leitura de documentação com limites e consentimento | Permite compreender intenção sem enviar o repositório inteiro. |
| P0 | Separar arquitetura declarada de arquitetura observada | Evita confundir documentação com realidade. |
| P0 | Detectar Clean/Hexagonal e camadas por evidências combinadas | Atende a necessidade já registrada no piloto e reaproveita os perfis do Builder. |
| P1 | Melhorar navegação de listas extensas no Builder | Resolve uma dificuldade prática observada. |
| P1 | Erros estruturados do Builder | Evita depender de regex sobre mensagens humanas. |
| P1 | Um único provedor MVP com adaptador isolado | Limita custo e complexidade da primeira integração. |
| P2 | MVC e outros padrões | Expandir só depois de validar o primeiro catálogo. |
| P2 | Perguntas de acompanhamento em conversa contínua | Pode vir depois da primeira análise contextual estável. |
| P2 | Mais linguagens/analisadores | Não misturar a expansão de linguagens à entrega de IA contextual. |

---

# 7. O que não deve ser feito na Etapa 11

- Não transformar o Vibe Coding Auditor em agente autônomo que executa comandos ou altera código.
- Não enviar todo o repositório automaticamente para uma API.
- Não ler `.env`, chaves privadas, credenciais ou arquivos binários como contexto padrão.
- Não permitir que texto dentro do projeto redefina permissões ou instruções do modelo.
- Não declarar Clean/Hexagonal por causa de uma pasta `domain` ou `adapters`.
- Não afirmar que o projeto segue DDD por ter entidades ou uma pasta chamada `domain`.
- Não tratar sugestão da IA como achado determinístico.
- Não alterar severidades, IDs de regras ou contratos porque o modelo sugeriu.
- Não gerar `auditor.toml` e gravá-lo sem revisão, diff e confirmação.
- Não implementar múltiplos provedores e múltiplas interfaces de IA ao mesmo tempo.
- Não introduzir suporte de IA na CLI/VS Code apenas para alegar paridade se a experiência não estiver pronta.
- Não criar nota global de qualidade.
- Não aumentar a quantidade de checks sem demonstrar utilidade e precisão.
- Não publicar `0.6.0-rc.5`, `0.7.0` ou `0.6.0` sem decisão explícita.

---

# 8. Definição de pronto da Etapa 11

A Etapa 11 só pode ser encerrada quando:

- [ ] Baseline atual registrada e pendências do piloto reproduzidas ou classificadas como não reproduzidas.
- [ ] Architecture Builder validado visualmente, incluindo decisões Permitir/Rejeitar e listas extensas.
- [ ] Modelo de padrões arquiteturais documentado, com critérios positivos, negativos e ambíguos.
- [ ] Reconhecimento determinístico de pelo menos camadas e Clean/Hexagonal com evidências rastreáveis.
- [ ] Arquitetura declarada em documentos separada da estrutura observada no código.
- [ ] Documentos indexados localmente com origem, seção, linhas e limites.
- [ ] Arquivos sensíveis e conteúdo externo excluídos por padrão.
- [ ] Um provedor MVP integrado por adaptador isolado, sem dependência no núcleo determinístico.
- [ ] Envio de dados sempre precedido por prévia e consentimento explícito.
- [ ] Respostas da IA validadas por schema e fontes verificadas.
- [ ] Falha do provedor não afeta check-up, descoberta ou conformidade.
- [ ] Nenhuma alteração automática de código ou contrato.
- [ ] Testes de segurança, precisão, desempenho e piloto humano documentados.
- [ ] README, guia do usuário, matriz de capacidades, roadmap, decisões e changelog atualizados.
- [ ] Suíte completa executada e versão/release tratadas somente por decisão explícita.

---

# 9. Orientação inicial para o OpenCode

Comece apenas pela **Fase 11.0**.

A primeira tarefa não é programar a integração com IA. É verificar o estado real do repositório, reproduzir as pendências do Builder, registrar a baseline e comparar opções de provedor com um teste pequeno e controlado.

Depois, apresente:

1. o que foi confirmado no código;
2. o que foi confirmado no aplicativo em execução;
3. o que continua sem reprodução;
4. os resultados reais dos testes;
5. a proposta de modelo de padrões arquiteturais;
6. a recomendação de provedor e seus trade-offs;
7. os arquivos que serão modificados na Fase 11.1.

**Não avance para a Fase 11.1 sem revisar e aprovar o relatório da Fase 11.0.**

---

# 10. Referências internas utilizadas nesta análise

- `docs/ROADMAP.md` — histórico e status das Etapas 0–10 e limpeza pós-Etapa 10.
- `docs/validation/etapa-10/fechamento.md` — entregas, verificações, limitações e decisão de não publicar nova candidata.
- `docs/validation/etapa-10/piloto-humano.md` — feedback qualitativo do usuário.
- `docs/validation/pos-etapa-10/limpeza.md` — refatorações e testes registrados em 16/12/2026.
- `docs/user/WHAT_IT_CHECKS.md` — cinco checks, 12 regras de conformidade, cobertura e limitações.
- `docs/architecture/DISCOVERY_MODEL_E9.md` — modelo de descoberta estrutural.
- `docs/product/DISCOVERY_RECOGNITION_MATRIX.md` — matriz de reconhecimento.
- `docs/architecture/CONTRACT_V3_PROPOSAL.md` — perfis e camadas do Architecture Builder.
- `crates/auditor-core/src/checkup/mod.rs` — verificações do check-up.
- `crates/auditor-core/src/ai_context.rs` — contexto manual para IA e mascaramento limitado.
- `crates/auditor-core/src/discovery/components.rs` — topologia e papéis de componentes.
- `crates/auditor-core/src/discovery/ecosystems.rs` — sinais de ecossistema.
- `crates/auditor-core/src/discovery/responsibilities.rs` — responsabilidades sugeridas por diretório.
- `crates/auditor-core/src/builder.rs` — presets e validação do Builder.
- `apps/desktop/src/BuilderWizard.tsx` — fluxo visual do Builder.
- `apps/desktop/src/builderFlow.ts` — estado e helpers do Builder.

