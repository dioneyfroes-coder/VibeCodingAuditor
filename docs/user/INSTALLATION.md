# Instalação

A distribuição atual é Windows 11 x64. A versão publicada é a pré-release `0.6.0-rc.3`, em [GitHub Releases](https://github.com/dioneyfroes-coder/VibeCodingAuditor/releases/tag/v0.6.0-rc.3). A versão estável `0.6.0` ainda não foi publicada. A candidata `0.6.0-rc.4` foi preparada localmente em 08/12/2026 e reconstruída em 09/12/2026 com correções de experiência, mantendo o número, mas não foi publicada. A candidata local `0.6.0-rc.5` (25/12/2026) inclui as mudanças da Etapa 11, inclusive a aba opcional de análise assistida, e possui instalador NSIS local assinado com certificado autoassinado, sem `.sig`/`latest.json`, tag ou release; use-a apenas para teste local.

## Baixar e conferir

A release contém:

- instalador NSIS (`Vibe.Coding.Auditor_0.6.0-rc.3_x64-setup.exe`);
- assinatura do instalador (`.sig`) e `latest.json` para o atualizador;
- ZIP da CLI (`vibe-coding-auditor-cli`);
- extensão VS Code (`.vsix`);
- `SHA256SUMS.txt` e notas da release.

Confira o download antes de instalar:

```powershell
Get-FileHash <arquivo-baixado> -Algorithm SHA256
```

Compare o valor com a linha correspondente em `SHA256SUMS.txt`. A release `rc.2` trocou espaços por pontos no nome publicado do instalador, para que `latest.json` e os checksums batam com o asset baixado. O `SHA256SUMS.txt` também lista `release-notes.md`, que é o corpo da release e não é um asset separado.

## Instalar

1. Execute o instalador. A instalação é por usuário atual, em `%LOCALAPPDATA%\Vibe Coding Auditor`, sem elevação e sem alterar o `PATH`.
2. Para usar a CLI fora do instalador, extraia o ZIP em qualquer diretório. O histórico da CLI isolada fica em `data/auditor.db` por padrão; `--database <arquivo>` escolhe outro local.
3. Instale a extensão VS Code pelo `.vsix`, pela interface `Extensions → Install from VSIX...`.

O aplicativo desktop usa por padrão `%APPDATA%\com.vibecodingauditor.desktop\auditor.db`. O campo **Banco de histórico** permite escolher outro caminho.

## Assinatura

O instalador é assinado no workflow de release com um certificado **autoassinado**. O CI fixa a impressão digital do signatário e exige carimbo de tempo RFC3161, mas o Windows dos usuários não confia na raiz do projeto. Por isso, o instalador pode mostrar **“Publicador desconhecido”** e o SmartScreen. Isso é esperado; a verificação de integridade é o hash publicado.

Nenhum PFX, senha ou chave privada está versionado. Builds locais não são releases oficiais. Quando assinados nesta máquina, usam o mesmo certificado autoassinado e não geram `.sig` nem `latest.json`, que dependem da chave privada guardada nos segredos do CI.

## Atualizar

O atualizador é manual. Clique em **Verificar atualizações** na desktop: ela consulta um `latest.json` assinado publicado na release da versão corrente e mostra versão, data e notas antes de qualquer decisão. Download e instalação só começam após confirmação explícita. No Windows, o instalador fecha o aplicativo, que precisa ser aberto manualmente depois.

Não há verificação automática em segundo plano. A URL `latest.json` é fixada por versão; builds locais não publicam manifesto.

## Desinstalar

Na desinstalação interativa, o aplicativo lista os contratos registrados que serão removidos e pede confirmação. Após a confirmação, o diretório de dados do aplicativo e os `auditor.toml` das raízes registradas são removidos. Nenhuma outra raiz é procurada no disco.

Em instalação silenciosa, `/S` preserva os dados. Use `/DELETEAPPDATA` como confirmação explícita para removê-los. Atualizações preservam dados.

A extensão não grava contratos nem dados do histórico. Remover o `.vsix` não apaga projetos auditados.
