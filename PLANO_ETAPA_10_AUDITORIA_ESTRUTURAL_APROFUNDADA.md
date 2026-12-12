# Etapa 10 (nova fase) — Auditoria estrutural aprofundada e diagnóstico acionável

**Tipo:** plano de implementação para o OpenCode  
**Base analisada:** `VibeCodingAuditor-main(3).zip`, recebido em 09/12/2026  
**Versão encontrada nos manifestos:** `0.6.0-rc.4`  
**Pré-requisito:** Etapa 9 concluída (`E9.9`)  
**Objetivo central:** fazer o Vibe Coding Auditor encontrar mais problemas estruturais relevantes, explicar por que merecem atenção e orientar o usuário sobre o que revisar — inclusive quando o projeto ainda não possui `auditor.toml`.

---

## 0. Instruções importantes antes de começar

### 0.1 Não confundir com a Etapa 10 histórica

O repositório já possui uma **Etapa 10 histórica**, concluída na primeira fase do projeto, referente à expansão de linguagens e recursos. Ela deve permanecer intacta no histórico.

Este documento define a **Etapa 10 da nova fase, posterior à Etapa 9**, seguindo a sequência que já utiliza nomes como `Etapa 4 (nova fase)` até `Etapa 9 (nova fase)`.

Ao atualizar `docs/ROADMAP.md`, diferenciar explicitamente as duas etapas. Não apagar, renumerar ou reescrever as decisões antigas `D10.1`, `D10.2` e demais registros históricos.

### 0.2 Trabalhar em fases pequenas

- Executar uma fase por vez.
- Antes de implementar cada fase, inspecionar o código relacionado e registrar a decisão técnica quando houver mudança de escopo, modelo ou compatibilidade.
- Não antecipar a fase seguinte para “aproveitar” uma alteração.
- Não iniciar implementação antes da fase 10.0 aprovar o escopo e registrar a baseline.
- Ao concluir cada fase, executar os testes pertinentes, registrar resultados reais e atualizar o roadmap.
- Não declarar teste concluído se ele não foi executado.

### 0.3 Respeitar a arquitetura atual

A Etapa 10 deve preservar estes princípios já presentes no projeto:

1. O núcleo Rust é a única fonte de verdade dos diagnósticos.
2. Desktop, CLI e extensão VS Code consomem o mesmo relatório; não devem implementar regras independentes.
3. O check-up funciona sem `auditor.toml` e não pode fingir que existe uma arquitetura aprovada.
4. Descoberta, hipótese e observação não são violações arquiteturais.
5. Análise somente leitura: não alterar o projeto auditado, não executar scripts dele e não enviar seus arquivos para serviços externos.
6. IA não é requisito desta etapa. A análise precisa continuar útil, determinística e offline.

---

# 1. Diagnóstico de partida

## 1.1 O que já existe e não deve ser refeito

A Etapa 9 adicionou descoberta genérica de componentes, ecossistemas, frameworks, papéis prováveis, responsabilidades por diretório e algumas relações entre frontend e backend.

O check-up independente de contrato já contém três verificações formais:

| Identificador atual | O que verifica | Limite conhecido |
|---|---|---|
| `checkup.cycle` | Ciclos entre arquivos ligados por importações estáticas resolvidas | Não enxerga todas as relações dinâmicas, geradas ou não resolvidas. |
| `checkup.duplicated_block` | Blocos de quatro ou mais linhas normalizadas repetidos entre arquivos | Não entende equivalência semântica, renomeações ou blocos reorganizados. |
| `checkup.concentration` | Arquivos que concentram três ou mais origens ou destinos distintos | Concentração pode ser intencional; o limite atual é fixo. |

O check-up também resume componentes, pacotes, papéis prováveis, tecnologias, responsabilidades sugeridas, relações observadas e limitações.

A auditoria com contrato contém 12 regras estáveis, entre elas `dep.not_allowed`, `dep.cycle`, `module.concentration`, `code.duplicated` e `module.unreferenced`. Essas regras não devem ser confundidas com as verificações independentes de contrato.

## 1.2 Lacuna central

O Auditor já consegue descrever uma parte da estrutura do projeto, mas ainda encontra poucos problemas quando o usuário executa um check-up sem contrato.

A nova etapa deve melhorar a capacidade de investigação, sem transformar qualquer convenção de pasta em uma regra universal.

Exemplos:

