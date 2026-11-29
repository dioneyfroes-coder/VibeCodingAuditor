# Etapa 8 — Auditoria útil e experiência acessível

**Status:** concluída em 29/11/2026 **com ressalva** — decisão `E8.7`; piloto com pessoas iniciantes pendente<br>
**Base da análise:** `VibeCodingAuditor-main(1).zip`, versão declarada `0.6.0-rc.2`<br>
**Objetivo central:** fazer o Vibe Coding Auditor entregar diagnósticos que uma pessoa sem formação em programação consiga entender e usar, sem perder precisão técnica nem transformar o produto em um amontoado de verificações superficiais.

> **Fechamento em 29/11/2026:** as fases 8.0 a 8.6 foram implementadas, testadas e publicadas em `main`. A fase 8.7 foi encerrada com validação manual feita **somente pelo desenvolvedor**, sem participantes iniciantes; por isso as metas de 80% de compreensão **não foram medidas** e não são afirmadas. Nenhuma tag ou release foi publicada nesta etapa: a versão oficial continua `0.6.0-rc.2`, e o instalador NSIS gerado localmente não é assinado nem é release oficial. Evidência em [docs/validation/etapa-8/8.7.md](docs/validation/etapa-8/8.7.md), [docs/ROADMAP.md](docs/ROADMAP.md), [docs/DECISIONS.md](docs/DECISIONS.md) (`E8.7`) e [CHANGELOG.md](CHANGELOG.md).

---

## 1. Diagnóstico que motiva a etapa

A base técnica evoluiu consideravelmente: o projeto tem núcleo Rust, CLI, desktop Tauri/React, extensão VS Code, descoberta sem contrato, contrato arquitetural v3, histórico SQLite, relatórios estruturados, testes automatizados e distribuição Windows.

O gargalo atual deixou de ser principalmente empacotamento ou infraestrutura. O problema agora é **valor percebido e utilidade da auditoria**.

### 1.1 O que o auditor verifica hoje

O motor possui 12 identificadores de regras:

- Dependências não permitidas por módulo, camada, domínio ou regra personalizada.
- Dependências que não puderam ser resolvidas com segurança.
- Ciclos entre módulos.
- Arquivos fora dos módulos declarados ou associados a mais de um módulo.
- Módulos declarados sem arquivos correspondentes ou sem ligações identificadas.
- Concentração de dependências em um módulo.
- Linhas idênticas em arquivos diferentes.

Essas regras são úteis, mas representam principalmente **conformidade arquitetural e alguns sinais estruturais**. Não equivalem a uma revisão geral da qualidade ou da correção de um projeto.

Limites observados no código:

- A conformidade arquitetural depende de um `auditor.toml` definido pelo usuário.
- Sem contrato, o fluxo atual é descoberta: observa estrutura e relações, mas não classifica essas observações como violações.
- A verificação de duplicação compara linhas idênticas com pelo menos 40 caracteres; não identifica, de forma geral, blocos semelhantes ou lógica duplicada.
- `module.unreferenced` significa que o módulo não tem ligações resolvidas no grafo analisado. Isso não prova que suas funções sejam código morto.
- A análise de relações no código-fonte cobre Rust, Python e TypeScript/JavaScript. O leitor reconhece `package.json`, `pyproject.toml` e `go.mod`, mas arquivos `.go` continuam sem analisador de código.
- O programa não executa o projeto, não testa o comportamento da aplicação e não comprova que a lógica de negócio esteja correta.

A descoberta sem contrato é uma decisão correta do ponto de vista de segurança: o auditor não deve inventar a arquitetura desejada. Entretanto, para um iniciante, uma descoberta sem problemas classificados pode parecer uma auditoria vazia. A nova etapa deve resolver essa lacuna sem confundir observação com violação.

### 1.2 O que falta nos diagnósticos

O tipo `Finding` já contém título, mensagem, caminho, linha, evidência, expectativa, sugestão e confiança. Ainda faltam informações orientadas à decisão do usuário:

- Explicação em linguagem comum.
- Por que o item merece atenção.
- Consequência provável, sem exagerar o risco.
- Próxima ação concreta, preferencialmente em passos curtos.
- Distinção clara entre problema comprovado, suspeita e informação insuficiente.
- Explicação do que o auditor conseguiu e não conseguiu verificar.

