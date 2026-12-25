# Escopo do produto

Este documento descreve o que o Vibe Coding Auditor **realmente verifica** no código entregue, sem prometer capacidade que não existe. Ele é a referência das Etapas 8 e 9 para produto, documentação e interface. Decisões que mudam este escopo devem ser registradas em [DECISIONS.md](../DECISIONS.md).

## Posicionamento

> Uma ferramenta local que examina a estrutura de um projeto, encontra riscos e inconsistências que consegue comprovar, explica o que significam e orienta o próximo passo. Foi pensada também para quem cria software com ajuda de IA e ainda está aprendendo programação.

A ferramenta **não**:

- executar o projeto, seus scripts, builds ou testes;
- garantir correção funcional, segurança ou ausência de bugs;
- substituir testes, revisão humana ou ferramentas especializadas;
- aprovar uma arquitetura, alterar arquivos ou aplicar sugestões;
- enviar código a serviços externos;
- atribuir nota geral de qualidade ou prioridade automática sem metodologia validada.

## Três tipos de resultado (distintos, nunca misturados)

| Tipo | Quando acontece | O que produz | O que **não** produz |
|---|---|---|---|
| **Check-up rápido** | `checkup <pasta>` ou o botão **Check-up rápido**, sem exigir nem usar `auditor.toml` | Respostas sobre estrutura observável, problemas comprováveis, sinais para revisão e lacunas de verificação | Violação de arquitetura, aprovação de contrato, conclusão sobre código não analisado |
| **Descoberta** | `audit`/`discover` sem contrato válido, ou `discover` explícito | Inventário, observações, candidatos a módulo, manifests, relações observadas e limitações | `findings` de conformidade; nenhuma observação vira violação |
| **Conformidade arquitetural** | `auditor.toml` válido e aprovado pelo usuário | Achados das 12 regras com `rule_id`, severidade e evidência | Aprovação automática da arquitetura encontrada; mudança no contrato |

O check-up é uma **camada aditiva** sobre os dados já produzidos pelo núcleo: ele não reclassifica observações de descoberta como violações. A ausência de contrato continua sendo informada como "conformidade ainda não verificada", não como aprovação.

## O que o produto consegue verificar hoje

### Regras de conformidade (exigem contrato)

| `rule_id` | Severidade | Pré-requisito | Evidência usada | Limite que precisa ser dito |
|---|---|---|---|---|
| `dep.not_allowed` | `error` | Módulo declarado com `allowed_dependencies`; aresta resolvida | Arquivo, linha e declaração de import | Vale para o que o analisador consegue resolver; imports dinâmicos e símbolos sem arquivo não são concluídos |
| `dep.layer_not_allowed` | `error` | Contrato v2/v3 com camadas | Aresta resolvida permitida pelo módulo, mas não pela camada | `dep.not_allowed` tem precedência; camada ausente em tempo de execução vira limitação |
| `dep.domain_not_allowed` | `error` | Contrato v3 com domínios | Aresta resolvida permitida pelas dimensões anteriores | Módulo sem domínio gera limitação, não erro |
| `dep.custom_not_allowed` | `error` ou `needs_review` | Regra declarada no contrato v3 | Aresta resolvida e definição da regra | Nenhuma regra executa código; severidade vem da declaração |
| `dep.cycle` | `warning` | Grafo com arestas resolvidas | Componente fortemente conectado, até 8 arestas na evidência | Ciclo é sinal estrutural, não prova de defeito; um achado por componente |
| `module.no_files` | `warning` | Módulo declarado no contrato | Inventário de arquivos do módulo | Não afirma que o código é inútil |
| `module.concentration` | `needs_review` | Grafo resolvido; limite fixo de 3 origens ou destinos distintos | Pares origem/destino deduplicados | Limite é sinal para revisão, não limite ótimo universal |
| `code.duplicated` | `needs_review` | Linhas já lidas pela análise, com 40+ caracteres | Linha idêntica em mais de um arquivo | Não detecta blocos, renomeações ou trechos reformatados |
| `module.unreferenced` | `needs_review` | Módulo com arquivos incluídos e zero arestas incidentes | Grafo resolvido | É proxy por módulo, **não prova de código morto** |
| `dep.unresolved` | `needs_review` | Import que não pôde ser associado a um único módulo | Especificador, candidatos e local | Indica limite da resolução, não uma dependência proibida |
| `file.unmapped` | `needs_review` | Arquivo de código incluído fora de todos os módulos | Caminho do arquivo | Pode ser arquivo legítimo fora do escopo declarado |
| `file.ambiguous_module` | `needs_review` | Arquivo que corresponde a mais de um `path` do contrato | Caminho e candidatos ordenados | Nenhum candidato é escolhido automaticamente |