- Reconhecer `frontend`, `backend`, `shared`, `domain`, `core`, `models` e `infrastructure` ajuda a formar hipóteses, mas esses nomes não provam a arquitetura.
- Uma dependência entre frontend e backend pode ser legítima quando passa por um pacote compartilhado ou contrato de API.
- Um arquivo sem importadores pode ser um ponto de entrada, uma rota, um comando, um plugin ou uma integração dinâmica.
- Uma importação não resolvida pode ser erro real, alias não compreendido, arquivo gerado ou caminho excluído.

**Nenhum desses casos pode ser apresentado como defeito confirmado sem evidência suficiente.**

## 1.3 Arquivos e módulos de referência

Antes de alterar código, estudar pelo menos:

| Área | Arquivos principais | Uso na Etapa 10 |
|---|---|---|
| Check-up | `crates/auditor-core/src/checkup/mod.rs` | Pipeline e verificações atuais. |
| Descoberta | `crates/auditor-core/src/discovery/components.rs` | Componentes e sua identificação. |
| Descoberta | `crates/auditor-core/src/discovery/candidates.rs` | Relações e dependências observadas. |
| Descoberta | `crates/auditor-core/src/discovery/responsibilities.rs` | Responsabilidades prováveis por diretório. |
| Análise | `crates/auditor-core/src/analysis/mod.rs` | Grafo, cobertura e resultados dos analisadores. |
| Análise | `crates/auditor-core/src/analysis/typescript.rs` | Resolução TS/JS e limitações atuais. |
| Análise | `crates/auditor-core/src/analysis/python.rs` | Resolução Python e limitações atuais. |
| Achados | `crates/auditor-core/src/findings/explanations.rs` | Explicações determinísticas. |
| Relatório | `crates/auditor-core/src/report/mod.rs` | Check-up, serialização e saída textual/Markdown/JSON. |
| Conformidade | `crates/auditor-core/src/rules/mod.rs` | Regras dependentes de contrato; preservar separação. |
| Desktop | `apps/desktop/src/CheckupPanel.tsx`, `checkupView.ts`, `reportView.ts`, `model.ts` | Apresentação dos resultados. |
| Extensão | `extensions/vscode/src/model.ts`, `extension.ts` | Conversão do relatório para diagnósticos e saída. |
| CLI | `crates/auditor-cli/src/main.rs` | Comandos e formatos de saída. |
| Documentação | `docs/product/CAPABILITY_MATRIX.md`, `docs/user/WHAT_IT_CHECKS.md` | Capacidades e limites publicados. |

Os caminhos são pontos de partida. Confirmar a estrutura real antes de editar ou criar módulos.

---

# 2. Princípios de produto da Etapa 10

## 2.1 O resultado deve responder a cinco perguntas

Todo novo diagnóstico precisa responder, em linguagem clara:

1. **O que foi encontrado?**
2. **Onde está?**
3. **Por que pode importar?**
4. **O que o usuário pode revisar em seguida?**
5. **O que o Auditor não conseguiu confirmar?**

A resposta deve ser útil para alguém que programa com IA e ainda está aprendendo os conceitos.

## 2.2 Diferenciar resultado, hipótese e cobertura

Usar os estados existentes do check-up sempre que forem suficientes:

- `no_findings`: a verificação foi executada e não encontrou o sinal procurado dentro do escopo analisado;
- `needs_review`: encontrou uma situação que merece conferência humana;
- `not_verified`: não havia informação suficiente para executar a verificação.

Não transformar `not_verified` em “tudo certo”. Não transformar `needs_review` em erro confirmado.

## 2.3 Não criar uma nota geral de qualidade

Não implementar uma nota de 0 a 100, selo de “arquitetura boa”, ranking de qualidade ou percentual de saúde.

A cobertura dos analisadores é parcial e depende da linguagem, do formato dos imports e da configuração do projeto. Uma nota geral esconderia essas limitações e produziria uma precisão falsa.

Usar resumo por verificação, impacto provável, evidência, confiança e cobertura.

## 2.4 Manter as regras sem contrato conservadoras

Novas verificações do check-up devem:

- usar identificadores estáveis com prefixo `checkup.`;
- ser determinísticas e reproduzíveis;
- usar `needs_review` para sinais estruturais que exigem julgamento;
- nunca criar violações `error` de arquitetura sem contrato aprovado;
- explicar evidência e limitações;
- evitar inferir intenção com base apenas no nome de uma pasta.

