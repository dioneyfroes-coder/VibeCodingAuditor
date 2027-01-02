# Matriz de capacidades

Base: `0.6.0-rc.3` (pré-release publicada em 07/12/2026), inspeção do código e execução das fixtures em 01/12/2026. "Código" significa analisador de relações implementado no núcleo; ler um manifest **não** implica analisar a linguagem. A seção de análise assistida descreve o estado do código local `0.6.0-rc.5` (não publicada), com validação estrutural parcial da Fase 11.8.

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

## Descoberta estrutural (sem contrato)

As linhas abaixo descrevem **observações**, não regras de conformidade. Elas não produzem `findings`, não aprovam dependências e não escrevem `auditor.toml`. A matriz de doze projetos em [9.7.md](../validation/etapa-9/9.7.md) registra determinismo, evidências e grupo de controle.

| Sinal reconhecido | Formas cobertas | Resultado serializado | Evidência | Confiança / estado | Limite explícito |
|---|---|---|---|---|---|
| Componentes e topologia | `Cargo.toml`, `package.json` (incluindo workspaces), diretórios sem manifesto e hierarquia de caminhos | `component_topology.components`, com `parent`, linguagens, ecossistemas e origem da unidade | Caminho do manifesto ou diretório | `unknown` quando não há sinal de papel | Nomes arbitrários não viram componente por si só quando não há manifesto nem agrupamento observável |
| Papéis prováveis | React/Vite, Next.js, Express/Fastify/NestJS, metadados npm (`bin`, `module`, `types`, `exports`), CLI Node, configuração Tauri/VS Code por conteúdo | `roles`, `specialized_label`, `role_confidence` | Manifesto + código/configuração quando convergentes | `alta` com convergência; `média` com declaração isolada; `baixa` com sinal periférico | `specialized_label` nunca aumenta confiança; nomes enganosos e nomes personalizados não passam de hipótese |
| Responsabilidades por diretório | `src/domain`, `src/core`, `src/models`, `src/types` em qualquer profundidade, com aliases iniciais | `directory_responsibilities` | Nome do diretório, extensão/conteúdo já lido e palavra-chave simples | `média` com corroboração; `baixa` com nome isolado ou conflito | Nunca `alta`; conflito vira ressalva/revisão, não escolha automática |
| Relações HTTP | Rotas Express/Fastify/NestJS literais e chamadas `fetch`/`axios` literais com método e caminho fixos | `integrations`, estados `matched`, `probable`, `external`, `unresolved`, `ambiguous`, `needs_review` | Arquivo, linha, método e caminho | `matched` somente com correspondência determinística; `probable` reservado | URL externa, interpolação, baseURL/proxy/env e múltiplos destinos não são forçados |
| Integrações locais | `invoke(...)` Tauri, `#[tauri::command]`, chamada literal da extensão à CLI | `integrations` com origem, destino e estado | Arquivo e linha do literal | Confirmada quando há literal e destino observável | Chamadas construídas em tempo de execução viram revisão ou limitação |
| Dependências declaradas | Tabelas de dependências dos quatro manifests reconhecidos | Lista de pacotes com escopo (runtime, dev, peer, opcional) | Manifesto e tabela | Somente declaração | Nenhuma dependência é aprovada, rejeitada ou marcada como usada |

## Por linguagem

Base: `0.6.0-rc.3`, decisões `E8.4.3` e `E9.2`–`E9.4`. “Código analisado” significa analisador determinístico de relações no núcleo; **ler um manifesto nunca implica analisar a linguagem**. “Confiança” descreve apenas o subconjunto declarado na coluna “Formas cobertas”: ela não avalia correção funcional, segurança ou qualidade do projeto.