Ordem de precedência no v3: módulo → camada → domínio → regra personalizada. Exceções declaradas suprimem apenas o achado exato e continuam visíveis em `exceptions_applied` e nas limitações.

### Verificações independentes de contrato (check-up e descoberta)

- Inventário somente leitura, com motivos de exclusão e contagem de código incluído/analisado/não analisado (`coverage` e `skip_summary`).
- Observações de dependências a partir de Rust, TypeScript/JavaScript e Python, com arquivo, linha e evidência — sem rótulo de permitida/proibida.
- Candidatos a módulo e componentes a partir de manifests e diretórios, sempre como sugestão que exige confirmação.
- Leitura de `Cargo.toml`, `package.json`, `pyproject.toml` e `go.mod`, separando dependências declaradas, built-ins e pacotes não confirmados.
- Topologia genérica de componentes derivada de manifests e agrupamentos de diretório, com papéis prováveis (`frontend`, `backend`, `full_stack`, `unknown`), confiança qualitativa (`alta`, `média`, `baixa`, `não determinada`) e evidência por classificação. Nomes de diretório convencionais e nomes personalizados são sinais fracos, nunca aprovação.
- Responsabilidades sugeridas por diretórios como `src/domain`, `src/core`, `src/models` e `src/types`, com confiança no máximo média; sinais conflitantes viram revisão, não escolha automática.
- Relações HTTP frontend/backend observadas em um subconjunto literal: rotas e chamadas com método e caminho fixos podem ser associadas (`matched`); URL externa, destino dinâmico, múltiplos destinos e ausência de rota local permanecem `external`, `needs_review`, `ambiguous` ou `unresolved`.
- Integrações explícitas reconhecidas em um subconjunto estreito (`invoke(...)` Tauri, comandos registrados e chamada literal da extensão à CLI); o resto vira revisão ou limitação. A desktop apresenta tipo provável, partes, conexões e o que é confirmado ou ainda hipótese; a extensão mostra as mesmas partes no canal de saída. Nenhuma dessas observações vira `finding`.

- `checkup.cycle`: ciclo entre pelo menos dois arquivos com analisador, arestas observadas e resolvidas para arquivos incluídos, um achado `needs_review` por componente e até oito arestas como evidência. Relações externas, ambíguas ou não resolvidas não entram no grafo.
- `checkup.duplicated_block`: quatro ou mais linhas consecutivas com doze ou mais caracteres após normalização simples, em pelo menos dois arquivos incluídos; evidência com até três localizações e contagem do restante, sem copiar o código integral.
- `checkup.concentration`: arquivo com três ou mais origens ou destinos distintos no grafo resolvido; até cinco exemplos por lado, sem conclusão de acoplamento indevido e sem medir funções.
- Ausência de testes, lint ou formatação aparece apenas como lacuna de verificação, com base em nomes reconhecidos na raiz; dependência declarada sem uso não foi implementada por falta de resolução confiável. Os limites e a ordem estão em [CAPABILITY_MATRIX.md](CAPABILITY_MATRIX.md). A descoberta continua sem achados classificados; o check-up é um comando separado.

## O que ainda não consegue verificar

