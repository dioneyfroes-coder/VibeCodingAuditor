# Formato do contrato arquitetural

O contrato de um projeto auditado é `auditor.toml`. Ele é opcional: ausência significa descoberta, não erro. O arquivo pertence ao usuário e nunca é reescrito silenciosamente. O comando `auditor init <diretorio>` cria um modelo v3 sem sobrescrever contrato existente; o modelo gerado precisa de revisão e confirmação humanas antes de ser considerado aprovado.

## Campos

`schema_version` aceita `1`, `2` ou `3`.

- `[project] name`: nome do projeto.
- `[scan] include` e `exclude`: padrões de caminho relativo, com `/` como separador.
- `[architecture] style`: atualmente apenas `modular_monolith`; o perfil escolhido no Builder não é gravado.
- `[[architecture.modules]]`: `name`, `path`, `responsibility` e `allowed_dependencies`.
- `[[architecture.layers]]` (v2/v3): `name`, `modules`, `allowed_dependencies`.
- `[[architecture.domains]]` (v3, opcional): `name`, `modules`, `allowed_dependencies`. Cada módulo pertence a no máximo um domínio.
- `[[architecture.rules]]` (v3, opcional): `id`, `scope` (`module`, `layer` ou `domain`), `from`, `to`, `severity` e `justification`. São proibições declarativas; nenhum campo executa código.
- `[[architecture.exceptions]]` (v3, opcional): `rule`, `from`, `to`, `path` opcional, `justification` obrigatório e `expires_on` opcional. A data é metadado de revisão, sem expiração automática.

`responsibility` é descrição para pessoas: o auditor não interpreta texto livre como regra.

Exemplos:

- modelo gerado: [auditor.example.toml](../../auditor.example.toml);
- v2: [layer_boundaries/auditor.toml](../../tests/fixtures/projects/layer_boundaries/auditor.toml);
- v3: [contract_v3/auditor.toml](../../tests/fixtures/projects/contract_v3/auditor.toml).

## Validação

Campos desconhecidos, nomes ou caminhos duplicados, referências a módulos inexistentes, caminhos absolutos e versões de schema não suportadas são rejeitados com mensagem que nomeia o campo.

Em v2/v3, quando `layers` é declarado, cada módulo deve pertencer a exatamente uma camada. Também são rejeitados nomes de camada duplicados, lista vazia, auto-dependência, destino desconhecido, dependência duplicada, ciclo entre camadas e paths de módulos sobrepostos.

Em v3, são rejeitados domínios órfãos, módulo em dois domínios, ciclo de domínio, regra com campo executável e exceção sem justificativa.

## Precedência

Em v2/v3, `dep.not_allowed` tem precedência: se a lista do módulo já proíbe a aresta, a camada não gera segundo erro para a mesma ligação.

Em v3, a ordem completa é módulo → camada → domínio → regra personalizada. A primeira negação encerra a avaliação da aresta, e regras personalizadas só apertam a política. Módulo sem domínio quando há domínios gera limitação localizada, nunca erro. Dependência não resolvida permanece `dep.unresolved`, sem conclusão de camada ou domínio.

O identificador de `dep.layer_not_allowed` é `dep.layer_not_allowed:{origem}:{destino}:{path}`, sem linha: linha e evidência continuam fora da identidade. Regras personalizadas seguem o mesmo padrão, com o `id` da regra em `dep.custom_not_allowed`.

## Leitura e escrita

O núcleo lê v1, v2 e v3. Contratos v1/v2 existentes são convertidos para revisão no Builder, sem reescrita automática. `init` e o Builder geram v3. A gravação pelo Builder exige diff e confirmação separada; `Create` nunca sobrescreve arquivo existente e `Replace` confere o texto atual antes da substituição atômica.

A proposta completa e as decisões associadas estão em [CONTRACT_V3_PROPOSAL.md](CONTRACT_V3_PROPOSAL.md) e [CONTRACT_V2_PROPOSAL.md](CONTRACT_V2_PROPOSAL.md).