A interface desktop ainda apresenta os resultados a partir dos conceitos internos do motor: arquivos, módulos, pacotes, ligações, severidade e tipo de regra. Os detalhes técnicos ficam recolhidos em alguns pontos, mas a primeira camada continua exigindo familiaridade com esses termos.

A extensão VS Code também transforma um achado em uma mensagem extensa contendo evidência, expectativa e sugestão no mesmo diagnóstico. Isso é rastreável, mas não é a melhor primeira explicação para um usuário iniciante.

### 1.3 O problema do README

O `README.md` da cópia analisada tem aproximadamente 340 linhas e 61 mil caracteres. Ele mistura apresentação, histórico de etapas, decisões, comandos de desenvolvimento, explicações internas do contrato, resultados de testes, execuções de CI, instruções de assinatura e detalhes de distribuição.

Além de longo, contém informações desatualizadas ou contraditórias com a Etapa 7 e o `CHANGELOG.md`, incluindo referências a artefatos `0.6.0-rc.1`, afirmações antigas sobre assinatura do instalador, atualização e limpeza durante a desinstalação.

O README deve ser uma página de entrada para o projeto. A documentação aprofundada deve permanecer em `docs/` e ser acessada por links claros.

### 1.4 Risco de manutenção

Alguns pontos de entrada da aplicação estão muito concentrados: `App.tsx` tem aproximadamente 916 linhas e `BuilderWizard.tsx`, 1.033. No núcleo, `analysis/mod.rs`, `rules/mod.rs`, `report/mod.rs` e `audit.rs` também são arquivos grandes.

Isso não exige uma reescrita geral. Porém, uma reformulação da experiência será mais segura se os componentes de interface forem separados por responsabilidade enquanto forem modificados, sem duplicar as regras do núcleo.

### 1.5 Validação existente e lacuna

A Etapa 7 registra uma suíte técnica extensa, incluindo testes Rust, testes de interface, CLI E2E, extensão E2E, desktop E2E e pipeline de release. Esses testes dão confiança à implementação e à distribuição.

Não encontrei nesta cópia uma validação estruturada com pessoas que não programam ou que dependem de IA para desenvolver. Testes de código não demonstram, por si só, que essas pessoas entendem os resultados e sabem o que fazer depois.

---

## 2. Direção do produto

### 2.1 Posicionamento proposto

O Vibe Coding Auditor deve ser apresentado como:

> Uma ferramenta local que examina a estrutura de um projeto, encontra riscos e inconsistências que consegue comprovar, explica o que significam e orienta o próximo passo. Foi pensada também para quem cria software com ajuda de IA e ainda está aprendendo programação.

O produto não deve prometer detectar todo bug, garantir segurança ou substituir testes, revisão humana e ferramentas especializadas.

### 2.2 Dois tipos de verificação, claramente separados

A etapa deve definir e implementar uma distinção explícita entre:

**Análise geral / check-up rápido**

- Deve ser útil mesmo quando o projeto ainda não tem `auditor.toml`.
- Deve executar apenas verificações que não dependam de uma arquitetura desejada previamente declarada.
- Deve separar problemas comprováveis, pontos de atenção e itens que não puderam ser analisados.
- Deve continuar informando que a conformidade com uma arquitetura pretendida ainda não foi verificada.

**Auditoria de arquitetura**

- Usa um `auditor.toml` aprovado pelo usuário.
- Compara a estrutura observada com as regras que o usuário declarou.
- Mantém as regras atuais de módulos, camadas, domínios, dependências, exceções e limitações.
- Nunca transforma automaticamente a arquitetura encontrada em arquitetura aprovada.

A descoberta atual continua existindo como uma etapa informativa. A nova análise geral não deve reclassificar observações de descoberta como violações de contrato.

A representação técnica final — novo modo, seções aditivas no relatório ou composição dos dois relatórios — deve ser decidida na fase 8.0 e registrada antes de alterar o schema.

### 2.3 Princípios obrigatórios