---

# 3. Fases de implementação

## Fase 10.0 — Baseline, escopo e critérios de utilidade

**Objetivo:** conhecer o estado exato antes das mudanças e impedir que a Etapa 10 vire uma coleção de recursos desconectados.

### Passo a passo

1. Confirmar branch, commit, estado do working tree e versão real dos manifestos.
2. Conferir se `0.6.0-rc.4` está apenas preparada localmente ou também publicada. Não presumir que versão presente nos manifestos equivale a release distribuída.
3. Ler o fechamento da Etapa 9, a matriz de capacidades e as decisões existentes.
4. Executar a suíte atual em ambiente compatível e registrar resultados reais.
5. Executar o check-up no próprio Vibe Coding Auditor e em todas as fixtures existentes da Etapa 9.
6. Salvar os relatórios atuais de texto, Markdown e JSON para comparação.
7. Medir tempo de execução em pelo menos um projeto real e nas fixtures. Registrar tamanho aproximado do inventário e quantidade de arestas.
8. Criar `docs/validation/etapa-10/baseline.md` com comandos, ambiente, commit, resultados e limitações.
9. Registrar uma decisão `E10.0` em `docs/DECISIONS.md`, distinguindo a Etapa 10 nova da Etapa 10 histórica.
10. Congelar o escopo obrigatório das fases 10.1 a 10.8. Recursos opcionais não entram sem decisão posterior.

### Comandos de validação de referência

Executar os comandos disponíveis no ambiente do projeto. Se algum falhar por configuração ou pré-requisito ausente, registrar a causa em vez de omitir o resultado.

```powershell
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets --config 'build.incremental=false' -- -D warnings
npm --prefix apps/desktop test
npm --prefix apps/desktop run build
npm --prefix extensions/vscode test
node scripts/check-version.mjs
node --test tests/version.test.mjs tests/updateManifest.test.mjs
```

A suíte E2E da CLI deve ser executada após compilar o binário correto para a versão do código. E2E desktop e extensão devem ser executados conforme os scripts existentes e os pré-requisitos do host.

### Critérios de aceite

- Baseline reproduzível registrada.
- Contagens das fixtures atuais documentadas.
- Cobertura por linguagem e limites atuais registrados.
- Tempo de execução de referência registrado.
- Decisão `E10.0` criada sem apagar decisões históricas.
- Nenhum código de produção alterado nesta fase.

---

## Fase 10.1 — Modelo de diagnóstico e evidência

**Objetivo:** preparar o núcleo para adicionar verificações sem duplicar lógica, confundir observações com achados ou quebrar os consumidores.

### Passo a passo

1. Mapear o fluxo atual de `evaluate_project()` em `checkup/mod.rs` e como ele consome inventário, cobertura e dependências observadas.
2. Identificar quais informações já existem por arquivo e por componente: origem, destino, caminho resolvido, linha, tipo de resolução, componente provável e confiança.
3. Evitar releitura de arquivos ou reconstrução duplicada do grafo quando a informação já estiver disponível.
4. Definir um formato interno comum para resultados de verificações, sem alterar desnecessariamente o JSON público.
5. Garantir que cada diagnóstico possua identificador estável, evidência limitada e ordenada, mensagem, significado, motivo de importância, próximo passo e escopo da verificação.
6. Avaliar se os tipos atuais `Finding`, `CheckupCheck` e `CheckupSection` atendem ao requisito. Só criar campos novos se houver necessidade concreta.
7. Preservar `CHECKUP_REPORT_SCHEMA_VERSION = 3` enquanto não houver mudança incompatível. Se um campo novo for realmente necessário, registrar decisão de compatibilidade, atualizar serialização e testar relatórios antigos.
8. Manter o catálogo de explicações em `findings/explanations.rs` ou propor uma separação interna caso o tamanho justifique. Não espalhar textos de regra pela UI.
9. Criar testes para ordenação determinística, IDs estáveis, ausência de contrato e saída sem achados.
10. Registrar `E10.1` com o modelo escolhido e alternativas rejeitadas.

### Sugestão técnica

Não criar uma abstração genérica complexa antes de haver pelo menos duas verificações novas implementadas. Uma função auxiliar pequena e estruturas explícitas são preferíveis a um framework interno de plugins de regras.

