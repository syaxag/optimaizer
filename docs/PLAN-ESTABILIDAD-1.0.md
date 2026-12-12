# Optimaizer 1.0.0 · Plan de correcciones y mejoras

**Revisión local del 12 de diciembre de 2026** · Rama `main` · Commit `4d23ed0`

**Primera decisión recomendada.** Priorizar la recuperación de cambios de Windows. En dos simulaciones, el motor perdió la referencia al respaldo mientras el cambio seguía activo. El primer parche debería conservar los originales incluso cuando falla una consulta, se corta una operación o Windows deniega un permiso.

El plan cubre la aplicación Tauri, la interfaz, las mediciones y la API del servidor. Complementa el [plan anterior](PLAN.md). Los plazos son estimaciones para una persona, con desarrollo y pruebas, suponiendo acceso a un Windows desechable para validar la integración.

| Entrega propuesta | Orden de trabajo | Esfuerzo | Condición para cerrar |
|---|---|---:|---|
| 1.0.1 · Recuperación | A1 → A2 → A3 | 4–6 días | Cada cambio se restaura o conserva su respaldo y el motivo del fallo. |
| 1.0.2 · Operaciones y avisos | B1 → B2 → B3 → B4 → B5 | 3–5 días | La app informa de los resultados reales y aplaza actualizaciones durante una partida. |
| 1.0.3 · Mediciones y rendimiento | C1 → C2 → C3 | 3–5 días | La app y el servidor coinciden. El inicio evita búsquedas innecesarias. |

**Total orientativo de 10–16 días laborables.** La numeración indica el orden sugerido. Las pruebas de regresión van dentro de cada entrega. Conviene preparar en paralelo los datos simulados de la siguiente.

## Continuación y validación en Windows

La ejecución ya avanzó a Windows desechable en GitHub Actions. El [informe de validación](VALIDACION-WINDOWS.md) recoge los resultados, las ejecuciones exactas y las limitaciones restantes. Los ajustes de Windows, los paquetes y los cierres forzados se probaron fuera del equipo de desarrollo. La rama de trabajo es codex/estabilidad-recuperacion.

## Estado de la primera implementación local

Los cambios de A1 a C3 estan implementados localmente. El cierre completo sigue pendiente de las comprobaciones de integracion sobre Windows desechable. No se publico una version ni se ejecutaron perfiles reales en el equipo del usuario. Los numeros 1.0.1 a 1.0.3 siguen siendo entregas propuestas. Los binarios locales conservan 1.0.0 y se compilan con la configuracion de CI, sin generar firmas de actualizacion.

| Trabajo | Implementacion | Evidencia disponible |
|---|---|---|
| A1 | Lectura sin borrar copias, fallo de lectura distinto de ausencia, estado desconocido, confirmacion de cambios externos | Pruebas de JSON danado, lectura fallida, formato anterior y captura original fallida |
| A2 | Registro de acciones intentadas antes de ejecutarlas, recuperacion inversa y verificacion, errores de guardado visibles, originales conservados | Pruebas de ida y vuelta y de recuperacion defectuosa |
| A3 | Archivo separado de originales de juegos, conservacion de valores ajenos, deteccion de cambios externos y configuracion propia | Prueba sobre clave HKCU de test con valores existentes, ausentes y cambiados externamente |
| B1 | Formato validado, IDs unicos, aceptacion explicita del riesgo y resumen de omitidos, errores y reinicio | Prueba de interaccion con comandos simulados |
| B2 | Cuenta cancelada al perder foco o empezar partida, descarga e instalacion separadas, nueva comprobacion en Rust | Prueba del segundo 7 con partida, foco y ventana oculta |
| B3 | Archivo original obligatorio, lectura fallida conserva recuperacion, plan manual respetado, mensajes segun origen | Revision de codigo. Reinicio real y cierre forzado siguen pendientes |
| B4 | Rust devuelve el resultado de GPU y CPU, refresco tras errores y opcion de quitar configuracion propia | Prueba de interfaz con resultado parcial |
| B5 | Codigo de salida y estado de cada GPU, resultado parcial y reinicio pendiente | Pruebas del analizador con codigos 0, 5 y 3010 |
| C1 | Mismo margen de ruido en servidor e interfaz, perfil vaciado al iniciar otro antes | Prueba comparativa con cero, ausencia de datos y distintos margenes |
| C2 | No se deduce limite GPU sin medirla, diagnostico pertenece a la ultima medicion, aviso de datos insuficientes | CSV sintetico sin telemetria de GPU |
| C3 | Cache compartida de juegos, preferencias actualizadas por separado, carga al abrir la vista, modulos separados | Pruebas de 0, 50 y 200 juegos y recorrido de las 17 vistas en ambos idiomas |

