param(
  [string]$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path,
  [string]$Installer = (Join-Path $RepoRoot 'target\release\bundle\nsis\Vibe Coding Auditor_0.6.0-rc.4_x64-setup.exe'),
  [string]$InstallDir = (Join-Path $env:TEMP 'vca-uninstall-instalacao'),
  [string]$AppDataDir = (Join-Path $env:APPDATA 'com.vibecodingauditor.desktop')
)

$ErrorActionPreference = 'Stop'
$completed = $false
$backup = "$AppDataDir.vca-uninstall-backup-$PID"
$appDataExisted = Test-Path -LiteralPath $AppDataDir
$projectRoot = Join-Path $env:TEMP "vca-uninstall-projeto-$PID"
$unregisteredRoot = Join-Path $env:TEMP "vca-uninstall-nao-registrado-$PID"

# O template NSIS restaura o diretório do registro antes de aplicar /D; sem
# remover as chaves da instalação anterior, o teste instalaria no local antigo.
$registryKeys = @(
  'HKCU\Software\Vibe Coding Auditor\Vibe Coding Auditor',
  'HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\Vibe Coding Auditor'
)
$registryBackups = @()

function Assert-True {
  param([bool]$Condition, [string]$Message)
  if (-not $Condition) { throw "FAIL: $Message" }
  Write-Host "PASS: $Message"
}

function Prepare-Data {
  param([string]$Root)

  New-Item -ItemType Directory -Path $AppDataDir -Force | Out-Null
  New-Item -ItemType Directory -Path $Root -Force | Out-Null
  New-Item -ItemType Directory -Path $unregisteredRoot -Force | Out-Null

  $registeredContract = Join-Path $Root 'auditor.toml'
  $unregisteredContract = Join-Path $unregisteredRoot 'auditor.toml'
  Set-Content -LiteralPath $registeredContract -Value 'schema_version = 3' -Encoding ascii
  Set-Content -LiteralPath $unregisteredContract -Value 'schema_version = 3' -Encoding ascii

  # O manifesto real é escrito pelo Rust com LF e sem BOM.
  [System.IO.File]::WriteAllText(
    (Join-Path $AppDataDir 'registered-projects.txt'),
    "$Root`n",
    (New-Object System.Text.UTF8Encoding($false))
  )
  Set-Content -LiteralPath (Join-Path $AppDataDir 'auditor.db') -Value 'banco-teste' -Encoding ascii
  Set-Content -LiteralPath (Join-Path $AppDataDir 'marcador-teste.txt') -Value 'dados-teste' -Encoding ascii
}

function Install-App {
  if (Test-Path -LiteralPath $InstallDir) {
    Remove-Item -LiteralPath $InstallDir -Recurse -Force
  }
  foreach ($key in $registryKeys) {
    $psPath = "HKCU:\" + $key.Substring(5)
    if (Test-Path -LiteralPath $psPath) {
      Remove-Item -LiteralPath $psPath -Recurse -Force
    }
  }
  # /D precisa ser o último argumento e sem aspas para o NSIS.
  $installed = Start-Process -FilePath $Installer -ArgumentList "/S /D=$InstallDir" -Wait -PassThru
  Assert-True ($installed.ExitCode -eq 0) 'instalação silenciosa terminou com código 0'
  Assert-True (Test-Path -LiteralPath (Join-Path $InstallDir 'uninstall.exe')) 'uninstall.exe foi instalado'
}

if (-not (Test-Path -LiteralPath $Installer)) {
  throw "Instalador não encontrado: $Installer"
}

if ($appDataExisted) {
  Move-Item -LiteralPath $AppDataDir -Destination $backup -Force
}

