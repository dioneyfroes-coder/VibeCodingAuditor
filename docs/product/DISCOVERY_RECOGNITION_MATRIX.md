# Matriz inicial de reconhecimento da descoberta

Status: **matriz da subfase 9.0**, congelada antes da implementação. Ela descreve o estado verificado no baseline (`docs/validation/etapa-9/baseline.md`) e o alvo das fases seguintes. Nenhuma capacidade marcada como "alvo" está implementada neste momento.

Data: 30/11/2026. Especificação do modelo: `docs/architecture/DISCOVERY_MODEL_E9.md`. Decisão: `E9.0`.

## Legenda

| Estado | Sentido |
|---|---|
| **Reconhecido hoje** | O núcleo já produz o dado, com evidência serializada e teste de regressão. |
| **Parcialmente reconhecido** | Um sinal é lido, mas sua significação arquitetural não é interpretada; o dado aparece cru ou agrupado de forma genérica. |
| **Não suportado** | Não há mecanismo determinístico no estado atual; a limitação deve ser explícita. |
| **Alvo 9.x (planejado)** | Capacidade especificada para as fases 9.1–9.4, ainda não implementada. |

## 1. Projetos-alvo

| # | Projeto de exemplo | Estado no baseline 9.0 | Alvo 9.x (planejado, não implementado) | Sinais mínimos exigidos | Limitação a declarar |
|---:|---|---|---|---|---|
| 1 | React + Vite em pacote único, sem backend local | **Parcial**: `package.json` é lido com dependências e escopos; nenhum componente nem papel é inferido | Componente único com papel `frontend` e ecossistema React/Vite | `react`/`react-dom` em runtime + `vite.config.*` + arquivos `.tsx`/JSX; ausência de sinal de servidor | Dependência React sozinha não prova aplicação; configuração declarada sem uso no código fica `média` |
| 2 | React + Express com `frontend/` e `backend/` | **Parcial**: candidatos por primeiro segmento (`frontend`, `backend`) e dependências lidas, sem papéis ou relação | Dois componentes, papéis `frontend` e `backend`/`api`, chamadas HTTP classificadas | manifests separados + inicialização de Express + rotas + chamadas literais com método/caminho | Nomes de pasta sozinhos não provam backend; destino por variável de ambiente fica `unresolved` |
| 3 | Monorepo npm com `workspaces` em `apps/web` e `apps/api`, Fastify na API | **Parcial**: workspaces e dependências `workspace:` são lidos como `local_packages`/`local_workspace` | Pacotes locais viram componentes; relação `frontend → backend` com estados explícitos | `workspaces` declarado + manifestos reconhecidos + evidência de rotas Fastify e chamadas no frontend | Pacote chamado `api` sem sinal de servidor permanece `unknown`/`baixa`; não dividir o monorepo em "apps" por nome |
| 4 | Frontend TypeScript e API Python em diretório separado | **Parcial**: manifesto Python lido, imports `.py` analisados; nenhuma associação entre as partes é inferida | Componentes separados quando houver evidência; associação entre linguagens permanece limitada | manifests/código de cada lado + chamada HTTP literal correspondível a rota declarada | Sem analisador de rotas Python nesta etapa, a associação fica `probable` ou `unresolved`; nunca "matched" por aproximação |
| 5 | Next.js full-stack em pacote único | **Parcial**: manifesto npm lido; framework não interpretado | Papel `full_stack`, sem divisão artificial em frontend e backend | `next` declarado + `next.config.*` + estrutura de rotas/páginas coerente no mesmo pacote | Dependência declarada sem uso observado fica `média`; ausência de separação física não é ausência de arquitetura |
| 6 | Estrutura com `src/domain`, `src/core`, `src/models`, `src/types` | **Parcial**: os quatro diretórios desaparecem dentro de um candidato genérico `src` | Responsabilidades sugeridas em qualquer profundidade, cada uma com caminho, sinais e ressalva | nome convencional + arquivos/extensões/imports coerentes no interior do diretório | Nome isolado resulta no máximo em `baixa`; não afirmar DDD, camadas ou isolamento real |

## 2. Casos de controle negativo e ambiguidade

| Cenário | Estado no baseline 9.0 | Resultado esperado na 9.x | Risco vigiado |
|---|---|---|---|
| Nomes convencionais usados com outro significado (por exemplo, `models/` com apenas folhas de estilo) | Nenhuma interpretação de responsabilidade | Conflito vira `não determinada` ou `baixa` com ressalva | Falso positivo de alta confiança |
| Projeto com nomes personalizados e sem pastas convencionais | Sem sugestão por nome; candidatos genéricos | Componentes reconhecidos por manifestos/código; responsabilidade `unknown` quando não houver sinal | Forçar rótulo convencional onde não existe |
| Dependência de framework declarada sem evidência de uso | Dependência aparece cru em `manifest.dependencies` | `média` com texto "declarado; uso no código não confirmado" | Usar manifesto como prova de comportamento |
| Frontend chamando URL externa | Nenhuma classificação de chamada HTTP | `external`, separada de relações entre componentes locais | Inventar backend local |
| Rotas e chamadas construídas dinamicamente | Nenhuma extração de chamada HTTP | `unresolved` ou `ambiguous`, sem URL inventada | Associar por aproximação |
| Chamada com `baseURL` ou variável de ambiente | Nenhuma extração de chamada HTTP | Chamada registrada com destino não confirmado | Declarar destino local sem prova |
| Go com manifesto lido, mas sem analisador de código Go | Manifesto e cobertura parcial já são explícitos | Continua sem analisador; nenhuma inferência de papel a partir de `go.mod` sozinho | Fingir compreensão de código sem analisador |
| Detectores Tauri e extensão → CLI no próprio Auditor | Já reconhecidos por caminhos fixos | Detectores especializados sobre o modelo genérico, sem perder `invoke` e `generate_handler!` | Perder cobertura atual ao generalizar |
| Ausência de `auditor.toml` | Já produz descoberta com `findings: []` | Continua sem erro e sem aprovação de arquitetura | Transformar sugestão em conformidade |

## 3. Fora do escopo desta matriz

Não há mecanismo previsto na Etapa 9 para: executar o projeto auditado; instalar ou baixar dependências; analisar todas as linguagens; identificar padrões de projeto arbitrários; atribuir nota de qualidade, segurança ou saúde; decidir automaticamente o contrato; substituir o Architecture Builder; enviar código ou relatórios para IA ou serviços externos. Essas ausências são limitações declaradas, não pendências silenciosas.

As 12 regras de conformidade e as 3 verificações do check-up não entram nesta matriz: elas permanecem estáveis e não recebem novo `rule_id` apenas para aumentar a quantidade de resultados.
