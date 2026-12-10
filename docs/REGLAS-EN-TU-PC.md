# Reglas de «En tu PC» (Fase 6.1) · borrador para revisar

Escrito el 10 de diciembre de 2026. Nada de esto está programado todavía.

## Cómo funciona

Cada ajuste recibe uno de estos veredictos, con su motivo en una frase:

| Veredicto | Cuándo |
|---|---|
| **Te conviene** | Tu PC tiene algo que hace que el ajuste rinda más de lo normal. |
| **Poco efecto en tu PC** | El ajuste funciona, pero en tu PC se nota poco. |
| **No te conviene** | Rompe algo que usas o tienes. El botón de aplicarlo pedirá confirmación. |
| **No aplica** | Tu PC ya está así o no tiene el componente. |
| **Efecto parecido en cualquier PC** | No hay evidencia de que dependa del hardware. Es el veredicto por defecto. |

Hay dos tipos de reglas:
- **Por componentes:** procesador, gráfica, RAM, disco y tarjeta de red.
- **Por lo que usas:** impresora, Game Pass, máquinas virtuales, Valorant. No son componentes, pero son lo que más daño evita: hoy esos avisos son genéricos para todos.

Una regla sin fuente no entra. Donde la fuente no basta, lo marco como **⚠ Pendiente**.

---

## Reglas por componentes