Resultado final local del codigo modificado.

- Rust, 27 pruebas aprobadas y 4 omitidas.
- Interfaz simulada, 5 pruebas aprobadas.
- Recomendaciones, 11 pruebas aprobadas.
- Servidor con Node 22, 5 pruebas aprobadas.
- Navegador, 17 vistas recorridas en cada idioma, sin errores JavaScript.
- Clippy, sintaxis, traducciones, catalogo y marca aprobados.
- Compilacion final de portable e instalador completada con configuracion CI.

Son 48 pruebas aprobadas, ademas del recorrido de 34 vistas. Las 4 omitidas conservan las restricciones del proyecto.

Comandos reproducibles de comprobacion local.

    npm test
    npm run test:ui
    npx --yes --package=node@22 node --test server/test/server.test.js
    cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
    cargo test --locked --manifest-path src-tauri/Cargo.toml
    python -X utf8 -B tools/gen_catalog.py --check
    ./tools/comprobar-marca.ps1
    npx tauri build --config src-tauri/tauri.ci.conf.json

La prueba de navegador admite Chrome instalado, PLAYWRIGHT_CHROME_PATH apuntando al ejecutable o el Chromium instalado por Playwright.

Falta ejecutar el flujo de los 71 ajustes con este codigo sobre Windows desechable, validar instalacion y desinstalacion reales, migracion de una instalacion 1.0.0 con ajustes reales, apagado o cierre forzado durante una operacion, recuperacion despues de reiniciar y medicion real con GPU. Las pruebas de navegador usan datos ficticios y no sustituyen estas comprobaciones. Windows Sandbox no esta disponible en este equipo.

Se anadio Playwright como dependencia de desarrollo para poder repetir la prueba de las vistas. Los ensayos que tocan el registro usan claves de prueba propias bajo HKCU. Las pruebas no modifican los ajustes reales de Windows. Las capturas y simulaciones temporales quedan fuera del proyecto.

## A · Prioridad crítica, preservar el estado original

### A1. Impedir que una consulta borre respaldos

**Reproducido con el motor Rust aislado.** Al consultar un ajuste activo, simulé el resultado `false` que genera el bloque `catch` de PowerShell. El motor devolvió `off` y `backup: false`. El valor simulado seguía activo. La consulta también se ejecuta al arrancar. Además, si el archivo de respaldo es ilegible, la carga devuelve una colección vacía y permite continuar.

