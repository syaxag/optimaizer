# Valida y envía el manifiesto de Optimaizer al repositorio oficial de Microsoft Winget (microsoft/winget-pkgs).
#
#   1) Validar localmente:
#      powershell -ExecutionPolicy Bypass -File tools\publicar-winget.ps1 -ValidateOnly
#
#   2) Enviar PR oficial a microsoft/winget-pkgs (requiere wingetcreate):
#      powershell -ExecutionPolicy Bypass -File tools\publicar-winget.ps1 -Submit
param(
  [string]$Version = "1.0.0",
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

if ($ValidateOnly -or -not $Submit) {
  Write-Host "`nPara probar la instalación local: winget install --manifest `"$dir`"" -ForegroundColor Gray
  Write-Host "Para publicar en el catálogo oficial de Microsoft: ejecuta este script con -Submit" -ForegroundColor Gray
  return
}

if (-not (Get-Command wingetcreate -ErrorAction SilentlyContinue)) {
  Write-Host "Instalando Microsoft.WingetCreate..." -ForegroundColor Cyan
  winget install --id Microsoft.WingetCreate --silent --accept-source-agreements --accept-package-agreements
}
$token = gh auth token
if (-not $token) { throw "Inicia sesión antes con: gh auth login" }
wingetcreate submit --token $token $dir
