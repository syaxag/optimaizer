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
| 6 | Guía, tutorial y recomendaciones según tu PC | 0.7.0 | Leer los textos del tutorial y la tabla de reglas |
| 7 | Versión en inglés | 0.8.0 | Revisar la traducción |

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

## Fase 6 · Guía, tutorial y recomendaciones según tu PC (versión 0.7.0)

Pedida el 10 de diciembre de 2026. Optimaizer ya hace muchas cosas (mediciones, Modo Partida automático, FPS en tus juegos) y quien lo abre por primera vez no sabe para qué sirve cada una ni qué le conviene a su PC. Esta fase no añade ajustes: hace que la app explique, guíe y avise.

Va antes que la versión en inglés a propósito: añade mucho texto, y así se traduce todo una sola vez.

Las partes van en este orden. El tutorial va casi al final porque describe la interfaz ya terminada.

### 6.1 · «En tu PC»: cada recomendación, según tus componentes

1. **Un veredicto por ajuste y por perfil**, con su motivo en una frase que nombra tu componente:
   - «Te conviene», «Poco efecto en tu PC», «No te conviene» o «No aplica».
   - Ejemplo: «Poco efecto en tu PC: tu procesador es reciente y desactivar la Integridad de memoria casi no da FPS, pero sí quita seguridad».
2. **Reglas escritas en el catálogo, cada una con su fuente.** Parten de lo que Optimaizer ya detecta (portátil o sobremesa, batería, tipo de disco, RAM, Hz del monitor) más lo que falta por detectar: generación y núcleos del procesador, y si la gráfica es dedicada o integrada.
   - Dónde: `tools/gen_catalog.py` (las reglas), `src-tauri/src/system.rs` (los datos nuevos) y una función `tweakFit` junto a `tweakSupported` en `ui/app.js`.
3. **Sin inventar.** Si no hay evidencia de que un ajuste dependa del hardware, la app dice «Efecto parecido en cualquier PC». No se prometen FPS por componente.
4. **El perfil recomendado explica por qué es ese** para tu equipo, y el Panel ordena «Qué te está quitando rendimiento» por lo que más pesa en tu PC. Un monitor a 60 Hz que admite 144 va antes que cualquier ajuste.

**Estado: hecha el 10 de diciembre de 2026, sin publicar** (salvo ordenar el Panel por peso, que pasa a 6.2). Reglas aprobadas en `docs/REGLAS-EN-TU-PC.md`, programadas en `ui/fit.js` con 10 pruebas de PCs inventados (`node tools/test_fit.js`). Cada ajuste muestra su veredicto en Ajustes y en Optimizar. Los perfiles y «Activar los seguros» se saltan lo que no te conviene y lo dicen; activarlo a mano avisa con el motivo y pide confirmación, sin bloquear. Los datos nuevos del PC se leen en el mismo tiempo que antes (1,4 s) y no se comparten. En tu PC: no te conviene la Integridad de memoria (Vanguard), ni los servicios de Xbox (app Xbox), ni la Plataforma de máquina virtual (WSL); te conviene HAGS (RTX 5060 Ti).

### 6.2 · «Qué va a pasar ahora», después de optimizar

Hoy, al terminar de aplicar, solo sale un registro y una pregunta de reinicio. Pasa a ser una pantalla de resumen con tres bloques:

1. **Qué cambió:** cuántos ajustes, y qué vas a notar distinto. Sale del campo `warning` que ya tienen 22 ajustes, por ejemplo una búsqueda de Windows más lenta si quitaste la indexación.
2. **Qué va a pasar al reiniciar,** en orden y con sus motivos: qué ajustes necesitan reinicio, qué ventana de permiso te mostrará Windows al volver y por qué aceptarla, que Optimaizer se abrirá solo y medirá el después, y que no toques nada durante ese medio minuto.
   - Antes de escribir el texto compruebo qué aparece exactamente al arrancar, para describirlo tal cual.