| Ajuste | Si en tu PC… | Veredicto y motivo que verás | Fuente |
|---|---|---|---|
| Integridad de memoria (`hvci_off`) | ya está apagada | **No aplica:** «Ya está desactivada en tu PC». | Ya lo lee Optimaizer |
| | tu procesador **no tiene MBEC/GMET** (Intel anterior a 7.ª gen., AMD anterior a Zen 2) | **Te conviene:** «Tu procesador no tiene la función que la acelera: Windows la emula y cuesta más FPS que en PCs nuevos». | Microsoft, citado por [Tom's Hardware](https://www.tomshardware.com/software/windows/microsoft-will-expand-windows-11-memory-integrity-feature-to-more-pcs-starting-in-october-security-feature-reduces-gaming-performance-on-some-systems) y [Tom's Hardware (pruebas)](https://www.tomshardware.com/news/windows-11-gaming-benchmarks-performance-vbs-hvci-security) |
| | tiene MBEC/GMET | Se queda como hoy: entre 4 y 10 % en juegos limitados por CPU, con su aviso de seguridad. | Las dos de arriba |
| HAGS (`hags_on`) | gráfica **NVIDIA RTX 40 o 50** | **Te conviene:** «Tu gráfica puede usar DLSS Frame Generation, y sin HAGS no funciona». | [Tom's Hardware](https://www.tomshardware.com/pc-components/gpu-drivers/amd-finally-adds-hardware-accelerated-gpu-scheduling-support-to-some-of-its-gpus-three-years-after-the-feature-first-debuted-in-windows), [CD Projekt Red](https://support.cdprojektred.com/en/cyberpunk/pc/sp-technical/issue/2369/dlss-hua-ge-sheng-cheng-ru-he-qi-yong-ying-ti-jia-su-gpu-pai-cheng) |
| | gráfica **GTX 10 o anterior** | **Poco efecto en tu PC:** «En gráficas de esa generación HAGS no ayuda y a veces rinde un poco peor». | [Tom's Hardware](https://www.tomshardware.com/news/gpu-hardware-scheduling-tested) (GTX 1050 algo peor) |
| | ya está activado | **No aplica.** | Ya lo lee Optimaizer |
| Aparcamiento de núcleos (`core_parking_off`) | procesador **Ryzen X3D de dos chiplets** (7900X3D, 7950X3D, 9900X3D, 9950X3D) | **No te conviene:** «Tu procesador aparca a propósito la mitad de sus núcleos al jugar para usar la caché 3D. Desactivarlo te quita FPS». | [Hardware Busters](https://hwbusters.com/cpu/amd-ryzen-9-7950x3d-core-parking-problem-solution/), [PCWorld](https://www.pcworld.com/article/1524857/how-to-use-amds-ryzen-7000-v-cache-on-windows.html) |
| Modo Juego (`game_mode_on`) | el mismo **Ryzen X3D de dos chiplets** | **Te conviene:** «El driver de AMD usa el Modo Juego para saber cuándo juegas y mover el juego a los núcleos con caché 3D». | [ASCII.jp](https://ascii.jp/elem/000/004/126/4126513/3/), [PCWorld](https://www.pcworld.com/article/1524857/how-to-use-amds-ryzen-7000-v-cache-on-windows.html) |
| SysMain (`sysmain_off`) | Windows en un **disco mecánico** | **No aplica** (ya existe como regla). | Ya en el catálogo |
| TRIM (`trim_on`) | sin SSD | **No aplica.** | Ya en el catálogo |
| Agrupar svchost (`svchost_split`) | **menos de 3,5 GB de RAM** | **No aplica:** «Con tu RAM, Windows ya los agrupa». | [Microsoft Learn](https://learn.microsoft.com/windows/application-management/svchost-service-refactoring) |
| | más RAM | **Poco efecto en tu PC:** «Baja el número de procesos, pero apenas cambia el rendimiento». | [NinjaOne](https://www.ninjaone.com/blog/change-the-svchost-exe-split-threshold/) |
| Hibernación (`hibernation_off`) | sobremesa y el disco de Windows con **menos del 15 % libre** | **Te conviene:** «Libera X GB, el tamaño real de tu archivo de hibernación». Se mide en tu PC, no se estima. | Se mide en tu PC |
| Ajustes de la tarjeta de red (`nic_power_off`, `nic_irq_mod_off`) | **sin tarjeta de red por cable** (solo Wi-Fi) | **No aplica:** «Solo cambian la tarjeta de red por cable y tu PC usa Wi-Fi». | Ya lo hace el script: solo toca adaptadores físicos |
| Widgets, apps en segundo plano, Edge en segundo plano | **8 GB de RAM o menos** | **Te conviene:** «Ahora mismo ocupan X MB de tus 8 GB». La cifra se mide en tu PC al abrir la sección. | Se mide en tu PC |
| Efectos visuales y transparencias (`visual_fx`, `transparency_off`) | solo **gráfica integrada** | ⚠ **Pendiente:** el catálogo dice que se nota más en PCs modestos, pero no encontré una medición que lo respalde. Hasta encontrarla: «Efecto parecido en cualquier PC». | — |

## Reglas por lo que usas

| Ajuste | Si en tu PC… | Veredicto y motivo que verás | Cómo se detecta (solo lectura) |
|---|---|---|---|
| Integridad de memoria (`hvci_off`) | está instalado **Riot Vanguard** (Valorant) | **No te conviene:** «Valorant puede exigir la Integridad de memoria y no abrirá sin ella». | El servicio `vgc` existe. Fuente: [Dot Esports](https://dotesports.com/valorant/news/how-to-fix-valorant-hvci-enabled-van) |
| Plataforma de máquina virtual (`vmp_off`) | usas **WSL, Hyper-V, Docker o BlueStacks** | **No te conviene:** «Dejarían de funcionar». Nombra el que encontró. | Características de Windows activas y programas instalados |
| | la Integridad de memoria sigue activa | **Poco efecto en tu PC:** «Mientras la Integridad de memoria esté activa, el hipervisor sigue en marcha». | Ya lo lee Optimaizer |
| Impresión (`spooler_off`) | hay una **impresora real instalada** | **No te conviene:** «Tienes instalada la impresora X». | Impresoras que no son de Microsoft (PDF, OneNote, Fax) |
| Servicios de Xbox (`xbox_services_off`) | está instalada la **app Xbox** (Game Pass) | **No te conviene:** «Game Pass y tus guardados en la nube dejarían de funcionar». | El paquete `Microsoft.GamingApp` existe |
| Compartir archivos (`file_sharing_off`) | tienes **carpetas compartidas** tuyas | **No te conviene:** «Compartes la carpeta X». | Recursos compartidos que no son los ocultos de Windows (`C$`, `ADMIN$`) |
| Multiplane Overlay (`mpo_off`) | **un solo monitor** | **Poco efecto en tu PC:** «El parpadeo que arregla suele darse con varios monitores». | Número de pantallas |

## El resto de ajustes

**Efecto parecido en cualquier PC.** Son los de privacidad, interfaz, teclado y ratón, DNS, Windows Update, red y servicios. No encontré evidencia de que dependan del hardware, así que la app no inventa diferencias.

## Fuera del ajuste a ajuste

1. **El perfil recomendado explica por qué es ese.** Por ejemplo: «Moderado: sobremesa con gráfica dedicada. Extremo no te lo recomiendo porque tu procesador ya tiene MBEC y la Integridad de memoria te cuesta menos».
2. **«Qué te está quitando rendimiento» se ordena por peso.** Primero el monitor por debajo de sus Hz y la RAM sin XMP (que Optimaizer ya detecta), luego la Integridad de memoria sin MBEC y después el resto.

## Datos nuevos que Optimaizer tiene que leer

Todo es lectura; no cambia nada en el PC.

- **MBEC/GMET:** Windows lo informa directamente (Device Guard, propiedad 7), sin adivinar por el nombre del procesador.
- **Tipo de gráfica:** dedicada o integrada y su generación, por el nombre que ya lee.
- **Ryzen X3D de dos chiplets:** por el nombre del procesador, que ya lee.
- **Tarjeta de red por cable presente.**
- **Impresoras reales, app Xbox, Vanguard, WSL/Hyper-V/Docker/BlueStacks, carpetas compartidas y número de monitores.**
- **Tamaño real del archivo de hibernación,** y la RAM que ocupan Widgets, Edge y las apps de la Tienda.

## Lo que necesito que decidas

1. **¿Te parecen bien los cinco veredictos y sus nombres?**
2. **¿«No te conviene» bloquea o solo avisa?** Propongo que avise y pida confirmación. Tú conoces tu PC mejor que la regla.
3. **¿Lo pendiente** (efectos visuales con gráfica integrada) se queda fuera hasta tener una fuente?
