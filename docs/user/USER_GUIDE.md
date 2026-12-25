# Guia do usuário

Este guia mostra como executar uma análise e interpretar o resultado. A ferramenta lê arquivos; ela não executa o projeto e não altera o que está sendo analisado.

## Primeira análise

1. Abra a aplicação desktop e escolha uma pasta.
2. Clique em **Check-up rápido** para ver sinais observáveis sem contrato, ou em **Auditar / descobrir** para inventariar ou comparar com o contrato.
3. Leia o resumo: ele informa o modo da execução, quantos problemas foram encontrados, quantos pontos precisam de revisão e o que não pôde ser analisado. Se a cobertura for parcial, há um aviso em destaque: “nenhum problema encontrado” vale somente para os arquivos analisados.
4. Abra um item da lista. A explicação vem primeiro; caminho, linha, regra e evidência ficam em **Detalhes técnicos**.
5. Registre a execução no histórico somente se quiser compará-la depois.

Não é necessário criar `auditor.toml` para começar. O **check-up rápido** mostra ciclos observados entre arquivos como itens de revisão; a **descoberta** mostra estrutura observada, sugestões e limitações; nenhuma das duas classifica violação de arquitetura.

Pela CLI instalada, os comandos equivalentes são:

```sh
vibe-coding-auditor-cli checkup <pasta>
vibe-coding-auditor-cli audit <pasta>
```

Use `--format json` para automação, `--format markdown` para compartilhar ou `--output <arquivo>` para salvar o relatório. Texto e Markdown começam pelo resumo, por **Por onde começar** e **Próximo passo**: os primeiros itens seguem a severidade e a ordem do próprio relatório, sem nota de prioridade. O JSON continua completo e estável para integrações. O comando `checkup` termina com código `0` mesmo quando há itens de revisão; `audit` termina com `1` quando há achados de conformidade. O projeto auditado nunca é modificado e o check-up não lê um `auditor.toml` eventualmente presente.

## Entender o modo da execução

| Modo | Como aparece | O que significa |
|---|---|---|
| `checkup` | `Modo: check-up rápido (sem usar contrato)` | Verificações observáveis, como ciclos entre arquivos. Os itens são revisões, não violações; um contrato presente não é usado. |
| `discovery` | `Modo: descoberta (sem contrato)` | Não há contrato válido. Há observações, sugestões e limitações; `findings` está vazio. A conformidade ainda não foi verificada. |
| `compliance` | `Modo: conformidade` | Existe `auditor.toml` válido. Os achados vêm das regras determinísticas declaradas no contrato. |
| `contract_invalid` | erro explícito | O arquivo existe, mas não passou na validação. Não há fallback automático para descoberta. |

O comando `discover <pasta>` força a descoberta mesmo quando existe contrato válido; o relatório continua informando o estado real do contrato. O comando `checkup <pasta>` é sempre independente de contrato. Na desktop, os modos aparecem no histórico; nele, check-up é exibido como “sem usar contrato” e não pode ser comparado com conformidade ou descoberta.

## Entender os achados

Cada achado traz:

- `rule_id`: identificador estável da regra.
- `severity`: `error`, `warning`, `info` ou `needs_review`.
- `title` e `message`: o que foi encontrado.
- `path`, `line_start` e `line_end`: onde foi encontrado, quando há localização.
- `evidence`: trecho observado.
- `expected` e `suggestion`: o que o contrato esperava e uma orientação, sem aplicação automática.
- `confidence`: sempre vazio nas regras determinísticas; o Auditor não inventa precisão numérica.

Cada achado também traz uma explicação produzida pelo núcleo, apresentada antes dos detalhes técnicos:

- **Título simples:** o problema em linguagem comum.
- **Classificação:** `problema comprovado`, `ponto de atenção`, `precisa de revisão` ou `informação`.
- **O que encontramos / o que isso significa / por que merece atenção:** a leitura recomendada antes de decidir.
- **O que fazer agora:** passos curtos, sem aplicação automática.
- **Quando revisar antes de mudar:** casos em que o comportamento pode ser intencional.
- **O que foi verificado:** até onde a análise chegou.

O título técnico, a regra, o caminho, a linha e a evidência continuam disponíveis em **Detalhes técnicos**. Relatórios gravados antes desta explicação mostram somente os campos técnicos, sem perda de compatibilidade.

Interpretação das severidades:

- **error:** regra do contrato comprovadamente violada, com evidência; aparece como `problema comprovado`.
- **warning:** sinal estrutural, como um ciclo; pode ser intencional e exige decisão humana. Aparece como `ponto de atenção`.
- **info:** informação sobre a execução.
- **needs_review:** o Auditor não tinha informação suficiente para decidir. Aparece como `precisa de revisão`. **Não é um erro confirmado.**

