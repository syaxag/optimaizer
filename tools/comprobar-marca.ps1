# Comprueba que la identidad de Optimaizer sigue intacta: nombre, logo, licencia,
# colaboración con Rycerz eSports y canal de actualizaciones firmadas.
# Se ejecuta en cada pull request (GitHub Actions) y antes de publicar (tools\release.ps1).
#
#   powershell -ExecutionPolicy Bypass -File tools\comprobar-marca.ps1
#
# Si TÚ (el titular) cambias a propósito el logo o la clave, actualiza aquí los valores esperados.
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
$fallos = New-Object System.Collections.Generic.List[string]

function Leer($rel) {
  $p = Join-Path $root $rel
  if (-not (Test-Path $p)) { $fallos.Add("Falta el archivo $rel"); return "" }
  return [IO.File]::ReadAllText($p, [Text.Encoding]::UTF8)
}
function Contiene($rel, [string[]]$textos) {
  $t = Leer $rel
  foreach ($x in $textos) { if (-not $t.Contains($x)) { $fallos.Add("$rel ya no contiene: $x") } }
}
function Huella($rel, $esperada) {
  $p = Join-Path $root $rel
  if (-not (Test-Path $p)) { $fallos.Add("Falta el archivo $rel"); return }
  $h = (Get-FileHash $p -Algorithm SHA256).Hash.ToLower()
  if ($h -ne $esperada) { $fallos.Add("$rel (logo/icono) ha cambiado") }
}

# Nombre, identificador y canal de actualizaciones firmadas
$conf = Leer "src-tauri/tauri.conf.json" | ConvertFrom-Json
if ($conf.productName -ne "Optimaizer") { $fallos.Add("productName debe ser Optimaizer") }
if ($conf.identifier -ne "org.optimaizer.desktop") { $fallos.Add("identifier ha cambiado") }
if ($conf.app.windows[0].title -ne "Optimaizer") { $fallos.Add("El título de la ventana debe ser Optimaizer") }
if ($conf.bundle.licenseFile -ne "../LICENSE") { $fallos.Add("El instalador debe mostrar la licencia (bundle.licenseFile)") }
if (-not ("$($conf.bundle.copyright)".Contains("Syax") -and "$($conf.bundle.copyright)".Contains("Rycerz eSports"))) { $fallos.Add("bundle.copyright debe nombrar a Syax y a Rycerz eSports") }
$pub = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDRBRTcxNEFDNTU0MUE3NzMKUldSenAwRlZyQlRuU3J6YlpRRkxYTFpGS3VRQXhibWVGU3Vzdkg0VXhzeHZzV0poTzB6SjhVN2IK"
if ($conf.plugins.updater.pubkey -ne $pub) { $fallos.Add("La clave pública de actualizaciones ha cambiado") }
$end = "https://github.com/syaxag/optimaizer/releases/latest/download/latest.json"
if (@($conf.plugins.updater.endpoints).Count -ne 1 -or $conf.plugins.updater.endpoints[0] -ne $end) { $fallos.Add("La dirección de actualizaciones ha cambiado") }

# Licencia y avisos
Contiene "LICENSE" @("Todos los derechos reservados", "Syax", "Rycerz eSports")
Contiene "TRADEMARKS.md" @("Optimaizer", "Rycerz eSports")
Contiene "NOTICE.md" @("winutil", "Win11Debloat", "Chakra Petch")
Contiene "README.md" @("Rycerz eSports", "TRADEMARKS.md", "LICENSE")

# Interfaz: nombre, créditos y colaboración
Contiene "ui/index.html" @(
  "<title>Optimaizer</title>",
  "en colaboración con <b>Rycerz eSports</b>",
  'data-view="rycerz"',
  "Optimaizer <em>×</em> Rycerz eSports",
  "Todos los derechos reservados",
  "Syax"
)
Contiene "ui/app.js" @('name: "Rycerz eSports"', "https://www.instagram.com/rycerz_esports/")

# Logo e iconos
Huella "app-icon.svg" "ed33eb43f6e09666b83143fe7e49d6a93c8931532afa1379bea9d9e6057d9ee2"
Huella "app-icon.png" "a96e6d084e5e46763389e40d00e76672645447cd75a1ddc180f3abbe498be1b8"
Huella "ui/logo.svg" "bd12b257f8cb0ffef7b0bb0c08eeeecd540717b58ea43cde4517cd8a925c44ec"
Huella "src-tauri/icons/icon.ico" "afb72c7e3601d45bc8d66cbc8d5d88111305aa1527035676ef7cdaa9c9d412e3"

if ($fallos.Count) {
  Write-Host "La identidad de Optimaizer ha cambiado (ver CONTRIBUTING.md):" -ForegroundColor Red
  $fallos | ForEach-Object { Write-Host "  - $_" -ForegroundColor Red }
  exit 1
}
Write-Host "Marca intacta: nombre, logo, licencia, colaboración con Rycerz eSports y actualizaciones firmadas." -ForegroundColor Green
