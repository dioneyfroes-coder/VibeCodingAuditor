# Matriz de capacidades

Base: `0.6.0-rc.2`, inspeção do código e execução das fixtures em 29/11/2026. "Código" significa analisador de relações implementado no núcleo; ler um manifest **não** implica analisar a linguagem.

## Por regra

| Regra | Dependente de contrato? | Rust | TS/JS | Python | Pré-requisito principal | Evidência | Limitação principal |
|---|---|---|---|---|---|---|---|
| `dep.not_allowed` | Sim (v1–v3) | Sim | Sim | Sim | Aresta resolvida para módulo declarado | Arquivo, linha, import | Só o que o analisador resolve |
| `dep.layer_not_allowed` | Sim (v2/v3) | Sim | Sim | Sim | Camadas válidas e aresta resolvida | Aresta + camada de origem | Precedência do módulo |
| `dep.domain_not_allowed` | Sim (v3) | Sim | Sim | Sim | Domínios válidos e aresta resolvida | Aresta + domínio de origem | Módulo sem domínio vira limitação |
| `dep.custom_not_allowed` | Sim (v3) | Sim | Sim | Sim | Regra declarada, sem execução | Definição da regra + aresta | Não aprova dependências |
| `dep.unresolved` | Sim | Sim | Sim | Sim | Import sem associação inequívoca | Especificador + candidatos | Não é violação comprovada |
| `file.unmapped` | Sim | Sim | Sim | Sim | Arquivo de código incluído fora dos módulos | Caminho | Pode ser intencional |
| `file.ambiguous_module` | Sim | Sim | Sim | Sim | Mais de um `path` corresponde | Caminho + candidatos | Nenhuma escolha automática |
| `dep.cycle` | Sim | Sim | Sim | Sim | Grafo com arestas resolvidas | Componente + até 8 arestas | Sinal, não defeito |
| `module.no_files` | Sim | — | — | — | Módulo declarado sem arquivo | Inventário | Não prova código inútil |
| `module.concentration` | Sim | Sim | Sim | Sim | 3+ origens ou destinos distintos | Pares deduplicados | Limite fixo, não ótimo |
| `code.duplicated` | Sim | Sim | Sim | Sim | Linha idêntica com 40+ caracteres | Uma linha + arquivos | Sem blocos ou semântica |
| `module.unreferenced` | Sim | Sim | Sim | Sim | Módulo com arquivos e zero arestas | Grafo | Proxy, não prova de código morto |
| Observações de dependência | Não | Sim | Sim | Sim | Arquivo incluído com analisador | Arquivo, linha, declaração | Nunca viram violação sem contrato |
| Candidatos a módulo | Não | Sim (manifesto + diretório) | Sim (manifesto + diretório) | Sim (manifesto + diretório) | Evidência de manifesto ou diretório | Caminho + evidência | `needs_confirmation: true` |
| Cobertura e exclusões | Não | Sim | Sim | Sim | Inventário e leitura de arquivos | Contagens e motivos | Extensões fora da lista não são classificadas como código |
| Integrações entre processos | Não | Sim (`invoke`/`#[tauri::command]`) | Sim (`invoke`, CLI literal) | — | Literal reconhecido | Arquivo e linha | Subconjunto estreito; o resto vira revisão |

## Por linguagem