3. **Qué te queda por hacer a ti,** porque Optimaizer no puede: activar XMP si tu RAM va por debajo de su velocidad, subir los Hz del monitor, actualizar el driver de la gráfica. Cada punto lleva a su sección.
4. Lo mismo, en pequeño, al encender el Modo Partida automático («desde ahora Optimaizer se abre junto al reloj») y al instalar drivers.
   - Dónde: la función que aplica el perfil y `applySafe` en `ui/app.js`.

**Estado: hecha el 10 de diciembre de 2026, sin publicar.** Al aplicar un perfil, en vez del registro y una pregunta de reinicio sale el resumen de tres bloques, con los avisos reales de lo aplicado. Qué pasa al reiniciar, comprobado en el código antes de escribirlo: si mediste el antes, la tarea que abre Optimaizer al minuto de entrar en Windows (sin pedir permiso) queda programada al aplicar, así que «Más tarde» también mide en el siguiente reinicio. Si no, al abrirlo tú Windows pide permiso de administrador, y el resumen explica que hay que aceptar. «Lo que te toca a ti»: XMP, Hz del monitor y driver de la gráfica. Modo Partida automático y drivers explican qué pasará a partir de ahora. El Panel se ordena por gravedad y peso, y usa «En tu PC»: con Valorant, la Integridad de memoria activa sale como correcta. Probado en la vista previa con aplicaciones simuladas; no se aplicó nada en tu PC.

### 6.3 · Pruebas guiadas paso a paso

1. **«Antes y después» con pasos numerados:** medir antes, optimizar, reiniciar, medir después, resultado. Siempre se ve en cuál estás y hay un solo botón para el siguiente.
   - Antes de medir, una lista corta: cierra juegos y navegador, enchufa el portátil, no toques el ratón.
2. **«FPS en tus juegos» con pasos numerados:** elegir el juego, empezar a escuchar, abrir el juego, Ctrl+Mayús+F10 ya en partida, jugar 60 s, volver. Con el aviso de repetir la misma escena y los mismos gráficos para que la comparación valga.
3. **Corregir la ayuda antigua de Respaldo,** que todavía manda a descargar CapFrameX o PresentMon aparte. Ya lo hace Optimaizer.
4. **Dónde viven las mediciones.** El Panel tiene hoy cinco bloques. Propongo una sección nueva «Mediciones» con las dos pruebas y su guía, y dejar en el Panel solo el resumen y el siguiente paso.
   - Dónde: `renderBench` y `renderFpsGame` en `ui/app.js`, `ui/index.html`.

**Estado: hecha el 10 de diciembre de 2026, sin publicar.** Elegiste la sección «Mediciones» (debajo de Panel en el menú). Cada prueba tiene cuatro pasos que se marcan solos según su estado real (hecho, el que toca ahora resaltado, pendiente), y el paso «Optimiza» lleva su botón. Debajo, «Para que la comparación sea justa». La ventana de medición pide cerrar juegos y navegador, enchufar el portátil y no tocar el ratón. En el Panel queda «Tus mediciones»: último resultado de cada prueba y el siguiente paso. Respaldo ya no manda a descargar CapFrameX ni PresentMon. Probado en la vista previa con estados simulados.

### 6.4 · Tutorial de bienvenida, opcional

1. **Aparece una sola vez, al terminar la primera medición:** «¿Te enseño Optimaizer en un minuto?», con «Sí, enséñame» y «Ahora no».
2. **Recorrido sobre la interfaz real:** oscurece el resto, ilumina cada parte y la explica en dos líneas. Unos ocho pasos: Panel, Optimizar, Modo Partida, Ajustes, Limpieza, Drivers y BIOS, Respaldo y Mediciones.
3. **Se puede saltar en cualquier paso** (botón «Saltar» o Esc) y no vuelve a salir solo.
4. **Se puede repetir:** un botón «?» en la cabecera de cada sección repite solo su paso, y en Acerca de se repite entero.
5. **Cada sección dice en una línea para qué sirve y cuándo usarla,** y los términos (FPS, 1% bajo, latencia, HAGS, VBS, XMP) llevan su explicación al pasar el ratón.
   - Dónde: un archivo nuevo `ui/tour.js`, estilos en `ui/style.css`. Lo visto o saltado se guarda con el resto de preferencias.

