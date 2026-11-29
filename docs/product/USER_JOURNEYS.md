# Jornadas de uso

Jornadas descritas a partir da tarefa da pessoa, não dos módulos do motor. Elas orientam a 8.3 (desktop), a 8.5 (contexto para IA) e a 8.6 (paridade entre interfaces).

## Jornada A —Primeiro contato, sem saber o que é arquitetura

1. A pessoa abre o aplicativo e escolhe uma pasta. A interface explica, em uma frase, que a ferramenta só lê arquivos e não muda o projeto.
2. Escolhe "Check-up rápido". Não precisa criar `auditor.toml`, nem saber o que ele é.
3. O resumo responde: o que foi verificado, o que foi encontrado, o que precisa de revisão, o que não pôde ser analisado e qual é o próximo passo. Não há nota de 0 a 100 nem selo de "projeto saudável".
4. Abre o primeiro item: título simples, o que encontramos, o que isso significa, por que merece atenção e o que fazer agora. Detalhes técnicos (regra, arquivo, linha, evidência) ficam em uma seção expansível.
5. Pede **Copiar contexto deste achado**, lê o texto gerado localmente, remove o que não quiser compartilhar e só então copia para a IA de sua escolha. O texto inclui limitações e pede causa, opções e riscos antes de qualquer alteração; nada é enviado automaticamente.
6. Só depois, se fizer sentido, abre o Architecture Builder. Ele começa perguntando o que o projeto faz e termina com diff e confirmação separada antes de gravar qualquer contrato.

**Critério de sucesso:** a pessoa consegue dizer o que o Auditor verificou e qual é o próximo passo sem conhecer os termos "módulo", "camada" ou "aresta".

## Jornada B —Projeto com contrato já aprovado

1. A pessoa escolhe uma pasta com `auditor.toml` válido.
2. A interface informa que a execução é de **conformidade** e mostra a versão do contrato. A distinção entre check-up, descoberta e conformidade aparece no resumo.
3. Os achados mostram erro comprovado, aviso, informação e revisão necessária como categorias separadas; `needs_review` nunca aparece como erro.
4. A pessoa abre evidência, compara com a regra declarada e decide se a arquitetura ou o contrato precisa mudar. O Auditor não altera nenhum dos dois.
5. Registra a execução no histórico de forma explícita e, em uma nova execução, vê o que mudou desde a anterior.

## Jornada C —Projeto criado com ajuda de IA

1. A pessoa não tem contrato e quer saber se o resultado "parece estruturado".
2. O check-up mostra sinais concretos (por exemplo, um ciclo entre arquivos ou trecho repetido) com arquivo e linha, e separa "encontramos" de "precisa de atenção" e "não conseguimos verificar".
3. O texto de cada item diz quando o comportamento pode ser intencional, para que uma escolha humana não seja tratada como erro.
4. A pessoa copia o contexto de um item para a IA pedindo explicação e opções, com instrução explícita para não alterar arquivos nem remover regras sem autorização.
5. Depois de decidir, usa o Builder para descrever a arquitetura desejada — a encontrada nunca é automaticamente aprovada.

## Jornada D —Projeto com mais de uma linguagem

1. O resumo mostra cobertura parcial com destaque: quais arquivos de código foram analisados e quais linguagens não têm analisador.
2. A pessoa consegue entender que "nenhum problema encontrado" vale apenas para o código analisado.
3. A matriz em [CAPABILITY_MATRIX.md](CAPABILITY_MATRIX.md) explica o que cada linguagem cobre, sem anunciar suporte completo com base apenas no manifesto.

## Jornada E —Reanálise

1. A pessoa repete a análise no mesmo projeto.
2. O resumo mostra o que mudou desde a execução anterior, usando identificadores estáveis e sem reescrever o histórico.
3. Mudança de texto ou linha de evidência não cria um achado novo; mudança de regra, origem, destino ou arquivo cria.

## Regras comuns a todas as jornadas

- Navegação por teclado, foco visível, contraste e rótulos acessíveis.
- Trocar de projeto limpa resultados e filtros anteriores.
- Nenhuma edição de arquivo, contrato ou dependência acontece sem ação explícita e confirmação separada.
- Nenhum conteúdo é enviado para fora da máquina sem uma ação explícita da pessoa.
- Na CLI, na desktop e na extensão, o mesmo achado mantém conclusão, evidência, regra, severidade e local; a interface apenas ajusta a quantidade de detalhe visível.