| Linguagem | Extensões analisadas | Formas cobertas | Manifesto lido | Não coberto |
|---|---|---|---|---|
| Rust | `.rs` | `mod`, `use`, `crate::`, `self::`, `super::`, dependências `path` e externas declaradas | `Cargo.toml` (workspace, membros com `*` no último componente, tabelas de dependências) | Imports em corpos de função, macros complexas, código gerado, nomes dinâmicos |
| TypeScript / JavaScript | `.ts`, `.tsx`, `.js`, `.jsx` | `import`, `export ... from`, `require(...)`, `import(...)` com literal; `tsconfig` local (`baseUrl`, `paths`, `extends`) | `package.json` (runtime/dev/peer/optional/workspace) | `tsconfig` externo, workspaces resolvidos por registry, templates, imports dinâmicos construídos em tempo de execução |
| Python | `.py` | `import`, `from ... import`; comentários e strings triplas mascarados | `pyproject.toml` (PEP 621) | `import *`, nomes absolutos sem sufixo, imports relativos fora da raiz, Poetry/uv específicos, resolução dinâmica |
| Go | Nenhuma | Nenhuma relação de código | `go.mod` (`module`, `require`, `replace`, `exclude`) | Todo o código `.go`; diretivas não compreendidas viram limitação |
| Java / C# / C++ / Ruby | Nenhuma | Nenhuma | Nenhum | Código e dependências; contados como sem analisador quando a extensão é conhecida |

## Verificações do check-up — decisão final da 8.4.0

Ordem decidida pelo valor observado em [baseline.md](../validation/etapa-8/baseline.md), pelo custo de execução e pelo risco de conclusão injustificada. Nenhuma verificação abaixo depende de `auditor.toml`. Status “implementado” significa que a regra já tem fixtures positiva e negativa e medição de falsos positivos; as verificações planejadas para 8.4.2 foram concluídas.

| Ordem | Identificador ou categoria | Implementação | Severidade | Pré-requisito | Evidência obrigatória | Limite conservador | Status |
|---:|---|---|---|---|---|---|---|
| 1 | `checkup.cycle` | 8.4.1 | `needs_review` | Arestas observadas entre arquivos com analisador disponível | Componente e até 8 arestas com arquivo, linha e declaração | Mínimo 2 nós; somente destinos associáveis de forma inequívoca a arquivo incluído; um achado por componente | Implementado na 8.4.1 |
| 2 | `checkup.duplicated_block` | 8.4.2 | `needs_review` | Arquivos de código com analisador já lidos pela varredura | Bloco normalizado e pares arquivo/linha; no máximo 3 localizações na evidência, com contagem do restante | Mínimo 4 linhas consecutivas, cada uma com 12+ caracteres após normalização; ignorar vazias, comentários, importações e pontuação isolada | Implementado na 8.4.2 |
| 3 | `checkup.concentration` | 8.4.2 | `needs_review` | Grafo observado com destinos resolvidos | Arquivo, número de origens/destinos distintos e até 5 exemplos | Mínimo 3 origens ou 3 destinos distintos para o mesmo arquivo; sinal contextual, não conclusão de acoplamento indevido | Implementado na 8.4.2 |
| — | Lacuna de testes, lint ou formatação | 8.4.2 | Não é achado: linha em `limitations` | Ausência de configuração reconhecida na raiz | Nomes procurados e diretório analisado | Nunca afirma qualidade baixa; apenas informa o que não pôde ser verificado | Implementado na 8.4.2 |
| — | Dependência declarada sem uso | Não implementar | — | Resolução confiável de pacotes externos | — | A resolução atual não distingue uso dinâmico, reexportação e ferramentas de build com segurança suficiente | Rejeitado |

As 12 regras de conformidade existentes permanecem dependentes de contrato válido e não mudam de `rule_id`, severidade ou evidência. O ciclo em check-up usa identificador próprio e `needs_review`, para não ser confundido com `dep.cycle` de conformidade (`warning`). O relatório de check-up é representado por `ExecutionMode::Checkup` e campo aditivo `checkup`, com `report_schema_version = 3` somente nesse modo; relatórios antigos e de conformidade continuam legíveis sem o campo.

Cada regra implementada tem fixture positiva e negativa, explicação no catálogo determinístico do núcleo e medição de falsos positivos contra as fixtures de referência. `checkup.cycle` foi medido em [8.4.1.md](../validation/etapa-8/8.4.1.md); as três verificações do check-up foram medidas novamente em [8.4.2.md](../validation/etapa-8/8.4.2.md): quatro positivos verdadeiros, seis negativos verdadeiros e zero falsos positivos.