foreach ($key in $registryKeys) {
  $psPath = "HKCU:\" + $key.Substring(5)
  if (-not (Test-Path -LiteralPath $psPath)) { continue }
  $file = Join-Path $env:TEMP "vca-uninstall-reg-$PID-$($registryBackups.Count).reg"
  & reg.exe export $key $file /y | Out-Null
  if ($LASTEXITCODE -ne 0) { throw "Falha ao exportar $key" }
  $registryBackups += [pscustomobject]@{ Key = $key; File = $file }
}

try {
  # 1. Confirmação explícita em modo silencioso: apaga dados e somente o contrato registrado.
  Prepare-Data -Root $projectRoot
  Install-App
  $uninstaller = Join-Path $InstallDir 'uninstall.exe'
  $removed = Start-Process -FilePath $uninstaller -ArgumentList '/S /DELETEAPPDATA' -Wait -PassThru
  Assert-True ($removed.ExitCode -eq 0) 'desinstalação com confirmação explícita terminou com código 0'
  Assert-True (-not (Test-Path -LiteralPath $AppDataDir)) 'diretório de dados do aplicativo foi removido'
  Assert-True (-not (Test-Path -LiteralPath (Join-Path $projectRoot 'auditor.toml'))) 'auditor.toml do projeto registrado foi removido'
  Assert-True (Test-Path -LiteralPath (Join-Path $unregisteredRoot 'auditor.toml')) 'auditor.toml de projeto não registrado foi preservado'

  # 2. Sem confirmação, a desinstalação silenciosa preserva os dados.
  Prepare-Data -Root $projectRoot
  Install-App
  $removed = Start-Process -FilePath $uninstaller -ArgumentList '/S' -Wait -PassThru
  Assert-True ($removed.ExitCode -eq 0) 'desinstalação sem confirmação terminou com código 0'
  Assert-True (Test-Path -LiteralPath $AppDataDir) 'dados foram preservados sem confirmação explícita'
  Assert-True (Test-Path -LiteralPath (Join-Path $AppDataDir 'auditor.db')) 'banco de histórico foi preservado sem confirmação'
  Assert-True (Test-Path -LiteralPath (Join-Path $projectRoot 'auditor.toml')) 'auditor.toml registrado foi preservado sem confirmação'

  $completed = $true
}
finally {
  if (Test-Path -LiteralPath $InstallDir) {
    Remove-Item -LiteralPath $InstallDir -Recurse -Force
  }
  foreach ($entry in $registryBackups) {
    try {
      $psPath = "HKCU:\" + $entry.Key.Substring(5)
      if (Test-Path -LiteralPath $psPath) {
        Remove-Item -LiteralPath $psPath -Recurse -Force
      }
      # Start-Process evita que a mensagem de sucesso do reg.exe no stderr
      # aborte o finally quando $ErrorActionPreference é Stop.
      $import = Start-Process -FilePath 'reg.exe' -ArgumentList @('import', $entry.File) -Wait -PassThru -NoNewWindow
      if ($import.ExitCode -ne 0) { Write-Warning "Falha ao restaurar $($entry.Key)" }
    } catch {
      Write-Warning "Falha ao restaurar $($entry.Key): $($_.Exception.Message)"
    } finally {
      Remove-Item -LiteralPath $entry.File -Force -ErrorAction SilentlyContinue
    }
  }
  try {
    if (Test-Path -LiteralPath $AppDataDir) {
      Remove-Item -LiteralPath $AppDataDir -Recurse -Force
    }
    if ($appDataExisted -and (Test-Path -LiteralPath $backup)) {
      Move-Item -LiteralPath $backup -Destination $AppDataDir -Force
    }
  } catch {
    Write-Warning "Falha ao restaurar os dados do aplicativo: $($_.Exception.Message)"
  }
  Remove-Item -LiteralPath $projectRoot -Recurse -Force -ErrorAction SilentlyContinue
  Remove-Item -LiteralPath $unregisteredRoot -Recurse -Force -ErrorAction SilentlyContinue
  if (-not $completed) {
    Write-Warning 'Falha na validação; o diretório de dados e o registro originais foram restaurados quando existiam.'
  }
}
