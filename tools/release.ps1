# Publica una versión nueva de Optimaizer y la reparte a todos los que ya la tienen instalada.
#
#   powershell -ExecutionPolicy Bypass -File tools\release.ps1 -Version 0.2.1 -Notes "Qué cambia en esta versión"
#
# Qué hace:
#   1. Sube el número de versión en tauri.conf.json, Cargo.toml y package.json.
#   2. Compila y firma la actualización con tu clave privada (%USERPROFILE%\.tauri\optimaizer.key).
#   3. Crea latest.json, que es lo que consultan las apps instaladas al abrirse.
#   4. Hace commit, sube a GitHub y publica la release con el instalador, el portable y latest.json.
# Las apps instaladas verán la versión nueva la próxima vez que se abran (o en menos de 6 h si están abiertas).
#
# IMPORTANTE: guarda una copia de optimaizer.key en un sitio seguro. Si la pierdes, las copias
# instaladas no aceptarán actualizaciones nuevas (tendrían que reinstalar a mano).
param(
  [Parameter(Mandatory = $true)][string]$Version,
  [string]$Notes = "",
  [switch]$NoPublish   # solo compila y prepara dist\, sin subir nada
)
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
Set-Location $root
$repo = "syaxag/optimaizer"
$key = Join-Path $env:USERPROFILE ".tauri\optimaizer.key"

if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw "La versión debe tener el formato 1.2.3" }
if (-not (Test-Path $key)) { throw "No encuentro la clave de firma en $key" }
$current = (Get-Content src-tauri\tauri.conf.json -Raw | ConvertFrom-Json).version
if ([version]$Version -lt [version]$current) { throw "La versión $Version es anterior a la actual ($current)" }
if (-not $NoPublish) {
  if ((git branch --show-current).Trim() -ne "main") { throw "Publica desde main para que la etiqueta y el código fuente coincidan." }
  if (git status --porcelain) { throw "El árbol de trabajo debe estar limpio antes de publicar; guarda primero los cambios." }
  git ls-remote --exit-code --tags origin "refs/tags/v$Version" *> $null
  $tagLookup = $LASTEXITCODE
  if ($tagLookup -eq 0) { throw "La etiqueta v$Version ya existe." }
  if ($tagLookup -ne 2) { throw "No se pudo comprobar si la etiqueta remota v$Version existe." }
}
& (Join-Path $PSScriptRoot "comprobar-marca.ps1")
if ($LASTEXITCODE -ne 0) { throw "No se publica: la identidad de Optimaizer ha cambiado" }

Write-Host "== Ejecutando comprobaciones previas" -ForegroundColor Cyan
npm ci; if ($LASTEXITCODE -ne 0) { throw "Falló npm ci" }
npm test; if ($LASTEXITCODE -ne 0) { throw "Fallaron las pruebas de Node e i18n" }
npm run test:ui; if ($LASTEXITCODE -ne 0) { throw "Fallaron las pruebas de interfaz" }
python tools/gen_catalog.py --check; if ($LASTEXITCODE -ne 0) { throw "El catálogo no coincide con tools/gen_catalog.py" }
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings; if ($LASTEXITCODE -ne 0) { throw "Falló cargo clippy" }
cargo test --manifest-path src-tauri/Cargo.toml; if ($LASTEXITCODE -ne 0) { throw "Fallaron las pruebas de Rust" }
Push-Location server
try {
  npm ci --ignore-scripts; if ($LASTEXITCODE -ne 0) { throw "Falló npm ci del servidor" }
  npm test; if ($LASTEXITCODE -ne 0) { throw "Fallaron las pruebas del servidor" }
} finally { Pop-Location }