Severidade não é prioridade automática. Um `needs_review` pode ser mais importante para você do que um `warning`, dependendo do contexto.

## Pedir ajuda a uma IA

Na desktop, cada achado tem o botão **Copiar contexto deste achado**; acima da lista há **Copiar contexto do resumo**. O texto aparece em uma caixa editável: leia, remova o que não quiser compartilhar e só depois clique em **Copiar texto revisado**. A janela confirma a cópia; nada é enviado enquanto você não cola o texto em outro lugar.

Pela CLI:

```sh
vibe-coding-auditor-cli context <pasta> --checkup
vibe-coding-auditor-cli context <pasta> --checkup --finding "<id do achado>"
vibe-coding-auditor-cli context <pasta>
```

Sem `--checkup`, o texto usa o modo escolhido pelo contrato. Em descoberta (`findings` vazio), a CLI informa que não há contexto de achado. A saída vai para o terminal: redirecione para um arquivo somente se você decidir guardá-la.

O texto traz o modo, a explicação do núcleo, a regra técnica, caminho e linha, um trecho limitado de evidência, limitações/cobertura e um pedido explícito: explicar a causa provável, apresentar opções e riscos antes de propor alterações, sem mudar arquivos, remover regras ou dispensas e sem aprovar a arquitetura. Evidência, esperado e sugestão passam por mascaramento de padrões óbvios (senhas, tokens, chaves de API, credenciais em URL e chaves privadas). **O mascaramento é heurístico**: segredos em nomes ou formatos incomuns podem passar. Revise o texto antes de copiar, especialmente em projetos com dados sensíveis.

O contexto é recalculado dos arquivos atuais no momento da ação e não é gravado no histórico. Se o projeto mudou desde a última execução exibida, o texto pode diferir do relatório na tela. A ferramenta continua funcionando sem internet e sem IA; nenhuma integração externa é automática.

## Análise assistida (opcional, apenas na desktop local)

Na candidata local `0.6.0-rc.5` (ainda não publicada), a desktop tem uma aba separada **Análise assistida**. Ela pede a um serviço de chat em loopback na sua própria máquina uma leitura da documentação e da estrutura observada. É uma interpretação para você revisar: **não** gera achados, `rule_id`, severidade, aprovação de dependências nem contrato, e não altera o check-up, a descoberta ou a conformidade. O check-up continua disponível offline e sem IA.

1. **Configurar o serviço local:** informe o endpoint (padrão `http://127.0.0.1:11434/v1/chat/completions`), o nome do modelo, o tempo limite (padrão 15 000 ms) e o limite de contexto (padrão 262 144 bytes). Somente `localhost`, `127.0.0.1` e `::1` via HTTP são aceitos; HTTPS, endereço remoto e chave de API são recusados. O aplicativo não inicia o serviço nem baixa modelo.
2. **Escolher a pergunta:** resumir a documentação, reconhecer padrões com evidência ou comparar intenção documentada e estrutura observada. A pergunta pode ser editada.
3. **Preparar e revisar a prévia:** clique em **Preparar prévia do envio**. Nada é enviado nessa etapa. A prévia mostra destino, modelo, tarefa, pergunta, documentos e fatos determinísticos incluídos, bytes usados e deixados de fora, ressalvas, instruções fixas, trechos mascarados e a impressão digital do pedido. Qualquer alteração na configuração, na tarefa ou na pergunta invalida a prévia.
4. **Autorizar o envio:** marque a caixa de confirmação e clique em **Analisar com IA (serviço local)**. O Rust confere a impressão digital do pedido revisado e só então envia uma única requisição. Se o projeto ou a configuração mudou, é preciso preparar nova prévia.
5. **Ler o resultado com revisão humana:** as afirmações aparecem separadas entre declaração documental, fato observado, hipótese e “não foi possível determinar”, com próximos passos, perguntas em aberto e fontes citadas (`evidence_id`, tipo, caminho e linhas). Use **Revelar arquivo** (Windows) para abrir a fonte no local certo, confira a citação no arquivo e só depois decida o que fazer. A resposta também pode ser copiada com as fontes e limitações.

Na primeira etapa do **Architecture Builder**, a mesma prévia e autorização permitem pedir uma sugestão entre os três perfis existentes (`modular_monolith`, `layered_monolith`, `clean_hexagonal`), com justificativa citada ou “não foi possível determinar”. Aplicar o perfil ao rascunho exige clique separado; gravar `auditor.toml` continua exigindo o diff e a confirmação separada de sempre.

**Limitações importantes:** o mascaramento de trechos é heurístico, não detector completo de segredos; revise a lista da prévia antes de autorizar. A validação das citações é estrutural e não prova que a interpretação esteja correta. Ainda não houve avaliação com modelo real, medição de qualidade/latência/custo nem piloto humano (Fase 11.8 parcial); cancelamento durante requisição já iniciada não é suportado. Se preferir não usar provedor, continue com o fallback manual descrito acima. Detalhes em [Privacidade e segurança da análise assistida](PRIVACY_ASSISTED_ANALYSIS.md).

