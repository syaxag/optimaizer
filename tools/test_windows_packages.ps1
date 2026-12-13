# Instala el release anterior, actualiza sobre él y también prueba una instalación limpia.
# Se limita a GitHub-hosted Windows desechable; nunca ejecutarlo en el PC de uso diario.
param(
    [ValidateSet('1.0.0', '1.0.1', '1.0.2', '1.1.0', '1.1.1')][string]$PreviousVersion = '1.1.1'
)
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:OPTIMAIZER_PRUEBA_AJUSTES -ne 'maquina-desechable') {
    throw 'Esta prueba requiere el Windows desechable de GitHub Actions.'
}
$packageRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
Set-Location -LiteralPath $packageRoot
& npm.cmd ci --ignore-scripts
if ($LASTEXITCODE -ne 0) { throw 'npm ci failed' }
& npm.cmd test
if ($LASTEXITCODE -ne 0) { throw 'Regression tests failed' }
& npm.cmd run test:ui
if ($LASTEXITCODE -ne 0) { throw 'Responsive browser tests failed' }
& npx.cmd tauri build --config src-tauri/tauri.ci.conf.json
if ($LASTEXITCODE -ne 0) { throw 'Package build failed' }

$tempPath = [IO.Path]::GetFullPath([IO.Path]::GetTempPath()).TrimEnd('\') + '\'
$packageTestRoot = [IO.Path]::GetFullPath((Join-Path $tempPath ('optimaizer-packages-' + [guid]::NewGuid().ToString('N'))))
if (-not $packageTestRoot.StartsWith($tempPath, [StringComparison]::OrdinalIgnoreCase) -or
    [IO.Path]::GetFileName($packageTestRoot) -notmatch '^optimaizer-packages-[0-9a-f]{32}$') {
    throw 'Refusing to use a package test path outside the dedicated temporary directory.'
}
$upgradeInstallRoot = Join-Path $packageTestRoot 'upgrade'
$cleanInstallRoot = Join-Path $packageTestRoot 'clean'
$dataRoot = Join-Path $packageTestRoot 'data'
$legacyFile = Join-Path $dataRoot 'Optimaizer\backup.json'
$packageLocalAppData = $env:LOCALAPPDATA
$packageApp = $null
$currentVersion = (Get-Content -LiteralPath (Join-Path $packageRoot 'src-tauri\tauri.conf.json') -Raw | ConvertFrom-Json).version
if ([version]$currentVersion -le [version]$PreviousVersion) { throw "The target ($currentVersion) must be newer than $PreviousVersion." }
$currentSetup = Join-Path $packageRoot "src-tauri\target\release\bundle\nsis\Optimaizer_${currentVersion}_x64-setup.exe"
$portable = Join-Path $packageRoot 'src-tauri\target\release\optimaizer.exe'
$previousSetup = Join-Path $packageTestRoot "Optimaizer-Setup-$PreviousVersion.exe"
$previousUrl = "https://github.com/syaxag/optimaizer/releases/download/v$PreviousVersion/Optimaizer-Setup.exe"
$previousHash = @{
    '1.0.0' = '9F46571842710E7EBA9958B8E82D705B8482FCE2F5E1A5F024C89964EEB6BDCA'
    '1.0.1' = '21AA5243D115B088A99D850214626AC618A7C5D757D3EE4A9B796BE2FFD08F47'
    '1.0.2' = 'C93B7BFEB269AF040ECDAD2E9B0B268C5A0CEB2A59E55D6670971902DB614A9F'
    '1.1.0' = '2FD39CE904C8AC8B0E36180AEF5D3F7914B26D44FEA176454A5EAAFF0B532913'
    '1.1.1' = '9CBFA91B1E61E552EFE27D8B274D4D22DB50B55A73A63BFE667A662955627968'
}[$PreviousVersion]
$legacyBackup = '{"show_ext":{"applied_at":1,"prev":[{"t":"reg","existed":true,"vtype":4,"hex":"01000000","key_from":null}]}}'

function Test-ApplicationProcess([string]$Executable) {
    $script:packageApp = Start-Process -FilePath $Executable -PassThru -WindowStyle Hidden
    Start-Sleep -Seconds 8
    $script:packageApp.Refresh()
    if ($script:packageApp.HasExited) { throw "La aplicación se cerró durante el arranque ($Executable)." }
    Stop-Process -Id $script:packageApp.Id -Force
    if (-not $script:packageApp.WaitForExit(10000)) { throw 'El proceso de prueba no terminó.' }
    $script:packageApp = $null
}

function Install-Package([string]$Setup, [string]$Destination) {
    $install = Start-Process -FilePath $Setup -ArgumentList @('/S', "/D=$Destination") -PassThru -Wait -WindowStyle Hidden
    if ($install.ExitCode -ne 0) { throw "Instalación fallida de $Setup ($($install.ExitCode))." }
    $installedExe = Join-Path $Destination 'optimaizer.exe'
    if (-not (Test-Path -LiteralPath $installedExe)) { throw "Falta el ejecutable instalado en $Destination." }
    return $installedExe
}

function Assert-BackupUnchanged([string]$Stage) {
    if ([IO.File]::ReadAllText($legacyFile) -cne $legacyBackup) { throw "$Stage alteró el respaldo anterior." }
}

function Get-Sha256([string]$Path) {
    $algorithm = [Security.Cryptography.SHA256]::Create()
    try {
        return [BitConverter]::ToString($algorithm.ComputeHash([IO.File]::ReadAllBytes($Path))).Replace('-', '')
    } finally {
        $algorithm.Dispose()
    }
}

function Assert-ProductVersion([string]$Executable, [string]$Expected, [string]$Stage) {
    $actual = (Get-Item -LiteralPath $Executable).VersionInfo.ProductVersion
    if (-not $actual -or [version]$actual -ne [version]$Expected) {
        throw "$Stage contiene versión de producto '$actual'; se esperaba $Expected."
    }
}

try {
    New-Item -ItemType Directory -Path $packageTestRoot,$dataRoot -Force | Out-Null
    New-Item -ItemType Directory -Path (Split-Path -Parent $legacyFile) -Force | Out-Null
    [IO.File]::WriteAllText($legacyFile, $legacyBackup)
    $env:LOCALAPPDATA = $dataRoot

    if (-not (Test-Path -LiteralPath $portable)) { throw 'Falta el ejecutable portable recién compilado.' }
    Test-ApplicationProcess $portable
    Assert-BackupUnchanged 'El arranque portable'

    Write-Host "Descargando y verificando el instalador público anterior (v$PreviousVersion)." -ForegroundColor Cyan
    Invoke-WebRequest -Uri $previousUrl -OutFile $previousSetup
    $downloadHash = Get-Sha256 $previousSetup
    if ($downloadHash -ne $previousHash) { throw "El instalador anterior no coincide con la huella publicada ($downloadHash)." }

    $oldExe = Install-Package $previousSetup $upgradeInstallRoot
    Assert-ProductVersion $oldExe $PreviousVersion 'La instalación anterior'
    Test-ApplicationProcess $oldExe
    Assert-BackupUnchanged 'La instalación anterior'

    if (-not (Test-Path -LiteralPath $currentSetup)) { throw "Falta el instalador v$currentVersion recién compilado." }
    Write-Host "Actualizando v$PreviousVersion a v$currentVersion sobre la misma instalación." -ForegroundColor Cyan
    $upgradedExe = Install-Package $currentSetup $upgradeInstallRoot
    Assert-ProductVersion $upgradedExe $currentVersion 'La actualización'
    Test-ApplicationProcess $upgradedExe
    Assert-BackupUnchanged 'La actualización'

    $cleanExe = Install-Package $currentSetup $cleanInstallRoot
    Assert-ProductVersion $cleanExe $currentVersion 'La instalación limpia'
    if ((Get-Sha256 $upgradedExe) -ne (Get-Sha256 $cleanExe)) {
        throw 'La actualización no instaló los mismos archivos que una instalación limpia actual.'
    }
    Test-ApplicationProcess $cleanExe

    # Confirma que el desinstalador quita tareas de Modo Partida e informe de medición.
    $action = New-ScheduledTaskAction -Execute $upgradedExe
    Register-ScheduledTask -TaskPath '\Optimaizer\' -TaskName 'Inicio con Windows' -Action $action -Force | Out-Null
    Register-ScheduledTask -TaskName 'Optimaizer - medir el despues' -Action $action -Force | Out-Null
    foreach ($root in @($upgradeInstallRoot,$cleanInstallRoot)) {
        $uninstaller = Join-Path $root 'uninstall.exe'
        if (-not (Test-Path -LiteralPath $uninstaller)) { throw "Falta el desinstalador en $root." }
        $uninstall = Start-Process -FilePath $uninstaller -ArgumentList '/S' -PassThru -Wait -WindowStyle Hidden
        if ($uninstall.ExitCode -ne 0) { throw "Desinstalación fallida en $root ($($uninstall.ExitCode))." }
        if (Test-Path -LiteralPath (Join-Path $root 'optimaizer.exe')) { throw "La desinstalación dejó archivos en $root." }
    }
    if (Get-ScheduledTask -TaskPath '\Optimaizer\' -TaskName 'Inicio con Windows' -ErrorAction SilentlyContinue) { throw 'Quedó la tarea de Modo Partida.' }
    if (Get-ScheduledTask -TaskName 'Optimaizer - medir el despues' -ErrorAction SilentlyContinue) { throw 'Quedó la tarea de medición.' }
    Assert-BackupUnchanged 'La desinstalación'
    Write-Host "Correcto: portable, instalación limpia, actualización sobre v$PreviousVersion, datos y tareas al desinstalar." -ForegroundColor Green
} finally {
    if ($packageApp -and -not $packageApp.HasExited) {
        Stop-Process -Id $packageApp.Id -Force
        $packageApp.WaitForExit(10000) | Out-Null
    }
    $env:LOCALAPPDATA = $packageLocalAppData
    if (Test-Path -LiteralPath $packageTestRoot) {
        $resolved = [IO.Path]::GetFullPath($packageTestRoot)
        if ($resolved.StartsWith($tempPath, [StringComparison]::OrdinalIgnoreCase) -and
            [IO.Path]::GetFileName($resolved) -match '^optimaizer-packages-[0-9a-f]{32}$') {
            Remove-Item -LiteralPath $resolved -Recurse -Force
        } else {
            Write-Warning "No se eliminó el directorio temporal porque no coincide con la ruta aislada: $resolved"
        }
    }
}
