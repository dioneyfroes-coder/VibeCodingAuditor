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

## Verificações candidatas ao check-up (decisão da 8.4)

| Candidata | Valor observado na baseline | Custo | Risco de falso positivo | Decisão preliminar |
|---|---|---|---|---|
| Ciclos entre arquivos descobertos | Alto: ciclo é estrutura observável e já existe algoritmo no núcleo | Baixo (reusa SCC) | Baixo se evidência for obrigatória e severidade for revisão | Implementar primeiro |
| Duplicação de blocos com normalização conservadora | Médio-alto em projeto de IA (`ai_assisted`) | Médio (leitura de linhas já feita) | Médio; exige limite e evidência de todos os trechos | Implementar com limites estreitos e medição |
| Dependência declarada sem uso | Médio | Médio | Alto quando a resolução não é completa | Não implementar sem resolução confiável |
| Concentração/acoplamento em componentes descobertos | Médio | Baixo-médio | Médio; é sinal contextual | Avaliar depois de ciclos e duplicação |
| Ausência de testes/lint/formatação | Médio para quem está aprendendo | Baixo (presença de arquivos/config) | Alto como "prova" de qualidade | Mostrar apenas como lacuna de verificação, nunca como erro |

A lista final, os limites numéricos e as permissões de severidade são fixados na 8.4, com fixtures positivas e negativas e medição em [baseline.md](../validation/etapa-8/baseline.md).
