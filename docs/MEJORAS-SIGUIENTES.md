# Propuestas posteriores al plan de estabilidad

Esta página registra las mejoras implementadas hasta la versión 1.0.1. El [plan de la siguiente etapa](PLAN-1.1.md) detalla el parche de Respaldo, las prioridades y los criterios de entrega.

| Orden | Propuesta | Beneficio para quien usa la app | Esfuerzo orientativo |
|---|---|---|---|
| 1 | Historial de cambios con fecha, resultado y boton de reintentar o restaurar | Entender que cambio y resolver operaciones pendientes | Implementado |
| 2 | Centro de tareas con progreso, resultado por paso y aviso de reinicio | Ver que esta trabajando y que falta | Implementado |
| 3 | Resumen antes de optimizar con cambios, advertencias y programas afectados | Decidir con informacion antes de confirmar | Implementado |
| 4 | Ficha por juego con ruta editable, GPU, prioridad y mediciones comparables | Resolver detecciones incorrectas y mantener cada juego | Implementado |
| 5 | Comparador de mediciones con graficas de frametime y contexto de la prueba | Entender tirones y evitar comparar escenas diferentes | Implementado |
| 6 | Informe de soporte exportable con vista previa y control de los datos | Compartir informacion suficiente para diagnosticar un problema | Implementado |
| 7 | Accesibilidad con foco visible, dialogos navegables y contraste comprobado | Usar toda la interfaz con teclado o necesidades visuales diferentes | Implementado |
| 8 | Modo compacto y buscador global de ajustes y herramientas | Llegar rapido a una accion sin recorrer secciones | Implementado |

El historial persiste hasta 100 operaciones de aplicar o restaurar ajustes de Windows en `%LOCALAPPDATA%\\Optimaizer\\history.json`. Incluye fecha, ID, resultado y reinicio requerido; omite mensajes de Windows y valores originales. Los fallos se pueden reintentar y los ajustes que siguen aplicados se pueden restaurar.

El centro de tareas conserva las últimas 20 operaciones en el almacenamiento local de la app, marca como interrumpida una tarea que quedó ejecutándose al cerrar, muestra el resultado de cada paso y deja reconocer manualmente los reinicios completados. Se integra con perfiles, importación, lotes de ajustes, limpieza, herramientas y restauraciones.

La vista previa del perfil resume los ajustes marcados, los elementos de limpieza, advertencias, reinicios previstos y aplicaciones abiertas detectadas en las cachés incluidas. El resumen se actualiza al marcar o desmarcar ajustes y al terminar el análisis de limpieza. Aclara que no cierra aplicaciones y que los archivos en uso se omiten.

La ficha de cada juego permite corregir y guardar localmente la ruta del ejecutable, configurar por separado la preferencia de GPU y prioridad permanente, y consultar hasta cinco mediciones recientes de FPS para ese ejecutable. Compara el último resultado con el anterior y recuerda repetir la misma escena y calidad gráfica. Corregir una ruta no altera las preferencias del sistema ni las mediciones guardadas.

El comparador de FPS ahora guarda el contexto escrito para cada pasada y calcula el P95 de frametime total y segundo a segundo. La vista superpone la curva por segundo de la primera y última medición, compara FPS medio, 1% bajo y P95 de frametime, y avisa si los contextos no coinciden o faltan. El historial antiguo sigue visible; sus campos nuevos aparecen como no registrados.

El informe de soporte ofrece selección independiente de hardware, estado de Windows/Optimaizer, ajustes aplicados y mediciones de juegos. La vista previa cambia con cada selección; se puede copiar o descargar en TXT. Las mediciones y la lista de ajustes se excluyen inicialmente, y la vista informa que no agrega usuario, rutas personales, números de serie ni mensajes de error.

Los diálogos de confirmación, resultado, consentimiento, medición y búsqueda mantienen el foco dentro del diálogo, lo devuelven al control que lo abrió y permiten cerrarse con Escape cuando corresponde. El buscador comunica opciones y selección con ARIA. Se añadió un foco visible general y soporte de colores forzados; se aclaró el rojo de error tras una revisión estática de contraste sobre la paleta oscura.

