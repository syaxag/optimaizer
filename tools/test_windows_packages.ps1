# Este ensayo instala y desinstala únicamente en el runner desechable de ajustes.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:OPTIMAIZER_PRUEBA_AJUSTES -ne 'maquina-desechable') {
    throw 'Esta prueba requiere el Windows desechable de GitHub Actions.'
}
$packageRoot = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
Set-Location -LiteralPath $packageRoot
& npm.cmd ci --ignore-scripts
if ($LASTEXITCODE -ne 0) { throw 'npm ci failed' }
& npm.cmd test
if ($LASTEXITCODE -ne 0) { throw 'UI regression tests failed' }
& npm.cmd run test:ui
if ($LASTEXITCODE -ne 0) { throw 'Browser smoke test failed' }
& npx.cmd tauri build --config src-tauri/tauri.ci.conf.json
if ($LASTEXITCODE -ne 0) { throw 'Package build failed' }

$packageTestRoot = Join-Path ([IO.Path]::GetTempPath()) ('optimaizer-packages-' + [guid]::NewGuid().ToString('N'))
$packageInstallRoot = Join-Path $packageTestRoot 'installed'
New-Item -ItemType Directory -Path $packageTestRoot -Force | Out-Null
$packageLocalAppData = $env:LOCALAPPDATA
$packageApp = $null
function Test-ApplicationProcess([string]$Executable) {
    $script:packageApp = Start-Process -FilePath $Executable -PassThru -WindowStyle Hidden
    Start-Sleep -Seconds 8
    $script:packageApp.Refresh()
    if ($script:packageApp.HasExited) { throw "La aplicacion se cerro durante el arranque ($Executable)." }
    Stop-Process -Id $script:packageApp.Id -Force
    if (-not $script:packageApp.WaitForExit(10000)) { throw 'El proceso no termino.' }
    $script:packageApp = $null
}
try {
    $env:LOCALAPPDATA = Join-Path $packageTestRoot 'data'
    New-Item -ItemType Directory -Path (Join-Path $env:LOCALAPPDATA 'Optimaizer') -Force | Out-Null
    # Formato real de backup.json anterior, sin el campo attempted.
    $legacyBackup = '{"show_ext":{"applied_at":1,"prev":[{"t":"reg","existed":true,"vtype":4,"hex":"01000000","key_from":null}]}}'
    $legacyFile = Join-Path $env:LOCALAPPDATA 'Optimaizer\backup.json'
    [IO.File]::WriteAllText($legacyFile, $legacyBackup)
    $portable = Join-Path $packageRoot 'src-tauri\target\release\optimaizer.exe'
    Test-ApplicationProcess $portable
    if ([IO.File]::ReadAllText($legacyFile) -cne $legacyBackup) { throw 'El arranque portable altero el respaldo anterior.' }

    $setup = Get-ChildItem -LiteralPath (Join-Path $packageRoot 'src-tauri\target\release\bundle\nsis') -Filter '*-setup.exe' | Select-Object -First 1
    if (-not $setup) { throw 'No se genero instalador.' }
    $install = Start-Process -FilePath $setup.FullName -ArgumentList @('/S', "/D=$packageInstallRoot") -PassThru -Wait -WindowStyle Hidden
    if ($install.ExitCode -ne 0) { throw "Instalacion fallida ($($install.ExitCode))." }
    $installedExe = Join-Path $packageInstallRoot 'optimaizer.exe'
    if (-not (Test-Path -LiteralPath $installedExe)) { throw 'Falta el ejecutable instalado.' }
    Test-ApplicationProcess $installedExe
    if ([IO.File]::ReadAllText($legacyFile) -cne $legacyBackup) { throw 'El arranque instalado altero el respaldo anterior.' }

    $uninstaller = Join-Path $packageInstallRoot 'uninstall.exe'
    if (-not (Test-Path -LiteralPath $uninstaller)) { throw 'Falta el desinstalador.' }
    $action = New-ScheduledTaskAction -Execute $installedExe
    Register-ScheduledTask -TaskPath '\Optimaizer\' -TaskName 'Inicio con Windows' -Action $action -Force | Out-Null
    Register-ScheduledTask -TaskName 'Optimaizer - medir el despues' -Action $action -Force | Out-Null
    $uninstall = Start-Process -FilePath $uninstaller -ArgumentList '/S' -PassThru -Wait -WindowStyle Hidden
    if ($uninstall.ExitCode -ne 0) { throw "Desinstalacion fallida ($($uninstall.ExitCode))." }
    $deadline = [DateTime]::UtcNow.AddSeconds(30)
    while ((Test-Path -LiteralPath $installedExe) -and [DateTime]::UtcNow -lt $deadline) { Start-Sleep -Milliseconds 250 }
    if (Test-Path -LiteralPath $installedExe) { throw 'La desinstalacion dejo el ejecutable instalado.' }
    if (Get-ScheduledTask -TaskPath '\Optimaizer\' -TaskName 'Inicio con Windows' -ErrorAction SilentlyContinue) { throw 'Quedo la tarea de Modo Partida.' }
    if (Get-ScheduledTask -TaskName 'Optimaizer - medir el despues' -ErrorAction SilentlyContinue) { throw 'Quedo la tarea de medicion.' }
    if ([IO.File]::ReadAllText($legacyFile) -cne $legacyBackup) { throw 'La desinstalacion borro o altero los originales.' }
    'Portable, instalacion, cierre forzado, respaldo anterior y desinstalacion comprobados.'
} finally {
    if ($packageApp -and -not $packageApp.HasExited) { Stop-Process -Id $packageApp.Id -Force }
    $env:LOCALAPPDATA = $packageLocalAppData
}