1. **Linguagem simples primeiro; detalhes técnicos sob demanda.** Não remover precisão, mas não exigir conhecimento prévio para entender o primeiro resumo.
2. **Evidência antes de conclusão.** Todo diagnóstico precisa indicar o que foi observado e onde.
3. **Incerteza explícita.** O auditor deve dizer quando não sabe, quando a cobertura é parcial e quando algo exige decisão humana.
4. **Sem nota mágica.** Não criar uma pontuação geral de qualidade sem metodologia validada e explicação verificável.
5. **Sem correção silenciosa.** Nenhum arquivo, contrato ou dependência pode ser alterado sem autorização explícita.
6. **Núcleo determinístico.** Regras e classificação técnica continuam no Rust; a interface apenas apresenta os resultados.
7. **IA como apoio, não como autoridade.** A IA pode ajudar a explicar e propor caminhos, mas não decide se uma regra foi violada nem aprova arquitetura.
8. **Privacidade local por padrão.** Nenhum código deve ser enviado automaticamente a serviços externos.
9. **Cobertura honesta.** Arquivos sem analisador, imports dinâmicos, ambiguidades e outras limitações precisam aparecer de forma compreensível.
10. **Não inflar o escopo.** Cada novo tipo de auditoria precisa provar utilidade e controlar falsos positivos.

---

# 3. Fases da Etapa 8

## 8.0 — Redefinição do escopo e baseline de utilidade

**Objetivo:** decidir com precisão o que o produto promete auditar antes de aumentar o número de regras ou redesenhar telas.

### Trabalho

- Documentar as capacidades reais atuais, regra por regra, incluindo pré-requisitos, evidência necessária, limitações e linguagens cobertas.
- Separar verificações independentes de contrato das que exigem `auditor.toml`.
- Definir quais perguntas o produto deve responder para alguém que não programa:
  - Meu projeto tem problemas estruturais visíveis?
  - Quais são os três pontos que merecem atenção primeiro?
  - O que cada ponto significa?
  - O que pode acontecer se eu ignorar?
  - Como posso pedir ajuda à IA sem perder o contexto?
  - O que o auditor não conseguiu verificar?
- Definir o fluxo principal de uma pessoa que abre o projeto pela primeira vez e não conhece arquitetura de software.
- Selecionar projetos de referência para medir o comportamento: projeto simples, projeto com problemas intencionais, projeto criado com auxílio de IA e projeto com mais de uma linguagem.
- Registrar um baseline de resultados: quantidade de achados, cobertura, ambiguidades, falsos positivos conhecidos e tempo necessário para compreender o relatório.
- Decidir a arquitetura do relatório sem contrato, preservando compatibilidade com CLI, desktop, extensão e histórico.

### Entregáveis

- `docs/product/PRODUCT_SCOPE.md`: o que o produto verifica e o que não verifica.
- `docs/product/USER_JOURNEYS.md`: jornadas principais, com foco em iniciantes.
- Matriz de capacidades atuais e futuras por linguagem, regra e necessidade de contrato.
- Decisão registrada em `docs/DECISIONS.md` sobre a separação entre check-up rápido, descoberta e conformidade arquitetural.

### Critérios de aceite

- Nenhuma capacidade é anunciada sem suporte no código.
- Está explícito o que funciona sem `auditor.toml` e o que depende dele.
- A proposta não confunde ausência de evidência com ausência de problema.
- O schema e as compatibilidades afetadas foram identificados antes de começar a implementação.

## 8.1 — README como apresentação e reorganização documental

**Objetivo:** transformar o README em uma entrada rápida e confiável, não em uma cópia da documentação interna.

### Novo conteúdo do README

Manter somente:

1. Nome e descrição curta, em linguagem comum.
2. Qual problema o Vibe Coding Auditor resolve e para quem foi feito.
3. O que ele consegue verificar atualmente.
4. O que ele ainda não consegue verificar, em poucas linhas.
5. Como instalar ou baixar a versão atual.
6. Um início rápido com o fluxo mais simples.
7. Links para a documentação aprofundada.
8. Estado da versão publicada, sem diário de etapas ou números internos de CI.

### Conteúdo a retirar do README e realocar

- Ambiente de desenvolvimento e comandos de compilação: `docs/development/DEVELOPMENT.md`.
- Instalação, atualização, assinatura, hashes e solução de problemas: `docs/user/INSTALLATION.md` e `docs/user/TROUBLESHOOTING.md`.
- Como executar uma análise e interpretar resultados: `docs/user/USER_GUIDE.md`.
- Cobertura real, regras e limitações por linguagem: `docs/user/WHAT_IT_CHECKS.md`.
- Arquitetura, contrato, formatos internos e detalhes de implementação: manter em `docs/architecture/`.
- Decisões, roadmap e relatórios de validação: manter em seus locais atuais.
- Histórico de versões: manter em `CHANGELOG.md` e nas notas de release.