El modo compacto reduce el espaciado de contenido, tarjetas, instrucciones y ajustes sin reducir el tamaño de los controles interactivos; su preferencia se conserva localmente. La búsqueda global existente se abre con Ctrl+K o desde el botón superior y encuentra secciones, ajustes y herramientas.

Con este punto quedan implementadas las ocho propuestas de la tabla. La siguiente entrega 1.0.1 aborda las cuatro líneas siguientes: recuperación y actualización en Windows aislado, adaptación visual y escalado, medianas de FPS para pasadas comparables y distribución mediante WinGet.

## Mejoras adicionales implementadas

- El Panel ofrece cuatro accesos rápidos configurables a secciones de la app. La selección se guarda localmente y cada tarjeta permite cambiar su destino sin abrir ajustes.
- La bandeja del sistema ya permitía abrir Optimaizer, alternar Modo Partida, liberar RAM en espera y salir. Se añadieron accesos directos a Mediciones, Herramientas, Inicio de Windows y Limpieza; el evento de navegación se limita a esas cuatro vistas.
- El diagnóstico de Inicio de Windows agrupa las entradas por nombre y comando: antitrampas/drivers/seguridad, periféricos, aplicaciones conocidas opcionales y entradas por identificar. Mantiene la confirmación al desactivar elementos delicados y no estima tiempos de arranque ni ganancias de FPS; la decisión sigue siendo manual.
- La comparación de perfiles muestra, para el equipo actual, ajustes compatibles, riesgos altos, confirmaciones, reinicios, ajustes omitidos por compatibilidad, limpieza y la ganancia orientativa ya asociada a cada perfil. Comparar no selecciona ni aplica un perfil.
- La matriz visual recorre las 18 vistas en español e inglés con la interfaz compacta activada y desactivada, en ventanas desde 980 × 640 hasta 1920 × 1080 y escalas de dispositivo de 125 % y 150 %. Conserva capturas para revisión visual.
- La tabla de FPS en juegos calcula la mediana de hasta las tres últimas pasadas del mismo ejecutable y contexto; no mezcla escenas sin etiqueta y explica cuándo hacen falta más pasadas.
- El ensayo de paquetes comprueba portable, instalación limpia, actualización de la versión pública anterior, conservación del respaldo y limpieza de tareas al desinstalar, dentro de Windows desechable.
- El release script exige una carpeta limpia, prueba la interfaz, el servidor y Rust, actualiza también `package-lock.json` y dirige la etiqueta a su commit publicado.
- El servidor queda en `@vercel/blob` 2.4.0, sin las dependencias transitivas vulnerables de OIDC/Zod detectadas en la versión anterior.

## Validación de cierre

- `npm test`: correcto; 5 pruebas de estabilidad, 11 pruebas de reglas de compatibilidad, mediana/contexto de FPS y cobertura de traducciones.
- `npm run test:ui`: correcto en español e inglés; 18 vistas con 7 tamaños, modo compacto activado/desactivado y escalas de 125 % y 150 %, sin desbordamiento horizontal.
- `cargo check`, `cargo test` y `cargo clippy --all-targets -- -D warnings`: correctos; Rust reportó 28 pruebas pasadas y 8 ignoradas por requerir reinicios, permisos o una máquina desechable.
- `server`: `npm test` pasa y `npm audit` reporta 0 vulnerabilidades después de cambiar a `@vercel/blob` 2.4.0.
- Build Tauri: el instalador NSIS 1.0.1 de 2,91 MiB, el portable y la firma del actualizador se generaron con la clave local. El ensayo de instalación/actualización/desinstalación corre únicamente en los dos Windows desechables de GitHub Actions.
- Prueba autorizada de PresentMon en escena 3D: 20 s, 180,0 FPS medios, 172,2 FPS en el 1 % bajo; la escena midió 180,0 FPS y PresentMon vio el juego ya abierto. Se comprobó que no quedaron proceso ni sesión de captura.