### Critérios de aceite

- Contrato `auditor.toml` e suas 12 regras permanecem inalterados.
- Relatórios anteriores continuam legíveis.
- Nenhuma lógica nova é implementada na React UI ou na extensão.
- Testes comprovam IDs estáveis e saída determinística.

---

## Fase 10.2 — Grafo de componentes e fronteiras entre partes

**Objetivo:** deixar de olhar apenas para arquivos isolados e entender melhor como componentes descobertos dependem uns dos outros.

### Passo a passo

1. Associar cada arquivo analisado ao componente descoberto correspondente, respeitando ambiguidades e arquivos sem componente.
2. Construir uma visão agregada de dependências entre componentes com base apenas em arestas internas resolvidas.
3. Separar dependências entre arquivos, dependências entre componentes e relações HTTP observadas. Não misturar importação de código com comunicação em rede.
4. Calcular, de forma determinística, origens e destinos distintos por componente.
5. Identificar componentes sem associação confiável, componentes sobrepostos e relações que atravessam componentes compartilhados.
6. Preservar a evidência no nível do arquivo e da linha para que a relação agregada possa ser explicada.
7. Usar o papel provável (`frontend`, `backend`, `full_stack`, `unknown`) somente quando a confiança e as evidências forem suficientes.
8. Tratar `shared`, `common`, contratos, tipos e bibliotecas compartilhadas como partes explícitas do mapa; não presumir que uma ligação entre frontend e backend é indevida se passa por um componente compartilhado.
9. Criar fixtures de monorepo, frontend/backend separados, pacote compartilhado, componente desconhecido e projeto com caminhos ambíguos.
10. Exibir os resultados primeiro como topologia observada; não classificá-los automaticamente como defeitos.

### Sugestão de novo diagnóstico

`checkup.component_boundary` — possível dependência direta entre partes que parecem ter responsabilidades distintas.

Emitir somente quando:

- os componentes de origem e destino foram identificados com confiança suficiente;
- há importação estática resolvida com caminho e linha;
- a relação é direta entre implementações internas, e não apenas uma chamada HTTP observada;
- não é uma dependência que passa por pacote compartilhado identificado;
- a mensagem deixa claro que é uma revisão, não uma violação confirmada.

Exemplos de casos que podem merecer revisão: código de interface importando diretamente um módulo interno de acesso ao banco; servidor importando diretamente componentes visuais do frontend.

Não emitir quando o único indício for o nome da pasta ou um papel `unknown`/ambíguo.

### Critérios de aceite

- Relatório identifica dependências entre componentes e mantém evidências rastreáveis.
- Relações HTTP não são confundidas com imports internos.
- Fixtures negativas demonstram que pacote `shared` e componentes ambíguos não geram alertas indevidos.
- Nova verificação, se aprovada, usa `needs_review` e identificador `checkup.*` estável.

---

## Fase 10.3 — Novos diagnósticos de valor prático

**Objetivo:** aumentar a quantidade de problemas úteis detectados sem produzir alertas genéricos.

A implementação deve selecionar diagnósticos com base na qualidade das evidências. Não é obrigatório implementar todos os candidatos abaixo. A fase 10.0 deve definir os escolhidos após examinar o grafo real e as limitações do núcleo.

### Candidato A — Importação local não resolvida

Identificador sugerido: `checkup.unresolved_local_import`.

Passos:

1. Considerar primeiro imports literais relativos (`./` e `../`) que deveriam apontar para arquivo local.
2. Diferenciar destino inexistente de alias não compreendido, arquivo excluído, geração de código e importação dinâmica.
3. Usar configurações conhecidas (`tsconfig`, `baseUrl`, `paths` e workspaces) somente quando puderem ser interpretadas deterministicamente.
4. Incluir arquivo, linha, declaração observada e motivo da não resolução.
5. Marcar como `needs_review`; nunca afirmar que o arquivo está faltando quando a limitação pode ser do analisador.
6. Se o problema for somente a ausência de suporte a uma configuração, preferir `not_verified` e uma limitação explícita em vez de gerar um achado.

### Candidato B — Dependência suspeita entre componentes

Identificador sugerido: `checkup.component_boundary`.

Implementar conforme a fase 10.2, com foco em dependências internas diretas que cruzem fronteiras prováveis de frontend, backend e infraestrutura.

### Candidato C — Concentração no nível de componente

