# O que o Auditor verifica

Este documento descreve capacidade real, não intenção. A matriz completa por regra, linguagem, pré-requisito e limite está em [CAPABILITY_MATRIX.md](../product/CAPABILITY_MATRIX.md).

Há três categorias distintas, que não devem ser confundidas:

| Categoria | O que é | O que nunca é |
|---|---|---|
| **Check-up e regras com contrato** | Verificações determinísticas do núcleo, com evidência de arquivo/linha, `rule_id` e severidade estáveis | Interpretação por IA, nota de qualidade ou aprovação automática de arquitetura |
| **Observações de arquitetura** | Sinais estruturais da descoberta (componentes, papéis prováveis, responsabilidades, relações HTTP, hipóteses de padrões), com confiança qualitativa e limitações | Violação, aprovação de dependência ou contrato |
| **Interpretação assistida (opcional)** | Leitura em linguagem comum produzida por um serviço de chat em loopback, com citações verificáveis localmente, mediante revisão prévia e consentimento explícito | Regra de auditoria, achado, severidade, histórico, contrato ou prova de veracidade |

## Regras com contrato

As 12 regras exigem `auditor.toml` válido. Os identificadores são estáveis e aparecem em JSON, histórico, desktop e extensão.

| `rule_id` | Severidade | O que sinaliza | Limite que precisa ser lembrado |
|---|---|---|---|
| `dep.not_allowed` | `error` | Dependência entre módulos não permitida por `allowed_dependencies` | Vale somente para o que o analisador conseguiu resolver. |
| `dep.layer_not_allowed` | `error` | Dependência permitida pelo módulo, mas não pela camada de origem | Tem precedência do módulo; camada ausente em execução vira limitação. |
| `dep.domain_not_allowed` | `error` | Dependência permitida pelas dimensões anteriores, mas não pelo domínio | Módulo sem domínio gera limitação, não erro. |
| `dep.custom_not_allowed` | `error` ou `needs_review` | Dependência proibida por regra declarada no contrato v3 | Regras são declarativas: nenhuma executa código. |
| `dep.unresolved` | `needs_review` | Import que não pôde ser associado a um único módulo | Não é uma dependência proibida comprovada. |
| `file.unmapped` | `needs_review` | Arquivo de código incluído fora de todos os módulos | Pode ser intencional. |
| `file.ambiguous_module` | `needs_review` | Arquivo que corresponde a mais de um módulo | Nenhum candidato é escolhido automaticamente. |
| `dep.cycle` | `warning` | Componente fortemente conectado no grafo resolvido | Ciclo é sinal estrutural, não prova de defeito. |
| `module.no_files` | `warning` | Módulo declarado sem arquivos correspondentes | Não afirma que o código é inútil. |
| `module.concentration` | `needs_review` | Módulo com 3 ou mais origens ou destinos distintos | Limite fixo; um hub legítimo pode aparecer. |
| `code.duplicated` | `needs_review` | Linha idêntica com 40 ou mais caracteres em mais de um arquivo | Não detecta blocos, renomeações ou semântica. |
| `module.unreferenced` | `needs_review` | Módulo com arquivos e zero arestas resolvidas | É proxy, não prova de código morto. |

Precedência no contrato v3: módulo → camada → domínio → regra personalizada. A primeira negação encerra a avaliação da aresta. Exceções suprimem apenas o achado exato e continuam visíveis em `exceptions_applied` e nas limitações.

## Check-up rápido

`checkup <pasta>` executa cinco verificações mesmo quando existe `auditor.toml`: o contrato não é usado.

| Verificação | O que encontra | Evidência | O que fica fora |
|---|---|---|---|
| `checkup.cycle` | Ciclo com pelo menos dois arquivos no grafo de importações resolvidas | Componente e até oito arestas com arquivo, linha e declaração | Ligações externas, ambíguas, dinâmicas, geradas ou sem analisador |
| `checkup.duplicated_block` | Quatro ou mais linhas consecutivas semelhantes após normalização em dois ou mais arquivos | Hash estável e até três localizações com linhas, mais contagem do restante | Renomeações, reordenação, semântica e conteúdo integral dos arquivos |
| `checkup.concentration` | Arquivo com três ou mais origens ou destinos distintos no grafo resolvido | Arquivo, contagens e até cinco exemplos por lado | Funções, chamadas dinâmicas e conclusão de acoplamento indevido |
| `checkup.unresolved_local_import` | Import local relativo literal (`./` ou `../`) que não resolveu para arquivo do inventário | Arquivo, linha, alvo, evidência e detalhe do analisador | Imports não-relativos, aliases, imports dinâmicos, resolução por bundler/runtime e linguagens sem analisador |
| `checkup.component_boundary` | Import estático resolvido entre componentes distintos com papéis complementares (apresentação ↔ servidor/API) e confiança alta nos dois lados | Componentes, arquivo e linha de origem, arquivo resolvido e declaração; até cinco importações por relação | Papel `unknown`/ambíguo, confiança média ou baixa, componentes compartilhados (`shared`, `common`, contratos, tipos, libs), mesmo componente e relações HTTP |