- Código sem analisador: Go, Java, C#, C/C++, Ruby, PHP, Swift, Kotlin e demais extensões listadas em [CAPABILITY_MATRIX.md](CAPABILITY_MATRIX.md). O manifesto pode ser lido, mas isso nunca habilita a análise da linguagem; a cobertura parcial é explícita no resumo.
- Correção lógica, comportamento em execução, segurança, vulnerabilidades e versões desatualizadas (sem consulta externa).
- Comportamento dinâmico: imports construídos em tempo de execução, macros complexas, código gerado, `tsconfig` externo e workspaces npm resolvidos por registry. O `checkup.cycle` também não vê essas relações nem ciclos que passam por pacotes externos. Na descoberta, URLs interpoladas e rotas dinâmicas não recebem associação automática.
- Inferência de papel para pacotes Python pelo nome de distribuição, detecção de frameworks fora do subconjunto inicial e transformação de nomes enganosos ou personalizados em componente confirmado. Quando dois ecossistemas usam linguagens diferentes sem equivalência determinística, a limitação é exibida em vez de uma correspondência inventada.
- Semântica de duplicação: no check-up, apenas blocos normalizados; renomeações, reordenação e código gerado podem escapar ou aparecer sem indicar problema.
- Presença ou ausência de testes não é prova de qualidade; por decisão da 8.4.0, essa verificação nunca vira achado e aparece somente como lacuna de verificação.
- A ferramenta não executa testes do projeto analisado nem altera `auditor.toml`. A gravação pelo Architecture Builder exige diff e confirmação separada.

## Perguntas que o produto deve responder

1. Meu projeto tem problemas estruturais visíveis? (check-up: sim/não/parcial, com evidência)
2. Quais são os três pontos que merecem atenção primeiro? (somente quando houver critério determinístico de ordenação)
3. O que cada ponto significa, em linguagem comum?
4. O que pode acontecer se eu ignorar? (consequência plausível, nunca impacto inventado)
5. Como posso pedir ajuda a uma IA sem perder contexto? (contexto copiável e revisável, sem envio automático)
6. O que o auditor não conseguiu verificar? (cobertura, linguagens sem analisador, ambiguidades)

O contexto para IA responde à pergunta 5: o núcleo monta um texto a partir da explicação determinística, da regra, da localização, de um trecho curto de evidência e das limitações já presentes no relatório. A pessoa revê e edita esse texto antes de copiá-lo manualmente; o auditor não escolhe provedor, não abre conexão e não envia código. Padrões óbvios de segredo são mascarados, mas o mascaramento é heurístico: a revisão continua sendo uma decisão humana. O texto não é gravado no histórico. O passo a passo está em [USER_GUIDE.md](../user/USER_GUIDE.md).

Na candidata local `0.6.0-rc.5` (não publicada), a desktop acrescenta uma interpretação assistida opcional, separada das regras: a pessoa configura um serviço de chat apenas em loopback, revisa a prévia completa do pedido e autoriza cada envio explicitamente. Mesmo assim, o Auditor não escolhe modelo, não inicia serviço, não envia a provedor externo e não transforma a resposta em achado ou aprovação; a validação é estrutural e a revisão humana continua obrigatória. O detalhamento está em [Privacidade e segurança da análise assistida](../user/PRIVACY_ASSISTED_ANALYSIS.md) e na [Matriz de capacidades](CAPABILITY_MATRIX.md).

## Regras de honestidade

- "Não encontrou" ≠ "não existe"; "não conseguiu verificar" é sempre uma categoria separada. Cobertura parcial é destaque no resumo, não detalhe escondido nem campo novo de JSON.
- `needs_review` nunca é tratado como erro confirmado; severidade não é prioridade automática.
- Toda conclusão precisa de regra aplicável e evidência rastreável (arquivo, linha ou descrição do caminho).
- A interface não implementa regras: textos explicativos vêm do núcleo ou de catálogos de apresentação sem lógica de auditoria.
- O mesmo achado tem a mesma conclusão e evidência em CLI, desktop e extensão; só muda o nível de detalhe. Diagnóstico curto no VS Code não é conclusão diferente: regra, severidade, arquivo e linha são preservados, e a explicação completa fica no painel de detalhes.

Os detalhes por linguagem e regra estão em [CAPABILITY_MATRIX.md](CAPABILITY_MATRIX.md) e as jornadas em [USER_JOURNEYS.md](USER_JOURNEYS.md).