## Contrato arquitetural

`auditor.toml` descreve a arquitetura que você aprovou. Ele pertence ao projeto auditado e nunca é reescrito silenciosamente.

- `auditor init <diretorio>` cria um modelo v3 **sem sobrescrever** um arquivo existente. Revise o modelo antes de considerá-lo aprovado.
- O Architecture Builder da desktop transforma a descoberta em um rascunho editável. Ele mostra o diff e exige uma confirmação separada antes de gravar.
- Fechar ou cancelar o assistente não cria nem altera arquivo.
- O contrato gerado pelo `init` e pelo Builder é v3; o núcleo lê v1, v2 e v3.
- O perfil escolhido no Builder (`modular_monolith`, `layered_monolith`, `clean_hexagonal`) não é gravado no contrato: ele serve para gerar camadas iniciais.

O formato completo dos campos está em [CONTRACT_FORMAT.md](../architecture/CONTRACT_FORMAT.md). A proposta v3 está em [CONTRACT_V3_PROPOSAL.md](../architecture/CONTRACT_V3_PROPOSAL.md).

## Check-up rápido

`checkup <pasta>` faz cinco verificações que não usam contrato: ciclos entre arquivos (`checkup.cycle`), blocos repetidos (`checkup.duplicated_block`), concentração de ligações (`checkup.concentration`), importação local relativa não resolvida (`checkup.unresolved_local_import`) e fronteira direta entre componentes (`checkup.component_boundary`). Todas aparecem com severidade `needs_review`: são sinais para você revisar, não violações. A seção `checkup` do relatório separa três situações: “não encontrou”, “precisa de revisão” e “não conseguiu verificar”. Ciclos e concentração usam somente importações estáticas resolvidas para arquivos incluídos; blocos repetidos comparam quatro linhas consecutivas após normalização simples; importação não resolvida cobre apenas alvos relativos literais (`./` ou `../`) em arquivos analisados; a fronteira só aparece quando os dois componentes têm papel único e confiança alta. Carregamento dinâmico, código gerado, linguagens sem analisador, pacotes externos, renomeações, aliases, regras de bundler/runtime e funções ficam fora; componentes compartilhados e relações HTTP não geram achado de fronteira. A ausência de testes, lint ou formatação reconhecidos na raiz aparece só em “O que este resultado não cobre”, nunca como achado. O check-up também resume o que foi identificado: componentes nomeados (com caminho e ecossistema), pacotes declarados, papéis prováveis, tecnologias reconhecidas, responsabilidades sugeridas por diretório (com caminho e confiança) e relações HTTP agregadas. Esses itens são indícios sujeitos a confirmação; não comprovam uso em execução, camadas ou arquitetura.

O check-up não lê nem grava `auditor.toml` e nunca altera o código; ele inventaria somente extensões com analisador e diz isso nas limitações. Já em `audit` e `analyze`, se houver arquivo de código sem analisador no inventário, o resumo avisa que a cobertura é parcial; essa informação vem de `coverage` e não cria campo novo no JSON. A matriz de linguagens, formas de import cobertas e grau de confiança está em [CAPABILITY_MATRIX.md](../product/CAPABILITY_MATRIX.md). Na desktop, o resultado aparece em **Verificações do check-up**; na extensão, as verificações aparecem no canal de saída sem virar diagnósticos.

## Descoberta e Architecture Builder

Na descoberta:

- `scan` inventaria arquivos e motivos de exclusão.
- `analyze` mostra relações **observadas**, sem rótulos de permitidas ou proibidas.
- `audit` entrega o mesmo conteúdo em texto, JSON ou Markdown, com `mode: "discovery"` e `findings: []`.
- Candidatos a módulo vêm de diretórios e manifests, têm `needs_confirmation: true` e não são aprovados automaticamente.
- Dependências declaradas em `package.json`, `pyproject.toml`, `go.mod` e `Cargo.toml` são observações com origem e evidência; nenhuma é aprovada ou rejeitada pelo Auditor.
- Componentes, papéis prováveis, responsabilidades sugeridas e relações entre partes aparecem como observações; “parece”, “confirmado” e “precisa de revisão” são estados diferentes, nunca uma conclusão arquitetural.
- A confiança é qualitativa: `alta` exige manifesto e sinal de papel convergentes; `média` vem de declaração isolada; `baixa` de nome de diretório ou sinal periférico; `não determinada` significa que não há base para classificar. Não há porcentagem calibrada.
- Uma ligação HTTP só é chamada de correspondida quando método e caminho literais encontram uma rota local. URL externa, interpolação e rota dinâmica continuam como revisão ou limitação; uma API em outra linguagem pode permanecer `unknown` com explicação.

