# Etapa 7.3 — Assinatura do instalador no CI

Registro da configuração validada em 28/11/2026. Nenhum certificado, PFX ou senha foi colocado no repositório; a assinatura acontece somente no workflow de release, a partir de segredos configurados no GitHub.

## Comportamento implementado

- `.github/workflows/release.yml` exige `WINDOWS_CERTIFICATE` (PFX em Base64) e `WINDOWS_CERTIFICATE_PASSWORD`. Se qualquer um estiver ausente, a etapa falha antes do build: uma release não pode ser publicada sem assinatura.
- `scripts/import-windows-certificate.ps1` decodifica o PFX em arquivo temporário, importa o certificado para `Cert:\CurrentUser\My`, lê a impressão digital e preenche temporariamente `bundle.windows.certificateThumbprint`, `digestAlgorithm: sha256` e `timestampUrl: http://timestamp.digicert.com` em `apps/desktop/src-tauri/tauri.conf.json`. O arquivo temporário é removido no `finally`.
- O Tauri chama `signtool` com esses campos. Depois do build, o workflow verifica `Get-AuthenticodeSignature` do `-setup.exe` e exige `Status = Valid` com certificado presente.
- As notas da release descrevem a assinatura e mantêm a orientação de conferir `SHA256SUMS.txt`; builds locais continuam sem assinatura.

## Verificação local

| Comando | Resultado |
|---|---|
| Certificado autoassinado temporário criado em `%TEMP%`, Base64 gerado e `scripts/import-windows-certificate.ps1` executado contra uma cópia de `tauri.conf.json` | `0`; impressão digital devolvida e gravada no JSON; `digestAlgorithm = sha256`; `timestampUrl = http://timestamp.digicert.com`; PFX temporário removido |
| Segunda execução com `CertificateBase64 = ' '` | `1`, com mensagem `WINDOWS_CERTIFICATE está vazio` |
| `npx --yes js-yaml .github/workflows/ci.yml` | `0` (YAML válido) |
| `npx --yes js-yaml .github/workflows/release.yml` | `0` (YAML válido) |
| `git diff --check` | `0` |

O certificado autoassinado usado no teste foi removido do repositório de certificados do usuário ao final. Ele serviu apenas para provar a decodificação, a importação e a edição temporária do manifesto; não foi usado para assinar um artefato publicado.

## Limitações

- Não há certificado configurado nos segredos do repositório neste trabalho; portanto a assinatura real no GitHub Actions e a confiança encadeada no Windows não foram exercitadas. Nenhuma tag será criada antes dessa validação.
- O timestamp usa o serviço público da DigiCert por padrão. Se o emissor do certificado exigir outro servidor de timestamp, o valor pode ser ajustado no parâmetro `-TimestampUrl` do script ou no chamador do workflow, com nova decisão documentada.
- O workflow falha fechado: uma release com segredos ausentes não é publicada. Isso impede a divulgação de build local não assinado como oficial.