function Set-FileText($path, $pattern, $replacement) {
  $t = [IO.File]::ReadAllText((Join-Path $root $path))
  $n = [regex]::Replace($t, $pattern, $replacement, 1)
  if ($n -eq $t) { throw "No se pudo cambiar la versión en $path" }
  [IO.File]::WriteAllText((Join-Path $root $path), $n, (New-Object Text.UTF8Encoding $false))
}
if ([version]$Version -gt [version]$current) {
  Write-Host "== Versión $current -> $Version" -ForegroundColor Cyan
  Set-FileText "src-tauri\tauri.conf.json" '"version":\s*"[^"]+"' "`"version`": `"$Version`""
  Set-FileText "src-tauri\Cargo.toml" '(?m)^version\s*=\s*"[^"]+"' "version = `"$Version`""
  npm version $Version --no-git-tag-version
  if ($LASTEXITCODE -ne 0) { throw "No se pudo actualizar package.json y package-lock.json" }
}

Write-Host "== Compilando y firmando" -ForegroundColor Cyan
try {
  $env:TAURI_SIGNING_PRIVATE_KEY = [IO.File]::ReadAllText($key).Trim()
  $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = ""
  npx tauri build
  if ($LASTEXITCODE -ne 0) { throw "La compilación falló" }
} finally {
  Remove-Item Env:TAURI_SIGNING_PRIVATE_KEY, Env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD -ErrorAction SilentlyContinue
}

$nsis = "src-tauri\target\release\bundle\nsis"
$setup = (Get-ChildItem $nsis -Filter "*_${Version}_*.exe" | Select-Object -First 1).FullName
if (-not $setup) { throw "No se generó el instalador de la versión $Version en $nsis" }
$sig = "$setup.sig"
if (-not (Test-Path $sig)) { throw "No se generó la firma $sig" }

Write-Host "== Preparando dist\" -ForegroundColor Cyan
New-Item -ItemType Directory dist -Force | Out-Null
Copy-Item $setup dist\Optimaizer-Setup.exe -Force
Copy-Item src-tauri\target\release\optimaizer.exe dist\Optimaizer-Portable.exe -Force
Copy-Item docs\LEEME.txt dist\LEEME.txt -Force
$setupHash = (Get-FileHash dist\Optimaizer-Setup.exe -Algorithm SHA256).Hash.ToLower()
$portHash  = (Get-FileHash dist\Optimaizer-Portable.exe -Algorithm SHA256).Hash.ToLower()
@("$setupHash  Optimaizer-Setup.exe", "$portHash  Optimaizer-Portable.exe") | Set-Content dist\SHA256SUMS.txt -Encoding ascii
$manifest = [ordered]@{
  version   = $Version
  notes     = $(if ($Notes) { $Notes } else { "Mejoras y correcciones." })
  pub_date  = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
  platforms = [ordered]@{
    "windows-x86_64" = [ordered]@{
      signature = [IO.File]::ReadAllText($sig).Trim()
      url       = "https://github.com/$repo/releases/download/v$Version/Optimaizer-Setup.exe"
    }
  }
}
[IO.File]::WriteAllText((Join-Path $root "dist\latest.json"), ($manifest | ConvertTo-Json -Depth 5), (New-Object Text.UTF8Encoding $false))

if ($NoPublish) { Write-Host "Listo (sin publicar). Archivos en dist\" -ForegroundColor Green; return }

Write-Host "== Subiendo a GitHub" -ForegroundColor Cyan
if ([version]$Version -gt [version]$current) {
  git add -- src-tauri\tauri.conf.json src-tauri\Cargo.toml src-tauri\Cargo.lock package.json package-lock.json
  git commit -m "Versión $Version" -m $(if ($Notes) { $Notes } else { "Mejoras y correcciones." })
  if ($LASTEXITCODE -ne 0) { throw "git commit falló" }
  git push origin main
  if ($LASTEXITCODE -ne 0) { throw "git push falló" }
}
$releaseCommit = (git rev-parse HEAD).Trim()
$vtSubmitted = @{}
if ($env:VT_API_KEY) {
  Write-Host "== Subiendo binarios a VirusTotal para indexar el análisis limpio" -ForegroundColor Cyan
  foreach ($f in @("dist\Optimaizer-Setup.exe", "dist\Optimaizer-Portable.exe")) {
    try {
      curl.exe -fsS -X POST "https://www.virustotal.com/api/v3/files" -H "x-apikey: $($env:VT_API_KEY)" -F "file=@$f" | Out-Null
      if ($LASTEXITCODE -eq 0) { $vtSubmitted[(Split-Path $f -Leaf)] = $true }
      else { Write-Warning "VirusTotal no aceptó $f; no se añadirá un enlace de análisis." }
    } catch { Write-Warning "No se pudo subir $f a VirusTotal; no se añadirá un enlace de análisis." }
  }
}
$setupVT = if ($vtSubmitted.ContainsKey("Optimaizer-Setup.exe")) { "[Ver en VirusTotal](https://www.virustotal.com/gui/file/$setupHash)" } else { "No enviado" }
$portableVT = if ($vtSubmitted.ContainsKey("Optimaizer-Portable.exe")) { "[Ver en VirusTotal](https://www.virustotal.com/gui/file/$portHash)" } else { "No enviado" }

$body = @"
## Optimaizer $Version

$($manifest.notes)

**Si ya tienes Optimaizer instalado, no hace falta descargar nada:** se actualiza solo la próxima vez que lo abras.

| Archivo | Para qué | SHA-256 / VirusTotal |
|---|---|---|
| **Optimaizer-Setup.exe** | Instalador (recomendado, recibe actualizaciones automáticas). | ``$($setupHash.Substring(0,16))…`` · $setupVT |
| **Optimaizer-Portable.exe** | Sin instalar. | ``$($portHash.Substring(0,16))…`` · $portableVT |
| LEEME.txt | Guía rápida. | — |
| SHA256SUMS.txt | Huellas completas para comprobar con ``Get-FileHash``. | — |
| latest.json | Manifiesto firmado (Minisign) para la actualización automática. | — |

> **Nota sobre Windows SmartScreen:** Si aparece *"Windows protegió tu PC"*, pulsa **Más información → Ejecutar de todas formas**. Sale porque no pagamos un certificado EV comercial; puedes comprobar arriba la huella SHA-256 y, si se publicó, el análisis en VirusTotal, además del código fuente en este repositorio.

¿Feedback? [Abre un issue](https://github.com/$repo/issues/new) o escríbenos en el [Discord de Rycerz eSports](https://discord.gg/NHBNk6B5Q). Contacto: Discord **syax.ag**.
"@
$bodyFile = Join-Path $env:TEMP "optimaizer-release-notes.md"
try {
  [IO.File]::WriteAllText($bodyFile, $body, (New-Object Text.UTF8Encoding $false))
  gh release create "v$Version" dist\Optimaizer-Setup.exe dist\Optimaizer-Portable.exe dist\LEEME.txt dist\SHA256SUMS.txt dist\latest.json `
    --repo $repo --target $releaseCommit --title "Optimaizer $Version" --notes-file $bodyFile --latest
  if ($LASTEXITCODE -ne 0) { throw "No se pudo crear la release" }
} finally {
  Remove-Item $bodyFile -ErrorAction SilentlyContinue
}
Write-Host "Publicada: https://github.com/$repo/releases/tag/v$Version" -ForegroundColor Green
