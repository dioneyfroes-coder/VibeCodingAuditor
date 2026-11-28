# Etapa 7.6 — Assinatura autoassinada gratuita

Registro da decisão `E7.6` em 28/11/2026. O projeto não comprou certificado: a credencial de assinatura foi gerada localmente com cmdlets nativos do Windows e a chave privada existe somente nos segredos do repositório.

## Credencial gerada

| Campo | Valor |
|---|---|
| Assunto | `CN=Vibe Coding Auditor (autoassinado), O=Vibe Coding Auditor` |
| Impressão digital | `DA8DAE5452137945074F86DF85846E7F11893960` |
| Algoritmo | RSA 3072 bits, SHA-256, EKU `Code Signing` |
| Validade | 2026-11-28 a 2031-11-28 |
| PFX local | `C:\Users\dratz\AppData\Local\Temp\opencode\vca-selfsigned\code-signing.pfx`, fora do repositório |
| Segredos | `WINDOWS_CERTIFICATE` e `WINDOWS_CERTIFICATE_PASSWORD` |

A senha foi gerada aleatoriamente com `RNGCryptoServiceProvider` e nunca foi exibida. O PFX em Base64 e a senha foram enviados diretamente para os segredos do repositório; nenhum dos dois foi gravado em arquivo versionado.

`gh secret list` confirmou a presença de `TAURI_SIGNING_PRIVATE_KEY`, `WINDOWS_CERTIFICATE` e `WINDOWS_CERTIFICATE_PASSWORD`. A data de atualização dos dois segredos Windows foi 28/11/2026 às 23:36 UTC.

## Ajuste no workflow

- `scripts/import-windows-certificate.ps1` continua exigindo os dois segredos e importando o PFX em `Cert:\CurrentUser\My`.
- Quando o certificado é autoassinado (`Subject = Issuer`), o script copia apenas a parte pública para `Cert:\CurrentUser\Root` do runner. A chave privada permanece somente em `My`. Isso permite que `Get-AuthenticodeSignature` avalie a cadeia como válida **no runner**.
- O workflow passa a avisar no log quando o signatário for autoassinado e as notas de release informam que o Windows do usuário final não confia nessa raiz.
- Para uma CA pública, o comportamento anterior permanece: a raiz já é confiável pelo Windows e o script não altera a loja raiz.

## Verificação local

| Comando | Resultado |
|---|---|
| Geração com `New-SelfSignedCertificate`, `Export-PfxCertificate`, `Export-Certificate`/`X509Store` e `gh secret set` | `0`; segredos listados; thumbprint `DA8DAE5452137945074F86DF85846E7F11893960` |
| `signtool sign /fd SHA256 /sha1 <thumbprint> /tr http://timestamp.digicert.com /td sha256 <cópia do instalador>` | `0`; `Successfully signed` |
| `signtool verify /pa <cópia assinada>` | `0`; `Successfully verified`, algoritmo `sha256`, timestamp RFC3161 |
| `Get-AuthenticodeSignature -FilePath <cópia assinada>` | `Status = Valid`; mensagem `Assinatura verificada.`; signatário e emissor iguais ao certificado autoassinado |
| `powershell -File scripts/import-windows-certificate.ps1 ... -ConfigPath <cópia de tauri.conf.json>` | `0`; devolveu o thumbprint, preencheu `certificateThumbprint`, `digestAlgorithm = sha256` e `timestampUrl`, e restaurou a raiz do usuário |
| Entrada vazia em `CertificateBase64` | `1`; parâmetro obrigatório recusado antes de qualquer importação |
| `Get-ChildItem $env:TEMP -Filter 'vca-signing-*.pfx'` | vazio; o PFX temporário do script foi removido |

A cópia assinada para teste e o PFX auxiliar usado no teste do script estavam em `%TEMP%\opencode\vca-selfsigned` e não fazem parte do repositório.

## Limitações

- A validade `Valid` observada depende da raiz instalada no runner. Em máquinas de usuários, o Windows não conhece essa raiz: a assinatura não fornece publicador confiável e o SmartScreen pode avisar.
- A assinatura protege contra alteração do artefato depois do build, mas não substitui um certificado OV/EV de CA pública nem estabelece reputação.
- Para confiança pública sem compra, a alternativa é o SignPath Foundation para projetos open source, com candidatura e aprovação externa; não foi adotada nesta decisão.
- Nenhuma tag, release ou instalador público foi criado por esta validação local.