**Estado: hecha el 10 de diciembre de 2026, sin publicar.** El recorrido tiene 9 pasos (Panel, Mediciones, Optimizar, Modo Partida, Ajustes, Limpieza, Drivers y BIOS, Respaldo y el cierre) sobre la interfaz real, con «Saltar», «Atrás», flechas y Esc. Se ofrece una sola vez: al terminar la primera medición o, si eliges «Más tarde» en la bienvenida, justo después. Lo visto o saltado se guarda en el almacenamiento de la ventana de Optimaizer (no había un archivo de preferencias; si se borra, se ofrece otra vez). Cada sección tiene su «?» y Acerca de tiene «Ver el recorrido». FPS, 1% bajo, latencia, HAGS, VBS/HVCI e XMP/EXPO llevan su explicación al pasar el ratón o con el teclado, una vez por bloque de texto. Probado en la vista previa.

### 6.5 · Interfaz y animaciones

1. **Un solo sistema de movimiento:** mismas duraciones y curvas en toda la app. Hoy hay unas 25 animaciones sueltas.
2. **Animaciones que informan:** lista de pasos con marcas mientras se aplica un perfil, resultado que se revela con su cifra, pasos de las pruebas que avanzan, foco del tutorial que se desplaza.
3. **Sin coste mientras juegas:** solo `transform` y `opacity`, y ninguna animación con el Modo Partida activo o la ventana oculta.
4. **Interruptor «Reducir animaciones»,** además de respetar el ajuste de Windows.
5. **Repaso visual** de las secciones que crecieron en las fases 4 y 5: Panel y Modo Partida.

**Estado: hecha el 10 de diciembre de 2026, sin publicar.** Cuatro duraciones con nombre (`--t-fast`, `--t`, `--t-slow`, `--t-reveal`) en las 31 transiciones y en las entradas; las del logo de arranque conservan su coreografía. Lo que se repite en bucle (LED, paso actual, brillo del botón, barras de progreso) usa solo `transform` y `opacity`; el foco del tutorial y el aro de la nota son las dos excepciones, y solo se mueven una vez. Con el Modo Partida activo o la ventana oculta todo se detiene, y la pantalla de arranque se quita del todo al terminar (antes seguía animándose oculta). Al aplicar un perfil cada ajuste se marca mientras se aplica y con ✓ o ! al terminar; el índice de la prueba se revela contando al medir; el paso que se acaba de completar se marca con un salto. «Reducir animaciones» en Acerca de, además del ajuste de Windows: tu Windows ya tiene las animaciones desactivadas, así que en tu PC Optimaizer ya no mueve nada. Repaso visual de Panel y Modo Partida a 1280×800 y al tamaño mínimo (980×640); corregido el texto de Modo Partida, que hablaba de un botón «Restaurar» que no existe.

**Necesito de ti:**
- Leer los textos del tutorial y de «Qué va a pasar ahora» antes de darlos por buenos.
- Revisar la tabla de reglas de «En tu PC» (ajuste, condición, veredicto, fuente) antes de programarla.
- Decidir si las mediciones pasan a una sección propia.