- **Cambio.** Separar los estados activo, inactivo y desconocido. Hacer que consultar el estado solo lea. Si falla la lectura del original o del archivo, bloquear la escritura afectada y ofrecer reintentar o recuperar la copia. Mantener la lectura de respaldos de 1.0.0.
- **Prueba de cierre.** Simular acceso denegado, fallo de una consulta entre varias válidas, archivo dañado y cambio manual del usuario. Tras consultar y reiniciar, el original debe seguir disponible y el archivo debe permanecer intacto. Ante un cambio externo, pedir una decisión antes de sobrescribirlo.
- **Código.** [tweaks.rs](../src-tauri/src/tweaks.rs#L363), líneas 149–155, 363–413 y 679–760. [Arranque](../ui/app.js#L2708).

### A2. Conservar la copia cuando falla una reversión

**Reproducido con dos acciones simuladas.** La primera cambió un valor, la segunda falló y la restauración de la primera también falló. El resultado informó del error de aplicación. El valor quedó cambiado y la lista de respaldos quedó vacía. En la ruta de reversión normal también se ignoran ciertos errores al guardar.

- **Cambio.** Registrar qué acciones efectivamente cambiaron, deshacerlas en orden inverso y verificar el original. Conservar las pendientes y mostrar el error de aplicación, el de recuperación y la opción de reintentar. Tratar por separado las rutas alternativas de `widgets_off`. Un error de persistencia debe quedar visible.
- **Prueba de cierre.** Forzar un fallo en cada paso, incluido el último guardado. Cerrar y abrir la app, reintentar y comprobar que se recuperan valor y tipo originales. Repetir «Revertir todo» sin provocar cambios adicionales.
- **Código.** [tweaks.rs](../src-tauri/src/tweaks.rs#L561), líneas 561–587 y 642–668. [Respaldo en la interfaz](../ui/app.js#L1854).

### A3. Quitar la configuración de un juego sin borrar preferencias anteriores

**Detectado en código.** Al desactivar la prioridad se borra toda la subclave `PerfOptions`, incluidos otros valores que pudieran existir. Al quitar la GPU dedicada se elimina `GpuPreference` aunque antes tuviera otro valor. La lista recoge también configuraciones previas de Windows. El botón «Quitar» puede aparecer sin que Optimaizer haya preparado el juego.

- **Cambio.** Distinguir ajustes existentes de los creados por Optimaizer. Guardar el valor previo y su existencia, modificar únicamente los campos propios y conservar los demás. Si falta el original en una instalación anterior, indicar que procede de una configuración previa y evitar el borrado automático. Compartir esta lógica entre «Mis juegos» y «Programas abiertos».
- **Prueba de cierre.** En un registro simulado o una máquina desechable, preparar y quitar un juego con prioridad previa, una segunda propiedad en `PerfOptions` y preferencia de ahorro de GPU. Comparar todos los valores antes y después. Probar también dos rutas con el mismo nombre de ejecutable.
- **Código.** [game.rs](../src-tauri/src/game.rs#L59), líneas 59–98, 270–301 y 568–589. [app.js](../ui/app.js#L1080), líneas 1080–1103 y 1247–1269.

## B · Prioridad alta, evitar operaciones incompletas y avisos engañosos

| ID | Hallazgo y evidencia | Corrección y prueba de aceptación |
|---|---|---|
| B1 · Importación | **Simulado.** Con `hvci_off` repetido, `show_ext` fallido y un ID desconocido, la app solicitó dos veces el primer cambio y anunció dos éxitos. El diálogo mostró nombres y ocultó la advertencia de riesgo. [Importación](../ui/app.js#L1890) y [perfiles](../ui/app.js#L465). | Validar el formato y eliminar duplicados. Reutilizar las advertencias de perfiles y dejar los ajustes de riesgo alto sin seleccionar hasta que el usuario los acepte. Mostrar éxitos, omitidos, fallos y reinicio pendiente. Repetir el caso y comprobar una sola solicitud por ID aceptado y cero si se cancela. |
| B2 · Actualizador | **Simulado.** Al segundo 4 de la cuenta atrás de 8 segundos, activé el estado de partida y oculté la ventana. Al segundo 8, la interfaz invocó `install_update`. [app.js](../ui/app.js#L1945) y [updates.rs](../src-tauri/src/updates.rs#L53). | Cancelar la cuenta al perder foco, ocultarse o empezar una partida. Comprobar también mediciones y operaciones activas. Separar descarga e instalación para volver a validar en Rust antes de instalar. Probar cambios de estado al segundo 7 y durante la descarga. La instalación automática debe esperar. |
| B3 · Modo Partida | **Detectado en código.** La bandeja inicia sin proceso asociado y anuncia que se apagará al cerrar «bandeja». Si falla guardar el plan original, aun así intenta activar el temporal. Si al recuperar no puede leer el plan activo, puede eliminar el archivo de recuperación. [main.rs](../src-tauri/src/main.rs#L683), [game.rs](../src-tauri/src/game.rs#L164) y [app.js](../ui/app.js#L1314). | Informar del origen de la sesión y del proceso vigilado. Antes de cambiar el plan, exigir el guardado correcto. Conservar el archivo si falla la consulta. Respetar cambios manuales y evitar «Todo restaurado» cuando quede algo pendiente. Probar bandeja, juego detectado, cierre forzado y fallo de lectura. |
| B4 · Preparar juego | **Simulado sin administrador.** Solo se llamó a la preferencia de GPU y apareció el mensaje de GPU y prioridad configuradas. Con permisos, si falla el segundo paso, el primero puede quedar aplicado sin refrescar la lista. [app.js](../ui/app.js#L1091). | Devolver el resultado de cada paso desde Rust y refrescar siempre. Permitir deshacer solo lo aplicado con el mecanismo de A3. Probar con y sin permisos y con error en el segundo paso. Un resultado parcial debe indicar lo pendiente. |
| B5 · Reinicio gráfico | **Simulación del proceso externo.** Al sustituir el ejecutable por uno que terminó con código 5, PowerShell devolvió 0 y el nombre de la GPU simulada. La herramienta añade el nombre sin comprobar el código de cada llamada. [tools.rs](../src-tauri/src/tools.rs#L1088) y [ps.rs](../src-tauri/src/ps.rs#L10). | Capturar el código de salida de cada adaptador inmediatamente y verificar el estado posterior. Distinguir éxito, error y reinicio pendiente. Simular dos adaptadores con un fallo y comprobar que el resumen indica éxito parcial. |

## C · Mejoras de calidad, mediciones y velocidad

### C1. Un único criterio para medir la mejora

**Reproducido.** Con dos mediciones aceptadas por el servidor, la app calculó **100,00** y el servidor **101,43**. La app neutraliza el ruido antes de calcular la media geométrica y el servidor lo incluye. Además, iniciar otro «Antes» conserva el nombre del perfil previo, que puede terminar asociado a ajustes sueltos.

- Compartir la fórmula o usar los mismos casos de prueba en ambos lados. Reiniciar el perfil al iniciar una comparación nueva. Comprobar el índice de la interfaz, el panel privado y el mensaje de Discord con envíos simulados.
- Caso de regresión para la discrepancia, con el resto de los valores constantes y válidos.

| Métrica | Antes | Después |
|---|---:|---:|
| FPS medios / 1 % bajo | 100 / 60 | 103 / 64 |
| CPU de un núcleo / todos | 1800 / 12000 | 1825 / 12200 |
| Procesos / servicios | 100 / 100 | 99 / 99 |
| RAM en uso | 10 | 9,9 |
| Ancho de banda / latencia | 45,2 / 68,4 | 45,9 / 67,4 |

Valores fijos del caso en el orden arranque, p99, cortes por segundo, CPU en reposo y apps de inicio — 12, 400, 1,5, 2 y 5. Si se conserva el criterio de la app, el índice esperado es 100. Añadir casos de cero, dato ausente, umbrales y versiones de FPS distintas.

**Código.** [app.js](../ui/app.js#L2035), [comun.js](../server/lib/comun.js#L47), [panel.js](../server/api/panel.js#L58) y [bench.rs](../src-tauri/src/bench.rs#L439).

### C2. Hacer explícita la incertidumbre del diagnóstico de FPS

**Detectado en código.** PresentMon se inicia con `--no_track_gpu`. La etiqueta «Límite: GPU» se deduce del tiempo de CPU. Si falta la etiqueta en la última medición, la interfaz puede reutilizar la primera.

- Mostrar «Sin datos suficientes» cuando no haya evidencia directa. Identificar la medición que originó el diagnóstico. Antes de ampliar la captura, medir el coste de hacerlo.
- Probar archivos CSV sintéticos con y sin espera de CPU, sincronización, datos incompletos y dos mediciones distintas. La última no debe heredar el diagnóstico anterior.
- **Código.** [presentmon.rs](../src-tauri/src/presentmon.rs#L244), líneas 244–246 y 498–515. [app.js](../ui/app.js#L2215).

### C3. Reducir exploraciones de disco y cubrir la interfaz

**Detectado en código.** El inicio carga candidatos de FPS aunque la vista esté oculta. Entrar en Mediciones o Modo Partida puede repetir la búsqueda de juegos y ejecutables. Falta medir el coste real.

- Cargar las bibliotecas al abrir una vista que las necesita, compartir una búsqueda en curso y conservar su resultado hasta actualizar. Refrescar preferencias sin recorrer las carpetas de nuevo.
- Medir el número de recorridos y el tiempo hasta mostrar la lista con 0, 50 y 200 juegos simulados. Meta inicial de cero recorridos al arrancar en el panel, uno al abrir las dos vistas seguidas y otro al pulsar «Actualizar».
- Añadir pruebas de interacción con Tauri simulado para B1, B2 y B4. Incluir respuestas reales en forma y tipo para `list_installed_games` en la vista previa. Extraer primero importación, actualizador y mediciones de `app.js` a módulos comprobables.
- **Código.** [app.js](../ui/app.js#L2160), líneas 158, 1064–1078, 2160–2167, 2203 y 2730. [game.rs](../src-tauri/src/game.rs#L331).

## Verificación y límites

| Comprobación local | Resultado |
|---|---|
| Rust · `cargo test --locked --manifest-path src-tauri/Cargo.toml` | 20 aprobadas, 4 omitidas por la configuración del proyecto |
| Servidor · `npm --prefix server test` | 5 aprobadas con Node 24.21.0. Repetir en Node 22, la versión declarada en el servidor |
| Recomendaciones · `node tools/test_fit.js` | 11 aprobadas |
| Clippy con avisos como errores, sintaxis JS, traducciones, catálogo y marca | Sin errores. Catálogo de 71 ajustes |

Las reproducciones adicionales se hicieron con datos ficticios, comandos de Tauri sustituidos y una copia temporal de `tweaks.rs` con PowerShell simulado. Los hallazgos marcados «Detectado en código» requieren validación de integración. No se aplicaron perfiles reales, se reiniciaron adaptadores ni se instaló una actualización.

**Antes de cada entrega**

- [x] Convertir las reproducciones automatizables en regresiones y confirmar que pasan tras el arreglo. Las reproducciones iniciales y sus resultados están registrados arriba.
- [x] Ejecutar los controles existentes y las pruebas nuevas en español e inglés, con permisos normales y elevados. Rust: 28 aprobadas y 8 optativas omitidas; Clippy sin avisos. Las suites de Node, servidor y vistas se aprobaron antes en esta misma rama.
- [x] Probar en Windows desechable la aplicación y reversión de 69 ajustes, registrar los dos omitidos y comprobar la restauración de un respaldo del formato anterior.
- [x] Validar instalador y portable, cierre forzado, conservación de datos anteriores y desinstalación en Windows desechable.
- [x] Validar FPS sobre una GPU real con elevación autorizada. PresentMon y el contador independiente de la escena mostraron 180,0 FPS.
- [x] Aplicar y revertir `nic_power_off` y `nic_irq_mod_off` en Ethernet Realtek; comprobar cada valor original, reconexión y velocidad de enlace.
- [x] Validar la recuperación tras reinicio real durante Modo Partida. Optimaizer restauró Equilibrado y luego se restituyó el plan que estaba activo antes del ensayo.
- [x] Sincronizar package-lock.json con la versión del proyecto y excluir __pycache__/ de Git.
