# Vibe Coding Auditor

Ferramenta local que examina a estrutura de um projeto, encontra riscos e inconsistências que consegue comprovar, explica o que significam e orienta o próximo passo. Foi pensada também para quem cria software com ajuda de IA e ainda está aprendendo programação.

## Para que serve

Muitos projetos crescem sem que ninguém tenha decidido claramente como as partes devem se relacionar. O Auditor lê o código e os arquivos de configuração, mostra o que encontrou e separa três situações: **problema comprovado**, **ponto que precisa de revisão** e **o que não foi possível verificar**. Ele não muda seu projeto e não decide por você.

Tudo acontece na sua máquina. Não há envio automático de código para serviços externos, nem dependência de internet ou de IA para funcionar.

## O que verifica hoje

- **Sem `auditor.toml`:** inventaria arquivos, mostra relações observadas no código, candidatos a módulo, manifestos reconhecidos e limitações de cobertura. Também resume que tipo de projeto parece ser, quais são as partes principais e como elas se conectam, separando confirmado de hipótese. A conformidade com uma arquitetura desejada ainda não foi verificada, e nenhuma observação é apresentada como violação.
- **Com `auditor.toml` válido:** compara a estrutura observada com o contrato que você aprovou, usando 12 regras determinísticas para dependências, ciclos, módulos, arquivos e duplicação de linhas.
- **Cobertura:** informa quais arquivos de código foram analisados, quais não foram e por quê. Linguagens com manifesto reconhecido, mas sem analisador de código, aparecem como limitação.

Não há nota geral de qualidade nem selo de “projeto saudável”. Veja [o que o Auditor verifica](docs/user/WHAT_IT_CHECKS.md) para os detalhes honestos por linguagem e por regra.

A desktop da candidata local `0.6.0-rc.5` também oferece uma aba opcional de **Análise assistida**: você configura um serviço de chat apenas em loopback, revisa a lista completa de documentos e trechos que seriam enviados e autoriza cada envio separadamente. É interpretação para revisão humana, nunca regra de auditoria nem aprovação de arquitetura. Sem provedor, tudo continua funcionando offline. Antes de usar, leia [Privacidade e segurança da análise assistida](docs/user/PRIVACY_ASSISTED_ANALYSIS.md).

## O que não verifica

- Não executa o projeto, seus scripts, testes ou builds.
- Não garante correção lógica, segurança ou ausência de bugs.
- Não substitui testes, revisão humana ou ferramentas especializadas.
- Não aprova uma arquitetura nem altera `auditor.toml`, código ou dependências sem sua autorização explícita.
- Não analisa o código de Go, Java, C#, C++ ou Ruby, embora possa ler alguns manifestos desses ecossistemas.

## Instalar

A versão publicada é Windows 11 x64. Baixe o instalador, a CLI em ZIP e a extensão VS Code na [release `0.6.0-rc.3`](https://github.com/dioneyfroes-coder/VibeCodingAuditor/releases/tag/v0.6.0-rc.3) e confira os hashes em `SHA256SUMS.txt`. O instalador é por usuário atual e não altera o `PATH`.

O certificado do instalador é autoassinado: o Windows pode mostrar “Publicador desconhecido”. A conferência do hash é a forma confiável de validar o download. Detalhes em [Instalação](docs/user/INSTALLATION.md) e [Solução de problemas](docs/user/TROUBLESHOOTING.md).

## Começar

1. Abra o aplicativo desktop e escolha a pasta do projeto. A leitura é somente leitura.
2. Execute a análise inicial. Sem contrato, você verá observações e limitações; com contrato aprovado, verá os achados de conformidade.
3. Abra um item: a explicação simples vem primeiro, e arquivo, linha, regra e evidência ficam sob “Detalhes técnicos”.
4. Se fizer sentido, use o Architecture Builder para descrever a arquitetura desejada. Ele mostra o diff e pede confirmação separada antes de gravar `auditor.toml`.
5. Para pedir ajuda a uma IA, gere o contexto de um achado, revise o texto e copie manualmente. Nada é enviado automaticamente. Se quiser uma leitura assistida dentro do app, abra a aba **Análise assistida**, revise a prévia e confirme o envio ao serviço local.

Também é possível usar a CLI instalada:

```sh
vibe-coding-auditor-cli audit <pasta>
```

O guia completo está em [Como usar](docs/user/USER_GUIDE.md).

## Documentação

| Assunto | Link |
|---|---|
| Primeiros passos e interpretação dos resultados | [Guia do usuário](docs/user/USER_GUIDE.md) |
| Regras, linguagens e cobertura real | [O que o Auditor verifica](docs/user/WHAT_IT_CHECKS.md) |
| O que é enviado à IA e o que nunca sai da máquina | [Privacidade da análise assistida](docs/user/PRIVACY_ASSISTED_ANALYSIS.md) |
| Download, instalação, atualização e desinstalação | [Instalação](docs/user/INSTALLATION.md) |
| Problemas comuns | [Solução de problemas](docs/user/TROUBLESHOOTING.md) |
| Escopo do produto e o que ele promete | [Escopo do produto](docs/product/PRODUCT_SCOPE.md) |
| Jornadas de uso | [Jornadas](docs/product/USER_JOURNEYS.md) |
| Capacidades por regra e linguagem | [Matriz de capacidades](docs/product/CAPABILITY_MATRIX.md) |
| Contrato e formatos internos | [Arquitetura](docs/architecture/) |
| Ambiente e comandos de desenvolvimento | [Desenvolvimento](docs/development/DEVELOPMENT.md) |
| Decisões técnicas | [DECISIONS.md](docs/DECISIONS.md) |
| Progresso das etapas | [ROADMAP.md](docs/ROADMAP.md) |
| Histórico de versões | [CHANGELOG.md](CHANGELOG.md) |
| Relatórios de validação | [Validação](docs/validation/) |

## Estado da versão publicada

`0.6.0-rc.3` é a pré-release publicada em 07/12/2026. Ela reúne as mudanças das Etapas 8 e 9; a `0.6.0-rc.2` permanece publicada como release anterior. A candidata `0.6.0-rc.4` foi preparada localmente em 08/12/2026 e reconstruída em 09/12/2026 com correções de experiência, mantendo o número, mas não foi publicada. A candidata local `0.6.0-rc.5` (25/12/2026) reúne as mudanças da Etapa 11 e tem instalador NSIS local assinado com certificado autoassinado, sem tag, release ou atualizador automático; a análise assistida opcional existe nesse estado local, não no instalador `0.6.0-rc.3` publicado. A versão estável `0.6.0` depende de nova decisão. Builds gerados localmente não são releases oficiais.