| Linguagem | Extensões | Formas cobertas | Recursos não cobertos | Manifesto reconhecido | Confiança |
|---|---|---|---|---|---|
| Rust | `.rs` | `mod`, `use` (grupos, apelidos e glob), `crate::`, `self::`, `super::`, caminhos qualificados de módulos declarados e dependências locais `path` | `use` dentro de corpos de função, macros complexas, código gerado, nomes construídos em tempo de execução | `Cargo.toml`: workspace, membros com `*` no último componente e tabelas de dependências | Alta no subconjunto |
| TypeScript / JavaScript | `.ts`, `.tsx`, `.js`, `.jsx` | `import`, `export ... from`, `require(...)`, `import(...)` com literal estático; `tsconfig` local (`baseUrl`, `paths`, `extends`) | Especificadores dinâmicos, `tsconfig` externo, workspaces resolvidos por registry, templates e código gerado | `package.json`: runtime, dev, peer, optional e workspace | Alta no subconjunto |
| Python | `.py` | `import`, `from ... import`, imports relativos; comentários e strings triplas mascarados | `import *`, nomes absolutos sem sufixo, imports relativos fora da raiz, Poetry/uv específicos e resolução dinâmica | `pyproject.toml` no subconjunto PEP 621 | Alta no subconjunto |
| Go | `.go` | Nenhuma relação de código | Todo o código `.go`; diretivas fora do subconjunto viram limitação | `go.mod`: `module`, `require`, `replace`, `exclude` | Somente manifesto |
| Java | `.java` | Nenhuma | Código e dependências | Nenhum | Nenhuma para código |
| C# | `.cs` | Nenhuma | Código e dependências | Nenhum | Nenhuma para código |
| C / C++ | `.c`, `.cc`, `.cpp`, `.cxx`, `.h`, `.hpp` | Nenhuma | Código, includes e dependências | Nenhum | Nenhuma para código |
| Ruby | `.rb` | Nenhuma | Código e dependências | Nenhum | Nenhuma para código |
| PHP | `.php` | Nenhuma | Código e dependências | Nenhum | Nenhuma para código |
| Swift | `.swift` | Nenhuma | Código e dependências | Nenhum | Nenhuma para código |
| Kotlin | `.kt`, `.kts` | Nenhuma | Código e dependências | Nenhum | Nenhuma para código |
| Scala | `.scala` | Nenhuma | Código e dependências | Nenhum | Nenhuma para código |
| Dart | `.dart` | Nenhuma | Código e dependências | Nenhum | Nenhuma para código |
| Objective-C | `.m`, `.mm` | Nenhuma | Código e dependências | Nenhum | Nenhuma para código |
| Clojure | `.clj`, `.cljs` | Nenhuma | Código e dependências | Nenhum | Nenhuma para código |
| Elixir | `.ex`, `.exs` | Nenhuma | Código e dependências | Nenhum | Nenhuma para código |
| Erlang | `.erl` | Nenhuma | Código e dependências | Nenhum | Nenhuma para código |
| F# | `.fs`, `.fsx` | Nenhuma | Código e dependências | Nenhum | Nenhuma para código |
| Haskell | `.hs` | Nenhuma | Código e dependências | Nenhum | Nenhuma para código |
| Lua | `.lua` | Nenhuma | Código e dependências | Nenhum | Nenhuma para código |
| Perl | `.pl` | Nenhuma | Código e dependências | Nenhum | Nenhuma para código |
| PowerShell | `.ps1` | Nenhuma | Código e dependências | Nenhum | Nenhuma para código |
| R | `.r` | Nenhuma | Código e dependências | Nenhum | Nenhuma para código |
| Shell | `.sh` | Nenhuma | Código e dependências | Nenhum | Nenhuma para código |
| Visual Basic | `.vb` | Nenhuma | Código e dependências | Nenhum | Nenhuma para código |
| Python (legado) | `.pyw` | Nenhuma | Todo o código `.pyw`, embora `pyproject.toml` seja lido | `pyproject.toml` | Somente manifesto |

Quando essas extensões entram no inventário, aparecem em `coverage.unsupported_code_extensions` e o resumo de `audit`, de `analyze` e da desktop informa explicitamente que a cobertura é parcial. O `checkup` e a descoberta sem contrato inventariam somente extensões com analisador e declaram essa limitação. Nenhuma dessas linguagens é anunciada como suportada por causa do manifesto.