Identificador sugerido: `checkup.component_concentration`.

Passos:

1. Primeiro verificar se o atual `checkup.concentration` já responde à pergunta no nível de componente.
2. Se não responder, agregar as arestas resolvidas por componente, sem duplicar alertas de arquivo e componente para o mesmo fato.
3. Definir e justificar qualquer limite com fixtures e medições; não copiar automaticamente o limite atual de três arquivos.
4. Distinguir um componente de integração legítimo de um ponto de concentração que merece revisão.
5. Mostrar quantidade e exemplos, sem dizer que o componente é “ruim” ou “monolítico” apenas pelo número de dependências.

### Candidato D — Alcance a partir de pontos de entrada reconhecidos

Identificador sugerido: `checkup.unreachable_from_entrypoints` (somente se a fase de viabilidade aprovar).

É uma ideia de maior risco de falso positivo. Não implementar uma regra simplista baseada em “zero imports”.

Pré-requisitos mínimos:

1. Reconhecer pontos de entrada com evidência a partir de manifestos ou configurações suportadas.
2. Separar pontos de entrada de bibliotecas, plugins, rotas, comandos, testes e carregamento dinâmico.
3. Ter cobertura suficiente do grafo para o componente analisado.
4. Quando não houver ponto de entrada conhecido, retornar `not_verified`.
5. Quando houver incerteza sobre carregamento dinâmico, marcar a limitação e não chamar o arquivo de código morto.

### Regras de seleção

- Priorizar no máximo duas novas verificações principais nesta rodada, além do aperfeiçoamento de relações entre componentes.
- Cada verificação precisa ter pelo menos um caso positivo, vários negativos plausíveis e um caso ambíguo.
- Não implementar complexidade ciclomática por contagem textual de palavras-chave.
- Não implementar “arquivos grandes” como sinônimo de má arquitetura.
- Não criar uma verificação de segurança ou vulnerabilidade sem scanner e fontes apropriadas; isso está fora do escopo.
- Não duplicar `checkup.cycle`, `checkup.duplicated_block` ou `checkup.concentration` com nomes diferentes.

### Critérios de aceite

- Pelo menos duas novas capacidades de diagnóstico aprovadas na fase 10.0/10.3, se os dados suportarem isso.
- Cada uma tem ID estável, explicação, evidência, escopo e limitações.
- Falsos positivos conhecidos estão representados por fixtures negativas.
- Nenhum sinal sem contrato aparece como erro de conformidade.

---

## Fase 10.4 — Qualidade da resolução e cobertura das linguagens existentes

**Objetivo:** melhorar a confiabilidade do grafo nas linguagens que o Auditor já afirma analisar, antes de ampliar a lista de linguagens.

### Passo a passo

1. Revisar a matriz de cobertura atual em `docs/product/CAPABILITY_MATRIX.md` e os limites explicados em `docs/user/WHAT_IT_CHECKS.md`.
2. Priorizar problemas que prejudiquem diagnósticos da Etapa 10, não implementar suporte amplo por vaidade de cobertura.
3. Para TypeScript/JavaScript, avaliar suporte determinístico a `tsconfig.paths`, `baseUrl`, referências locais e workspaces npm. Começar com formas simples e documentadas.
4. Distinguir imports de pacotes externos, imports locais, aliases, imports dinâmicos e caminhos gerados.
5. Para Python, avaliar layouts de pacote comuns (`src/`, pacotes sem `src/` e imports relativos) sem assumir que o nome da distribuição pip representa o pacote importável.
6. Não anunciar suporte a Go apenas porque `go.mod` é lido. A análise de arquivos `.go` continua fora do escopo até existir parser/resolvedor, fixtures e critérios próprios.
7. Não adicionar nova dependência Rust sem comparar custo, manutenção, licenças, tamanho do binário e compatibilidade Windows.
8. Cada extensão de resolução precisa de fixture positiva, negativa e ambígua.
9. Atualizar a matriz para separar “manifesto detectado” de “código analisado”.
10. Medir se a nova resolução aumenta a cobertura real sem associar falsamente imports externos a módulos internos.

### Sugestão

É preferível resolver bem aliases e workspaces usados em projetos reais do que anunciar mais linguagens com cobertura superficial.

### Critérios de aceite

