# Solução de problemas

| Sintoma | Causa provável | O que fazer |
|---|---|---|
| O Windows avisa “Publicador desconhecido” ou mostra SmartScreen | O instalador é assinado com certificado autoassinado; o Windows não conhece a raiz | Confira o signatário nas propriedades e, sobretudo, o hash em `SHA256SUMS.txt`. |
| `Get-FileHash` não confere com `SHA256SUMS.txt` | Download incompleto ou arquivo trocado | Baixe novamente pela [release](https://github.com/dioneyfroes-coder/VibeCodingAuditor/releases/tag/v0.6.0-rc.3). Não instale o arquivo. |
| “Verificar atualizações” informa falha de rede ou manifesto ausente | Build local, sem `latest.json` publicado, ou URL da versão indisponível | Confira se `latest.json` existe na release da versão instalada. Builds locais não têm atualizador. |
| A extensão não encontra a CLI | O nome padrão não está no `PATH`, ou o caminho antigo ficou configurado | Defina `vibeCodingAuditor.cliPath` para `%LOCALAPPDATA%\Vibe Coding Auditor\resources\cli\vibe-coding-auditor-cli.exe`. Não é feita varredura recursiva. |
| A desktop mostra um histórico diferente do esperado | Desktop e CLI isolada usam bancos diferentes | Confira o campo **Banco de histórico**. Padrão da desktop: `%APPDATA%\com.vibecodingauditor.desktop\auditor.db`; padrão da CLI: `data/auditor.db`. |
| `audit` termina com código `1` | Existem achados de conformidade | Não é falha técnica. Use `--format json` ou a desktop para inspecionar os achados. |
| Projeto sem contrato parece “sem resultados” | A execução é de descoberta: há observações e sugestões, mas `findings` está vazio | Aba **Descoberta** na desktop, `analyze <pasta>` na CLI ou `discover <pasta>` para ver o que foi observado. Conformidade ainda não foi verificada. |
| TOML existente e inválido gera erro `2` | O contrato não passou na validação | Corrija `auditor.toml`. O Auditor não cai em descoberta automaticamente. |
| Cobertura aparece como parcial | Arquivos de código não foram analisados, ou há extensão sem analisador | Veja `coverage` e `skip_summary`. “Nenhum problema encontrado” vale apenas para o código analisado. |
| `module.unreferenced` parece código morto | É somente um proxy: o módulo não tem arestas resolvidas no grafo analisado | Verifique chamadas dinâmicas e integrações antes de remover qualquer arquivo. |
| `code.duplicated` aponta linhas repetidas semelhantes | A regra compara apenas linhas idênticas com 40+ caracteres | Confira a evidência; a regra não entende renomeações, blocos ou semântica. |
| A janela mostra um fundo claro breve ao abrir | Repaint inicial conhecido no WebView2 desta máquina | Não há correção nesta versão; o aplicativo continua utilizável. |
| Desinstalação silenciosa removeu ou preservou dados de forma inesperada | `/S` preserva dados por padrão | Use `/DELETEAPPDATA` quando a remoção for explicitamente desejada. |
| Ao desinstalar, um contrato não foi removido | A raiz nunca foi registrada pelo aplicativo | O desinstalador não procura `auditor.toml` no disco. Remova manualmente se desejar. |
| `tauri build` falha dizendo que a CLI não existe | O passo que prepara a CLI release não foi executado | Rode `cargo build --release -p auditor-cli` e repita o build. Detalhes em [Desenvolvimento](../development/DEVELOPMENT.md). |

Se o problema não estiver aqui, consulte [O que o Auditor verifica](WHAT_IT_CHECKS.md) para distinguir limitação conhecida de falha operacional.