Na descoberta estrutural, React/Next.js/Express/Fastify/NestJS e Vite são reconhecidos por dependências e arquivos de configuração declarados; Tauri e a extensão VS Code são reconhecidos por conteúdo, não pelo caminho da pasta. `pyproject.toml` e `go.mod` são lidos para dependências, mas papéis de aplicação não são inferidos pelo nome de distribuição Python nem código Go é analisado. Confiança alta exige manifesto e sinal de papel convergentes; diretórios convencionais e nomes personalizados ficam em nível baixo/médio.

### Critério para incluir nova linguagem

Nenhuma linguagem nova foi acrescentada nesta subfase. A inclusão futura exige, nesta ordem:

1. Demanda real registrada (emissão, decisão ou fixture de projeto representativo), não suposição de mercado.
2. Analisador determinístico e somente leitura, com evidência de arquivo, linha e especificador para cada relação observada.
3. Fixtures positivas e negativas, incluindo casos que podem gerar falso positivo, com medição publicada no relatório da subfase.
4. Definição explícita de formas cobertas e não cobertas nesta matriz; manifesto reconhecido permanece prova somente de dependências declaradas.
5. Verificação de custo, limitações e privacidade, sem execução de código do projeto, scripts de build ou consulta externa.

Quando houver demanda, a prioridade é avaliada por evidência registrada, disponibilidade de analisador sintático mantido e custo das fixtures de regressão. Go é o único caso com manifesto já lido e código ainda sem analisador; isso não cria prioridade automática.

## Verificações do check-up — decisão final da 8.4.0

Ordem decidida pelo valor observado em [baseline.md](../validation/etapa-8/baseline.md), pelo custo de execução e pelo risco de conclusão injustificada. Nenhuma verificação abaixo depende de `auditor.toml`. Status “implementado” significa que a regra já tem fixtures positiva e negativa e medição de falsos positivos; as verificações planejadas para 8.4.2 foram concluídas.

| Ordem | Identificador ou categoria | Implementação | Severidade | Pré-requisito | Evidência obrigatória | Limite conservador | Status |
|---:|---|---|---|---|---|---|---|
| 1 | `checkup.cycle` | 8.4.1 | `needs_review` | Arestas observadas entre arquivos com analisador disponível | Componente e até 8 arestas com arquivo, linha e declaração | Mínimo 2 nós; somente destinos associáveis de forma inequívoca a arquivo incluído; um achado por componente | Implementado na 8.4.1 |
| 2 | `checkup.duplicated_block` | 8.4.2 | `needs_review` | Arquivos de código com analisador já lidos pela varredura | Bloco normalizado e pares arquivo/linha; no máximo 3 localizações na evidência, com contagem do restante | Mínimo 4 linhas consecutivas, cada uma com 12+ caracteres após normalização; ignorar vazias, comentários, importações e pontuação isolada | Implementado na 8.4.2 |
| 3 | `checkup.concentration` | 8.4.2 | `needs_review` | Grafo observado com destinos resolvidos | Arquivo, número de origens/destinos distintos e até 5 exemplos | Mínimo 3 origens ou 3 destinos distintos para o mesmo arquivo; sinal contextual, não conclusão de acoplamento indevido | Implementado na 8.4.2 |
| 4 | `checkup.unresolved_local_import` | 10.3 | `needs_review` | Observações de dependência com alvo relativo literal (`./`/`../`) e resolução `unresolved` | Arquivo, linha, alvo, evidência e detalhe do analisador | Apenas alvos relativos literais em TS/JS/Python analisados; resolve mapeamento conservador `.js/.jsx/.mjs/.cjs`→TS/JS no inventário; não inclui não-relativos, aliases, dinâmicos, exports conditions ou linguagens sem analisador | Implementado na 10.3 (`E10.3`) |
| 5 | `checkup.component_boundary` | 10.2.1 | `needs_review` | Topologia com componentes, papéis únicos e confiança alta; import estático resolvido entre arquivos internos de componentes distintos | Nomes dos componentes, arquivo/linha de origem, arquivo resolvido e declaração; até 5 importações por relação | Exclui papel `unknown`/ambíguo, confiança média/baixa, mesmo componente, componentes compartilhados (`shared`/`common`/contratos/tipos/libs) e relações HTTP | Implementado na 10.2.1 (`E10.2.1`) |
| — | Lacuna de testes, lint ou formatação | 8.4.2 | Não é achado: linha em `limitations` | Ausência de configuração reconhecida na raiz | Nomes procurados e diretório analisado | Nunca afirma qualidade baixa; apenas informa o que não pôde ser verificado | Implementado na 8.4.2 |
| — | Dependência declarada sem uso | Não implementar | — | Resolução confiável de pacotes externos | — | A resolução atual não distingue uso dinâmico, reexportação e ferramentas de build com segurança suficiente | Rejeitado |

