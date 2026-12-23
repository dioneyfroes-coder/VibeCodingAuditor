# Interface da análise assistida — E11.7

## Limites

- `auditor-ai` continua sendo o único módulo com transporte HTTP e validação de resposta assistida; o núcleo `auditor-core` não depende de IA, rede ou Tauri.
- O adaptador Tauri (`apps/desktop/src-tauri/src/lib.rs`) apenas delegou comandos: `ai_provider_defaults`, `ai_preview`, `ai_analyze`, `ai_builder_suggestion` e `reveal_ai_source`.
- A interface React não implementa regras de auditoria, não reavalia evidências e não altera relatórios, `auditor.toml` ou histórico.

## Fluxo de consentimento

1. A pessoa configura endpoint em loopback, modelo, timeout e limite de contexto (padrões locais recebidos de `ai_provider_defaults`). Qualquer edição invalida a prévia.
2. `ai_preview` remonta o `AiRequest` de forma determinística a partir de `audit::discover_project` e devolve `AiPreview { request, fingerprint, destination, processing }`. Nenhuma conexão é aberta.
3. A interface exibe: destino, processamento local, tarefa, pergunta, quantidade de trechos de documentação e fatos determinísticos, bytes usados/limite, trechos deixados de fora, ressalvas, instruções fixas (em detalhes), lista completa de evidências com trecho mascarado truncado para exibição e impressão digital.
4. Somente após marcar a confirmação e clicar em "Analisar com IA (serviço local)" ou "Pedir sugestão", a interface chama `ai_analyze` / `ai_builder_suggestion` com `expectedFingerprint` e `confirmed: true`.
5. O Rust remonta o pedido e confere `request.fingerprint() == expected_fingerprint`. Se o projeto ou a configuração mudou, exige nova prévia. `LocalChatAdapter` exige `SendAuthorization::explicit()`, construído apenas quando `confirmed == true`.
6. A resposta é validada localmente em `auditor-ai` antes de voltar à interface; metadados de provedor, modelo e data são preenchidos localmente, nunca pelo modelo.

## Apresentação

- `apps/desktop/src/assistedAnalysis.ts` espelha os DTOs serializados e oferece helpers puros para resumo da prévia, lista de evidências, seções em linguagem comum, distinção entre declaração documental / fato observado / hipótese / não determinado e texto copiável com fontes e limitações.
- `apps/desktop/src/AssistedAnalysisPanel.tsx` é uma aba separada do check-up e da conformidade; mantém o fallback manual (`ai_context` + `AiContextPanel`) sem envio.
- `apps/desktop/src/BuilderSuggestionPanel.tsx` fica na primeira etapa do Builder. A aplicação do perfil sugerido ao rascunho usa o fluxo já existente (`preset_layers` + `setProfile`) mediante clique separado; a gravação de `auditor.toml` permanece no fluxo de diff e confirmação.
- `reveal_ai_source` valida que o caminho citado é relativo e canonicaliza dentro da raiz antes de revelar o arquivo no explorador do Windows; não executa conteúdo do projeto.

## Limitações

- Sem serviço de chat local ativo, a aplicação mantém integralmente o comportamento anterior; nenhum modelo é iniciado automaticamente.
- Cancelamento durante uma requisição já iniciada não é suportado.
- A validação estrutural não prova veracidade semântica; revisão humana e fontes continuam obrigatórias.
- Nenhum envio de rede, modelo consultado ou teste em janela real com provedor ocorreu nesta fase.