Os arquivos novos devem ser criados apenas quando houver conteúdo real para eles. Não criar documentação duplicada só para aumentar a quantidade de arquivos.

### Critérios de aceite

- README curto, escaneável e compreensível sem conhecimento de Rust, Tauri, TOML ou arquitetura de software.
- Não contém etapas de desenvolvimento, logs de CI, contagens de testes, segredos, detalhes de assinatura ou comandos internos de manutenção.
- Não contém instruções contraditórias ou versões antigas.
- Todos os links foram verificados.
- A documentação aprofundada continua acessível por links, sem perder informações úteis.

## 8.2 — Diagnóstico explicável e modelo de achados orientado a pessoas

**Objetivo:** fazer cada achado responder não só o que o motor detectou, mas o que aquilo significa e o que a pessoa pode fazer.

### Estrutura conceitual de cada achado

Preservar os campos técnicos existentes e adicionar uma camada de explicação estruturada, com nomes finais definidos na implementação:

- **Título simples:** descreve o problema sem depender de jargão.
- **O que encontramos:** resumo do fato observado.
- **O que isso significa:** explicação curta em linguagem comum.
- **Por que merece atenção:** consequência possível, sem afirmar impactos que não foram demonstrados.
- **O que fazer agora:** uma ação concreta ou uma sequência curta de passos.
- **Quando revisar antes de mudar:** casos em que o comportamento pode ser intencional.
- **Onde encontramos:** arquivo, linha e evidência técnica.
- **Detalhes técnicos:** regra, módulos, direção da dependência, contrato envolvido e demais informações atuais.

### Semântica e classificação

- Manter `error`, `warning`, `info` e `needs_review` como classificações técnicas estáveis, salvo decisão de migração justificada.
- Não tratar `needs_review` como erro confirmado.
- Não confundir severidade com prioridade. Uma situação pode ser tecnicamente comprovada e ter baixo impacto prático.
- Não adicionar pontuação de risco, confiança numérica ou prioridade automática sem critérios demonstráveis.
- Para heurísticas novas, registrar a evidência e o limite da inferência.
- Preparar explicações consistentes para todos os 12 identificadores atuais antes de ampliar o catálogo.

### Compatibilidade

- Preservar `rule_id` e os identificadores estáveis dos achados.
- Planejar campos aditivos, versão do schema e comportamento com relatórios antigos.
- Verificar como os dados são serializados e guardados no histórico SQLite antes de alterar modelos.
- A interface não pode reconstruir ou reinterpretar regras; as explicações devem vir de dados produzidos pelo núcleo ou de catálogos de apresentação sem lógica de auditoria.
- Manter JSON adequado para automação, sem substituir dados técnicos por textos destinados somente à interface.

### Critérios de aceite

- Cada regra atual tem explicação simples, impacto plausível, evidência e próximo passo.
- Uma pessoa iniciante consegue diferenciar erro confirmado, aviso e item que exige revisão.
- Nenhum texto afirma que o projeto está inseguro, quebrado ou incorreto sem evidência suficiente.
- Relatórios antigos continuam legíveis ou têm migração explícita e testada.

## 8.3 — Nova experiência desktop e Architecture Builder acessível

**Objetivo:** organizar a aplicação a partir das tarefas do usuário, e não das partes internas do motor.

### Fluxo principal proposto

1. **Escolher projeto:** selecionar uma pasta e explicar em uma frase o que será analisado.
2. **Análise inicial:** permitir um check-up útil sem exigir que a pessoa conheça `auditor.toml`.
3. **Resumo:** mostrar o estado geral da análise, os pontos mais importantes e a cobertura.
4. **Entender os achados:** abrir cada item com explicação simples primeiro e detalhes técnicos depois.
5. **Definir arquitetura, quando fizer sentido:** oferecer o assistente como próximo passo, não como barreira para a primeira análise.
6. **Reanalisar:** mostrar o que mudou desde a execução anterior.

### Resumo inicial

A primeira tela de resultado deve priorizar:

