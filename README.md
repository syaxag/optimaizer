<div align="center">

<img src="app-icon.png" width="112" alt="Logo de Optimaizer">

# Optimaizer

**El optimizador gratuito para jugar mejor en Windows 10/11.**
Sin anuncios, sin rastreo, sin versión de pago. Todo se puede deshacer.

Hecho por la comunidad en colaboración con **[Rycerz eSports](https://www.instagram.com/rycerz_esports/)**

[![Descargar](https://img.shields.io/github/v/release/syaxag/optimaizer?label=Descargar&style=for-the-badge&color=2f8fff)](https://github.com/syaxag/optimaizer/releases/latest)
[![Discord](https://img.shields.io/badge/Discord-Rycerz%20eSports-5865F2?style=for-the-badge&logo=discord&logoColor=white)](https://discord.gg/NHBNk6B5Q)
[![Licencia](https://img.shields.io/badge/licencia-todos%20los%20derechos%20reservados-lightgrey?style=for-the-badge)](LICENSE)

<img src="docs/screenshots/panel.png" width="860" alt="Panel de Optimaizer">

</div>

---

## ¿Para quién es?

| Si eres… | Optimaizer te sirve para… |
|---|---|
| 🎮 **Jugador competitivo** (Valorant, CS2, Fortnite, CoD, LoL…) | Quitar lo que mete tirones y latencia, comprobar que tu PC está "listo para torneo" y activar un impulso temporal antes de cada partida. |
| 🖥️ **Gamer casual** con un PC normal | Ganar FPS estables con un clic sin tener que saber qué es cada ajuste de Windows. |
| 💻 **Dueño de un portátil gaming o de marca** | Quitar el *bloatware*, la grabación en segundo plano y los planes de energía que vienen de fábrica, sin destrozar la batería. |
| 🧓 **Alguien a quien le cuesta la BIOS** | Saber si tu RAM va a su velocidad real (XMP/EXPO), si tienes TPM 2.0 y Secure Boot, **dónde está cada opción en tu placa** y entrar en la BIOS con un clic. |
| 🛠️ **El "técnico" de la familia o del equipo** | Diagnóstico rápido, salud de discos, drivers viejos y reparaciones oficiales de Windows desde un solo sitio. |

## Descargar e instalar

1. Ve a **[Releases](https://github.com/syaxag/optimaizer/releases/latest)** y descarga:
   - `Optimaizer-Setup.exe` → **instalador** (recomendado, se puede desinstalar).
   - `Optimaizer-Portable.exe` → **portable**, sin instalar.
2. Ábrelo y acepta el permiso de administrador (hace falta para aplicar ajustes del sistema).
3. Si Windows muestra *"Windows protegió tu PC"*, pulsa **Más información → Ejecutar de todas formas**. Sale porque la app aún no tiene una firma digital de pago; el código completo está aquí para que cualquiera lo revise.

> Requisitos: Windows 10 u 11 de 64 bits. Pesa ~4 MB porque usa el WebView2 que ya trae Windows.

### 🔄 Se actualiza sola
Si usas el **instalador**, solo tienes que descargarla una vez: cada vez que abres Optimaizer comprueba si hay una versión nueva en GitHub y **se actualiza sola en segundos** (tienes 8 segundos para posponerlo si lo necesitas). Nunca interrumpe una partida en Modo Partida. Cada actualización va **firmada**: si alguien modificara el archivo, la app lo rechazaría. La versión portable te avisa y te lleva a la descarga.

---

## Qué hace cada sección

### 🏠 Panel
Detecta tu procesador, gráfica, RAM, disco, versión de Windows y si es portátil o escritorio, y te saluda con el nombre de tu cuenta de Windows (también con cuenta Microsoft). Te da una **puntuación de optimización** y una lista de **lo que te está quitando rendimiento**, ordenado de más a menos grave, con el botón para arreglarlo al lado.

### 📏 Antes y después *(nuevo)*
Una prueba de unos 35 segundos que mide tu PC **antes de optimizar** y la repite **después**. Incluye una **prueba de FPS** con una escena 3D propia a 1080p sin límite de Hz (FPS medios y 1% más bajos, la mediana de 3 pasadas), además de CPU en un núcleo y en todos, memoria, latencia del sistema, tirones, procesos y arranque. Al optimizar, Optimaizer se abre solo **tras reiniciar** y mide el después sin que tengas que hacer nada, en cuanto Windows termina de cargar. Verás con números cuánto ha mejorado cada cosa y un índice global; los cambios dentro del margen de ruido se marcan como "≈" para no inventar mejoras. Si quieres, puedes **compartir tus resultados** con el equipo: el hardware, las mediciones, qué ajustes aplicaste y, si alguno falla, el nombre del ajuste y el error de Windows. Nunca tu nombre, tu usuario ni tus archivos. Así sabemos qué ajustes funcionan de verdad en PCs reales y arreglamos fallos antes de que los notes.

**FPS en tus juegos:** también puedes medir tu juego de verdad. Eliges el juego, Optimaizer empieza a escuchar, lo abres y, ya en partida, pulsas **Ctrl+Mayús+F10**: mide 60 segundos (un pitido al empezar y dos al acabar) y guarda los FPS medios y el 1% más bajo. Tras optimizar repites y ves la diferencia. Usa **PresentMon** de Intel, que va dentro de Optimaizer y lee los fotogramas desde Windows sin inyectar nada en el juego. Empieza a escuchar antes de que abras el juego porque algunos antitrampas no dejan medir un juego ya abierto. Para comparar bien, mide la misma escena con la misma calidad gráfica.

### 🎯 Optimizar (perfiles)
Tres paquetes de ajustes probados. Antes de aplicar se crea un **punto de restauración** y se guarda tu valor original de cada ajuste.

<img src="docs/screenshots/perfiles.png" width="860" alt="Perfiles Estándar, Moderado y Extremo">

| | Estándar | Moderado | Extremo |
|---|:-:|:-:|:-:|
| Quita grabación en segundo plano, anuncios, telemetría y Bing en Inicio | ✅ | ✅ | ✅ |
| Juegos en ventana con modelo *flip* (menos latencia), Modo Juego | ✅ | ✅ | ✅ |
| Limpieza de temporales y reportes de error | ✅ | ✅ | ✅ |
| Plan de energía máximo (escritorio) / "Mejor rendimiento" (portátil) | | ✅ | ✅ |
| HAGS, prioridad multimedia (MMCSS), efectos visuales ligeros, servicios a manual | | ✅ | ✅ |
| Sin aparcamiento de núcleos ni Power Throttling, indexación y SysMain (solo SSD) | | | ✅ |
| Desactivar Integridad de memoria (VBS/HVCI) | | | opcional, a mano |

Los perfiles **se adaptan solos**: en portátiles no se aplican ajustes que destrozan la batería.

### 🎮 Modo Partida
Un **impulso temporal** mientras juegas: plan de máximo rendimiento, RAM en espera liberada, caché DNS limpia y prioridad alta para el juego que elijas. Al pulsar **Restaurar** todo vuelve a como estaba. También puedes marcar un juego como *Siempre alta* o forzar la **GPU dedicada** (útil en portátiles con gráfica integrada).

**Sigue funcionando en segundo plano:** con el Modo Partida activo puedes cerrar la ventana y Optimaizer se queda junto al reloj. Desde ese icono lo abres, lo desactivas o sales restaurando todo. Y si elegiste un juego, **se desactiva solo al cerrarlo**.

**Modo automático (opcional, apagado de fábrica):** enciéndelo y Optimaizer se abre junto al reloj cada vez que enciendas el PC (sin ventana; al apagarlo deja de abrirse); cuando abres uno de tus juegos (los que marcaste con ⭐ Siempre alta o GPU dedicada) activa el Modo Partida y, al cerrarlo, lo restaura todo. Te avisa con una notificación de Windows que no salta encima del juego. Puedes excluir cualquier juego. El vigilante solo mira qué ventana tienes delante cada 3 segundos: gasta menos del 0,01 % de CPU.

<img src="docs/screenshots/modo-partida.png" width="860" alt="Modo Partida">

### 🧩 Ajustes
71 ajustes individuales con interruptor, en 9 secciones: Juegos, Energía y CPU, Rendimiento, Privacidad, Servicios, Red, **Estabilidad**, Seguridad e Interfaz. Cada uno indica su **impacto en FPS**, su **nivel de riesgo**, la **evidencia real** de que funciona y las fuentes. Nada de "tweaks mágicos". Cada sección tiene un botón para **activar de una vez todos sus ajustes seguros**.

- **Privacidad y telemetría:** telemetría de Windows y sus tareas programadas, historial de actividad, ID de publicidad, apps promocionadas, Bing en Inicio, Copilot y Recall, Widgets, lo que escribes y tus opiniones, telemetría de Office, PowerShell y .NET, ubicación, y Edge sin barra lateral, compras, recomendaciones ni procesos en segundo plano.
- **Servicios:** pasa a *Manual* los servicios que casi nadie necesita (siguen arrancando solos si algo los pide) y, si quieres, desactiva del todo la **impresión** (si no tienes impresora) o los **servicios de Xbox** (si no usas Game Pass). No borramos servicios: se pueden volver a activar con un clic.
- **Estabilidad** *(nuevo)*: ajustes que no suben FPS pero hacen que el PC falle menos. TRIM activado en SSD, Windows Update no reinicia el PC solo ni cambia tus drivers de gráfica, Inicio rápido desactivado y los USB no se duermen (adiós a ratones y cascos que se desconectan).

### 🧹 Limpieza
Temporales del usuario y de Windows, descargas de Windows Update, reportes de error, miniaturas, cachés de navegadores, de Discord/Steam/Spotify y de shaders de la GPU, papelera y DNS. Solo borra cosas que **se regeneran solas**; los archivos en uso se saltan.

<img src="docs/screenshots/limpieza.png" width="860" alt="Limpieza de basura">

### 🚦 Inicio de Windows · 📦 Apps preinstaladas
Activa o desactiva programas que arrancan con Windows (mismo método que el Administrador de tareas) y quita apps que vienen de fábrica (Candy Crush, Noticias, Clipchamp, Teams personal…). Cada una explica qué es y si recomendamos quitarla.

### 🔌 Drivers
Lista **todos tus drivers con su antigüedad**, ordenados de más viejo a más nuevo, y busca actualizaciones **oficiales y firmadas** en Windows Update (chipset, audio, red, Bluetooth, almacenamiento…). Solo busca: no instala nada sin tu permiso. Para la gráfica te lleva directo a la web de NVIDIA, AMD o Intel.

<img src="docs/screenshots/drivers.png" width="860" alt="Drivers">

### 🧠 BIOS y RAM *(nuevo)*
Mucha gente tiene la RAM funcionando **a velocidad básica** sin saberlo, porque el perfil **XMP/EXPO** viene apagado de fábrica. Y varios juegos y antitrampas exigen **TPM 2.0** y **Secure Boot** (Valorant/Vanguard, FACEIT, Battlefield 6, Call of Duty Black Ops 7).

Esta sección:
- **Comprueba** si tu RAM va a la velocidad para la que fue fabricada (la leemos del número de modelo de cada módulo) y cuánto rendimiento estás perdiendo.
- **Comprueba** TPM 2.0, Secure Boot y modo UEFI, sin necesitar administrador.
- Te dice **dónde está cada opción en tu placa** (ASUS, MSI, Gigabyte/AORUS, ASRock y genérico), paso a paso.
- **Te lleva directo a la BIOS** con un clic: reinicia el PC y entra sin tener que pulsar teclas al arrancar.
- Si tienes un **Ryzen 7000/8000/9000 con DDR5**, te indica cómo activar EXPO **desde Windows** con AMD Ryzen Master (2.14.1 o superior), sin entrar en la BIOS.

<img src="docs/screenshots/bios.png" width="860" alt="BIOS y RAM">

> **Por qué no lo activamos nosotros directamente:** XMP/EXPO, TPM y Secure Boot son ajustes del *firmware* de la placa base. Windows solo puede leerlos; ningún programa de terceros puede cambiarlos de forma segura. Lo comprobamos con la documentación de Microsoft y de AMD: la única excepción oficial es Ryzen Master para EXPO en Ryzen recientes, y por eso la recomendamos.

### 🧰 Herramientas
Utilidades oficiales de Windows y Microsoft, explicadas y con el resultado en una ventana clara:

| Comprobar | Mantener | Reparar |
|---|---|---|
| Test de ping y estabilidad (Cloudflare y Google) | Actualizar todas tus apps (winget) | Reparar archivos de Windows (SFC) |
| Salud de los discos: estado, % de vida y temperatura | Optimizar SSD (TRIM) | Reparar imagen de Windows (DISM) |
| Informe de batería (portátiles) | Limpiar restos de actualizaciones | Reiniciar la red · Reparar Microsoft Store · Restaurar sistema |

<img src="docs/screenshots/resultado.png" width="860" alt="Resultado de una herramienta">

### 🏆 Rycerz eSports
Una **lista de puesta a punto competitiva**: monitor a su frecuencia máxima, RAM con XMP/EXPO, driver de gráfica al día, Modo Juego, grabación en segundo plano, plan de energía… Cada punto está medido en tu PC y, si falta, te dice cómo arreglarlo.

<img src="docs/screenshots/rycerz.png" width="860" alt="Puesta a punto Rycerz eSports">

### ♻️ Respaldo
Cada cambio guarda tu valor original. Puedes **revertir ajustes uno a uno o todos a la vez**, y abrir Restaurar sistema si algo no te convence.

---

## Expectativas honestas

- En un PC de escritorio ya limpio: **3–10 % más FPS**, casi todo por la *Integridad de memoria* (VBS/HVCI) y el plan de energía.
- **10–15 %** es realista en portátiles y PCs de marca que vienen con VBS, plan "Equilibrado", grabación en segundo plano y muchos programas al inicio.
- Lo que más mejora son los **1 % lows** (los tirones), más que el FPS medio.
- **Activar XMP/EXPO** suele dar más que cualquier ajuste de Windows: en DDR5, pasar de 4800 a 6000 MT/s es un 25 % más de ancho de banda de memoria.
- Usa la prueba **Antes y después** del Panel, y para medir FPS en tus juegos [CapFrameX](https://github.com/CXWorld/CapFrameX) o [PresentMon](https://github.com/GameTechDev/PresentMon).

**No incluimos** ajustes placebo o dañinos: desactivar el archivo de paginación, `bcdedit useplatformclock`, "tweaks" de TCP/Nagle, borrar Prefetch o desactivar las mitigaciones de Spectre/Meltdown. Lo explicamos en [docs/INVESTIGACION.md](docs/INVESTIGACION.md).

## Seguridad

- **Nada cambia sin que tú lo pidas**, y todo se puede deshacer desde *Respaldo*.
- **Se abre siempre como administrador** para poder aplicar los ajustes del sistema. Si Windows protege algún servicio incluso para administradores, Optimaizer lo cambia a través del Administrador de servicios de Windows.
- **No toca archivos de juegos ni antitrampas**: no hay riesgo para tu cuenta.
- **No envía datos sin tu permiso.** No hay rastreo ni cuentas. Consulta si hay una versión nueva en GitHub y, solo si marcas "Compartir mis resultados", manda la prueba antes/después (hardware, mediciones y qué ajustes aplicaste) y, si un ajuste falla, su nombre y el error de Windows, al equipo de Optimaizer y Rycerz eSports. Nunca tu nombre, tu usuario ni tus archivos: si el error menciona tu carpeta, tu usuario o el nombre del PC, se borran antes de enviarlo. Se puede desactivar en Acerca de.
- **Actualizaciones firmadas**: la app solo instala actualizaciones firmadas con la clave del proyecto.
- Código a la vista en GitHub: puedes leer cada línea de lo que hace.

---

## 💬 Ayúdanos a mejorarla

Optimaizer es de la comunidad y crece con lo que nos contéis. **Cualquier aporte cuenta**, aunque nunca hayas programado:

- 🐛 **¿Algo falla o no se entiende?** Abre un [issue](https://github.com/syaxag/optimaizer/issues/new) con tu Windows, tu hardware y lo que pasó (una captura ayuda mucho).
- 💡 **¿Echas en falta algo?** Propón ideas en [issues](https://github.com/syaxag/optimaizer/issues) o en el Discord.
- 📊 **¿Mediste FPS antes y después?** Compártelo: los datos reales nos ayudan a quitar lo que no sirve y a reforzar lo que sí.
- 🧠 **¿Sabes dónde está XMP/TPM en tu placa y no la tenemos?** Cuéntanoslo y la añadimos a la guía de BIOS.
- ⭐ **Dale una estrella al repo** y pásaselo a tu equipo: así llega a más gente.
- 🛠️ **¿Programas?** Los *pull requests* son bienvenidos: herramientas nuevas, arreglos, guías de BIOS… Lee antes [CONTRIBUTING.md](CONTRIBUTING.md).

### Contacto

- **Discord de Rycerz eSports:** https://discord.gg/NHBNk6B5Q
- **Instagram de Rycerz eSports:** https://www.instagram.com/rycerz_esports/
- **Contacto directo con el desarrollador:** Discord **`syax.ag`**

---

## Para desarrolladores

Hecha con [Tauri 2](https://tauri.app): motor en **Rust** e interfaz en **HTML/CSS/JS sin frameworks**.

```
ui/                    interfaz (index.html, app.js, style.css)
src-tauri/src/
  tweaks.rs            aplicar / revertir ajustes con copia de seguridad automática
  cleaner.rs           limpieza
  startup.rs           programas de inicio
  game.rs              Modo Partida (y su icono en la bandeja)
  auto.rs              Modo Partida automático (vigilante de tus juegos)
  bench.rs             prueba antes/después y envío opcional de resultados
  system.rs            detección de hardware
  drivers.rs           lista de drivers y búsqueda en Windows Update
  bios.rs              XMP/EXPO, TPM, Secure Boot y reinicio a la BIOS
  tools.rs             herramientas y apps preinstaladas
  updates.rs           actualizaciones automáticas (GitHub Releases + firma)
src-tauri/catalog/tweaks.json   catálogo de ajustes (se genera con tools/gen_catalog.py)
server/api/bench.js    recibe los resultados compartidos y los publica en el Discord del equipo
```

**Añadir un ajuste:** edita `tools/gen_catalog.py` y ejecuta `python tools/gen_catalog.py src-tauri/catalog/tweaks.json`. Cada ajuste es una lista de acciones `reg` (registro), `svc` (servicio) o `ps` (PowerShell con `apply`/`revert`/`check`). Incluye siempre `risk`, `evidence` y `sources`.

**Añadir una placa a la guía de BIOS:** edita `BIOS_GUIDE` en `ui/app.js` (tecla de entrada y ruta de XMP, fTPM/PTT y Secure Boot).

**Compilar** (Windows): necesitas [Rust](https://rustup.rs), [Node.js](https://nodejs.org) y Visual Studio Build Tools con "Desarrollo para el escritorio con C++".

```powershell
npm install
npx tauri build
```

El instalador queda en `src-tauri/target/release/bundle/nsis/` y el portable en `src-tauri/target/release/optimaizer.exe`. Las pruebas: `cargo test` dentro de `src-tauri`.

**Publicar una versión nueva** (llega sola a todos los que la tienen instalada):

```powershell
powershell -ExecutionPolicy Bypass -File tools\release.ps1 -Version 0.2.1 -Notes "Qué cambia en esta versión"
```

El script sube el número de versión, compila, **firma la actualización** con la clave privada del mantenedor (`%USERPROFILE%\.tauri\optimaizer.key`, nunca se sube al repo), genera `latest.json`, hace commit y publica la release en GitHub. Las apps instaladas la detectan al abrirse.

**Compilar sin instalar nada:** ejecuta la acción *build* desde la pestaña *Actions* (`.github/workflows/release.yml`). Deja el instalador como artefacto para probar; no publica versiones.

**Vista previa de la interfaz** en el navegador (datos de ejemplo, no toca nada): `python -m http.server 5174` y abre `http://localhost:5174/ui/`.

## Licencia

**© 2026 Syax ([@syaxag](https://github.com/syaxag)), en colaboración con Rycerz eSports. Todos los derechos reservados.**

Optimaizer es gratis de usar, pero no es de código abierto: el código está aquí para que puedas revisarlo y proponer mejoras, **no para copiarlo, redistribuirlo ni publicarlo con otro nombre**. Ver [LICENSE](LICENSE).

- El nombre **Optimaizer**, su logo y la marca **Rycerz eSports** no se pueden usar en otras apps ni versiones modificadas: [TRADEMARKS.md](TRADEMARKS.md).
- Para aportar (herramientas, arreglos, guías): [CONTRIBUTING.md](CONTRIBUTING.md). Todos los cambios los aprueba el titular.
- Solo las versiones publicadas aquí están firmadas: la app instalada rechaza cualquier actualización que no venga de este repositorio.
- Las versiones 0.1.0 y 0.2.0 se publicaron con licencia MIT.

Algunos ajustes se basan en proyectos MIT (ver [NOTICE.md](NOTICE.md)). Optimaizer incluye, sin modificar, **PresentMon** de Intel (licencia MIT) para medir los FPS de tus juegos. De proyectos GPL solo usamos la investigación y los hechos técnicos (rutas de registro, GUIDs), nunca su código. Fuente Chakra Petch bajo licencia OFL.

<div align="center"><sub>Hecho con 💜 para la comunidad · Optimaizer × Rycerz eSports</sub></div>
