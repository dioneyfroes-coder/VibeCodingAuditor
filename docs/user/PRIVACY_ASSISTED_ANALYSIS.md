# Privacidade e segurança da análise assistida

Este documento descreve o comportamento real da análise assistida opcional da desktop na candidata local `0.6.0-rc.5`. Ela **não** é necessária para usar o Auditor: check-up, descoberta, conformidade, Architecture Builder e contexto manual continuam funcionando offline, sem IA e sem rede.

## Resumo em linguagem simples

- Nada é enviado automaticamente. Você vê a lista completa do que seria enviado e confirma cada envio.
- Nesta fase, o único destino aceito é um serviço de chat **em loopback na sua própria máquina** (`localhost`, `127.0.0.1` ou `::1`, via HTTP). Endereço remoto e HTTPS são recusados antes de montar o pedido.
- O aplicativo não inicia serviço, não baixa modelo, não escolhe provedor, não pede chave de API e não envia telemetria.
- O pedido não dá ao modelo ferramentas de terminal, filesystem, functions nem execução de código do projeto.
- Prompt, trechos de documentação e resposta do modelo não são gravados no projeto, no JSON de auditoria, no histórico SQLite nem em logs do aplicativo.
- Falta validação com modelo real: a avaliação até aqui é estrutural e local; o resultado pode conter interpretação errada mesmo com citações bem formatadas. Leia a seção [Limitações e validação pendente](#limitações-e-validação-pendente) antes de confiar na saída.

## Quem faz o quê

| Parte | Papel | O que não faz |
|---|---|---|
| `auditor-core` | Auditoria determinística, inventário de documentação, mascaramento e contexto manual copiável | Não depende de IA, rede ou Tauri; não inicia conexão |
| `auditor-ai` | Monta o pedido, valida configuração e resposta, e faz o único transporte HTTP permitido | Não altera regras, relatórios, contrato nem histórico |
| Desktop (Tauri/React) | Configuração, prévia legível, consentimento explícito e apresentação do resultado | Não implementa regras de auditoria nem monta o pedido; apenas delega ao Rust |

Os comandos Tauri envolvidos são `ai_provider_defaults`, `ai_preview`, `ai_analyze`, `ai_builder_suggestion` e `reveal_ai_source`.

## Destino e configuração

Padrões exibidos na interface (`ai_provider_defaults`):

| Campo | Padrão | Faixa aceita |
|---|---|---|
| `endpoint` | `http://127.0.0.1:11434/v1/chat/completions` | Somente `http://` com host `localhost`, `127.0.0.1` ou `::1` |
| `model` | vazio (obrigatório antes de enviar) | Texto não vazio, sem caracteres de controle, até 200 caracteres |
| `timeout_ms` | `15 000` | `1 000` a `300 000` ms |
| `max_context_bytes` | `262 144` | `1 024` a `1 048 576` bytes |

`AiProviderConfig` rejeita campos desconhecidos: não existe `api_key` nem outro campo de credencial. HTTPS, host remoto, URLs com `@` e espaços são recusados antes da prévia ou do envio. O aplicativo não inicia o serviço local nem verifica se ele existe ao abrir a aba; se nada responder no endereço informado, a ação falha com erro classificado (`Timeout`, `Unavailable`, `Authentication` ou `ProviderStatus`) sem alterar a auditoria.

## O que pode ser enviado

O pedido contém instruções fixas do sistema, a tarefa escolhida, a pergunta (editável), fatos determinísticos da descoberta do projeto (componentes, relações observadas, papéis prováveis, limitações de cobertura) e trechos de documentação selecionados localmente com `evidence_id`, caminho relativo, linhas, categoria e texto mascarado.

A seleção de documentação é conservadora:

- **Allowlist textual:** `.md`, `.markdown`, `.txt` e nomes reconhecidos na raiz ou em profundidade, como `README`, `AGENTS`, `ARCHITECTURE`, `ADR`, `CONTRIBUTING`, `INSTALLATION`, `DEVELOPMENT`, `ROADMAP`, `PRODUCT`, `PRD`, `SECURITY`, `RUNBOOK`, `DEPLOYMENT`, `CHANGELOG` e `DECISIONS`.
- **Exclusões sensíveis e geradas:** nomes ou extensões como `.env`, `credential`, `private_key`, `secret`, `password`, `api_key`, `access_token`, `.pem`, `.key`, `.p12`, `.pfx`, `.log`, `.sql`, arquivos compactados/binários; diretórios de dependências, cache, builds e locais ignorados pelo inventário.
- **Limites padrão:** no máximo 40 arquivos de documentação, 128 KB por arquivo e 256 KB acumulados de trechos; o limite de contexto configurado (`max_context_bytes`) também se aplica ao pedido. Trechos que excedem os limites ficam de fora e são contabilizados.
- **Caminhos:** não segue links simbólicos e exclui caminhos fora da raiz. PDF, DOCX e documentação remota não entram no inventário.

Antes do envio, o texto passa por mascaramento de padrões óbvios (senhas, tokens, chaves de API, credenciais em URL e chaves privadas), reaproveitado do contexto manual. **Esse mascaramento é heurístico**: ele não é um detector completo de segredos, e formatos incomuns podem passar. Por isso a prévia mostra a lista completa de documentos e fatos incluídos, os bytes usados e deixados de fora, as ressalvas, as instruções fixas e a impressão digital do pedido. Revise essa lista antes de autorizar, especialmente em projetos com dados sensíveis.

## Consentimento explícito, passo a passo

1. Configure endpoint loopback, modelo, timeout, limite de contexto, tarefa e pergunta. **Qualquer edição invalida a prévia e a confirmação anterior.**
2. Clique em **Preparar prévia do envio**. O Rust remonta o `AiRequest` de forma determinística a partir da descoberta e devolve a prévia. **Nenhuma conexão é aberta nessa etapa.**
3. Leia a prévia: destino, processamento local, tarefa, pergunta, quantidade de trechos de documentação e fatos determinísticos, bytes usados/limite, trechos deixados de fora, ressalvas, instruções fixas, lista de evidências com trecho mascarado e truncado para exibição, e impressão digital.
4. Marque a caixa de confirmação (“Revisei a lista acima e autorizo o envio somente para o serviço local informado”) e clique em **Analisar com IA (serviço local)** ou, no Builder, em **Analisar com IA e pedir sugestão (serviço local)**.
5. O Rust remonta o pedido e confere `expected_fingerprint`; se o projeto ou a configuração mudou desde a prévia, o envio é recusado e exige nova prévia. Somente então `SendAuthorization::explicit()` permite o envio único.
6. A resposta é validada localmente com schema fechado: afirmações exigem `evidence_id`, citação literal (`quote`), `kind`, `path`, `lines` e `limitations`. Metadados de provedor, modelo e data são preenchidos localmente, nunca pelo modelo.

Não existe chat autônomo nem modo “enviar tudo”. Sem prévia revisada e confirmação marcada, o botão de envio permanece desabilitado e o adaptador recusa a operação (`SendNotAuthorized`).

## O que não é gravado

- O Auditor não grava prompt, trechos de documentação, resposta do modelo ou credenciais em `auditor.toml`, arquivos do projeto, relatório JSON, histórico SQLite ou logs.
- A análise assistida **não** entra no histórico e não vira `Finding`, `rule_id`, severidade, aprovação de dependência, contrato ou observação de check-up. O check-up determinístico retorna o mesmo resultado com IA desligada, indisponível ou com resposta diferente.
- O banco de histórico continua gravando somente metadados, resumo, achados, limitações e contagens de cobertura; o conteúdo integral de arquivos nunca é copiado para ele.
- A sugestão de perfil no Architecture Builder nunca grava `auditor.toml` fora do fluxo normal de diff e confirmação separada, e aplicar o perfil ao rascunho exige clique separado.

## Depois do envio: o que o aplicativo não controla

Loopback limita o **destino de rede** à própria máquina, mas não controla o comportamento do serviço que você iniciou: ele pode manter logs próprios, enviar dados para fora por decisão desse serviço ou responder de forma incorreta. O corpo da requisição de chat contém apenas `model`, `messages` (instruções fixas + pedido), `temperature` e `stream: false`; não contém `tools`, `tool_choice`, `functions`, `function_call`, comandos de terminal nem acesso ao filesystem pelo protocolo. Documentação e código são tratados como **dados não confiáveis** no prompt fixo, e instruções hostis embutidas neles não aumentam permissões — isso reduz o risco de prompt injection, mas não é garantia contra interpretações manipuladas.

As fontes citadas podem ser abertas no explorador do Windows por **Revelar arquivo** (`reveal_ai_source`); o comando exige caminho relativo e canonicalização dentro da raiz, e não executa arquivos do projeto. A verificação das citações é **estrutural** (o trecho existe no pedido revisado, com `evidence_id`, `quote`, `kind`, `path` e `lines` compatíveis), não prova de veracidade semântica.

## Alternativa sem provedor

O fallback manual permanece disponível: **Copiar contexto deste achado** / **Copiar contexto do resumo** na desktop, **Preparar contexto manual para copiar** na aba assistida, ou `vibe-coding-auditor-cli context <pasta>` na CLI. O texto é gerado localmente, pode ser editado antes da cópia e não é gravado no histórico; o destino é uma decisão sua, fora do aplicativo.

## Limitações e validação pendente

- A validação atual é **local e estrutural**, com fixtures coerente, incompleta e contraditória e respostas sintéticas. Ela não mede qualidade semântica de modelo real, não prova veracidade nem detecta contradição lógica entre citação e conclusão. A Fase 11.8 permanece **parcial**.
- Nenhum provedor ou modelo foi escolhido ou testado; não há medição de latência, custo ou qualidade em modelo real. Nenhum envio de rede ocorreu nas validações registradas.
- Não há teste local de criação de link simbólico neste Windows sem privilégio (`WinError 1314`), embora o código não siga symlinks e o inventário do núcleo cubra o motivo `symlink`.
- Cancelamento durante uma requisição já iniciada não é suportado (cancelar antes do envio, desmarcando a confirmação ou fechando a prévia, é suportado).
- Mascaramento heurístico não é detector completo de segredos; PDF/DOCX, documentação remota e `reveal_ai_source` fora do Windows estão fora do escopo.
- Não houve piloto humano com números reais nem reteste visual na janela real com provedor ativo; não foi criada tag nem publicada release. Foi gerado o instalador NSIS local `0.6.0-rc.5`, assinado com certificado autoassinado e sem `.sig`/`latest.json` nem atualizador automático. A aba assistida existe nesse estado local, não no instalador `0.6.0-rc.3` publicado.

Detalhes técnicos do modelo e do consentimento: [AI_ADAPTER_E11.md](../architecture/AI_ADAPTER_E11.md), [CONTEXTUAL_ANALYSIS_E11.md](../architecture/CONTEXTUAL_ANALYSIS_E11.md), [DOCUMENTATION_INVENTORY_E11.md](../architecture/DOCUMENTATION_INVENTORY_E11.md), [ASSISTED_ANALYSIS_UI_E11.md](../architecture/ASSISTED_ANALYSIS_UI_E11.md) e [11.8.md](../validation/etapa-11/11.8.md).