Todos os itens são `needs_review`: o relatório diz quando não encontrou, quando precisa de revisão e quando não conseguiu verificar, sem transformar sinal em violação. A ausência de diretórios de teste ou de arquivos de lint/formatação reconhecidos na raiz aparece apenas como limitação; não é achado e não prova qualidade baixa.

Antes das verificações, o check-up também resume **o que foi identificado**: componentes nomeados com caminho/ecossistema, pacotes declarados, papéis prováveis, tecnologias reconhecidas em manifestos/configurações e responsabilidades sugeridas por diretório, com caminho e confiança qualitativa. O resumo é informativo: não prova uso em execução, não confirma camadas e não aprova arquitetura. Pontos de fronteira também aparecem como importação resolvida, dependência local declarada ou revisão `checkup.component_boundary`, sempre sem confirmar violação.

## Sem contrato

Sem `auditor.toml`, `audit <pasta>` executa descoberta:

- inventário somente leitura, com motivos de exclusão e contagens de cobertura;
- relações observadas em Rust, TypeScript/JavaScript e Python, com arquivo e linha;
- componentes e topologia a partir de manifests e diretórios, com papéis prováveis (`frontend`, `backend`, `full_stack`, `unknown`) e confiança qualitativa; uma confiança alta exige manifesto e sinal de papel convergentes;
- responsabilidades sugeridas por diretórios convencionais como `src/domain`, `src/core`, `src/models` e `src/types`, com confiança no máximo média e conflito mantido como revisão;
- relações HTTP frontend/backend quando há rota e chamada literais; chamada externa, URL interpolada, rota dinâmica e múltiplos destinos viram `external`, `needs_review` ou `ambiguous`, nunca correspondência forçada;
- leitura de `Cargo.toml`, `package.json`, `pyproject.toml` e `go.mod`; nomes de distribuição Python não viram papel de aplicação;
- integrações explícitas reconhecidas em um subconjunto estreito (`invoke(...)` Tauri, comandos registrados e chamada literal da extensão à CLI);
- limitações para tudo o que não pôde ser determinado.

Observação nunca vira violação sem contrato aprovado. Sugestão nunca vira aprovação de dependência. Nenhum desses dados cria `rule_id` ou achado: a desktop mostra o tipo provável, as partes, as conexões e o que ainda é hipótese antes dos detalhes técnicos; a extensão mostra as mesmas partes no canal de saída.

## Interpretação assistida (opcional)

Disponível somente na aba **Análise assistida** da desktop local `0.6.0-rc.4` e como sugestão de perfil na primeira etapa do Architecture Builder. Ela combina um subconjunto limitado de documentação textual (allowlist `.md`/`.markdown`/`.txt`, exclusões sensíveis e limites de arquivos/trechos, com mascaramento heurístico) e fatos determinísticos já calculados, e envia o pedido **somente** após prévia revisada e confirmação explícita para um serviço de chat em loopback (`localhost`, `127.0.0.1` ou `::1`, HTTP).

- O resultado separa declaração documental, fato observado, hipótese e “não foi possível determinar”, com próximos passos, perguntas em aberto e fontes citadas por `evidence_id`, tipo, trecho literal, caminho e linhas.
- A validação é **estrutural e local**: confere que cada citação existe no pedido revisado, com `quote`, `kind`, `path` e `lines` compatíveis, e rejeita schema desconhecido ou afirmação factual sem sustentação. Ela **não prova veracidade semântica** nem detecta contradição lógica entre a citação e a conclusão.
- A sugestão do Builder fica limitada aos três perfis existentes no núcleo; aplicar ao rascunho exige clique separado e gravar `auditor.toml` exige o fluxo normal de diff e confirmação.
- Sem provedor ativo, ou com IA desligada, com resposta inválida ou indisponível, o check-up, a descoberta, a conformidade e o Builder continuam com o mesmo resultado determinístico. CLI e extensão VS Code oferecem somente exportação manual de contexto.
- O que é enviado, o que fica de fora e o que não é gravado está detalhado em [Privacidade e segurança da análise assistida](../user/PRIVACY_ASSISTED_ANALYSIS.md).