- Novos casos suportados têm comportamento reproduzível e documentado.
- Ambiguidades continuam explícitas.
- A contagem das fixtures antigas permanece estável, salvo mudança intencional documentada.
- A matriz de capacidades não promete algo que o núcleo não executa.

---

## Fase 10.5 — Relatório orientado a decisão e linguagem acessível

**Objetivo:** transformar os novos diagnósticos em informações que uma pessoa iniciante consiga compreender e utilizar.

### Passo a passo

1. Revisar os textos atuais de todas as verificações do check-up, não apenas os novos achados.
2. Para cada resultado, mostrar em ordem: resumo simples, por que merece atenção, evidência, próximo passo e limite da análise.
3. Evitar termos como “aresta”, “grafo”, “fan-in”, “fan-out”, “grau do nó”, “SCC” e “acoplamento” como texto principal. Quando forem necessários, explicar em detalhes técnicos recolhidos.
4. Trocar frases que soem definitivas por formulações proporcionais à evidência: “encontramos uma possível ligação direta” em vez de “a arquitetura está errada”.
5. Distinguir visualmente “não encontrou”, “precisa de revisão” e “não conseguiu verificar”.
6. Mostrar cobertura e limitações perto do resumo; não esconder que parte dos arquivos pode não ter sido analisada.
7. Organizar resultados por prioridade prática, sem usar uma nota geral de qualidade.
8. Evitar repetir a mesma informação em status, título, categoria e resumo.
9. Deixar detalhes técnicos e evidências extensas recolhidos, mas acessíveis.
10. Atualizar textos copiáveis para IA somente para incluir contexto mais preciso; não enviar nada automaticamente.

### Exemplo de comunicação desejada

> **A interface parece acessar uma parte interna do servidor diretamente.**  
> Encontramos uma importação que sai do frontend e aponta para um arquivo dentro do backend. Isso pode dificultar a separação entre as duas partes. Confira se essa dependência deveria passar por uma API ou por um pacote compartilhado. O Auditor não sabe se a decisão foi intencional.

O exemplo é ilustrativo. A mensagem real só pode ser gerada quando houver evidência correspondente.

### Critérios de aceite

- Todos os diagnósticos novos possuem explicação acessível e orientação segura.
- Estados “não encontrou” e “não conseguiu verificar” não são confundidos.
- O relatório não afirma que o projeto está bom ou ruim como um todo.
- Textos técnicos permanecem disponíveis nos detalhes.

---

## Fase 10.6 — Integração entre núcleo, CLI, desktop e VS Code

**Objetivo:** fazer as novas capacidades aparecerem de forma consistente em todos os meios de uso.

### Passo a passo

1. Manter toda a lógica de análise no `auditor-core`.
2. Atualizar os relatórios texto, Markdown e JSON no núcleo.
3. Atualizar a visualização desktop em `CheckupPanel.tsx` e `checkupView.ts`, sem reproduzir a lógica de diagnóstico no React.
4. Atualizar o modelo da extensão para converter os novos resultados em mensagens apropriadas; não criar novos diagnósticos por heurística TypeScript da extensão.
5. Evitar inundar o painel Problems com todos os sinais exploratórios. Usar o canal de saída para resumo e diagnósticos navegáveis somente quando fizer sentido.
6. Preservar abertura do arquivo e linha de evidência quando existirem.
7. Garantir que ocultar diagnósticos na extensão não apague nem altere o relatório original.
8. Testar o mesmo projeto e comparar os resultados do núcleo, CLI, desktop e extensão.
9. Atualizar testes unitários, integração, conversão do relatório e E2E necessários.

### Critérios de aceite

- Mesmas verificações e mesmos IDs em todas as superfícies.
- Nenhuma regra duplicada na interface.
- CLI e JSON mantêm comportamento compatível com consumidores existentes.
- Desktop apresenta os novos estados sem poluição visual.
- Extensão não gera alertas duplicados nem notifica cada item de revisão individualmente sem necessidade.

---

## Fase 10.7 — Fixtures, precisão, desempenho e validação humana

**Objetivo:** provar que o Auditor encontrou algo real e não apenas aumentou o volume de mensagens.

### Passo a passo

1. Preservar as 12 fixtures de referência da Etapa 9.
2. Criar fixtures específicas para cada nova verificação, sem misturar todos os casos em um único projeto.
3. Para cada verificação, cobrir:
   - positivo verdadeiro;
   - negativo verdadeiro;
   - caso ambíguo;
   - caminho não resolvido;
   - projeto com código gerado ou excluído;
   - caso de dependência compartilhada legítima, quando aplicável.
