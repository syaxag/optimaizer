# Plan de mejoras de Optimaizer

Escrito el 9 de diciembre de 2026, con la versión 0.3.1 publicada.

## Cómo trabajamos

- Las fases van en orden. No se empieza una fase hasta que la anterior pasa su control.
- **Control de cada fase** (todo tiene que pasar, sin excepciones):
  1. `cargo build` y `cargo test` sin errores.
  2. `node --check ui/app.js` sin errores.
  3. Las 13 secciones abren en la vista previa sin errores en la consola.
  4. Los scripts nuevos se prueban en modo lectura o simulados. Nunca se aplica nada en tu PC sin tu permiso.
  5. La prueba propia de la fase (cada una dice cuál).
- Si un control falla, se arregla antes de seguir. No se publica una versión con un control en rojo.
- Publicar cada versión necesita tu «sí», igual que hasta ahora.
- Se mantienen las reglas del proyecto: nada de ajustes placebo, nada de datos personales, y la dirección del webhook de Discord solo vive en Vercel.

## Resumen

| Fase | Qué se hace | Versión | Necesito de ti |
|---|---|---|---|
| 1 | Detalles pendientes de la revisión | 0.3.2 | Nada |
| 2 | Guardar las mediciones y los fallos, con panel privado | 0.4.0 | Aprobar la base de datos y el texto del permiso |
| 3 | Pruebas automáticas de los ajustes | sin versión | Pegar un archivo en GitHub desde el navegador |
| 4 | Modo Partida automático | 0.5.0 | Nada |
| 5 | FPS medidos en tus juegos | 0.6.0 | Decidir cómo se incluye PresentMon |
| 6 | Versión en inglés | 0.7.0 | Revisar la traducción |

El orden cambia un poco respecto a mi lista anterior: los detalles pendientes van primero porque son correcciones cortas, y las pruebas automáticas van antes de las funciones grandes para que las protejan.

---

## Fase 1 · Detalles pendientes (versión 0.3.2)

**Estado: hecha el 9 de diciembre de 2026, sin publicar.** Control pasado: compila, 10 tests y 2 de solo lectura en verde, clippy sin avisos, las 13 secciones sin errores.

Tres correcciones cortas que salieron de la revisión.

1. **Desmarcar un ajuste que Optimaizer nunca aplicó.** Hoy borra tus valores del registro. Pasará a responder «Tu PC ya estaba así: Optimaizer no cambió nada» y no tocará nada.
   - Dónde: `revert_tweak` en `src-tauri/src/tweaks.rs` y `toggleTweak` en `ui/app.js`.
2. **Ajustes que hoy esperan a cerrar sesión.** La aceleración del ratón, las Teclas especiales y los menús rápidos se aplicarán al momento con la función de Windows `SystemParametersInfo`.
   - Dónde: una acción nueva en `tweaks.rs` y sus entradas en `tools/gen_catalog.py`.
   - Si alguno no se puede aplicar en vivo de forma fiable, se queda como está, con su aviso actual.
3. **Limpieza de avisos de estilo** de `cargo clippy` (6 avisos, ninguno era un error).

**Prueba de la fase:** un test nuevo en Rust para el caso «sin copia de seguridad», y la simulación de los scripts nuevos.

---

## Fase 2 · Datos reales de qué funciona (versión 0.4.0)

Hoy las mediciones compartidas solo llegan como mensajes a Discord. Esta fase las guarda para poder analizarlas.

**Estado: hecha el 9 de diciembre de 2026, sin publicar.** Se usó Vercel Blob (almacén privado `optimaizer-envios`) en vez de Postgres. Control pasado: compila, 11 tests y 2 de solo lectura en verde, clippy sin avisos, las 13 secciones sin errores, y el servidor en vivo guarda envíos y fallos de prueba y rechaza los inválidos. **Falta de tu parte:** poner `PANEL_PASSWORD` en Vercel, abrir `/api/panel?pruebas=1`, ver los envíos de prueba y borrarlos con el botón.

1. **Base de datos.** Una base Postgres en el proyecto `optimaizer-bench` de Vercel. Guarda lo mismo que ya se envía: hardware, mediciones, versión, perfil y ajustes aplicados. Ningún dato personal nuevo.
2. **El servidor guarda cada envío** además de mandarlo a Discord. Si la base falla, Discord sigue funcionando.
   - Dónde: `server/api/bench.js`.
