<div align="center">

<img src="app-icon.png" width="112" alt="Logo de Optimaizer">

# Optimaizer

**El optimizador gratuito para jugar mejor en Windows 10/11.**
Sin anuncios, sin rastreo, sin versión de pago. Todo se puede deshacer.

Hecho por la comunidad en colaboración con **[Rycerz eSports](https://www.instagram.com/rycerz_esports/)**

🇪🇸 **Español** · 🇺🇸 **[English](README.en.md)**

[![Descargar](https://img.shields.io/github/v/release/syaxag/optimaizer?label=Descargar&style=for-the-badge&color=2f8fff)](https://github.com/syaxag/optimaizer/releases/latest)
[![Discord](https://img.shields.io/badge/Discord-Rycerz%20eSports-5865F2?style=for-the-badge&logo=discord&logoColor=white)](https://discord.gg/NHBNk6B5Q)
[![Licencia](https://img.shields.io/badge/licencia-todos%20los%20derechos%20reservados-lightgrey?style=for-the-badge)](LICENSE)

<img src="docs/screenshots/panel.png" width="860" alt="Panel de Optimaizer">

</div>

---

## ¿Para quién es?

| Si eres… | Optimaizer te sirve para… |
|---|---|
| 🎮 **Jugador competitivo** (Valorant, CS2, Fortnite, CoD, LoL…) | Quitar lo que mete tirones y latencia, comprobar que tu PC está "listo para torneo", preparar tus juegos de Steam/Epic/Riot en un clic y activar un impulso temporal en cada partida. |
| 🖥️ **Gamer casual** con un PC normal | Ganar FPS estables con un clic sin tener que saber qué es cada ajuste de Windows. |
| 💻 **Dueño de un portátil gaming o de marca** | Quitar el *bloatware*, la grabación en segundo plano y los procesos que sobran, sin destrozar la batería. |
| 🧠 **Alguien a quien le cuesta la BIOS** | Saber si tu RAM va a su velocidad real (**XMP/EXPO**), si tienes **Resizable BAR / SAM**, **TPM 2.0** y **Secure Boot**, **dónde está cada opción en tu placa** y entrar en la BIOS con un clic. |
| 🛠️ **El "técnico" de la familia o del equipo** | 18 herramientas oficiales (analizador de pantallazos/cierres, diagnóstico de cable/router vs. ISP, audio Bluetooth, antitrampas, librerías VC++/DirectX, salud de SSD, SFC/DISM) e informe anónimo para Discord en un clic. |

## Descargar e instalar

1. Ve a **[Releases](https://github.com/syaxag/optimaizer/releases/latest)** y descarga:
   - `Optimaizer-Setup.exe` → **instalador** (recomendado, ~3 MB, recibe actualizaciones automáticas y se puede desinstalar).
   - `Optimaizer-Portable.exe` → **portable**, sin instalar.
2. Ábrelo y acepta el permiso de administrador (necesario para aplicar ajustes del sistema).
3. Si Windows muestra *"Windows protegió tu PC"* (SmartScreen), pulsa **Más información → Ejecutar de todas formas**. Aparece porque aún no usamos un certificado EV comercial de pago; en cada Release publicamos las huellas **`SHA256SUMS.txt`** y, cuando se sube un análisis, el enlace de verificación en **VirusTotal**, además de todo el código fuente aquí mismo.

> Requisitos: Windows 10 u 11 de 64 bits. Pesa ~3–4 MB porque usa el motor WebView2 integrado en Windows. Idiomas incluidos: **Español** e **Inglés** (100 % traducido).

### 🔄 Se actualiza sola y va firmada
Con el **instalador**, solo descargas Optimaizer una vez: al abrirla (con la ventana activa, nunca encima de una partida) comprueba si hay versión nueva en GitHub y **se actualiza sola en segundos** (con cuenta atrás por si prefieres posponerlo). Cada actualización va **firmada criptográficamente (Minisign)**: si alguien alterara el archivo, la app lo rechazaría.

---

## Qué hace cada sección (v1.0)

### 🏠 Panel y buscador rápido `Ctrl+K`
Detecta tu procesador, gráfica dedicada (distinguiéndola de la integrada en procesadores Ryzen/Intel modernos) con su VRAM real, RAM, disco, **todas tus pantallas con sus Hz actuales y máximos**, versión de Windows y tipo de equipo.
- **Puntuación de optimización** con evolución `Antes → Ahora`.
- **Qué te está quitando rendimiento**, ordenado por impacto real, con botones de **arreglo en 1 clic** (*Activar ahora* / *Quitar ahora*) directamente desde el Panel.
- **Tarjetas interactivas** y paleta global **`Ctrl+K`** para saltar al instante a cualquiera de los **71 ajustes**, **18 herramientas** o secciones.

### 📏 Mediciones: Antes y después + FPS reales en tus juegos
- **Prueba Antes y Después (~35 s):** mide una escena 3D propia a 1080p sin límite de Hz (FPS medios y *1 % lows*, mediana de 3 pasadas), CPU mononúcleo y multinúcleo, ancho de banda y latencia de memoria, microcortes del procesador, procesos y tiempo de arranque, mostrando **barras comparativas proporcionales** y marcando como `≈` lo que entra dentro del margen de ruido.
- **FPS en tus juegos (PresentMon 2.6.1 integrado):** mide tu juego real durante 60 segundos al pulsar **Ctrl+Mayús+F10** en partida, sin inyectar nada en el proceso del juego (compatible con antitrampas). Dibuja la **curva SVG de estabilidad segundo a segundo** e identifica el **cuello de botella (`Límite: CPU`, `Límite: GPU` o `V-Sync / Tope`)**.

### 🎯 Optimizar (perfiles inteligentes)
Tres paquetes de ajustes con evidencia real. Antes de aplicar crea un **punto de restauración** y guarda tu valor original exacto de cada ajuste.

<img src="docs/screenshots/perfiles.png" width="860" alt="Perfiles Estándar, Moderado y Extremo">

| | Estándar | Moderado | Extremo |
|---|:-:|:-:|:-:|
| Quita grabación en segundo plano, anuncios, telemetría y Bing en Inicio | ✅ | ✅ | ✅ |
| Juegos en ventana con modelo *flip* (menos latencia y VRR), Modo Juego, TRIM | ✅ | ✅ | ✅ |
| Limpieza segura de temporales, miniaturas y reportes de error | ✅ | ✅ | ✅ |
| Plan de energía máximo (escritorio) / "Mejor rendimiento" (portátil) | | ✅ | ✅ |
| HAGS, prioridad multimedia (MMCSS), USB/PCIe sin suspensión, servicios a manual | | ✅ | ✅ |
| Sin aparcamiento de núcleos ni Power Throttling, indexación y SysMain (solo SSD) | | | ✅ |
| Desactivar Integridad de memoria (VBS/HVCI) | | | opcional, a mano |

**Protección automática según tu hardware («En tu PC»):**
- En **portátiles** omite ajustes que degradan la batería o el reposo.
- En **AMD Ryzen 9 X3D de doble chiplet** (`7900X3D`, `7950X3D`, `9900X3D`, `9950X3D`…) conserva el plan *Equilibrado* y el aparcamiento de núcleos para no perder la caché 3D.
- En **Intel híbridos (12.ª–14.ª Gen P+E y Core Ultra)** protege *EcoQoS / Power Throttling* y el planificador para que las tareas de fondo no invadan los núcleos P del juego.
- Si detecta **Riot Vanguard**, impresoras, carpetas compartidas, **app Xbox** o **WSL / Docker**, te avisa y omite en los perfiles lo que rompería lo que usas.

### 🎮 Modo Partida y biblioteca «Mis juegos instalados»
Un **impulso temporal y limpio** mientras juegas: plan de alto rendimiento en sobremesas compatibles y prioridad de CPU *Por encima de lo normal* (para no quitar CPU al audio `audiodg` ni al ratón). Al cerrar el juego —incluso en títulos protegidos por **Easy Anti-Cheat** o **BattlEye**— o ante un apagón inesperado, restaura tu plan de energía original automáticamente.

- **Mis juegos instalados:** detecta sin abrirlos tus juegos de **Steam, Epic Games, Riot Games, Xbox y Battle.net** para configurar en un clic **GPU dedicada** y **prioridad permanente**.
- **Modo automático en bandeja (< 0,01 % CPU):** opcional y apagado de fábrica. Vigila desde el icono junto al reloj cuándo abres uno de tus juegos, activa el Modo Partida y lo restaura al salir, con menú rápido para alternar el modo o liberar RAM en espera.

<img src="docs/screenshots/modo-partida.png" width="860" alt="Modo Partida">

### 🧠 Optimizador de RAM
Muestra cuánta memoria está realmente en uso, modificada, en espera (*standby*) y libre. Permite vaciar la lista en espera como ISLC/RAMMap y activar un **modo automático durante partidas** que limpia únicamente las **páginas en espera de baja prioridad** cuando quedan menos de 300 MB libres, sin expulsar los archivos activos del juego ni provocar tirones.

### 🧩 Ajustes individuales (71 ajustes)
71 ajustes con interruptor en 9 categorías (*Juegos, Energía y CPU, Rendimiento, Privacidad, Servicios, Red, Estabilidad, Seguridad e Interfaz*), con filtro por estado, nivel de impacto, riesgo, fuentes técnicas y barra de cambios pendientes que avisa de antemano si alguno **pedirá reiniciar** o **reiniciará el Explorador**.

### 🧹 Limpieza segura
Temporales del usuario y de Windows (respetando recursivamente archivos recientes `< 24 h`), descargas de Windows Update, reportes de error, miniaturas, cachés de navegadores, cachés web de **Discord, Steam, Epic Games y Spotify** (conservando siempre tus cookies y sesiones iniciadas), caché de shaders de GPU (desmarcada por defecto y con aviso), papelera y DNS.

<img src="docs/screenshots/limpieza.png" width="860" alt="Limpieza de basura">

### 🚦 Inicio de Windows · 📦 Apps preinstaladas · 🔌 Drivers
- **Inicio de Windows:** identifica y protege componentes críticos (**Riot Vanguard `vgtray`**, **FACEIT**, drivers de audio/panel táctil y **Seguridad de Windows**) y software de periféricos (G HUB, Synapse, iCUE…).
- **Apps preinstaladas:** desinstala *bloatware* sin tocar Xbox, Game Bar ni Microsoft Store, y deja desmarcadas utilidades como *Obtener ayuda* (usada por los solucionadores de Windows 11) o *Clipchamp*.
- **Drivers:** inventario ordenado por antigüedad y búsqueda de actualizaciones firmadas en Windows Update, dejando los **drivers de pantalla desmarcados por seguridad** para que actualices tu gráfica desde la web oficial de NVIDIA, AMD o Intel.

<img src="docs/screenshots/drivers.png" width="860" alt="Drivers">

### 🧠 BIOS y RAM (+ Resizable BAR)
- Comprueba si tu RAM funciona a la velocidad real de sus módulos (**XMP / EXPO / DOCP**).
- Comprueba **Resizable BAR / Smart Access Memory** en gráficas RTX 30/40/50, RX 6000+ e Intel Arc.
- Comprueba **TPM 2.0**, **Secure Boot** y modo **UEFI** sin necesitar administrador.
- Guía paso a paso con las rutas exactas en placas **ASUS, MSI, Gigabyte/AORUS y ASRock**, botón para **reiniciar directo en la BIOS** y guía de **AMD Ryzen Master** para Ryzen 7000/8000/9000 con DDR5.

<img src="docs/screenshots/bios.png" width="860" alt="BIOS y RAM">

### 🧰 Herramientas (18 utilidades oficiales)

| 🔍 Comprobar (solo lectura) | 📦 Programas y Mantenimiento | 🛠️ Reparar |
|---|---|---|
| **Analizar cierres y pantallazos** (TDR de GPU, WHEA, BSOD, `.exe`) | **Librerías de juegos** (Visual C++ 2015–2022 x64/x86 y DirectX) | **Estado de Antitrampas y Xbox** (Vanguard, EAC, BattlEye, TPM/SB) |
| **Red local vs. operadora** (detecta cable limitado a 100 Mbps y salto al router) | **Actualizar todas tus apps** (`winget`) y **Reparar Microsoft Store** | **Reiniciar driver de gráfica** en caliente (PnP + DWM) |
| **Test de ping y jitter**, **Audio competitivo** (alerta *Hands-Free* BT), **Salud de discos** y **Batería** | **Optimizar SSD (TRIM)**, **Limpiar restos WinSxS** y **Vaciar caché DNS** | **Reparar Windows (SFC y DISM)**, **Reiniciar red** y **Restaurar sistema** |

<img src="docs/screenshots/resultado.png" width="860" alt="Resultado de una herramienta">

### 🏆 Rycerz eSports · ♻️ Respaldo portable y soporte Discord
- **Puesta a punto competitiva:** lista de verificación antes de torneo (Hz de cada monitor, XMP/EXPO, Resizable BAR, driver de GPU, Modo Juego, sin Game DVR, HAGS, plan de energía adecuado a tu CPU y test de latencia).
- **Respaldo y restauración:** deshaz cualquier ajuste uno a uno o todos de golpe, **exporta e importa tus ajustes en `.json`** (filtrando incompatibilidades al cambiar de PC) y copia en un clic un **informe técnico 100 % anónimo** listo para pegar en el Discord de soporte.

<img src="docs/screenshots/rycerz.png" width="860" alt="Puesta a punto Rycerz eSports">

---

## Expectativas honestas y seguridad

- En un PC de escritorio ya limpio: **3–10 % más FPS** (y entre **3–12 % extra** en DX12 si tenías *Resizable BAR* o *XMP/EXPO* apagados).
- En portátiles y PCs de marca cargados de fábrica: **10–15 %**, destacando sobre todo la subida en los **1 % lows** (menos tirones).
- **No incluimos** ajustes placebo o dañinos: quitar archivo de paginación, `bcdedit useplatformclock`, desactivar Nagle a ciegas, borrar Prefetch o apagar mitigaciones de seguridad de CPU. Documentado en [docs/INVESTIGACION.md](docs/INVESTIGACION.md).
- **No toca archivos de juegos ni inyecta nada:** cero riesgo de baneo en antitrampas.
- **No envía tus datos a ningún sitio:** las mediciones, el respaldo y la configuración se guardan solo en tu PC. Se conecta a GitHub para buscar actualizaciones, y a Microsoft solo cuando tú usas una herramienta que lo necesita (winget, librerías VC++/DirectX).

### Verificación de integridad (SHA-256 y VirusTotal)
En cada versión de [Releases](https://github.com/syaxag/optimaizer/releases/latest) encontrarás `SHA256SUMS.txt`; si se publicó un análisis, también habrá un enlace directo a **VirusTotal**. Puedes comprobar el archivo descargado en PowerShell con:

```powershell
Get-FileHash .\Optimaizer-Setup.exe -Algorithm SHA256
```

---

## 💬 Comunidad y contacto

- **Discord de Rycerz eSports:** https://discord.gg/NHBNk6B5Q
- **Instagram de Rycerz eSports:** https://www.instagram.com/rycerz_esports/
- **Issues y sugerencias:** https://github.com/syaxag/optimaizer/issues
- **Contacto directo con el desarrollador:** Discord **`syax.ag`**

---

## Para desarrolladores

Construida con [Tauri 2](https://tauri.app): backend nativo en **Rust** e interfaz en **HTML/CSS/JS sin frameworks pesados**.

```powershell
npm install
cargo test --manifest-path src-tauri/Cargo.toml
node tools/i18n_check.js
node tools/test_fit.js
python tools/gen_catalog.py --check
npx tauri build
```

- **Añadir o editar ajustes:** modifica `tools/gen_catalog.py` y `tools/catalog_en.py`, y ejecuta `python tools/gen_catalog.py`.
- **Publicar una versión firmada:** `powershell -ExecutionPolicy Bypass -File tools\release.ps1 -Version 1.0.1 -Notes "Notas"` (ejecuta todas las pruebas, firma con Minisign, genera `latest.json` + `SHA256SUMS.txt` y publica en GitHub Releases; añade enlaces de VirusTotal si la carga con API tuvo éxito).

## Licencia

**© 2026 Syax ([@syaxag](https://github.com/syaxag)), en colaboración con Rycerz eSports. Todos los derechos reservados.**

Optimaizer es gratuito para todos los usuarios, pero no es de distribución libre: el código es público para auditoría, transparencia y propuestas de mejora, **no para redistribuirlo ni publicarlo bajo otro nombre**. Consulta [LICENSE](LICENSE), [TRADEMARKS.md](TRADEMARKS.md), [CONTRIBUTING.md](CONTRIBUTING.md) y [NOTICE.md](NOTICE.md).

<div align="center"><sub>Hecho con 💜 para la comunidad · Optimaizer × Rycerz eSports</sub></div>