4. Verificar estabilidade dos IDs e da ordenação entre execuções.
5. Medir falsos positivos e falsos negativos conhecidos. Não publicar percentual sem denominador e conjunto de casos visível.
6. Comparar os resultados com a baseline da fase 10.0.
7. Medir tempo e memória em projetos pequenos, médios e grandes disponíveis. Investigar regressões antes de aceitar a fase.
8. Executar os testes da CLI, desktop e extensão e a suíte E2E compatível.
9. Fazer um piloto com pessoas que não sejam desenvolvedoras experientes, preferencialmente pessoas que estejam aprendendo programação com IA.
10. No piloto, pedir que cada pessoa explique o problema com as próprias palavras e diga qual seria o próximo passo. Não ensinar a resposta antes da avaliação.
11. Registrar quantidade de participantes, tarefas, respostas, dificuldades e alterações feitas. Não afirmar significância estatística em amostra pequena.

### Sugestão de validação humana

Como meta prática inicial, buscar que pelo menos quatro de cinco participantes consigam explicar corretamente um diagnóstico prioritário e identificar uma ação segura para investigá-lo. Tratar isso como um sinal de usabilidade, não como prova estatística definitiva.

### Critérios de aceite

- Nenhuma fixture negativa gera achado indevido para os casos cobertos.
- Casos ambíguos aparecem como revisão ou limitação, não como violação.
- Relatórios são determinísticos.
- Sem regressão grave de tempo ou memória em relação à baseline.
- O piloto e suas limitações estão documentados com dados reais.

---

## Fase 10.8 — Documentação, fechamento e candidata

**Objetivo:** concluir a etapa com documentação verdadeira, compatibilidade verificada e uma entrega reproduzível.

### Passo a passo

1. Atualizar `docs/product/CAPABILITY_MATRIX.md` com cada verificação, idioma suportado, pré-requisito, evidência e limitação.
2. Atualizar `docs/user/WHAT_IT_CHECKS.md` para explicar o que o check-up encontra e o que ainda não consegue avaliar.
3. Atualizar o guia do usuário apenas onde houver alteração no fluxo ou na interpretação dos resultados.
4. Atualizar `README.md` somente se houver mudança importante que mereça entrar na apresentação rápida do produto. Não transformar o README em changelog ou documentação técnica.
5. Atualizar `CHANGELOG.md` e `docs/ROADMAP.md`, distinguindo a Etapa 10 nova da Etapa 10 histórica.
6. Criar `docs/validation/etapa-10/fechamento.md` com baseline, fases, decisões, testes, resultados, limitações e itens adiados.
7. Confirmar que os documentos antigos e decisões anteriores continuam coerentes.
8. Conferir todos os manifestos de versão com `node scripts/check-version.mjs`.
9. Se for preparar nova candidata, definir o bump correto a partir do estado real dos manifestos e do release publicado. Não assumir que a RC4 foi publicada.
10. Executar CI e validar os artefatos antes de propor publicação. Criar tag/release somente com autorização explícita.

### Critérios de aceite

- Matriz de capacidade e documentação refletem exatamente o código.
- Roadmap não contém estados contraditórios.
- Fechamento registra o que foi concluído e o que foi adiado.
- Todos os testes obrigatórios passam ou têm falha explicada e aceita.
- Nenhuma publicação é feita sem aprovação explícita.

---

# 4. Lista priorizada de sugestões

Esta lista orienta decisões durante a etapa; não significa que todos os itens devam ser implementados.

