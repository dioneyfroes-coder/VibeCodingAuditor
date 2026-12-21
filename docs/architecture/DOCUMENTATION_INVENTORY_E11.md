# Modelo de inventário de documentação — Etapa 11.4

Este documento descreve o comportamento implementado pelo módulo
`crates/auditor-core/src/discovery/documentation.rs`. Ele é aditivo: o campo
`candidates.documentation` passa a existir no relatório de descoberta e, por
reutilização do mesmo modelo, também nos relatórios de auditoria e check-up que
serializam `DiscoveryCandidates`. Isso não altera `report_schema_version`,
regras, achados, contrato, SQLite, versão ou qualquer decisão arquitetural do
projeto analisado.

## Objetivo

Permitir que o Auditor selecione documentação textual local de forma
previsível, revisável e limitada. A seleção é entrada potencial para uma
análise contextual futura; ela não interpreta documentos e não aprova nada.

## Origem e allowlist

O inventário é separado do inventário de código. A raiz é canonicalizada e os
caminhos relativos usam `/`. A allowlist padrão aceita:

- `README.md`, `README.<idioma>.md` e equivalentes com extensão textual na
  raiz, desde que o stem seja `readme`;
- na raiz, os stems exatos `agents`, `architecture`, `adr`, `contributing`,
  `install`, `installation`, `development`, `developing`, `roadmap`, `product`,
  `prd`, `security`, `runbook`, `deployment`, `changelog` e `decisions`;
- ADRs numerados, como `0001-usar-modulos.md`, e nomes iniciados por `adr` em
  diretórios diferentes da raiz;
- arquivos `.md` e `.markdown` em `docs/`, em qualquer profundidade.

Outros formatos textuais e nomes fora dessas regras só entram por caminho extra
explícito. PDF, DOCX,
planilhas, apresentações, páginas web e documentação remota ficam fora do
escopo desta fase. Nenhuma ferramenta externa é executada para conversão.

Caminhos extras são informados por `DocumentationOptions.extra_paths` ou por
`--doc-path` repetido na CLI. Um caminho extra deve ser relativo à raiz, não
pode conter `..`, não pode ser absoluto, não pode resolver fora da raiz e não
pode ser link simbólico.

## Exclusões e segurança

São ignorados, em qualquer profundidade, `.git`, `target`, `node_modules`,
`dist`, `build`, `.venv`, `venv`, `.next`, `out`, `coverage`, `.turbo`,
`.vscode-test`, `e2e/artifacts`, `vendor`, `logs`, caches, `__pycache__`,
`.idea`, `.vscode`, `tests/fixtures` e `validation/targets`. Projetos de
exemplo não são documentação do projeto analisado.

São excluídos por política sensível arquivos com `.env*`, nomes que contenham
`credential`, `secret`, `password`, `api_key`, `access_token` ou `private_key`,
e extensões de chaves, certificados, credenciais, dumps, logs e binários.
A exclusão aparece no relatório com caminho, motivo e detalhe curto.

Nenhum link simbólico é seguido. A varredura não executa arquivos do projeto e
não faz requisições de rede. Documentos são tratados como dados não
confiáveis: instruções dentro de `README.md`, `AGENTS.md` ou ADRs não alteram
regras, permissões, ferramentas nem a execução do Auditor.

## Limites configuráveis

| Opção | Padrão | Finalidade |
|---|---:|---|
| `max_files` | 40 | limita a quantidade de arquivos selecionados |
| `max_file_bytes` | 131072 | limita o tamanho de cada arquivo |
| `max_context_bytes` | 262144 | limita o total de bytes dos trechos |

Na CLI, os limites são `--doc-max-files`, `--doc-max-file-bytes` e
`--doc-max-context-bytes`. Valores zero são válidos e excluem tudo com motivo
explícito, sem erro operacional. A ordem de seleção é por caminho relativo; a
ordem dos trechos é por caminho e linha inicial. Arquivos e trechos além dos
limites aparecem em `skipped`, com `FileLimit`, `TooLarge` ou `ContextLimit`.

## Estrutura dos trechos

Cada arquivo selecionado registra caminho, categoria, título, tamanho e
quantidade de trechos. Cada trecho registra:

- `path` e `category`;
- `title`, título do documento, e `section`, título da seção Markdown;
- `line_start` e `line_end`, ambos inclusivos e relativos ao arquivo de origem;
- `byte_size`, tamanho do texto já mascarado;
- `hash`, FNV-1a de 64 bits em 16 dígitos hexadecimais do texto mascarado;
- `text`, conteúdo do trecho já mascarado.

A divisão usa cabeçalhos ATX de `#` a `######`. O texto antes do primeiro
cabeçalho vira seção `início`. Linhas são preservadas; nenhuma seção é
reescrita para caber no limite — ela é inteiramente deixada de fora quando
excede o contexto restante.

Categorias funcionais: `architecture`, `product`, `operations`,
`installation`, `development` e `general`. As contagens por categoria são
aditivas e não classificam a qualidade da documentação.

## Mascaramento

O módulo reutiliza `ai_context::mask_secrets`, que oculta atribuições com nomes
sensíveis conhecidos, tokens Bearer, chaves AWS, credenciais em URL e linhas de
chave privada PEM. Isso cobre padrões óbvios, **não é um detector completo de
segredos**. Todo trecho precisa ser revisado antes de qualquer uso futuro com
IA. Nesta fase não há provedor, credencial, endpoint nem chamada de rede.

## Apresentação

Texto e Markdown mostram limites, contagens, arquivos selecionados, trechos
com intervalo de linhas e hash abreviado, exclusões agrupadas por motivo e
ressalvas. JSON traz os dados completos em `candidates.documentation`, incluindo
o texto mascarado. Nenhuma interface envia esse conteúdo automaticamente.

## Limitações conhecidas

- A allowlist pode deixar fora documentos relevantes com nomes incomuns; use
  `--doc-path` após revisar o caminho.
- Caminhos extras em diretórios gerados ou sensíveis continuam bloqueados.
- O mascaramento é heurístico e pode tanto omitir segredos não convencionais
  quanto alterar texto legítimo que se parece com uma atribuição sensível.
- A categorização é inferida por nome/pasta; não entende semântica do texto.
- A divisão por seção não reconhece títulos Setext (`===`, `---`).
- A seleção não compara documentação com código e não emite violações.