- O que foi verificado.
- Quantos problemas comprovados foram encontrados.
- Quantos pontos precisam de revisão humana.
- O que não pôde ser analisado.
- Os três itens mais importantes para começar, quando existir critério confiável de ordenação.
- Próxima ação sugerida.

Evitar exibir como informação principal a quantidade de arestas, pacotes, módulos ou identificadores de regra. Esses números podem permanecer em detalhes técnicos.

Não criar um selo genérico de “projeto saudável” nem uma nota de 0 a 100 sem validação metodológica.

### Linguagem e apresentação

- Substituir jargões na camada principal por explicações curtas. Exemplo: apresentar “uma parte do projeto depende de outra de um jeito que pode dificultar mudanças” antes de mostrar “dependência entre camadas”.
- Usar termos técnicos quando forem necessários, sempre acompanhados de explicação acessível na primeira ocorrência.
- Separar visualmente “Encontramos”, “Precisa de atenção” e “Não conseguimos verificar”.
- Deixar caminho, linha, regra, evidência bruta e configuração do contrato em uma seção “Detalhes técnicos”.
- Manter navegação por teclado, foco visível, contraste e rótulos acessíveis.
- Não esconder limitações de cobertura em áreas difíceis de encontrar.

### Architecture Builder

- Começar com perguntas sobre o projeto e sua intenção, não com uma tela cheia de campos de módulos, camadas, domínios e dependências.
- Oferecer opções explicadas em linguagem simples e somente para modelos que o núcleo realmente suporte.
- Incluir uma opção equivalente a “Não sei; quero começar com algo simples”.
- Permitir avançar com uma proposta inicial e revisar os detalhes depois.
- Mostrar exemplos concretos do que cada escolha muda.
- Manter descoberta, proposta e aprovação como ações distintas.
- Preservar o diff e a confirmação separada antes de gravar `auditor.toml`.
- Não transformar a arquitetura encontrada em arquitetura aprovada automaticamente.

### Organização do código de interface

Ao redesenhar, decompor `App.tsx` e `BuilderWizard.tsx` em componentes e modelos de apresentação por responsabilidade. Separar, quando fizer sentido, seleção do projeto, resumo, lista de achados, detalhes, cobertura, mapa, histórico e fluxo do Builder.

Não reescrever todo o núcleo apenas por causa do tamanho dos arquivos. Refatorar `analysis`, `rules`, `report` e `audit` incrementalmente, conforme a expansão exigir.

### Critérios de aceite

- O primeiro check-up não exige que a pessoa conheça arquitetura de software.
- O resultado começa com explicações, não com métricas internas.
- O usuário consegue localizar evidências e abrir detalhes técnicos quando necessário.
- O Builder é compreensível sem conhecimento prévio de camadas e domínios.
- Nenhum contrato é criado ou alterado sem diff e confirmação explícita.
- Trocar de projeto não deixa resultados ou filtros do projeto anterior.

## 8.4 — Aumentar a utilidade real da auditoria

**Objetivo:** ampliar o que o produto consegue detectar, priorizando verificações concretas que funcionem mesmo sem contrato arquitetural.

Esta fase deve começar por uma matriz de valor, custo de implementação, cobertura por linguagem e risco de falso positivo. Não implementar todas as ideias de uma vez.

### 8.4.0 — Separar verificações independentes de contrato

Definir quais verificações podem ser executadas no check-up rápido e quais exigem arquitetura declarada.

Candidatas a avaliação independente de contrato:

- Ciclos de dependência identificáveis pela estrutura descoberta.
- Pontos de concentração ou acoplamento estrutural, apresentados como sinais para revisão e não como defeitos automáticos.
- Arquivos ou funções com complexidade ou tamanho excepcional, com limites configuráveis e explicação do contexto.
- Duplicação de blocos de código, indo além da comparação de uma única linha idêntica.
- Dependências declaradas que não parecem ser usadas, somente quando a resolução for confiável.
- Indícios de falta de testes ou de configuração de qualidade, apresentados como lacunas de verificação, não como prova de código defeituoso.

A lista final deve ser escolhida pelo valor demonstrado nos projetos de referência.

### 8.4.1 — Melhorar verificações estruturais atuais