| Prioridade | Sugestão | Motivo | Recomendação |
|---|---|---|---|
| Alta | Dependências diretas entre componentes frontend/backend | Ataca uma limitação visível e pode revelar fronteiras frágeis | Implementar com papel de componente de alta confiança e evidência de import. |
| Alta | Imports locais não resolvidos | Expõe falhas ou lacunas que reduzem a confiança da auditoria | Distinguir arquivo ausente de alias/configuração não suportada. |
| Alta | Melhorar a visão agregada por componente | O usuário precisa entender como as partes do sistema se relacionam | Agregar o grafo existente, sem duplicar análise. |
| Média | Concentração no nível de componente | Complementa a concentração atual no nível de arquivo | Só implementar se trouxer informação diferente da verificação atual. |
| Média | Alcance a partir de pontos de entrada | Pode revelar partes desconectadas ou possivelmente não utilizadas | Exigir detecção confiável de entrypoints e cobertura suficiente. |
| Média | Sinais entre responsabilidades convencionais (`domain`, `core`, `infrastructure`) | Pode ajudar a explicar estrutura provável | Mostrar somente hipótese; nunca declarar violação sem contrato. |
| Baixa nesta etapa | Complexidade ciclomática | Exige parser e critérios por linguagem para ser confiável | Não estimar por contagem textual. Avaliar em etapa própria. |
| Baixa nesta etapa | Sugestões automáticas de refatoração | Alto risco de recomendar mudança errada sem contexto | Deixar para etapa com IA, revisão humana e contexto documental. |
| Fora do escopo | Scanner de vulnerabilidades e CVEs | Exige fontes, atualização e política próprias | Planejar separadamente; não simular segurança com heurísticas estruturais. |
| Fora do escopo | IA analisando o repositório inteiro | Ainda não há necessidade de acoplar IA ao motor | Manter para etapa futura depois de fortalecer os dados determinísticos. |

---

# 5. O que não deve ser feito na Etapa 10

- Não integrar um LLM ao núcleo.
- Não enviar código, documentação ou caminhos privados para APIs externas.
- Não criar uma nota geral de qualidade do projeto.
- Não chamar módulos sem importadores de “código morto” sem análise de pontos de entrada e carregamento dinâmico.
- Não interpretar nomes de pastas como arquitetura aprovada.
- Não criar alertas de violação sem `auditor.toml` aprovado.
- Não adicionar linguagens apenas para aumentar a lista de extensões detectadas.
- Não adicionar regras diretamente em React, CLI ou VS Code.
- Não alterar IDs já publicados sem plano de compatibilidade.
- Não aumentar a versão, criar tag ou publicar release automaticamente.
- Não refatorar módulos inteiros sem necessidade demonstrada pela implementação.

---

# 6. Definição de pronto da Etapa 10

A Etapa 10 (nova fase) só pode ser considerada concluída quando todos os pontos abaixo forem verdadeiros:

- [ ] A baseline anterior à implementação está registrada e reproduzível.
- [ ] O check-up analisa relações entre componentes com evidências rastreáveis.
- [ ] Pelo menos duas melhorias de diagnóstico de alto valor foram aprovadas e implementadas; caso a evidência não sustente duas, registrar a justificativa e não forçar alertas artificiais.
- [ ] Novas verificações são conservadoras, determinísticas e independentes de contrato.
- [ ] As 12 regras de conformidade e os contratos v1/v2/v3 continuam compatíveis.
- [ ] O relatório diferencia ausência de achados, necessidade de revisão e impossibilidade de verificar.
- [ ] As explicações são compreensíveis para usuários iniciantes e incluem um próximo passo seguro.
- [ ] CLI, desktop e VS Code apresentam resultados consistentes.
- [ ] Fixtures positivas, negativas e ambíguas cobrem os diagnósticos adicionados.
- [ ] Desempenho e limitações estão documentados.
- [ ] Validação humana foi realizada ou a pendência foi explicitamente registrada, sem inventar métricas.
- [ ] Documentação, roadmap, changelog e fechamento foram atualizados.
- [ ] CI e verificações exigidas estão verdes, ou qualquer exceção está documentada e aprovada.
- [ ] Nenhuma publicação foi feita sem autorização explícita.

---

# 7. Orientação final para o OpenCode

Trate este documento como plano de trabalho, não como autorização para implementar todas as sugestões de uma vez.

Comece exclusivamente pela **Fase 10.0**. Inspecione o estado real do repositório, valide a baseline e apresente o inventário de capacidades, limitações e propostas priorizadas. Não altere código de produção nessa primeira fase.

Depois da aprovação da 10.0, execute uma fase por vez. Antes de cada implementação, informe quais arquivos serão afetados, qual comportamento muda, quais riscos existem e como será testado. Preserve as decisões e IDs existentes. Se a inspeção mostrar que uma sugestão já está implementada, não a reimplemente: documente a evidência e avance para a lacuna seguinte.

O resultado esperado não é um relatório maior. É um Auditor que encontre situações relevantes, prove por que está chamando atenção para elas e ajude uma pessoa que está aprendendo a decidir o que investigar em seguida.