As 12 regras de conformidade existentes permanecem dependentes de contrato válido e não mudam de `rule_id`, severidade ou evidência. O ciclo em check-up usa identificador próprio e `needs_review`, para não ser confundido com `dep.cycle` de conformidade (`warning`). O relatório de check-up é representado por `ExecutionMode::Checkup` e campo aditivo `checkup`, com `report_schema_version = 3` somente nesse modo; relatórios antigos e de conformidade continuam legíveis sem o campo.

Cada regra implementada tem fixture positiva e negativa, explicação no catálogo determinístico do núcleo e medição de falsos positivos contra as fixtures de referência. `checkup.cycle` foi medido em [8.4.1.md](../validation/etapa-8/8.4.1.md); as três verificações originais do check-up foram medidas novamente em [8.4.2.md](../validation/etapa-8/8.4.2.md): quatro positivos verdadeiros, seis negativos verdadeiros e zero falsos positivos. As verificações `checkup.unresolved_local_import` e `checkup.component_boundary` foram medidas com fixtures dedicadas em [10.3.md](../validation/etapa-10/10.3.md) e [10.2.1.md](../validation/etapa-10/10.2.1.md).

## Análise contextual assistida (opcional) — decisões `E11.7`–`E11.9`

A interpretação assistida **não é regra de auditoria**, não produz `findings`, `rule_id`, severidade, aprovação de dependências, contrato, histórico nem altera o check-up ou a conformidade. Ela fica em uma aba separada da desktop e em uma seção opcional do Architecture Builder; CLI e extensão VS Code continuam oferecendo somente exportação manual de contexto, sem fingir IA integrada. Política completa em [Privacidade e segurança da análise assistida](../user/PRIVACY_ASSISTED_ANALYSIS.md).

| Superfície | O que oferece | Pré-requisito e consentimento | Limite explícito |
|---|---|---|---|
| Desktop — aba "Análise assistida" | Pergunta única (`document_summary`, `pattern_recognition` ou `intent_implementation_comparison`), prévia completa do pedido, resultado em linguagem comum com fatos/declarações/hipóteses separados, fontes com revelação do arquivo no explorador, cópia com fontes e fallback manual | Configuração explícita de endpoint em loopback, modelo, timeout e limite; revisão da lista de documentos/trechos e do tamanho antes de clicar em "Analisar com IA (serviço local)"; impressão digital confere que o conteúdo não mudou desde a prévia | Nenhum chat autônomo, nenhuma ferramenta, nenhum envio remoto/HTTPS, nenhum modelo iniciado automaticamente; sem provedor ativo, check-up, descoberta e Builder continuam funcionando |
| Desktop — Architecture Builder | Sugestão de um dos três perfis existentes (`modular_monolith`, `layered_monolith`, `clean_hexagonal`) com justificativa citada, ou "não foi possível determinar" | Mesma prévia e autorização explícita; aplicação ao rascunho exige clique separado depois de ler o resultado | Nunca grava `auditor.toml` fora do fluxo normal de diff e confirmação; sugestão não aprova arquitetura |
| Desktop — check-up / relatório / descoberta | "Copiar contexto" gerado pelo núcleo, revisável e copiável | Nenhum envio; decisão humana sobre destino | Fallback manual preservado, sem IA integrada |
| CLI e extensão VS Code | Exportação de contexto sobre achado ou resumo (quando disponível) | Nenhum envio | Não oferecem análise assistida integrada |

