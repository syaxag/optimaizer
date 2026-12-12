# Valida y envía el manifiesto de Optimaizer al repositorio oficial de Microsoft Winget (microsoft/winget-pkgs).
#
#   1) Validar localmente:
#      powershell -ExecutionPolicy Bypass -File tools\publicar-winget.ps1 -ValidateOnly
#
#   2) Enviar PR oficial a microsoft/winget-pkgs (requiere wingetcreate):
#      powershell -ExecutionPolicy Bypass -File tools\publicar-winget.ps1 -Submit
param(
  [string]$Version = "1.0.1",
  [switch]$ValidateOnly,
  [switch]$Submit
)
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
$dir = Join-Path $root "tools\winget\manifests\s\Syax\Optimaizer\$Version"
if (-not (Test-Path $dir)) { throw "No existe la carpeta de manifiestos: $dir" }

Write-Host "== Validando manifiesto Winget en $dir" -ForegroundColor Cyan
winget validate --manifest $dir
if ($LASTEXITCODE -ne 0) { throw "winget validate encontró errores" }
Write-Host "Manifiesto válido para Winget." -ForegroundColor Green

$installerManifest = Get-Content -LiteralPath (Join-Path $dir 'Syax.Optimaizer.installer.yaml') -Raw
$urlMatch = [regex]::Match($installerManifest, '(?m)^[ \t]*InstallerUrl:[ \t]*(\S+)[ \t]*\r?$')
$hashMatch = [regex]::Match($installerManifest, '(?m)^[ \t]+InstallerSha256:[ \t]*([0-9A-Fa-f]{64})[ \t]*\r?$')
if (-not $urlMatch.Success -or -not $hashMatch.Success) { throw 'Falta InstallerUrl o InstallerSha256 en el manifiesto.' }
$tempRoot = [IO.Path]::GetFullPath([IO.Path]::GetTempPath()).TrimEnd('\') + '\'
$installerPath = [IO.Path]::GetFullPath((Join-Path $tempRoot "Optimaizer-WinGet-$Version-$([guid]::NewGuid().ToString('N')).exe"))
if (-not $installerPath.StartsWith($tempRoot, [StringComparison]::OrdinalIgnoreCase)) { throw 'La ruta temporal del instalador no es segura.' }
try {
  Invoke-WebRequest -Uri $urlMatch.Groups[1].Value -OutFile $installerPath
  $actualHash = (Get-FileHash -LiteralPath $installerPath -Algorithm SHA256).Hash
  if ($actualHash -ne $hashMatch.Groups[1].Value) { throw "El SHA-256 del instalador publicado no coincide: $actualHash" }
  Write-Host "El instalador publicado coincide con el SHA-256 del manifiesto." -ForegroundColor Green
} finally {
  if (Test-Path -LiteralPath $installerPath) { Remove-Item -LiteralPath $installerPath -Force }
}

if ($ValidateOnly -or -not $Submit) {
  Write-Host "`nPara probar la instalación local: winget install --manifest `"$dir`"" -ForegroundColor Gray
  Write-Host "Para publicar en el catálogo oficial de Microsoft: ejecuta este script con -Submit" -ForegroundColor Gray
  return
}

if (-not (Get-Command wingetcreate -ErrorAction SilentlyContinue)) {
  Write-Host "Instalando Microsoft.WingetCreate..." -ForegroundColor Cyan
  winget install --id Microsoft.WingetCreate --silent --accept-source-agreements --accept-package-agreements
  if ($LASTEXITCODE -ne 0) { throw "No se pudo instalar Microsoft.WingetCreate ($LASTEXITCODE)." }
}
if (-not (Get-Command wingetcreate -ErrorAction SilentlyContinue)) { throw 'Microsoft.WingetCreate se instaló, pero wingetcreate no está disponible en PATH.' }
$token = gh auth token
if (-not $token) { throw "Inicia sesión antes con: gh auth login" }
$previousToken = $env:WINGET_CREATE_GITHUB_TOKEN
$env:WINGET_CREATE_GITHUB_TOKEN = $token
try {
  wingetcreate submit $dir
  if ($LASTEXITCODE -ne 0) { throw "wingetcreate no pudo enviar la propuesta ($LASTEXITCODE)." }
} finally {
  if ($null -eq $previousToken) { Remove-Item Env:WINGET_CREATE_GITHUB_TOKEN -ErrorAction SilentlyContinue }
  else { $env:WINGET_CREATE_GITHUB_TOKEN = $previousToken }
}