Na desktop, a descoberta responde primeiro, em linguagem corrente, que tipo de projeto parece ser, quais são as partes principais, o que cada uma parece fazer e como elas se conectam. Depois vêm o que foi confirmado, o que ainda é hipótese e os detalhes técnicos com evidências. Abra uma parte principal para ver responsabilidades, sinais e evidências antes de decidir; uma confiança baixa pede sua conferência, não uma correção automática. A CLI mostra as mesmas seções de topologia e integrações em texto/Markdown; a extensão inclui as partes e relações no canal de saída, sem transformá-las em diagnósticos.

O Builder percorre dez etapas: descoberta, escopo, organização, módulos, camadas, domínios, regras, exceções, dependências e revisão. A primeira etapa começa pelo nome do projeto e por uma pergunta simples: ver a estrutura básica, separar por camadas, usar um padrão com direções definidas ou “Não sei; quero começar com algo simples”. Cada opção mostra um exemplo do que muda; nenhuma aprova a estrutura encontrada. A etapa de organização repete as mesmas opções com os nomes técnicos.

## Analisar apenas mudanças

```sh
git diff > alteracoes.patch
vibe-coding-auditor-cli audit <pasta> --diff alteracoes.patch
```

O filtro mantém somente achados cujo arquivo e linha aparecem no patch. É uma visão parcial: não muda regras, severidades nem identificadores, e registra uma limitação dizendo que achados fora do diff foram omitidos. O relatório completo continua sendo `audit <pasta>` sem `--diff`.

Diffs combinados (`@@@`) e caminhos com escapes não são interpretados. Renomeações sem blocos são tratadas como mudança do caminho de destino.

## Histórico

```sh
vibe-coding-auditor-cli history record <pasta>
vibe-coding-auditor-cli history list
vibe-coding-auditor-cli history show <id>
vibe-coding-auditor-cli history compare <antes> <depois>
```

A gravação é explícita: executar `audit` sozinho não salva nada. São gravados metadados da execução, resumo, achados, limitações e contagens de cobertura. **O conteúdo integral dos arquivos nunca é gravado.**

`history compare` usa o `id` estável de cada achado. Mudar uma linha ou a evidência não cria um achado novo; mudar regra, origem, destino ou arquivo cria. A comparação recusa modos diferentes e conformidades com identidade de contrato diferente ou desconhecida.

A desktop usa por padrão `%APPDATA%\com.vibecodingauditor.desktop\auditor.db`. A CLI isolada usa `data/auditor.db` no diretório de execução e aceita `--database <arquivo>`.

## Desktop e extensão VS Code

A desktop mostra abas de resultados, mapa de módulos, contrato somente leitura, histórico e, na candidata local `0.6.0-rc.5`, a aba opcional **Análise assistida**. O resultado em conformidade começa pelo resumo do que foi verificado, por **Por onde começar** e pelas seções **Encontramos**, **Precisa de atenção**, **Não conseguimos verificar** e **Informações**. Cada achado traz a explicação simples primeiro; caminho, linha, regra, evidência e identificador ficam em **Detalhes técnicos**. Números de módulos, pacotes e ligações também ficam nessa área recolhida. Trocar de projeto limpa resultados, mensagens e filtros anteriores.

No histórico da desktop, cada execução registrada mostra a mudança nas contagens em relação à anterior. Isso não substitui `history compare`: a desktop compara números já gravados, enquanto a CLI compara a identidade estável de cada achado.

A extensão oferece **Auditar ou descobrir projeto** e **Check-up rápido (sem contrato)** pela paleta ou pelo menu de contexto. Em conformidade, os achados viram diagnósticos curtos no painel **Problems**, com título legível, significado e identificador; regra, severidade, arquivo e linha permanecem nos campos do diagnóstico. Use **Ver detalhes do achado...** para abrir a explicação completa, a evidência, o encaminhamento e as limitações em um documento Markdown temporário. Em descoberta e em check-up, ela limpa diagnósticos antigos e mostra observações ou verificações no canal `Vibe Coding Auditor`, incluindo o aviso quando a cobertura é parcial. Nenhuma regra é reavaliada na extensão.

Se a CLI não for encontrada, configure `vibeCodingAuditor.cliPath`. Veja [Solução de problemas](TROUBLESHOOTING.md).

## Códigos de saída da CLI

| Código | Significado |
|---|---|
| `0` | Operação concluída sem achados de conformidade, inclusive descoberta com observações e check-up com itens de revisão. |
| `1` | Pelo menos um achado de conformidade. Não é falha operacional. |
| `2` | Falha operacional, contrato inválido ou argumento inválido. |

Ausência de `auditor.toml` não produz código `2` em `scan`, `analyze`, `audit`, `checkup` ou `history record`.
