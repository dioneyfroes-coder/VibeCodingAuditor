# Etapa 7.6/7.7 — Assinatura autoassinada gratuita

Registro da decisão `E7.6` em 28/11/2026 e da revisão `E7.7` no mesmo dia. O projeto não comprou certificado: a credencial de assinatura foi gerada localmente com cmdlets nativos do Windows e a chave privada existe somente nos segredos do repositório.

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

## Fluxo adotado após E7.7

- `scripts/import-windows-certificate.ps1` continua exigindo os dois segredos e importando o PFX em `Cert:\CurrentUser\My`.
- O script **não altera mais** `Cert:\CurrentUser\Root`. Ele devolve a impressão digital do certificado importado ao workflow.
- O workflow fixa essa impressão digital na etapa “Verificar assinatura do instalador” e só aceita o arquivo quando:
  1. existe certificado de assinatura;
  2. a impressão digital do signatário é exatamente a devolvida pela importação;
  3. o carimbo de tempo RFC3161 está presente;
  4. o status é `Valid`, ou `UnknownError` com `Subject = Issuer` (autoassinado).
- O log e as notas de release avisam que a cadeia não é confiável para usuários finais. Para uma CA pública, o status `Valid` é aceito normalmente e a raiz já é confiável pelo Windows.

## Execução da primeira release e revisão E7.7

A tag `v0.6.0-rc.2` foi criada no commit `52c4bf92cb08b38170525a8e7cf7fdb8b32ddee4`, após o CI do mesmo commit terminar com `verify` e `E2E Windows` em `success`. O workflow `Release Windows` #46204119285 passou no preflight em 16 segundos, mas o job de build travou no passo “Importar certificado de assinatura” e foi cancelado após `1h32m58s`. Nenhuma release, artefato público ou `latest.json` foi publicado nessa tentativa.

A hipótese é que a escrita na loja raiz do runner esperava uma confirmação interativa. Um teste local com `certutil -addstore -user Root` concluiu com êxito, mas a dependência da interação com a loja raiz foi removida pela decisão `E7.7`.

## Verificação local

### Credencial de produção

| Comando | Resultado |
|---|---|
| Geração com `New-SelfSignedCertificate`, `Export-PfxCertificate`, `Export-Certificate`/`X509Store` e `gh secret set` | `0`; segredos listados; thumbprint `DA8DAE5452137945074F86DF85846E7F11893960` |
| `signtool sign /fd SHA256 /sha1 <thumbprint> /tr http://timestamp.digicert.com /td sha256 <cópia do instalador>` | `0`; `Successfully signed` |
| `signtool verify /pa <cópia assinada>` | `0`; `Successfully verified`, algoritmo `sha256`, timestamp RFC3161 |
| `Get-AuthenticodeSignature -FilePath <cópia assinada>` com raiz local confiável | `Status = Valid`; mensagem `Assinatura verificada.`; signatário e emissor iguais ao certificado autoassinado |
| `Get-AuthenticodeSignature -FilePath <cópia assinada>` sem raiz local confiável | `Status = UnknownError`; cadeia terminou em certificado raiz não confiável; signatário correto e timestamp presente |

### Critério revisado em E7.7

| Comando | Resultado |
|---|---|
| Novo certificado autoassinado temporário, gerado apenas para o teste com chave exportável | `0`; PFX temporário criado fora do repositório |
| `scripts/import-windows-certificate.ps1` com o PFX temporário | `0`; devolveu o thumbprint, preencheu `certificateThumbprint`, `digestAlgorithm = sha256` e `timestampUrl` sem tocar a loja raiz |
| `signtool sign` na cópia do instalador com o certificado temporário | `0` |
| Critério do workflow aplicado à assinatura temporária | aceito: `UnknownError`, autoassinado, thumbprint igual ao fixado, timestamp presente |
| Critério do workflow com thumbprint divergente | rejeitado |
| `[System.Management.Automation.Language.Parser]::ParseFile('scripts/import-windows-certificate.ps1', ...)` | `0` erro |
| `npx --yes js-yaml .github/workflows/release.yml` | `0` |
| `git diff --check` | `0` |
| Entrada vazia em `CertificateBase64` | `1`; parâmetro obrigatório recusado antes de qualquer importação |
| PFX temporário do script | removido ao final; nenhum material privado versionado |

As cópias assinadas e os PFX auxiliares usados nos testes estavam em `%TEMP%\opencode\vca-selfsigned` e não fazem parte do repositório.

## Publicação final (`E7.8`)

O fluxo revisado foi exercitado de ponta a ponta no GitHub Actions. A tag `v0.6.0-rc.2` foi apontada para `e044ce8` depois do CI aprovado no run `46270504521`. O workflow `Release Windows` #46272079145 terminou com `0`: preflight em 19s e build/assínatura/publicação em 9m28s. A importação do certificado não travou e a loja raiz do runner não foi alterada.

O instalador publicado foi baixado novamente da release e verificado:

| Comando | Resultado |
|---|---|
| `Get-AuthenticodeSignature -FilePath <instalador baixado>` | `Status = Valid` |
| Signatário | `CN=Vibe Coding Auditor (autoassinado), O=Vibe Coding Auditor` |
| Impressão digital | `DA8DAE5452137945074F86DF85846E7F11893960`, igual à fixada no CI |
| `TimeStamperCertificate` | `True` — carimbo RFC3161 presente |
| `latest.json` | `version = 0.6.0-rc.2`; URL do instalador existente; assinatura igual ao `.sig` |

A primeira publicação (`46265206318`) foi substituída porque o manifesto usava o nome local com espaços, enquanto o GitHub publicou o asset com pontos. A correção normaliza os nomes antes de gerar `latest.json` e `SHA256SUMS.txt`. Detalhes completos em `docs/validation/etapa-7/fechamento.md`.

## Limitações

- A verificação prova que o artefato foi assinado pela chave cuja impressão digital o CI conhece e que possui carimbo de tempo; não prova identidade pública nem confiança do Windows.
- Em máquinas de usuários, o Windows não conhece essa raiz: a assinatura não fornece publicador confiável e o SmartScreen pode avisar.
- A assinatura protege contra alteração do artefato depois do build, mas não substitui um certificado OV/EV de CA pública nem estabelece reputação.
- Para confiança pública sem compra, a alternativa é o SignPath Foundation para projetos open source, com candidatura e aprovação externa; não foi adotada nesta decisão.
- A assinatura real no GitHub Actions foi exercitada na release final (`E7.8`), mas o download e a confirmação do atualizador pela interface não foram feitos em um Windows de usuário fora desta máquina. Builds locais não são releases oficiais.