- Revisar o significado e a utilidade de `module.concentration` e `module.unreferenced` para evitar que o nome sugira uma conclusão mais forte do que a análise permite.
- Evoluir a detecção de duplicação por etapas, medindo falsos positivos e custo de execução.
- Tornar ciclos e dependências relevantes visíveis na análise sem contrato, sem afirmar que violam uma arquitetura que ainda não foi definida.
- Melhorar a identificação de relações dinâmicas ou ambíguas somente quando houver método confiável; caso contrário, manter limitação explícita.

### 8.4.2 — Novas verificações de manutenção

Implementar primeiro um conjunto pequeno, com evidência local e explicação útil. Recomenda-se avaliar:

1. Complexidade e concentração em arquivos/funções, se a análise sintática da linguagem permitir medir isso com consistência.
2. Duplicação de blocos, com normalização conservadora e links para todos os trechos envolvidos.
3. Dependências declaradas sem uso e referências não resolvidas em manifests, sem confundir dependência externa com módulo interno.
4. Presença e organização básica de testes, lint e formatação, como recomendações de manutenção e não como violações universais.

Não classificar um arquivo grande, uma função longa ou ausência de testes como erro automático. Esses são sinais contextuais.

### 8.4.3 — Cobertura por linguagem

- Publicar uma matriz explícita: linguagem, tipos de import cobertos, recursos não cobertos, manifests reconhecidos e grau de confiança.
- Priorizar novas linguagens pela demanda real e pela capacidade de manter testes de regressão.
- Não anunciar suporte de código apenas porque o manifesto da linguagem é reconhecido.
- Exibir cobertura parcial em destaque no resumo para que o usuário não confunda “nenhum problema encontrado” com “todo o projeto foi analisado”.

### Fora do escopo automático desta fase

- Garantir correção lógica ou funcional do programa.
- Executar scripts, builds ou testes do projeto sem uma ação explícita e isolada do usuário.
- Declarar que o projeto é seguro sem um conjunto próprio de verificações de segurança.
- Consultar serviços externos para verificar vulnerabilidades ou versões sem uma decisão específica de produto, consentimento e política de privacidade.
- Gerar ou aplicar correções de código sem revisão e aprovação humana.

### Critérios de aceite

- Cada regra nova tem especificação, fixtures positivas e negativas, evidência e limitação documentada.
- O número de falsos positivos é medido em projetos de referência, não presumido.
- Verificações independentes de contrato funcionam sem `auditor.toml`.
- Verificações dependentes de contrato continuam exigindo contrato aprovado.
- O relatório distingue claramente “não encontrou”, “não conseguiu verificar” e “encontrou um problema”.

## 8.5 — Fluxo de aprendizagem com IA

**Objetivo:** ajudar quem desenvolve com IA a transformar um achado em uma conversa produtiva, sem obrigar o auditor a depender de um provedor de IA.

### Primeira implementação: integração por contexto copiável

- Adicionar ação “Copiar contexto para IA” em cada achado e, opcionalmente, no resumo completo.
- Gerar um prompt que inclua explicação simples, evidência, caminho/linha, regra técnica, limitações e o objetivo da correção.
- Pedir ao assistente externo que explique a causa, apresente opções e indique riscos antes de propor alterações.
- Instruir explicitamente a IA a não alterar arquivos nem remover regras sem autorização do usuário.
- Permitir revisar o conteúdo que será copiado.
- Incluir apenas o trecho mínimo necessário, nunca o projeto inteiro por padrão.
- Evitar copiar segredos: adicionar detecção/mascaramento conservador quando houver trechos de código e sempre permitir revisar o texto final.

### Integração direta futura

Uma conexão direta com um provedor de IA não é requisito para a primeira entrega. Ela exigiria decisão própria, configuração explícita, consentimento antes do envio, transparência sobre arquivos e trechos compartilhados e política de retenção.

O motor determinístico continua funcionando sem internet, sem chave de API e sem IA. A IA não pode aprovar a arquitetura, alterar severidades ou transformar uma hipótese em violação comprovada.

### Critérios de aceite

- O usuário consegue levar um achado para OpenCode, ChatGPT ou outra IA copiando um contexto útil.
- O prompt explica o problema e contém evidência suficiente para iniciar uma análise.
- Nenhum conteúdo é enviado automaticamente para fora da máquina.
- A ferramenta continua funcional sem qualquer serviço de IA.

