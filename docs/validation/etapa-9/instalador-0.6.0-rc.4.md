# Instalador e desinstalador da candidata `0.6.0-rc.4`

Data: 08/12/2026, com reconstrução em 09/12/2026. Base: `main` em `82fcbf6`, com as mudanças não publicadas de `E9.5.2`, `E9.7.1` e `E9.8.2`. Decisões: `E9.8.1` e `E9.8.2` em `docs/DECISIONS.md`.

**Status:** artefatos gerados e validados localmente. Nenhuma tag, release ou publicação foi feita.

## 1. Motivo

O instalador publicado `0.6.0-rc.3` não contém o resumo positivo do check-up nem o protocolo do piloto. Recompilar a `rc.3` com outro conteúdo criaria dois artefatos diferentes com a mesma versão. Por isso, os quatro manifestos, `Cargo.lock`, os dois lockfiles npm e o endpoint fixo do atualizador passaram a `0.6.0-rc.4`.

## 2. Versão e arquivos

| Arquivo | Alteração |
|---|---|
| `Cargo.toml` / `Cargo.lock` | `0.6.0-rc.4` |
| `apps/desktop/package.json` / `package-lock.json` | `0.6.0-rc.4` |
| `extensions/vscode/package.json` / `package-lock.json` | `0.6.0-rc.4` |
| `apps/desktop/src-tauri/tauri.conf.json` | `0.6.0-rc.4` e endpoint fixo `v0.6.0-rc.4` |

Nenhuma regra, `rule_id`, schema, contrato ou comportamento de auditoria foi alterado.

## 3. Build

O linker MSVC existe em `C:\Program Files\Microsoft Visual Studio\2022\Community\VC\Tools\MSVC\14.44.35207\bin\HostX64\x64\link.exe`, mas não estava no `PATH`. O ambiente foi carregado com:

```powershell
& 'C:\Program Files\Microsoft Visual Studio\2022\Community\Common7\Tools\Launch-VsDevShell.ps1' -Arch amd64 -SkipAutomaticLocation
```

Sem a chave privada do atualizador, foi usado um override temporário fora do repositório apenas para desativar `createUpdaterArtifacts` neste build local:

```json
{"bundle":{"createUpdaterArtifacts":false}}
```

Comando executado:

```powershell
npm --prefix apps/desktop run tauri -- build --config <arquivo-temporario>
```

Resultado: **código `0`**. O `beforeBuildCommand` recompilou a CLI release e copiou `resources/cli/vibe-coding-auditor-cli.exe`; o binário responde `vibe-coding-auditor-cli 0.6.0-rc.4`.

Em 09/12/2026 o instalador foi reconstruído com as correções de experiência do assistente (`E9.8.2`): Descoberta sem duplicar Organização, etapa de camadas omitida na estrutura básica, explicações de módulos/camadas/domínios, navegação fixa e alinhamento de campos. Por decisão explícita do usuário, o número permaneceu `0.6.0-rc.4` e o artefato local anterior foi substituído; nada havia sido publicado.

Artefato gerado:

- `target/release/bundle/nsis/Vibe Coding Auditor_0.6.0-rc.4_x64-setup.exe`
- Tamanho: **7.137.344 bytes**

## 4. Assinatura local

O instalador foi assinado com o certificado autoassinado já presente em `Cert:\CurrentUser\My`:

```powershell
& 'C:\Program Files (x86)\Windows Kits\10\bin\10.0.26100.0\x64\signtool.exe' sign /sha1 DA8DAE5452137945074F86DF85846E7F11893960 /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 <instalador>
```

Verificação com `Get-AuthenticodeSignature`:

| Campo | Valor |
|---|---|
| `Status` | `Valid` |
| `StatusMessage` | `Assinatura verificada.` |
| `Subject` / `Issuer` | `CN=Vibe Coding Auditor (autoassinado), O=Vibe Coding Auditor` |
| `Thumbprint` | `DA8DAE5452137945074F86DF85846E7F11893960` |
| Carimbo de tempo | presente, respondente DigiCert |
| SHA256 | `B875CC1AE7843419649EA896783A93E2764997E79E81399BD99E74A9A2B40DDB` |

A assinatura prova integridade e correspondência com a chave fixada; a cadeia autoassinada não é confiável para usuários finais e pode acionar SmartScreen.

## 5. Desinstalador

O desinstalador é o `uninstall.exe` gerado pelo template NSIS do Tauri durante a instalação, com o hook `apps/desktop/src-tauri/nsis/uninstall-hooks.nsh`. O mesmo instalador contém o app, a CLI e esse desinstalador.

Validação executada:

```powershell
& .\scripts\check-uninstall-cleanup.ps1
```

Resultado final: **código `0`**, com 12 asserções `PASS`:

- instalação silenciosa terminou com código `0`;
- `uninstall.exe` foi instalado;
- desinstalação com `/S /DELETEAPPDATA` removeu o diretório de dados e o `auditor.toml` da raiz registrada;
- `auditor.toml` de raiz não registrada foi preservado;
- desinstalação com `/S` preservou o banco de histórico, os dados e o `auditor.toml` registrado.

Na reconstrução de 09/12/2026 o teste partiu de `%APPDATA%\com.vibecodingauditor.desktop` ausente; ao final não restaram diretório de backup nem pasta temporária pendente.

## 6. Correção do script de validação

A primeira execução passou nas 12 asserções, mas terminou com código `1` no bloco `finally`: o `reg.exe import` escreve a mensagem de sucesso no stderr e `$ErrorActionPreference = Stop` a tratava como erro, interrompendo a restauração dos dados originais. O backup foi restaurado manualmente e o script foi corrigido para usar:

```powershell
Start-Process -FilePath 'reg.exe' -ArgumentList @('import', $entry.File) -Wait -PassThru -NoNewWindow
```

A restauração do diretório de dados também passou a ter `try/catch`, para que uma falha não impeça as etapas seguintes. O caminho padrão do instalador no script passou a apontar para a `0.6.0-rc.4`. A segunda execução terminou com código `0` e restaurou os dados corretamente.

## 7. Compatibilidade

- `report_schema_version`: 3 (check-up) e 2 (descoberta).
- SQLite: v4.
- Contratos: v1/v2/v3.
- 12 `rule_id`s de conformidade e 3 check-ups estáveis.
- Nenhuma dependência, regra, analisador ou `auditor.toml` de projeto auditado foi alterado.
- Versão publicada: `0.6.0-rc.3`, inalterada.
- O número `0.6.0-rc.4` foi mantido por decisão do usuário, apesar do novo conteúdo; como a candidata nunca foi publicada, o artefato local anterior foi substituído, sem dois artefatos oficiais com a mesma versão.

## 8. Limitações e próximo passo

- O artefato é **local e não publicado**; não é release oficial.
- Sem a chave privada do atualizador, não foram gerados `.sig` nem `latest.json`. O build local não serve para publicar atualização automática.
- Como `v0.6.0-rc.4` não foi publicada, a verificação de atualização do aplicativo instalado tende a falhar com `404` ao procurar `latest.json`; isso é esperado nesta candidata local.
- A cadeia autoassinada não é confiável no Windows dos usuários finais.
- Não houve teste em VM limpa, em outro Windows ou em host sem Rust/Node.
- O piloto humano da 9.7 foi concluído em 09/12/2026 conforme confirmação do responsável (`E9.7.2`); formulários e métricas detalhadas não foram anexados ao repositório.
- Para publicar, ainda é necessário CI verde no commit, tag `v0.6.0-rc.4`, execução do workflow de release com os segredos e confirmação explícita.