3. **La app envía la lista de ajustes aplicados**, no solo cuántos. Sin eso no se puede saber qué ajuste ayuda.
   - Dónde: `send` en `src-tauri/src/bench.rs`.
4. **Informes de fallos.** Cuando un ajuste falla, la app manda el nombre del ajuste, el error y la versión de Windows. Solo si la persona dio el permiso de compartir.
   - Dónde: `apply_tweak` y `revert_tweak` en `tweaks.rs`, y una ruta nueva `server/api/fallo.js`.
5. **Panel privado.** Una página protegida con contraseña que muestra la mejora media por perfil y por ajuste, y los fallos más repetidos.
6. **Texto del permiso al día** en la app y en el `README.md`, para que diga exactamente qué se comparte.

**Necesito de ti:**
- Tu «sí» para crear la base de datos en tu cuenta de Vercel. Uso el plan gratuito; te aviso si algo tuviera costo.
- Tu visto bueno al texto del permiso.
- La contraseña del panel la pones tú directamente en Vercel; yo no la veo.

**Prueba de la fase:** un envío de prueba marcado como tal, comprobar que se guarda y aparece en el panel, y borrarlo después. Peticiones inválidas contra las rutas nuevas, como hice con la 0.3.1.

**Riesgo:** con pocos envíos, las medias engañan. El panel mostrará cuántos equipos hay detrás de cada número y no sacará conclusiones con menos de 10.

---

## Fase 3 · Pruebas automáticas de los ajustes (sin versión)

La revisión encontró ajustes que no revertían bien. Eso solo se detecta aplicándolos de verdad, y no se puede hacer en tu PC.

**Estado: hecha el 10 de diciembre de 2026, sin publicar.** En vez de un comando oculto en la app, es una prueba de Rust (`src-tauri/src/ida_y_vuelta.rs`) que no viaja en el programa y que fuera de GitHub Actions no toca nada. Control pasado: en Windows Server 69 ajustes van y vuelven bien y 2 se saltan (los de la tarjeta de red, que cortarían la conexión); con `show_ext` roto a propósito sale en rojo. Encontró y se corrigieron 3 fallos reales: hibernación en equipos que no la admiten, el modo de energía cuando no había valor, y el DNS con tarjetas sin DNS configurable.

1. **Modo de prueba en la app.** Un comando oculto que aplica cada ajuste, comprueba que quedó activo, lo revierte y comprueba que todo volvió al valor original.
   - Dónde: `src-tauri/src/tweaks.rs` y `main.rs`.
2. **Flujo en GitHub.** Una máquina Windows desechable ejecuta ese modo en cada cambio y marca en rojo el ajuste que falle.
   - Dónde: `.github/workflows/ajustes.yml`.

**Necesito de ti:** mi acceso a GitHub no puede crear flujos de trabajo. Te dejo el archivo listo y tú lo pegas desde el navegador.

**Prueba de la fase:** el flujo corre en verde, y un ajuste roto a propósito lo pone en rojo.

**Límite conocido:** esas máquinas usan Windows Server, no Windows 11. Los ajustes que dependen de cosas que Server no trae (Widgets, Game Bar, Copilot) se saltarán y el informe lo dirá. Los de registro, servicios, energía y tareas sí se prueban.

---

## Fase 4 · Modo Partida automático (versión 0.5.0)

1. **Vigilante de juegos.** La app, desde la bandeja, detecta cuándo se abre uno de tus juegos, activa el Modo Partida y lo desactiva al cerrarlo.
   - Dónde: `src-tauri/src/game.rs`. Reutiliza la lista de juegos con prioridad que ya existe.
2. **Interruptor en la sección Modo Partida**, apagado de fábrica. Cada juego se puede incluir o excluir.
3. **Aviso discreto** al activarse y al restaurar.

**Prueba de la fase:** con un programa de prueba puesto en la lista, comprobar que se activa al abrirlo y que el plan de energía vuelve al original al cerrarlo. Esta prueba cambia el plan de energía unos segundos, así que te pido permiso antes de hacerla.

**Riesgo:** el vigilante no puede gastar recursos mientras juegas. Objetivo: menos del 0,1% de CPU, medido antes de publicar.

