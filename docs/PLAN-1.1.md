# Optimaizer · Plan desde la versión 1.0.1 hasta la 1.1

Propuesta del 12 de diciembre de 2026, actualizada tras publicar 1.1.2. Las listas conservan el alcance original. El seguimiento siguiente indica qué se entregó y qué límites permanecen.

El objetivo es que una persona pueda decidir qué cambiar, medir el resultado en su juego y volver al estado anterior si la experiencia empeora. Primero conviene distribuir el arreglo de Respaldo, porque esa pantalla es la vía de recuperación cuando algo sale mal.

## Seguimiento de ejecución

### Cierre de la entrega

La versión [1.1.2 está publicada](https://github.com/syaxag/optimaizer/releases/tag/v1.1.2) e instalada en Program Files. El instalador terminó con código 0, conservó exactamente el respaldo existente y la app actualizada responde. Las huellas locales coinciden con las publicadas en GitHub. La firma se verificó con la clave pública de la app y se rechazó un instalador alterado.

[CI](https://github.com/syaxag/optimaizer/actions/runs/49162183194) y [recuperación y paquetes](https://github.com/syaxag/optimaizer/actions/runs/49162183198) pasaron en Windows 2022 y 2025 para el código publicado. La prueba de paquetes actualizó desde 1.1.1. Pasaron 30 pruebas Rust, Clippy, Node, servidor, traducciones y la matriz visual. La escena de GPU real completó 20 segundos con una diferencia del 1,1 % frente a su contador independiente.

| Fase | Entrega |
|---|---|
| 0 | Respaldo corregido y distribuido desde 1.0.2 |
| 1 | Alcance, recuperación e impacto estimado visibles, con inventario de 71 ajustes |
| 2 | Recuperación de ajustes globales por operación, protección de conflictos y revisión de pasos interrumpidos |
| 3 | Referencias fijas, grupos separados y métricas con variación e interpretación del resultado |
| 4 | Guardar, editar, duplicar y eliminar perfiles de juego, con revisión antes de aplicar |
| 5 | Diagnóstico desde tareas fallidas con selección de datos y estados normalizados |
| 6 | Pruebas, firma verificada, publicación e instalación completadas. Revisión visual manual de Respaldo, Mediciones y la ficha de juego; la matriz visual ahora incluye 931 px |

La recuperación por operación cubre sus ajustes globales. Las preferencias permanentes de GPU y prioridad se administran desde la ficha del juego. Un paso sin estado final verificado requiere revisión individual. Los archivos eliminados no se recuperan al deshacer ajustes.

WinGet queda pendiente por decisión del usuario. La revisión manual se hizo en una vista previa sin elevación, con datos de demostración y sin aplicar ajustes ni guardar preferencias. Se añadió la anchura de 931 px de la captura a la matriz visual: el título y la descripción ocupan todo el ancho disponible y las cinco acciones quedan debajo sin recortes. Una escena sintética no comprueba cada juego y no se ensayó una pérdida eléctrica.

### Registro durante la implementación

- La fase 0 está publicada como 1.0.2. El PR #3 pasó CI y las pruebas aisladas en Windows 2022 y 2025. Se generaron instalador, portable y actualización firmada.
- El candidato 1.1 implementa explicaciones, inventario de 71 ajustes en AJUSTES-ALCANCE.md, recuperación por operación, referencias fijas, perfiles de juego y diagnósticos de tareas. Se revisa en el PR #4.
- Las pruebas locales de lógica, traducciones, interfaz y Clippy pasan. La matriz incluye nueve tamaños, incluido 931 px, y los recorridos de guardado/edición de perfiles y diagnóstico sin títulos privados.
- La versión 1.1.0 se publicó en GitHub y se instaló correctamente en el equipo. El PR #4 pasó CI y recuperación/paquetes en Windows 2022 y 2025, incluida la actualización desde 1.0.2.
- La comprobación adicional de GPU detectó una carrera en la consulta del resultado y capturas parciales. La versión 1.1.1 corrige la finalización y la validación de datos. Pasaron 29 pruebas Rust, Clippy, Node, idiomas, matriz visual y la captura real de GPU de 20 segundos; se publicó e instaló.
- La revisión visual del Modo Partida detectó que Apex Legends, Geometry Dash y Wallpaper Engine quedaban asociados a ejecutables auxiliares. La versión 1.1.2 los filtra y prefiere los binarios principales; una prueba de regresión cubre los casos y la actualización desde 1.1.1 pasó en ambos Windows.
- La recuperación de una operación cubre sus ajustes globales. Las preferencias permanentes de GPU y prioridad se administran desde la ficha del juego. Los pasos cuyo resultado quedó sin registrar tras una interrupción requieren revisión individual en Respaldo.
- WinGet conserva la dependencia del CLA personal y de la revisión de Microsoft. La publicación de GitHub ya está disponible.

Las listas siguientes conservan el alcance previsto. El cierre de la entrega anterior indica el estado final y distingue lo implementado de la evidencia ejecutada. El registro intermedio se conserva como historial.

## Orden de entrega

| Prioridad | Entrega propuesta | Resultado visible | Días de trabajo |
|---|---|---|---|
| P0 | 1.0.2 · Respaldo | El instalador y el actualizador incluyen la corrección que ya tiene el portable local | 1–2 |
| P1 | 1.1 · Entender los ajustes | Se ve qué cambia, a quién afecta y cómo volver atrás | 2–3 |
| P1 | 1.1 · Deshacer por operación | Se revierte una optimización sin perder los cambios anteriores | 4–6 |
| P1 | 1.1 · Comparar partidas | Se comparan dos grupos de mediciones del mismo escenario | 3–5 |
| P2 | 1.1 · Perfiles por juego | Cada juego conserva una configuración que se puede revisar y reaplicar | 4–6 |
| P2 | 1.1 · Diagnóstico | Se comparte un fallo concreto con información elegida por el usuario | 2–3 |
| P1 | 1.1 · Validación y distribución | Se comprueba el recorrido completo y la actualización desde 1.0.2 | 2–3 |

**Estimación total de 18 a 28 días efectivos** para una persona, con las tareas en secuencia. No incluye esperas de Microsoft ni incidencias de controladores que requieran otro equipo. Revisar el cálculo al cerrar el parche y al terminar el prototipo de recuperación. Si hay que reducir alcance, aplazar perfiles y diagnóstico antes de recortar pruebas de recuperación.

## 0. Distribuir la corrección de Respaldo

En la versión publicada, la fila de cinco botones puede comprimir la descripción hasta dejar una palabra por línea. La prueba anterior medía el ancho de la página completa y podía pasar aunque un componente quedara recortado. La corrección local coloca las acciones debajo del texto. Ya pasó la matriz de interfaz y se compiló el portable. Falta entregar el arreglo a quienes usan la versión instalada.

- [ ] Revisar y guardar juntos los cambios de `ui/index.html`, `ui/style.css` y `tools/test_ui_smoke.cjs`. Conservar la comprobación del ancho del texto y de los límites de cada botón.
- [ ] Probar especialmente 1100, 1101 y 1180 píxeles de ancho. El primero marca el cambio de diseño global y el último es el ancho inicial de la app. Incluir una lista de ajustes aplicados y abrir la vista previa del informe.
- [ ] Parametrizar la versión de origen y su SHA-256 en `tools/test_windows_packages.ps1`. Hoy usa 1.0.0 de forma fija. Para este parche usar 1.0.1 como origen principal y conservar 1.0.0 como caso adicional.
- [ ] Generar un candidato 1.0.2 con instalador, portable y firma de actualización. En Windows aislado, instalar 1.0.1 con un respaldo de prueba, actualizar y comprobar que se puede restaurar el valor guardado. Ensayar también instalación limpia y desinstalación.
- [ ] Publicar las notas del parche junto con los archivos validados. Confirmar que el canal de actualización ofrece la versión adecuada y verificar la descarga desde una instalación anterior.

**Cierre.** Desde el acceso directo de la versión instalada se ven el título, la descripción y las cinco acciones sin superposición. El teclado llega hasta «Revertir todo». Cancelar la confirmación deja intactos los ajustes. Si falla la actualización, detener la distribución y conservar la última versión funcional y los respaldos.

**WinGet en paralelo.** Al elaborar el plan, la [solicitud de 1.0.1](https://github.com/microsoft/winget-pkgs/pull/504485) sigue abierta con el CLA, la instalación y los metadatos pendientes. El titular debe revisar el acuerdo de Microsoft y decidir si lo acepta. Revisar el resultado de esa solicitud antes de enviar otro manifiesto. Verificar URL y hash del instalador definitivo. La espera de WinGet no impide distribuir por GitHub.

## 1. Hacer comprensible cada cambio

Ya existen etiquetas de riesgo, barras de impacto y una vista previa de perfiles. El problema es distinguir una estimación de una mejora medida y saber si un ajuste afecta a un solo juego o a todo Windows.

- [ ] Inventariar los ajustes en `src-tauri/src/tweaks.rs` y su presentación en `ui/app.js`. Para cada uno registrar alcance, efecto esperado, posible inconveniente, reinicio y método de restauración.
- [ ] Mostrar una línea breve en cada tarjeta y ampliar los detalles al abrirla. Usar el mismo texto en la confirmación del perfil. Si falta evidencia de rendimiento, indicar «Impacto sin medir».
- [ ] Separar en la vista previa los cambios nuevos, los ya aplicados y los incompatibles. Indicar el motivo cuando no se pueda aplicar uno. Mantener la selección explícita de ajustes de riesgo alto.
- [ ] Distinguir las limpiezas irreversibles de los ajustes restaurables. Revisar el mensaje general del panel que actualmente promete que todo se puede deshacer.

**Ejemplo de interfaz.** Para mostrar segundos en el reloj, explicar que afecta a la barra de tareas, que el cambio es visual y que se puede recuperar la preferencia anterior. No atribuirle una ganancia de FPS.

**Cierre.** Revisar un cambio visual, uno con reinicio, uno incompatible y una limpieza en español e inglés. El número de cambios anunciado debe coincidir con las operaciones que se ejecutan. Cancelar debe producir cero escrituras en Windows.

## 2. Deshacer una optimización completa

Hoy se pueden restaurar ajustes individuales o todos juntos. Falta una opción intermedia. Si el usuario ya tenía A y un perfil añade B y C, «Deshacer esta optimización» debe retirar B y C y conservar A.

- [ ] Asignar un identificador a cada aplicación de perfil. Antes de escribir, guardar localmente el estado previo de cada ajuste reversible y distinguir un valor ausente de un valor igual a cero. Mantener separado el respaldo original.
- [ ] Registrar por paso qué se aplicó, qué falló y qué se omitió. Guardar el progreso de forma que un cierre inesperado permita reconstruir la operación. Conservar la lectura del historial antiguo sin inventar estados anteriores.
- [ ] Añadir «Ver cambios» y «Deshacer esta optimización» en Tareas e Historial. Mostrar la lista exacta antes de confirmar y restaurar en orden inverso solo los pasos completados.
- [ ] Si Windows, otro perfil o el usuario modificó después un valor, señalar el conflicto y omitirlo por defecto. Si falta el respaldo, explicar qué elemento no se puede recuperar. Permitir reintentar solo los pasos fallidos.
- [ ] Definir cuándo caducan los datos de recuperación. El historial visible conserva 100 entradas. No eliminar por rotación una operación incompleta ni ofrecer un botón de restauración sin datos válidos.

**Cierre en Windows aislado.** Probar éxito total, fallo en C, cierre después de B, cambio manual posterior y doble pulsación de Deshacer. Comparar los valores reales antes y después, incluido el plan de energía. Una segunda restauración no debe producir cambios adicionales. Un fallo parcial debe quedar visible.

## 3. Comparar el rendimiento antes y después

Mediciones ya conserva partidas, contexto, gráficas de tiempos de cuadro y una mediana reciente. La mejora consiste en fijar una referencia para que las mediciones nuevas no desplacen a las anteriores.

- [ ] Añadir «Guardar referencia» y «Comparar con referencia» en Mediciones y enlazarlos desde la ficha del juego. Guardar los identificadores de las pasadas seleccionadas y la fecha.
- [ ] Registrar juego, mapa o escena, resolución, calidad y duración. Reutilizar el último contexto para reducir escritura. Permitir consultar capturas antiguas sin asignarles una resolución desconocida.
- [ ] Formar dos grupos independientes de dos o tres pasadas válidas cada uno, idealmente tres. Comprobar el ejecutable y el contexto antes de calcular en `ui/bench-metrics.js`. Impedir que una pasada aparezca en ambos grupos.
- [ ] Mostrar las medianas de FPS medios, 1 % bajo y P95 del tiempo de cuadro. En las dos primeras métricas un valor mayor es mejor. En P95, menos milisegundos es mejor. Mostrar la dispersión y omitir porcentajes sin una base válida.
- [ ] Si cambió la escena o falta contexto, explicar qué repetir. Si la diferencia es pequeña frente a la variación entre pasadas, mostrar «Resultado inconcluso». Evitar atribuir causalidad automática al perfil.

**Ejemplo.** Si el promedio sube de 120 a 126 FPS y el 1 % bajo cae de 85 a 72, mostrar ambos resultados. El juego produjo más cuadros en promedio, pero los momentos lentos empeoraron. Ofrecer repetir la medición o revisar los cambios aplicados.

**Cierre.** Probar grupos idénticos, datos incompletos, juegos diferentes con el mismo mapa, pasadas duplicadas y una referencia eliminada. Verificar que la referencia sobrevive al reinicio y sigue fija al añadir otra partida.

## 4. Guardar perfiles por juego

La ficha actual permite administrar la ruta, la GPU y la prioridad. Se propone reunir esas preferencias con los ajustes elegidos y una referencia de rendimiento. Esta primera entrega será manual para que el usuario revise los cambios globales antes de aplicarlos.

- [ ] Añadir «Guardar como perfil» en la ficha. Permitir nombrar, duplicar, editar y eliminar un perfil. Vincularlo al juego y detectar rutas que ya no existen.
- [ ] Separar en la vista previa las preferencias del ejecutable, los cambios temporales del Modo Partida y los ajustes globales de Windows. Volver a comprobar compatibilidad al aplicar.
- [ ] Registrar la aplicación con el mecanismo de la fase 2. Al cerrar el juego, restaurar solo los cambios temporales de la sesión. Borrar una plantilla no debe cambiar Windows.
- [ ] Si hay dos juegos abiertos con preferencias incompatibles, conservar el estado activo y explicar el conflicto antes de sustituirlo. Si el ejecutable se movió, ofrecer localizarlo sin perder el perfil.

**Cierre.** Crear dos perfiles, reiniciar la app, alternarlos y restaurar el segundo. Comprobar que las preferencias del primer juego siguen guardadas. Probar también un cierre inesperado del juego y una GPU que dejó de estar disponible.

## 5. Preparar un diagnóstico desde el fallo

Respaldo ya permite elegir secciones, previsualizar y descargar un informe. El siguiente paso es llegar a ese mismo informe desde la tarea que falló, con el contexto mínimo para reproducir el problema.

- [ ] Añadir «Preparar diagnóstico» en una tarea fallida. Incluir versión, etapa, código de error normalizado, reinicio pendiente y resultado del último intento. Si el código es desconocido, mostrarlo sin inventar una causa.
- [ ] Ofrecer una acción concreta cuando proceda, como reintentar, abrir Respaldo o revisar permisos. Mantener las mediciones y los datos del juego como opciones voluntarias.
- [ ] Reutilizar la vista previa de `renderSupportReport`. Generar copia y descarga desde el mismo contenido. Excluir rutas personales, identificadores de equipo, valores del registro y mensajes de sistema sin filtrar.

**Cierre.** Simular falta de permisos y un respaldo ilegible. Revisar que el archivo coincida con la vista previa, que desmarcar una sección retire sus datos y que cancelar no cree ni envíe archivos.

## 6. Validar la versión 1.1

| Comprobación | Evidencia para cerrar |
|---|---|
| Lógica e idiomas | `npm test` sin errores y textos nuevos disponibles en español e inglés |
| Interfaz | `npm run test:ui` en modo normal y compacto, con escalas de 125 % y 150 %. Revisar los límites internos de los componentes y el foco de teclado |
| Motor de Windows | Pruebas Rust y Clippy. Registrar por separado las pruebas omitidas y los resultados de las ejecutadas en entornos aislados |
| Instalación | Portable, instalación limpia, actualización desde 1.0.2 y desinstalación en Windows 2022 y 2025. Comprobar respaldos, perfiles y referencias tras actualizar |
| Uso real | En un equipo con Windows de escritorio y un juego, guardar referencia, aplicar perfil, medir, comparar, deshacer y comprobar el estado final |
| Distribución | Versión coherente, firma del actualizador verificada, hashes publicados y notas que indiquen límites conocidos |

No dar por cerrada la entrega si se pierde un respaldo, se mezclan juegos, se altera un ajuste ajeno al perfil o queda inaccesible una acción de recuperación. Registrar cada fallo con versión, tamaño de ventana, pasos, resultado esperado y resultado observado. Corregirlo y repetir el recorrido afectado antes de distribuir.

## Primer bloque de trabajo

1. Guardar la corrección de Respaldo y revisar la ventana predeterminada de 1180 × 760 con datos visibles.
2. Actualizar el ensayo de paquetes para partir de 1.0.1 y preparar el candidato 1.0.2.
3. Validar la actualización desde el acceso directo instalado y documentar el resultado. Después, iniciar el inventario de ajustes de la fase 1.
