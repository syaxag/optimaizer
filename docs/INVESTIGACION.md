# Investigación: optimizadores open source y qué funciona de verdad

Fecha: diciembre 2026. Datos de GitHub obtenidos con `gh api` (estrellas aproximadas).

## 1. Proyectos analizados

| Proyecto | ⭐ | Lenguaje | Licencia | Qué aprendimos |
|---|---|---|---|---|
| [ChrisTitusTech/winutil](https://github.com/ChrisTitusTech/winutil) | 67k | PowerShell + WPF | MIT | Catálogo declarativo en JSON (`config/tweaks.json`) con valor original para revertir y presets *Minimal/Standard/Advanced*. Base de nuestro formato de catálogo. |
| [Raphire/Win11Debloat](https://github.com/Raphire/Win11Debloat) | 65k | PowerShell | MIT | Eliminación de apps preinstaladas, anuncios, Bing, Copilot/Recall. |
| [ntdevlabs/tiny11builder](https://github.com/ntdevlabs/tiny11builder) | 23k | C# | — | Crea ISOs reducidas. Fuera de alcance (no modificamos instalaciones). |
| [Atlas-OS/Atlas](https://github.com/Atlas-OS/Atlas) | 22k | PowerShell | GPL-3.0 | "Playbook" de modificación de Windows. Solo referencia. |
| [hellzerg/optimizer](https://github.com/hellzerg/optimizer) | 18.5k | C# | GPL-3.0 | Interfaz por categorías, limpieza, inicio, hosts. Solo referencia. |
| [itsfatduck/optimizerDuck](https://github.com/itsfatduck/optimizerDuck) | 14k | C# | GPL-3.0 | Cada ajuste lleva riesgo, condición de hardware, fuentes, "requiere reinicio" y "confirmar antes". Copiamos la **idea**, no el código. |
| [henrypp/memreduct](https://github.com/henrypp/memreduct) | 11.5k | C | GPL-3.0 | Limpieza de memoria. Nosotros solo vaciamos la *standby list* (vaciar working sets provoca más fallos de página). |
| [farag2/Sophia-Script-for-Windows](https://github.com/farag2/Sophia-Script-for-Windows) | 10k | PowerShell | MIT | El módulo más completo de ajustes; comprueba WDDM antes de activar HAGS y avisa contra planes de máximo rendimiento en portátiles. |
| [bleachbit/bleachbit](https://github.com/bleachbit/bleachbit) | 7.7k | Python | GPL-3.0 | Limpiador por "cleaners" declarativos. Referencia para rutas de caché. |
| [LeDragoX/Win-Debloat-Tools](https://github.com/LeDragoX/Win-Debloat-Tools) | 6.3k | PowerShell | MIT | Debloat. |
| [builtbybel/Bloatynosy](https://github.com/builtbybel/Bloatynosy) | 6k | C# | MIT | Debloat con UI. |
| [valleyofdoom/PC-Tuning](https://github.com/valleyofdoom/PC-Tuning) | 860 | docs | GPL-3.0 | **La fuente más rigurosa**: "mide, no apliques a ciegas". Base de nuestra lista de mitos. |
| [valleyofdoom/TimerResolution](https://github.com/valleyofdoom/TimerResolution) | 140 | C++ | GPL-3.0 | La resolución de temporizador es por proceso desde Win10 2004: no la incluimos como ajuste global. |
| [spddl/GoInterruptPolicy](https://github.com/spddl/GoInterruptPolicy) | 580 | Go | MIT | MSI/afinidad de interrupciones: depende del dispositivo, mal configurado da pantallazo azul. Fuera de alcance. |

⚠️ **Cuidado con repos falsos:** las búsquedas de "FPS booster" en GitHub devuelven muchos repos recientes con descargas "todo desbloqueado" sin código fuente. Son un vector típico de malware. No usar.

## 2. Qué da FPS de verdad (evidencia)

| Ajuste | Impacto medido | Fuente |
|---|---|---|
| Integridad de memoria (HVCI/VBS) desactivada | 4% medio (hasta 8% en un juego) en Ryzen 5000; hasta 10% incluso con RTX 4090; ~6% en 5800X + 7900 XTX. Microsoft dijo (oct. 2022) que los jugadores pueden desactivarla. | [Tom's Hardware](https://www.tomshardware.com/news/windows-11-gaming-benchmarks-performance-vbs-hvci-security), [Tom's (4090)](https://www.tomshardware.com/news/windows-vbs-harms-performance-rtx-4090), [ComputerBase](https://www.computerbase.de/2023-03/windows-11-vbs-hvci-spiele-benchmarks/), [gHacks](https://www.ghacks.net/2022/10/07/microsoft-turn-off-security-features-to-improve-windows-11-gaming-performance/) |
| Plataforma de máquina virtual desactivada | ~3% adicional junto a HVCI | [Digital Trends](https://digitaltrends.com/computing/are-windows-11-security-features-killing-gaming-performance) |
| HAGS | FPS medio ~neutro, ~+2% en percentil 99; necesario para DLSS Frame Generation | [Tom's Hardware](https://www.tomshardware.com/news/gpu-hardware-scheduling-tested) |
| Optimizaciones para juegos en ventana | Modelo flip en DX10/11: menos latencia, VRR | [Microsoft](https://support.microsoft.com/en-us/topic/3f006843-2c7e-4ed0-9a5e-f9389e535952) |
| Plan Alto / Máximo rendimiento | Sin benchmark riguroso; 1–3% y menos micro-latencias. **No en portátiles.** | [How-To Geek](https://www.howtogeek.com/368781/how-to-enable-ultimate-performance-power-plan-in-windows-10/) |
| Game DVR desactivado | Poco coste medido, evita capturas en segundo plano | [LaptopMedia](https://laptopmedia.com/news/game-dvr-fps-performance-impact-while-recording-at-different-settings/) |
| Modo Juego | FPS medio igual; los 1% lows suben o bajan según el juego | PC-Tuning |
| MPO desactivado | Solo arregla parpadeos/tirones; no sube FPS | PC-Tuning (NVIDIA publica `mpo_disable.reg`) |
| Win32PrioritySeparation | Sin benchmarks; la tabla de valores cambió en Win11 24H2 → "experimental" | [MS Learn](https://learn.microsoft.com/en-us/previous-versions/cc976120(v=technet.10)) |

Orden de impacto: **hardware > BIOS > sistema operativo.** XMP/EXPO, dual channel y Resizable BAR suelen superar a cualquier ajuste de Windows.

## 3. Mitos y ajustes dañinos (no incluidos)

- **Desactivar el archivo de paginación:** provoca cuelgues al llegar al límite de memoria comprometida y tirones. [Microsoft](https://learn.microsoft.com/en-us/troubleshoot/windows-client/performance/introduction-to-the-page-file)
- **`bcdedit useplatformclock` / `disabledynamictick`:** sin benchmarks a favor; usuarios reportan tirones. [Blur Busters](https://forums.blurbusters.com/viewtopic.php?p=103138)
- **TCP (autotuning, TCPNoDelay, NetworkThrottlingIndex):** Microsoft solo recomienda tocar autotuning para equipos incompatibles; sin pruebas de mejora en juegos. [Microsoft](https://learn.microsoft.com/en-us/archive/blogs/netgeeks/a-word-about-autotuninglevel-tcp-receive-auto-tuning-level-explained)
- **Mitigaciones de Spectre/Meltdown:** pueden empeorar en CPUs nuevas ([Phoronix](https://www.phoronix.com/review/amd-zen4-spectrev2)) y FACEIT las exige.
- **Borrar Prefetch:** Windows lo regenera y el arranque de programas se vuelve más lento.
- **Desactivar servicios en masa:** comprobar dependencias; SysMain solo si no hay HDD.
- **Desactivar C-states:** reduce las frecuencias boost de la CPU.

## 4. Licencias

- **MIT** (WinUtil, Win11Debloat, Sophia, Win-Debloat-Tools, Bloatynosy, GoInterruptPolicy): se puede reutilizar código manteniendo el aviso de copyright → `NOTICE.md`.
- **GPL-3.0** (optimizer, optimizerDuck, Atlas, PC-Tuning, BleachBit, memreduct): copiar o traducir su código obligaría a publicar Optimaizer como GPL. Solo usamos **hechos** (rutas de registro, valores, GUIDs, comandos `powercfg`), que no tienen copyright, y enlazamos a ellos.