**Estado: hecha el 10 de diciembre de 2026, sin publicar.** En vez de recorrer la lista de procesos (0,28 % de CPU), el vigilante mira cada 3 s qué programa tiene la ventana en primer plano: 0,0014 % de CPU medido. "Tus juegos" son los de ⭐ Siempre alta y GPU dedicada. Prueba de punta a punta en la máquina desechable de GitHub, no en tu PC: se activó a los 3,6 s de abrir un juego de prueba y el plan volvió a Equilibrado al cerrarlo. Con el modo automático encendido, Optimaizer se abre junto al reloj al iniciar sesión, mediante una tarea programada (la app pide administrador, así que la clave Run del registro no sirve). La tarea se borra al apagar el modo o al desinstalar, y la prueba de GitHub comprueba que se crea bien y se borra del todo. Una sola copia abierta a la vez.

---

## Fase 5 · FPS medidos en tus juegos (versión 0.6.0)

La prueba de FPS actual usa una escena propia. Esta fase mide el juego real.

1. **PresentMon**, la herramienta gratuita de Intel con licencia MIT. Lee los fotogramas desde Windows, sin inyectar nada en el juego.
2. **Flujo nuevo en «Antes y después»:** eliges el juego, juegas un minuto y la app guarda FPS medios y el 1% más bajo. Tras optimizar, repites y compara.
   - Dónde: un módulo nuevo `src-tauri/src/presentmon.rs`, y la sección de mediciones en `ui/app.js`.
3. **La prueba sintética se queda** como opción rápida para quien no quiera abrir un juego.

**Necesito de ti:** decidir cómo llega PresentMon al usuario.
- Incluido en el instalador: funciona sin internet, pero el instalador crece.
- Descargado la primera vez desde el GitHub de Intel, verificando su huella: el instalador no crece, pero necesita internet esa vez.

**Antes de escribir código** compruebo dos cosas y te las reporto: el tamaño real del ejecutable y que no da problemas con los antitrampas de los juegos principales (Vanguard, EasyAntiCheat, BattlEye). Si alguna sale mal, la fase se replantea.

**Prueba de la fase:** medir una aplicación 3D de prueba y comparar el resultado con el contador de la propia aplicación.

**Estado: hecha el 10 de diciembre de 2026, sin publicar.** PresentMon 2.6.1 va dentro de Optimaizer (firmado por Intel, huella comprobada) y se abre bloqueado contra escritura mientras mide. Tú eliges el juego, lo abres, pulsas Ctrl+Mayús+F10 ya en partida y mide 60 s. Guarda los FPS medios y el 1% más bajo de cada juego y compara la primera medición con la última. Prueba en tu PC (RTX 5060 Ti) con una escena WebGL en Edge: PresentMon midió 180,0 FPS (1% bajo 171,9, 3.599 fotogramas en 20 s) y la escena contó 180,0, sin diferencia. También ve el juego si ya estaba abierto al empezar a escuchar (a los 2,5 s). La prueba encontró un fallo real antes de publicar: Optimaizer buscaba una columna de tiempo con otro nombre y descartaba todos los fotogramas. En la máquina de GitHub no hay gráfica y PresentMon no ve fotogramas, así que allí solo se prueba que arranca, se bloquea y no deja restos.

---

## Fase 6 · Versión en inglés (versión 0.7.0)

1. **Textos fuera del código.** Hoy están escritos dentro de `ui/app.js` (unas 1.560 líneas), `ui/index.html` y el catálogo. Se mueven a archivos de idioma.
2. **Traducción al inglés** de la interfaz y de los 71 ajustes.
3. **Selector de idioma**, que arranca según el idioma de Windows.
4. **Mensajes del backend** en Rust, que también están en español.

**Necesito de ti:** una lectura de la traducción antes de publicar.

**Prueba de la fase:** recorrer las 13 secciones en los dos idiomas y comprobar que no queda ningún texto sin traducir ni cortado.

**Riesgo:** es la fase más larga y toca casi todos los archivos. Por eso va al final, cuando las pruebas automáticas ya protegen lo demás.

---

## Fuera de este plan

- **Firma digital** del instalador (quita el aviso azul de SmartScreen). Está aparcada por decisión tuya. Si la retomas: Azure Trusted Signing, unos 10 USD al mes.
