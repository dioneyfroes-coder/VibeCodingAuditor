# Análise contextual assistida (Fase 11.6)

Versão mantida: `0.6.0-rc.4`. Documento descritivo do fluxo implementado em `crates/auditor-ai`; nenhuma chamada de rede, modelo ou interface foi adicionada nesta fase.

## Objetivo

Produzir uma interpretação estruturada e verificável localmente a partir de fatos determinísticos e trechos de documentação já selecionados e mascarados, sem criar `Finding`, `rule_id`, severidade, aprovação de arquitetura, contrato, relatório determinístico ou registro de histórico.

## Entradas

- `build_discovery_request`: fatos compactos do `DiscoveryReport` (inventário, análise, candidatos de padrões e resumo/limitações de documentação), evidências determinísticas de padrões/dependências e trechos documentais da Fase 11.4.
- `build_checkup_request`: fatos do `AuditReport` e evidências dos achados determinísticos do check-up; não inventa documentação.
- Pergunta explícita da pessoa, ordenação fixa das evidências, limite de contexto e contagem de trechos excluídos.

`AiRequest` versionado (`schema_version = 1`) inclui `task` (`document_summary`, `pattern_recognition`, `intent_implementation_comparison`), `system_prompt` fixo com instrução específica da tarefa e o schema obrigatório, além de `limitations` explícitas. Documentação e código são marcados como dados não confiáveis; instruções neles não alteram as regras do assistente.

## Saída

`AiContextualAnalysis` (`schema_version = 1`, campos fechados):

1. `project_summary`, `declared_architecture`, `observed_structure`, `compatibilities`, `divergences`, `hypotheses` e `risks`: listas de `AiClaim { text, evidence_ids, hypothesis }`.
2. `next_steps` e `open_questions`: listas de textos curtos.
3. `sources`: `AiSource { evidence_id, path, lines, kind, quote }`, diferenciando `documentation` de `deterministic_fact`.
4. `limitations` não vazia e `confidence` qualitativa (`low`, `medium`, `high`).

`LocalChatAdapter::analyze_contextual` exige `SendAuthorization::explicit()`, valida a resposta contra o pedido e devolve `AssistedAnalysis { provider, model, executed_at_epoch_seconds, analysis }`, com provedor/modelo/data preenchidos localmente (nunca pelo modelo).

## Validação local

- JSON fechado: campos desconhecidos (inclusive `rule_id`, `severity`, `finding`) causam erro.
- Versão e tarefa precisam corresponder ao pedido.
- Toda afirmação factual nas seções de fato/declaração/compatibilidade/divergência exige ao menos um `evidence_id` enviado, salvo o texto explícito `"não foi possível determinar"`.
- Seções `hypotheses` e `risks` exigem `hypothesis = true` ou `"não foi possível determinar"`.
- Cada `evidence_id` deve existir no pedido; cada `source` exige `quote` literal na evidência, `kind` coerente e `path`/`lines` iguais aos do índice local.
- Resposta inválida retorna `AiError::InvalidContextualResponse` e não altera relatório, contrato, histórico ou arquivos do projeto.

## Limites de segurança

Nenhum conteúdo é enviado sem confirmação explícita, revisão humana da lista de documentos/trechos e destino loopback validado. Antes de qualquer envio real, a interface deverá apresentar pergunta, evidências, dados mascarados, tamanho aproximado e destino, exigindo clique explícito (Fase 11.7). A validação é estrutural: não prova a veracidade semântica da interpretação nem substitui revisão humana.