| Provedor / destino | Disponibilidade na candidata local `0.6.0-rc.5` | Restrição |
|---|---|---|
| Serviço de chat em loopback HTTP (`localhost`, `127.0.0.1`, `::1`, formato de chat compatível) | Único destino implementado na desktop; exige nome de modelo e confirmação explícita por envio | Padrão `http://127.0.0.1:11434/v1/chat/completions`, timeout 15 000 ms (1 000–300 000), limite 262 144 bytes (1 024–1 048 576); sem campo de credencial/`api_key`; nenhum serviço iniciado, modelo escolhido ou testado |
| Endpoint remoto ou HTTPS | Recusado por `AiProviderConfig::validate` antes de montar ou enviar o pedido | Sem exceções no MVP; sem autenticação externa |
| Copiar contexto manual (sem provedor) | Desktop (`Copiar contexto`) e CLI (`context`) | Nenhuma conexão aberta pelo Auditor; destino e envio ficam sob decisão humana |

A validação estrutural de `auditor-ai` garante `evidence_id`, `quote`, `path`, `lines` e `kind` contra o pedido revisado, mas **não prova veracidade semântica** nem detecta contradição lógica entre citação e conclusão. O mascaramento de trechos é heurístico e não substitui revisão humana.

### Separação do que foi validado, medido em modelo real e permanece experimental (atualizado em 31/12/2026, `E11.17`/`E11.18`)

A Fase 11.8 permanece **parcial nos critérios técnicos e humanos**. Por decisão explícita do responsável (`E11.18`), suas pendências restantes foram **formalmente adiadas com risco aceito** para permitir o início da Etapa 12 (fases determinísticas 12.1–12.9). Nenhum critério não executado foi marcado como concluído, e a análise assistida continua **experimental**.

| Categoria | O que está comprovado | Evidência | O que NÃO está comprovado |
|---|---|---|---|
| **Validado estruturalmente / mecanicamente (offline ou loopback controlado)** | Recusa de endpoint remoto/HTTPS; consentimento explícito antes de envio; prévia completa exibida (inclui `system_prompt` e `response_format`); extração de `choices[0].message.content` e instalação condicional de `rustls` `ring` no transporte loopback (E11.12); envio de `response_format` `json_schema` (`strict=true`) em `analyze_contextual` e `analyze_builder_suggestion` (E11.16); `parse_and_validate_analysis` estrito (`deny_unknown_fields`, citações verificadas contra o pedido); **3/3 respostas mecanicamente válidas** com Qwen2.5-Coder-7B-Instruct Q4_K_M + `response_format` no Bionic `1.2.9+2` (`timeout_ms` do teste = `300_000`, E11.17); `prompt v2` aplicado em `69fdf10` (E11.14) | Testes de `auditor-ai`, `tests/evaluation.rs`, `tests/loopback_http.rs`, relatórios `docs/validation/etapa-11/11.8.md` e artefatos `e11-17/` | Veracidade semântica, coerência lógica, ausência de alucinação ou utilidade real para o usuário |
| **Avaliado com modelo real** | Gemma 4 E2B com `prompt v1`: **0/3** válidas (E11.12); Gemma 4 E2B com `prompt v2`: **0/3** válidas (E11.15); Qwen2.5-Coder-7B Q4_K_M + `prompt v2` + `json_schema`: **3/3** válidas mecânicas, latências de teste `62 018`–`125 213 ms` (soma `304 545 ms`), **0/3 sem defeitos semânticos relevantes** na revisão preliminar do agente (E11.17); reteste visual em janela real: caminho de erro com provedor real sem crash (E11.12, E11.13 no exe instalado) e caminho de sucesso com **mock OpenAI em loopback** (E11.12) | `docs/validation/etapa-11/11.8.md` (complementos E11.12, E11.13, E11.15, E11.17) | Sucesso ponta a ponta na UI real com provedor real e resposta válida/útil (só houve mock no caminho de sucesso visual) |
| **Experimental / adiado formalmente por `E11.18` (risco aceito, não concluído)** | Revisão semântica humana final das 3 respostas `E11.17`; contexto com 0 evidências `code:*` em `coherent`/`incomplete` e rótulo `(externa)` de `infra` sob investigação; `system_prompt` e `response_format` fora do `fingerprint()`; app/NSIS `0.6.0-rc.5` instalado ainda com `prompt v1` e sem `response_format`; timeout padrão da UI `15 000 ms` (na `E11.17`, 0/3 terminaria em 15 s); `ai_analyze` síncrono que bloqueia interação/UIA na espera e sem cancelamento em voo; limite de tamanho de `quote` (P4); piloto humano (alvo >= 5) e monorepo grande totalmente incluído | Itens nomeados com risco item a item em `docs/DECISIONS.md` (`E11.18`) e `docs/ROADMAP.md` | Aprovação de qualidade semântica, interatividade, latência aceitável no padrão da UI, desempenho em monorepo grande ou usabilidade por iniciantes |

