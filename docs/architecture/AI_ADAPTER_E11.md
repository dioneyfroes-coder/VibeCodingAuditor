# Adaptador de IA da Etapa 11.5

## Decisão

O MVP usa **um único modo de provedor**: um serviço de chat em `http://` dentro
de loopback (`localhost`, `127.0.0.1` ou `::1`), com endpoint e modelo
configuráveis. O adaptador fica no crate `crates/auditor-ai`; o núcleo
determinístico continua sem cliente HTTP, sem credencial e sem modelo.

O modelo específico **não foi escolhido nesta rodada** porque o serviço Ollama
instalado na baseline não respondeu e nenhum outro serviço local foi iniciado.
A decisão fixa o protocolo, o limite de dados, a fronteira de rede e a
necessidade de confirmação; a escolha do modelo depende de serviço disponível e
de teste controlado na Fase 11.8.

## Comparação considerada

| Opção | Qualidade e citações | Privacidade | Latência e custo | Configuração | Resultado |
|---|---|---|---|---|---|
| Chat local compatível em loopback | Não medida nesta rodada; a validação local garante formato e citações verificáveis, não fluência do modelo | Nenhum dado sai da máquina pelo adaptador; o serviço local ainda precisa ser confiado pelo usuário | Latência local; custo é hardware/energia | Endpoint, modelo, timeout e limite de contexto | **Escolhida para o MVP** |
| Endpoint remoto autenticado | Provavelmente mais capaz, mas não testado com as mesmas perguntas/documentos | Exige envio explícito de trechos, chave em armazenamento seguro e consentimento por envio | Depende de rede e cobrança por token | Exige keychain, provedor, modelo, retry e política de retenção | Rejeitado nesta fase |
| Contexto manual já existente | Depende da IA escolhida pela pessoa | Nenhum envio pelo Auditor | Sem custo para o projeto | Nenhuma | Mantido como alternativa obrigatória |

Não houve teste de qualidade com provedor real: nenhum documento do projeto foi
enviado, nenhum modelo foi consultado e nenhum servidor foi iniciado. A tabela
registra critérios e decisão, não desempenho medido.

## Separação de responsabilidades

- **Core determinístico:** descoberta, análise, check-up, padrões, documentação
  e contexto manual continuam em `auditor-core`, sem mudança de dependência.
- **Context Builder:** `auditor-ai::build_request` transforma um
  `DiscoveryReport` já calculado em fatos compactos e trechos autorizados. A
  ordem é determinística, o limite incide sobre a serialização das evidências e
  os trechos excedentes aparecem em `skipped_evidence` e `limitations`.
- **AI Adapter:** `LocalChatAdapter` serializa a requisição, usa o transporte
  HTTP apenas em loopback e valida a resposta com
  `auditor-ai::parse_and_validate`. O transporte é interno ao crate; o código
  externo não consegue abrir a fronteira de rede diretamente.
- **Interface:** nenhuma mudança nesta fase. A prévia de documentos/trechos, o
  botão explícito e a apresentação interpretada pertencem às fases 11.6/11.7.

## Configuração

`AiProviderConfig` aceita apenas:

- `endpoint`: URL `http://` cujo host seja `localhost`, `127.0.0.1` ou `[::1]`;
- `model`: nome não vazio do modelo no serviço local;
- `timeout_ms`: de `1_000` a `300_000` (padrão `15_000`);
- `max_context_bytes`: de `1_024` a `1_048_576` (padrão `262_144`).

Não existe campo de chave, token ou credencial. Campos desconhecidos são
rejeitados na desserialização, de modo que `api_key` em arquivo de configuração
falha explicitamente. HTTPS foi excluído do MVP para evitar novas dependências
criptográficas; o tráfego permitido é somente HTTP dentro da mesma máquina.

## Fluxo e consentimento

1. A pessoa executa uma descoberta/auditoria normal, sem IA.
2. Um chamador futuro monta o pedido com `build_request`.
3. O chamador mostra a pergunta, as evidências, os limites e as ressalvas.
4. Somente após confirmação separada, ele constrói
   `SendAuthorization::explicit()` e chama `analyze`.
5. `analyze` recusa envio sem autorização, com cancelamento prévio ou com
   configuração remota; depois serializa o corpo e chama o transporte.
6. A resposta é aceita somente se for JSON com `summary`, `interpretation`,
   `citations`, `limitations` e `confidence`, sem campos desconhecidos, com
   citações existentes no pedido e aspas literalmente presentes na evidência.

A resposta nunca vira `Finding`, `rule_id`, severidade, contrato, aprovação ou
registro de histórico nesta fase.

## Erros previsíveis

| Situação | Resultado |
|---|---|
| Sem confirmação | `AiError::SendNotAuthorized` |
| Cancelamento antes da requisição | `AiError::Cancelled` |
| Endpoint remoto, HTTPS ou campo desconhecido | `AiConfigError` antes de construir o adaptador |
| Modelo divergente do pedido ou evidência vazia | `AiError::RequestMismatch` |
| Timeout do cliente | `AiError::Timeout` |
| Falha de conexão / `429` / `5xx` | `AiError::Unavailable` |
| `401` / `403` | `AiError::Authentication` |
| Outro status HTTP | `AiError::ProviderStatus`, com corpo curto e mascarado |
| JSON inválido, campo determinístico, citação inventada ou sem ressalvas | `AiError::InvalidResponse` |

Mensagens de erro passam por `ai_context::mask_secrets` e são limitadas a 512
caracteres. Prompts, documentos completos e respostas não são gravados em
SQLite, JSON de auditoria, logs ou arquivos do projeto.

## Dependência HTTP

`reqwest` já estava no grafo de dependências por meio do Tauri. O crate
`auditor-ai` passa a declará-lo diretamente com `blocking` e `json`, sem TLS,
sem cookies e sem compressão. O `Cargo.lock` ganha apenas a entrada do novo
crate e a ativação de `futures-channel`/`futures-sink` já presentes no grafo;
nenhuma nova criptografia, keychain ou runtime assíncrono é adicionado.

## Limitações

- Qualidade, latência e custo reais não foram medidos; o modelo escolhido pela
  pessoa precisa ser validado com o mesmo conjunto de perguntas/documentos.
- Cancelamento durante uma requisição iniciada não é suportado. A interface
  deve bloquear novos envios enquanto uma execução está em andamento.
- O serviço local pode encaminhar requisições para fora da máquina; o adaptador
  garante apenas o destino do próprio HTTP.
- A resposta é validada quanto a estrutura e citações, não quanto à veracidade
  da interpretação. Revisão humana continua obrigatória.
- Nenhuma interface usa o adaptador nesta fase; CLI e desktop mantêm apenas o
  contexto manual.