**Prueba de la fase:**
- **Reglas:** pruebas automáticas con PCs inventados (portátil con 8 GB y gráfica integrada, sobremesa con gráfica dedicada, procesador antiguo) que comprueban cada veredicto. Y en tu PC, solo leyendo, la lista de veredictos para que veas si tienen sentido.
- **Tutorial:** en la vista previa, primera apertura simulada: completar el recorrido, saltarlo a medias y repetirlo desde el «?». Sin errores en la consola, también con la ventana en su tamaño mínimo.
- **«Qué va a pasar ahora»:** con una aplicación simulada, el resumen nombra exactamente los ajustes que piden reinicio y sus avisos. No se aplica nada en tu PC.
- **Animaciones:** con «Reducir animaciones» no se mueve nada, y con la ventana abierta en reposo la app no gasta CPU medible.

**Riesgos:**
- Que el tutorial moleste. Por eso sale una vez, se salta con una tecla y no tapa ninguna acción.
- Que un veredicto prometa de más. Por eso cada regla lleva fuente, y sin fuente la app dice «Efecto parecido en cualquier PC».

**No entra en esta fase:** mostrar «medido en PCs como el tuyo» con las mediciones compartidas de la Fase 2. Hace falta saber antes cuántos resultados hay; con pocos, el dato engañaría.

---

## Fase 7 · Versión en inglés (versión 0.8.0)

1. **Textos fuera del código.** Hoy están escritos dentro de `ui/app.js` (unas 1.700 líneas), `ui/index.html` y el catálogo. Se mueven a archivos de idioma.
2. **Traducción al inglés** de la interfaz, de los 71 ajustes, del tutorial y de las reglas de «En tu PC».
3. **Selector de idioma**, que arranca según el idioma de Windows.
4. **Mensajes del backend** en Rust, que también están en español.

**Necesito de ti:** una lectura de la traducción antes de publicar.

**Prueba de la fase:** recorrer las 13 secciones en los dos idiomas y comprobar que no queda ningún texto sin traducir ni cortado.

**Riesgo:** es la fase más larga y toca casi todos los archivos. Por eso va al final, cuando las pruebas automáticas ya protegen lo demás.

**Estado: hecha el 10 de diciembre de 2026, sin publicar; falta tu lectura de la traducción.** El español sigue escrito en el código como texto original y el inglés vive al lado:
- La interfaz pasa sus textos por `T("…")`. El inglés está en `ui/lang/en.js` (unas 770 frases), con la frase en español como clave.
- `node tools/i18n_check.js` lista lo que falte por traducir o los huecos `{…}` que no coincidan. Hoy dice «Todo traducido».
- Los 71 ajustes y las 9 categorías llevan `name_en`, `description_en` y `warning_en`. Están en `tools/catalog_en.py`, y `tools/gen_catalog.py` se niega a generar el catálogo si falta alguno.
- En Rust, los mensajes usan `tr!("es", "en")`: errores, resultados, herramientas, limpieza, apps preinstaladas, guía de la BIOS, Modo Partida, avisos y el menú junto al reloj. El menú cambia de idioma al momento.
- El idioma sale del de Windows; se cambia en Acerca de («Idioma · Language») y se guarda para el backend en `%LOCALAPPDATA%\Optimaizer\lang.txt`.
- Términos fijos en `docs/GLOSARIO-EN.md`.

**Qué queda en español a propósito:**
- Lo que viene del propio Windows (nombres de planes de energía, salida de SFC, DISM y winget).
- Los nombres de las tareas programadas, porque el desinstalador las busca por nombre.
- Las notas de cada versión en GitHub.

**Probado en la vista previa:**
- Las 13 secciones en inglés, sin frases sin traducir.
- Nada cortado a 1280×800 ni al tamaño mínimo (980×640).
- El resumen tras optimizar, la bienvenida y el tutorial en inglés.
- El español, igual que antes.
- Pruebas de Rust, de «En tu PC» y clippy, bien.

**Sin probar:** dentro de la app instalada.

---

## Fuera de este plan

- **Firma digital** del instalador (quita el aviso azul de SmartScreen). Está aparcada por decisión tuya. Si la retomas: Azure Trusted Signing, unos 10 USD al mes.
