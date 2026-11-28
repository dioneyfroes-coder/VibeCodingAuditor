param(
  [Parameter(Mandatory = $true)][string]$CertificateBase64,
  [Parameter(Mandatory = $true)][string]$CertificatePassword,
  [Parameter(Mandatory = $true)][string]$ConfigPath,
  [string]$TimestampUrl = 'http://timestamp.digicert.com'
)

$ErrorActionPreference = 'Stop'

if ([string]::IsNullOrWhiteSpace($CertificateBase64)) {
  throw 'WINDOWS_CERTIFICATE está vazio.'
}
if ([string]::IsNullOrWhiteSpace($CertificatePassword)) {
  throw 'WINDOWS_CERTIFICATE_PASSWORD está vazio.'
}
if (-not (Test-Path -LiteralPath $ConfigPath)) {
  throw "Manifesto Tauri não encontrado: $ConfigPath"
}

# O PFX temporário nunca entra no repositório nem permanece no runner.
$pfx = Join-Path $env:TEMP ("vca-signing-{0}.pfx" -f [Guid]::NewGuid().ToString('N'))

try {
  $base64 = $CertificateBase64 -replace '\s', ''
  $bytes = [Convert]::FromBase64String($base64)
  [System.IO.File]::WriteAllBytes($pfx, $bytes)

  $password = ConvertTo-SecureString -String $CertificatePassword -Force -AsPlainText
  $certificate = Import-PfxCertificate -FilePath $pfx -CertStoreLocation Cert:\CurrentUser\My -Password $password

  if (-not $certificate -or [string]::IsNullOrWhiteSpace($certificate.Thumbprint)) {
    throw 'Não foi possível ler a impressão digital do certificado importado.'
  }

  # Um certificado autoassinado precisa entrar na raiz do usuário do runner para
  # que a cadeia seja considerada válida durante a verificação do build. Isso
  # não instala confiança nas máquinas dos usuários: a assinatura continua sem
  # publicador reconhecido pelo Windows fora deste runner.
  if ($certificate.Subject -eq $certificate.Issuer) {
    $rootStore = New-Object System.Security.Cryptography.X509Certificates.X509Store('Root', 'CurrentUser')
    $rootStore.Open([System.Security.Cryptography.X509Certificates.OpenFlags]::ReadWrite)
    try {
      $existing = $rootStore.Certificates.Find(
        [System.Security.Cryptography.X509Certificates.X509FindType]::FindByThumbprint,
        $certificate.Thumbprint,
        $false
      )
      if ($existing.Count -eq 0) {
        # Somente a parte pública vai para a raiz; a chave privada permanece em My.
        $publicCertificate = New-Object System.Security.Cryptography.X509Certificates.X509Certificate2 -ArgumentList (,$certificate.RawData)
        $rootStore.Add($publicCertificate)
      }
    }
    finally {
      $rootStore.Close()
    }
  }

  $config = Get-Content -LiteralPath $ConfigPath -Raw | ConvertFrom-Json
  $windows = $config.bundle.windows
  if ($null -eq $windows) {
    throw 'bundle.windows ausente no manifesto Tauri.'
  }

  # O Tauri usa esses três campos para chamar o signtool com o certificado
  # importado no repositório de certificados do usuário do runner.
  $windows | Add-Member -NotePropertyName certificateThumbprint -NotePropertyValue $certificate.Thumbprint -Force
  $windows | Add-Member -NotePropertyName digestAlgorithm -NotePropertyValue 'sha256' -Force
  $windows | Add-Member -NotePropertyName timestampUrl -NotePropertyValue $TimestampUrl -Force

  ($config | ConvertTo-Json -Depth 32) | Set-Content -LiteralPath $ConfigPath -Encoding utf8

  Write-Output $certificate.Thumbprint
}
finally {
  if (Test-Path -LiteralPath $pfx) {
    Remove-Item -LiteralPath $pfx -Force
  }
}
