param(
  [string]$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path,
  [string]$OldInstaller = (Join-Path $RepoRoot 'target\release\bundle\nsis\Vibe Coding Auditor_0.1.0_x64-setup.exe'),
  [string]$NewInstaller = (Join-Path $RepoRoot 'target\release\bundle\nsis\Vibe Coding Auditor_0.6.0-rc.1_x64-setup.exe'),
  [string]$InstallDir = (Join-Path $env:TEMP 'vca-upgrade-teste'),
  [string]$AppDataDir = (Join-Path $env:APPDATA 'com.vibecodingauditor.desktop')
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Assert-True {
  param([bool]$Condition, [string]$Message)
  if (-not $Condition) { throw $Message }
}

function Install-Setup {
  param([string]$Setup)
  Assert-True (Test-Path $Setup) "Instalador ausente: $Setup"
  $process = Start-Process -FilePath $Setup -ArgumentList @('/S', "/D=$InstallDir") -Wait -PassThru
  Assert-True ($process.ExitCode -eq 0) "Falha ao instalar $Setup (código $($process.ExitCode))"
}

function Cli-Version {
  param([string]$Cli)
  $output = & $Cli '--version' 2>&1 | Out-String
  Assert-True ($LASTEXITCODE -eq 0) "Falha ao consultar versão de $Cli : $output"
  return $output.Trim()
}

function Run-Cli {
  param([string]$Cli, [string[]]$Arguments)
  $output = & $Cli @Arguments 2>&1 | Out-String
  Assert-True ($LASTEXITCODE -eq 0) "Falha em $Cli $($Arguments -join ' '): $output"
  return $output
}

$expectedVersion = (Run-Cli -Cli 'node' -Arguments @((Join-Path $PSScriptRoot 'check-version.mjs'))).Trim()
Assert-True ($expectedVersion -match '^\d+\.\d+\.\d+(-rc\.\d+)?$') "Versão inesperada: $expectedVersion"

$projectRoot = Join-Path $RepoRoot 'tests\fixtures\projects\clean'
$contractPath = Join-Path $projectRoot 'auditor.toml'
Assert-True (Test-Path $contractPath) "Contrato da fixture ausente: $contractPath"
$contractHashBefore = (Get-FileHash -Algorithm SHA256 -Path $contractPath).Hash

if (Test-Path $InstallDir) { Remove-Item $InstallDir -Recurse -Force }
New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
New-Item -ItemType Directory -Path $AppDataDir -Force | Out-Null

$suffix = [Guid]::NewGuid().ToString('N').Substring(0, 8)
$markerPath = Join-Path $AppDataDir "vca-upgrade-marker-$suffix.txt"
$database = Join-Path $AppDataDir "auditor-upgrade-$suffix.db"
$markerText = "configuracao-preservada-$suffix"
Set-Content -LiteralPath $markerPath -Value $markerText -Encoding utf8

$completed = $false
try {
  Install-Setup -Setup $OldInstaller
  $oldCli = Join-Path $InstallDir 'resources\cli\vibe-coding-auditor-cli.exe'
  $oldVersion = Cli-Version -Cli $oldCli
  Assert-True ($oldVersion -match '0\.1\.0') "Versão antiga inesperada: $oldVersion"
  Write-Host "PASS: instalada a versão antiga ($oldVersion)"

  $recordBefore = Run-Cli -Cli $oldCli -Arguments @(
    'history', '--database', $database, 'record', $projectRoot
  )
  $listBefore = Run-Cli -Cli $oldCli -Arguments @('history', '--database', $database, 'list')
  $identityMatch = [regex]::Match($listBefore, 'identidade\s+([0-9a-f]+)')
  Assert-True $identityMatch.Success "Identidade ausente no histórico anterior: $listBefore"
  $identity = $identityMatch.Groups[1].Value
  Assert-True ($recordBefore -match '#1') "Registro anterior não recebeu o ID 1: $recordBefore"
  Write-Host "PASS: histórico criado pela versão antiga (identidade $identity)"

  Install-Setup -Setup $NewInstaller
  $newCli = Join-Path $InstallDir 'resources\cli\vibe-coding-auditor-cli.exe'
  $newVersion = Cli-Version -Cli $newCli
  Assert-True ($newVersion -match [regex]::Escape($expectedVersion)) "Versão nova inesperada: $newVersion"
  Assert-True (Test-Path (Join-Path $InstallDir 'auditor-desktop.exe')) 'Desktop não encontrado após a atualização'
  Write-Host "PASS: atualizada para a versão nova ($newVersion)"

  Assert-True ((Get-Content -LiteralPath $markerPath -Raw).Trim() -eq $markerText) 'Marca de configuração foi alterada'
  $contractHashAfter = (Get-FileHash -Algorithm SHA256 -Path $contractPath).Hash
  Assert-True ($contractHashAfter -eq $contractHashBefore) 'Contrato da fixture foi alterado'
  Write-Host 'PASS: configuração local e contrato do projeto preservados'

  $listAfter = Run-Cli -Cli $newCli -Arguments @('history', '--database', $database, 'list')
  Assert-True ($listAfter -contains $identity -or $listAfter.Contains($identity)) "Identidade perdida após a atualização: $listAfter"
  Assert-True ($listAfter -match '#1') "Execução anterior perdida após a atualização: $listAfter"
  Write-Host 'PASS: histórico da versão antiga legível pela versão nova'

  $recordAfter = Run-Cli -Cli $newCli -Arguments @(
    'history', '--database', $database, 'record', $projectRoot
  )
  Assert-True ($recordAfter -match '#2') "A versão nova não acrescentou execução: $recordAfter"
  Write-Host 'PASS: versão nova acrescentou execução ao banco migrado'

  $completed = $true
  Write-Host "PASS: atualização preservou histórico e configurações em $InstallDir"
}
finally {
  if ($completed) {
    Remove-Item -LiteralPath $markerPath, $database -Force -ErrorAction SilentlyContinue
  } else {
    Write-Warning "Artefatos de diagnóstico preservados: $markerPath e $database"
  }
}