## 8.6 — Consistência entre desktop, VS Code e CLI

**Objetivo:** apresentar o mesmo significado em todas as interfaces, adaptando o nível de detalhe ao contexto.

### Desktop

- Explicação simples como padrão.
- Detalhes técnicos expansíveis.
- Resumo de cobertura e limitações visível.
- Ações de copiar contexto e abrir evidência quando suportadas.

### VS Code

- Diagnóstico curto no painel Problems, com o problema em linguagem clara.
- Preservar regra, severidade, caminho e linha.
- Exibir explicação completa e evidência em canal/painel apropriado, evitando mensagens gigantes no editor.
- Manter o núcleo como fonte única dos achados.

### CLI

- Saída humana com resumo, prioridades explicadas, limitações e próximo passo.
- JSON completo e estável para integrações.
- Markdown adequado para compartilhar um relatório com uma pessoa ou uma IA.

### Critérios de aceite

- O mesmo achado tem a mesma conclusão e evidência nas três interfaces.
- Nenhuma interface implementa regras de auditoria próprias.
- JSON, histórico e contratos antigos continuam compatíveis ou possuem migração documentada.
- A extensão não despeja toda a estrutura técnica em uma única mensagem do Problems.

## 8.7 — Validação com usuários iniciantes e fechamento

**Objetivo:** provar que a nova experiência funciona para o público pretendido, e não apenas que compila.

**Resultado registrado:** a validação manual foi feita somente pelo desenvolvedor. Não houve participantes iniciantes, portanto os cenários, tarefas e percentuais abaixo permanecem como metas **não medidas**; o piloto segue pendente. Ver [docs/validation/etapa-8/8.7.md](docs/validation/etapa-8/8.7.md) e decisão `E8.7`.

### Cenários de validação

- Pessoa que nunca abriu o auditor e não conhece arquitetura de software.
- Pessoa que cria projetos com assistência frequente de IA.
- Projeto sem `auditor.toml`.
- Projeto com contrato e violações conhecidas.
- Projeto com cobertura parcial ou linguagem sem analisador.
- Projeto limpo, sem problemas estruturais conhecidos.

### Tarefas que o participante deve conseguir concluir

1. Selecionar uma pasta e iniciar uma análise.
2. Entender se foi executado check-up, descoberta ou conformidade arquitetural.
3. Explicar com suas próprias palavras um dos principais achados.
4. Distinguir um erro comprovado de algo que exige revisão.
5. Identificar o próximo passo e usar o contexto com uma IA, se desejar.
6. Perceber o que não foi analisado.

### Métricas sugeridas

- Pelo menos 80% dos participantes do teste piloto conseguem identificar o próximo passo sem explicação do desenvolvedor.
- Pelo menos 80% conseguem distinguir um erro confirmado de uma revisão necessária.
- 100% dos achados apresentados como violações têm evidência rastreável e regra aplicável.
- 100% das execuções mostram quando a cobertura é parcial ou insuficiente.
- Registrar falsos positivos e falsos negativos nos projetos controlados; não encerrar a etapa enquanto houver conclusões graves sem explicação ou evidência.

Os percentuais são metas iniciais para o piloto, não resultados presumidos. Ajustar a amostra e os critérios após a primeira rodada de testes.

### Fechamento técnico