## Cobertura por linguagem

| Linguagem | Código analisado | Formas cobertas | Manifesto lido | Confiança | Não coberto |
|---|---|---|---|---|---|
| Rust | `.rs` | `mod`, `use`, `crate::`, `self::`, `super::`, dependências `path` e externas declaradas | `Cargo.toml` | Alta no subconjunto | Imports em corpos de função, macros complexas, código gerado, nomes dinâmicos |
| TypeScript / JavaScript | `.ts`, `.tsx`, `.js`, `.jsx` | `import`, `export ... from`, `require(...)`, `import(...)` com literal; `tsconfig` local | `package.json` | Alta no subconjunto | `tsconfig` externo, workspaces via registry, templates, imports dinâmicos construídos em tempo de execução |
| Python | `.py` | `import` e `from ... import`, com comentários e strings mascarados | `pyproject.toml` (PEP 621) | Alta no subconjunto | `import *`, nomes absolutos sem sufixo, Poetry/uv específicos, resolução dinâmica |
| Go | Nenhum | Nenhuma relação de código | `go.mod` | Somente manifesto | Todo o código `.go` |
| Java, C#, C/C++, Ruby, PHP, Swift, Kotlin e demais extensões listadas na matriz | Nenhum | Nenhuma | Nenhum | Nenhuma para código | Código e dependências |

Ler um manifesto **não** significa analisar a linguagem. As extensões sem analisador entram no inventário como código e aparecem em `coverage.unsupported_code_extensions`; a lista completa, com o critério para incluir novas linguagens, está em [CAPABILITY_MATRIX.md](../product/CAPABILITY_MATRIX.md).

## Cobertura do relatório

O campo `coverage` informa:

- `code_files_included`: arquivos de código incluídos no inventário;
- `code_files_analyzed`: arquivos efetivamente processados;
- `code_files_not_analyzed`: arquivos com analisador, mas com falha de leitura ou parse;
- `unsupported_code_extensions`: extensões reconhecidas sem analisador;
- `partial`: `true` quando pelo menos um arquivo de código incluído não foi analisado.

O campo `skip_summary` separa exclusões intencionais de lacunas de cobertura. Diretórios ignorados por padrão, exclusões do contrato e arquivos fora de `include` são intencionais; link simbólico, entrada inacessível e tipo não tratado reduzem a cobertura.

**Nenhum problema encontrado vale apenas para o código analisado.** Quando há cobertura parcial, o aviso aparece no resumo de `audit`, de `analyze` e da desktop, em texto e Markdown; o JSON continua com os mesmos campos, sem nota ou campo novo.

## Falsos positivos e limitações conhecidas

- `module.unreferenced`: módulos sem arestas podem ser usados por caminho dinâmico; nunca descreva isso como código morto.
- `code.duplicated`: apenas linhas exatamente iguais e longas; linhas repetidas de bootstrap podem aparecer sem indicar problema.
- `module.concentration`: limite fixo de 3; pode sinalizar uma escolha legítima.
- `checkup.component_boundary`: depende de papel sugerido com confiança alta; fronteira entre apresentação e servidor pode ser intencional, e imports via runtime/bundler não entram.
- Ciclos: podem ser intencionais e não provam falha.
- `dep.unresolved`, `file.unmapped` e `file.ambiguous_module`: indicam informação insuficiente, não ausência de problema.
- Integrações entre processos são reconhecidas somente quando há literal e correspondência determinística; o resto vira revisão ou limitação.
- Descoberta: nomes enganosos, nomes personalizados e dependências apenas declaradas não recebem confiança alta; responsabilidades por diretório também não passam de confiança média.
- Descoberta: uma API em linguagem diferente do frontend pode ficar sem papel definido quando não há equivalência determinística; a limitação aparece no relatório em vez de uma suposição.
- Interpretação assistida: citações bem formatadas podem ainda sustentar conclusão errada; a validação estrutural não substitui conferência humana nas fontes. O mascaramento é heurístico e não é detector completo de segredos; trechos deixados de fora por limite podem omitir contexto relevante. Nenhum modelo/provedor foi avaliado com dados reais nesta fase (11.8 parcial).

O Auditor não executa scripts, builds ou testes do projeto, não consulta serviços externos, não verifica vulnerabilidades ou versões desatualizadas e não garante correção funcional ou segurança.