**Efeito na Etapa 12:** snapshots, linha do tempo Git local somente leitura, comparação estrutural, riscos determinísticos e baseline (fases 12.1–12.9) não dependem de IA. A fase **12.10 (explicação por IA) está fora do escopo congelado** e só poderá ser aberta por decisão explícita futura após validação real da qualidade assistida. Publicação de release continua bloqueada (`E11.11`–`E11.17`): `0.6.0-rc.5` é apenas candidata local não publicada e `0.6.0-rc.3` continua sendo a pré-release pública.

## Snapshot estrutural determinístico — fase 12.1 (`E12.1`, código-fonte `main` não publicado)

Estado em **02/01/2027**: a fase **12.1** implementou o modelo de snapshot estrutural **exclusivamente no núcleo Rust** (`auditor_core::snapshot`, `crates/auditor-core/src/snapshot/`), sobre a versão de pacote `0.6.0-rc.5` (sem bump, tag, release ou publicação). **Ele ainda não está na CLI, na aplicação desktop, no app/NSIS instalado nem na extensão VS Code** — essas integrações são da fase **12.8**. Especificação completa em `docs/architecture/STRUCTURAL_SNAPSHOT_E12.md` e validação em `docs/validation/etapa-12/12.1.md`.

| Capacidade | Estado na 12.1 | O que faz | Limites explícitos (o que NÃO faz / ainda não tem) |
|---|---|---|---|
| Modelo `StructuralSnapshot` (schema v1) | Implementado no núcleo (API Rust) | Projeta estado arquitetural observado de `DiscoveryReport` ou de `Inventory`+`Analysis`+`Option<DiscoveryCandidates>` em JSON canônico compacto com `content_hash` (SHA-256 de `content`); identidade `project.id` derivada de nome e raiz lógica relativa; `mode` `discovery`/`compliance` e `contract` `missing`/`present` explícitos | Não gera `findings`, `rule_id`, severidade nem aprova arquitetura; `checkup` é rejeitado (`UnsupportedMode`); não grava nem lê `auditor.toml` |
| Determinismo e imunidade a linhas/ordem | Implementado e testado | Mesma árvore/versão do motor → mesmo `content`, JSON e `content_hash`; IDs de componentes (`manifest:...`/`path:...`) e relações (`source->target`) imunes a linhas em branco/comentários e reordenação de coleções; campos `Option` serializados como `null` (nunca omitidos) | Hash cobre só `content`; mudanças em `mode`, `contract` ou `coverage` mudam `content_hash` por decisão explícita |
| Privacidade e redução de superfície | Implementado por construção | Sem caminhos absolutos do computador, sem `line`, sem conteúdo bruto/`evidence` textual de imports, sem `size`, sem `duplicate_lines`, sem `documentation` (trechos de documentos) e sem prompt de IA; `mask_secrets` e sanitização removem raiz, posições `:linha` e segredos conhecidos; `invoke`/URL dinâmicos viram placeholders fixos e HTTP perde query/fragmento | Mascaramento de segredos é heurístico, não prova formal; nomes de pacotes/módulos e URLs literais sem query permanecem; snapshot continua local por padrão |
| Política epistêmica e não aprovação | Implementado e revalidado em `validate()` | Separa `observed`/`probable`/`unknown` em 6 mapeamentos obrigatórios (papel, responsabilidade e módulo candidato nunca são `observed` de certeza funcional — papel/responsabilidade no máximo `probable`; candidato sempre `needs_confirmation = true`); `DiscoveryCandidates` `ambiguities` preservadas como `{subject, options}` | `observed` em `declared_package` significa limite de manifesto; `observed` em padrão significa hipótese forte observada, nunca conformidade aprovada |
| Leitura JSON estrita e compatibilidade de versões | Implementado | `from_json` valida objeto → `schema_version == 1` (`UnsupportedSchemaVersion` antes de campos desconhecidos) → chaves exatas (`deny_unknown_fields` + pré-checagem para variantes unitárias `missing`/`clean` do `serde`) → invariantes/FKs/política epistêmica (`validate`) → hash (`ContentHashMismatch`); `compatibility_with`/`ensure_compatible_with` bloqueiam diferença de schema, `engine.name`/`version`, projeto, `mode` ou `contract` | `compatibility_with` **não** compara topologia nem calcula diff (isso é a **12.4**); `content_hash` não é assinatura/autenticação; `from_json` não reexecuta analisadores nem recalcula ciclos |
| Cobertura, exclusões e afirmação por linguagem | Implementado | `coverage` registra contagens analisadas/não analisadas, `partial`, `unsupported_code_extensions`, todas as extensões em `languages` com `analyzer` (`rust`, `typescript_javascript`, `python` ou `null`), os 6 motivos de skip em ordem fixa com `reduces_coverage`, `inventoried_files`, `excluded_paths` (`Excluded` + `NotIncluded`) e `candidates_included`; `can_assert_language_unchanged(ext)` é conservador | Exclusão de diretório inteiro não casa sufixo `.{ext}` em `can_assert_language_unchanged` (embora mude `excluded_paths`/`content_hash`); analisadores cobrem só subconjuntos sintáticos (Rust, TS/JS, Python); `.go` tem manifesto `go.mod` lido mas **sem** analisador de código |
| Proveniência Git (`Commit` vs `WorkingTree`) | Modelo implementado; **sem leitor Git** | `provenance` fora de `content_hash` distingue árvore de commit (`commit_oid`, `tree_oid`, `parent_oids` em ordem preservada, `local_ref`) de working tree (`clean` sem listas, ou `dirty` com `staged`/`unstaged`/`untracked` não vazio em conjunto); limitação obrigatória de `dirty` afirma alterações não commitadas que não devem ser atribuídas ao último commit; OIDs 40/64 hex minúsculos validados | Na 12.1 proveniência chega por `SnapshotOptions` (dado externo): **não** abre `.git` nem prova que `content` veio do `commit_oid` informado; leitura Git local somente leitura é a fase **12.3** (linha do tempo, rebase, LFS, submódulos: 12.3) |
| Fallback sem `DiscoveryCandidates` e ciclos | Implementado | Sem candidatos (`candidates_included = false`), preenche `declared_modules`, `module_dependencies` (`allowed`/`forbidden`/`unresolved`) e `cargo_workspace`, usa fallback `file_dependencies` apenas de arestas `observed` com `resolution = unclassified` e emite ressalva + aviso de compatibilidade; ciclos de arquivo/componente/módulo via Tarjan de `dep.cycle` | Sem candidatos, listas de componentes, relações de componentes, integrações, padrões, módulos candidatos, ambiguidades e manifestos ficam vazias (perda declarada de cobertura, nunca ausência provada de relações); ciclos incluem auto-laços e não são recalculados em `from_json` |
| Persistência SQLite, baseline e histórico | **Não implementado na 12.1** | Nenhum | Migração SQLite aditiva, registro/listagem/obtenção de snapshots e marcação de baseline aceita são das fases **12.2** e **12.6**; `auditor.db` e `history/mod.rs` não foram alterados |
| Riscos determinísticos, relatório, CLI/desktop/VS Code, CI e IA | **Não implementado na 12.1** | Nenhum | Detecção de riscos (**12.5**), relatório acessível (**12.7**), CLI/desktop/extensão (**12.8**) e CI *report-only* (**12.9**) são fases futuras; **12.10 (IA) está fora do escopo congelado** por `E11.18` |