- Atualizar testes Rust, desktop, CLI, extensão e E2E conforme os fluxos alterados.
- Verificar migrações do histórico e compatibilidade de relatórios.
- Executar `cargo fmt --all --check`, `cargo check --workspace --all-targets`, `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, testes/build da desktop e testes/empacotamento da extensão.
- Revalidar instalação e atualização Windows, sem publicar release antes da validação de usuário.
- Atualizar README, guia do usuário, `CHANGELOG.md`, `docs/ROADMAP.md` e decisões técnicas.
- Fechar a etapa somente com evidência dos testes e dos cenários de usabilidade.

---

## 4. Ordem recomendada de execução

1. **8.0 — Definir o produto e os dois tipos de verificação.** Evita desenvolver recursos que não resolvem a percepção de pouco valor.
2. **8.1 — Corrigir o README e organizar a documentação.** É uma melhoria rápida e remove informações conflitantes.
3. **8.2 — Criar diagnósticos realmente explicáveis.** Estabelece o contrato de dados que a interface usará.
4. **8.3 — Simplificar o desktop e o Builder.** Entrega a principal mudança perceptível ao usuário.
5. **8.4 — Ampliar o que pode ser auditado.** Primeiro check-up sem contrato; depois verificações adicionais com evidência.
6. **8.5 — Integrar o fluxo de aprendizagem com IA.** Começar pelo contexto copiável, sem envio automático.
7. **8.6 — Alinhar VS Code e CLI.** Evita que cada interface explique o mesmo achado de maneira diferente.
8. **8.7 — Testar com iniciantes e fechar a versão.** A etapa só termina quando a experiência for compreensível fora do ambiente de desenvolvimento.

A ordem é intencional: não vale adicionar dezenas de regras se o usuário não entende os resultados atuais. Também não vale polir somente a interface se, sem contrato, o auditor continuar sem oferecer um check-up útil.

---

## 5. Itens que não devem acontecer nesta etapa

- Reescrever o núcleo inteiro ou trocar Rust/Tauri/React sem motivo técnico comprovado.
- Transformar o auditor em um linter genérico que apenas acumula avisos.
- Criar nota geral de qualidade baseada em pesos arbitrários.
- Tratar todos os `needs_review` como problemas confirmados.
- Fazer a IA decidir regras arquiteturais ou alterar o código automaticamente.
- Enviar projetos a serviços externos por padrão.
- Anunciar suporte completo a uma linguagem com base apenas na leitura de seu manifesto.
- Remover evidência técnica para deixar o texto mais simples.
- Marcar como concluído com base somente em testes automatizados, sem validar compreensão humana.

## 6. Definição de pronto da Etapa 8

A etapa poderá ser considerada concluída quando:

- O README for uma apresentação curta, atual e coerente.
- Uma pessoa iniciante conseguir executar uma primeira análise sem precisar configurar arquitetura antes de receber qualquer resultado útil.
- A diferença entre check-up rápido, descoberta e conformidade estiver explícita.
- Os achados explicarem significado, impacto possível, evidência e próximo passo em linguagem acessível.
- O conjunto de verificações tiver evoluído com critérios claros e falsos positivos medidos.
- A pessoa conseguir compartilhar um contexto confiável com uma IA sem envio automático de código.
- Desktop, VS Code e CLI mantiverem paridade de significado.
- A etapa tiver sido validada com pessoas do público pretendido.
- Documentação, testes, histórico e release estiverem coerentes com a implementação real.

**Registro de fechamento (29/11/2026):** os itens técnicos foram concluídos nas fases 8.0–8.6 e verificados com suíte automatizada verde. O item “A etapa tiver sido validada com pessoas do público pretendido” **não foi satisfeito**: não houve piloto com iniciantes e os percentuais sugeridos não foram medidos. Quanto ao último item, nenhuma tag ou release nova foi publicada; a release oficial `0.6.0-rc.2` permanece a da Etapa 7, e a documentação da Etapa 8 registra essa distinção. Por decisão explícita do usuário (`E8.7`), a Etapa 8 foi encerrada **com ressalva**, com o piloto mantido como pendência.

---

## 7. Arquivos e áreas de referência inspecionados

- `README.md`
- `AGENTS.md`
- `CHANGELOG.md`
- `docs/ROADMAP.md`
- `docs/DECISIONS.md`
- `docs/validation/etapa-6/`
- `docs/validation/etapa-7/`
- `crates/auditor-core/src/findings/mod.rs`
- `crates/auditor-core/src/rules/mod.rs`
- `crates/auditor-core/src/analysis/mod.rs`
- `crates/auditor-core/src/analysis/python.rs`
- `crates/auditor-core/src/analysis/typescript.rs`
- `crates/auditor-core/src/discovery/`
- `crates/auditor-core/src/report/mod.rs`
- `crates/auditor-core/src/audit.rs`
- `apps/desktop/src/App.tsx`
- `apps/desktop/src/BuilderWizard.tsx`
- `apps/desktop/src/reportView.ts`
- `extensions/vscode/src/model.ts`
- `crates/auditor-cli/src/main.rs`

**Observação sobre a análise:** este plano foi produzido por inspeção estática da cópia ZIP enviada. Os testes e builds registrados nos documentos da Etapa 7 foram consultados como histórico; não foram executados novamente nesta análise.
