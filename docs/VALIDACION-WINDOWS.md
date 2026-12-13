# Validación de estabilidad en Windows

Revisión del 12 de diciembre de 2026 sobre la rama `codex/estabilidad-recuperacion`. Los cambios están separados de `main`. Se usan máquinas desechables de GitHub Actions para aplicar ajustes e instalar paquetes.

| Comprobación | Resultado y evidencia |
|---|---|
| Aplicación y reversión de los ajustes | 69 ajustes aprobados. [Ejecución completa](https://github.com/syaxag/optimaizer/actions/runs/48941917440) |
| Modo Partida, inicio con Windows y PresentMon | Aprobados en la misma ejecución. PresentMon arranca y cancela sin dejar su proceso ni la captura activos |
| Compilación en un Windows limpio | Portable e instalador generados. [Compilación independiente](https://github.com/syaxag/optimaizer/actions/runs/48941947476) |
| Cierre forzado y paquetes | Aprobados. [Ejecución ampliada](https://github.com/syaxag/optimaizer/actions/runs/48942265560) |
| Detección de una reversión defectuosa | El fallo provocado de `show_ext` se detectó y terminó en rojo, como corresponde. [Control negativo](https://github.com/syaxag/optimaizer/actions/runs/48942492709) |
| Catálogo de la última revisión | Los 69 ajustes y Modo Partida pasaron en c73d693. La [ejecución completa](https://github.com/syaxag/optimaizer/actions/runs/48942413939) se canceló por la lentitud general del runner antes de terminar sus comprobaciones adicionales |
| Recuperación de la última revisión | Aprobada por separado en c73d693. Incluye conservar un tercer plan elegido manualmente. [Ejecución aislada](https://github.com/syaxag/optimaizer/actions/runs/48943581296) |
| Inicio con Windows y PresentMon de la última revisión | Aprobados por separado en c73d693. [Ejecución aislada](https://github.com/syaxag/optimaizer/actions/runs/48943928939) |
| Paquetes de la última revisión | Aprobados en c73d693. [Ejecución aislada](https://github.com/syaxag/optimaizer/actions/runs/48943772953) con compilación, 34 recorridos de vistas, arranque, instalación, respaldo anterior y desinstalación |
| Captura de FPS en una GPU real | Aprobada en el equipo de desarrollo con elevación autorizada. PresentMon y el contador independiente de la escena mostraron 180,0 FPS, con diferencia mostrada de 0,0 % |
| Ajustes reales de red | Aprobados en Ethernet Realtek con elevación. Los dos ajustes se aplicaron y revirtieron; el test verificó que cada valor volvió exactamente al original y que la conexión regresó a 1 Gbps |
| Recuperación tras reinicio real | Aprobada en este equipo. Modo Partida dejó su diario, Windows se reinició, el portable lo abrió y recuperó Equilibrado; después se restituyó el plan Optimaizer que estaba activo antes del ensayo |

## Qué se comprobó en los paquetes

- Arranque del portable y cierre forzado de su proceso.
- Conservación exacta de un respaldo del formato anterior al arrancar.
- Instalación silenciosa del paquete generado y arranque de la aplicación instalada.
- Cierre forzado de la aplicación instalada y conservación del respaldo.
- Desinstalación, eliminación del ejecutable y de las dos tareas programadas de la aplicación.
- Conservación del respaldo original después de desinstalar.
- Apertura de las 17 vistas en español y en inglés con datos simulados, sin errores de JavaScript.

El ensayo está en [test_windows_packages.ps1](../tools/test_windows_packages.ps1). Solo se ejecuta dentro del flujo de ajustes en Windows desechable. No instala paquetes en el equipo de desarrollo.

## Recuperación y migración

El ensayo de cierre forzado abre otro proceso, activa el Modo Partida, espera a que guarde el plan original y mata ese proceso. Después verifica que una sesión nueva recupera el plan. También se comprueba que respeta un plan que el usuario haya elegido manualmente. El código está en [recovery_tests.rs](../src-tauri/src/recovery_tests.rs).

La revisión añade una protección para que un archivo de recuperación ilegible o incompleto se conserve y bloquee una nueva activación. Así un segundo intento no sobrescribe el original pendiente.

La prueba de migración de [tweaks.rs](../src-tauri/src/tweaks.rs) carga un respaldo antiguo sin el campo `attempted`, restaura el valor previo en una clave HKCU de prueba y comprueba que el original queda recuperado.

## Captura real de FPS

Se ejecutó la prueba `presentmon::tests::fps_con_escena_3d_en_este_pc` con el permiso de elevación que requiere PresentMon. Terminó con código 0 y una prueba aprobada.

| Dato | Resultado |
|---|---:|
| FPS medios de PresentMon | 180,0 |
| FPS del contador independiente de la escena | 180,0 |
| Diferencia mostrada | 0,0 % |
| 1 % bajo | 172,2 FPS |
| Fotogramas | 3599 |
| Duración medida | 20,0 s |
| Detección con la escena ya abierta | 1,5 s |

El ensayo duró 41,46 segundos contando su preparación y limpieza. Se cerró el perfil temporal de Edge y no quedó ningún proceso de PresentMon. Estos números validan la captura de la escena de prueba. No miden una mejora de rendimiento después de optimizar.

## Límites que permanecen

### Verificación adicional de 1.1.1

El 12 de diciembre de 2026 se repitió la escena en la GPU real con el candidato que se publicó como 1.1.1. La prueba terminó con código 0. PresentMon midió 178,6 FPS medios, 159,2 FPS en el 1 % bajo y 3572 fotogramas en 20,0 segundos. El contador independiente de la escena dio 176,6 FPS, una diferencia del 1,1 %. La detección de la escena ya abierta tardó 1,5 segundos.

Durante la revisión se detectaron capturas parciales y una consulta del resultado antes de terminar el cierre. El parche exige un instante válido para indicar que vio fotogramas, mantiene el estado de procesamiento hasta publicar el resultado y rechaza una captura con menos del 80 % del intervalo previsto en datos. La prueba espera explícitamente a que termine la publicación del resultado.

Estos resultados comprueban la captura de una escena sintética. No representan una mejora de FPS causada por optimizar ni una partida completa en cada juego. La revisión visual mediante control de Windows se detuvo cuando el usuario pulsó Escape. No se continuaron acciones de interfaz después de esa detención.

### Revisión visual nativa de 1.1.1

El 13 de diciembre de 2026 se reanudó la revisión en una compilación de vista previa sin elevación, con datos de demostración aislados. En una ventana de 1182 × 792, Respaldo mostró el título, la ruta explicativa, las cinco acciones y los estados vacíos del historial sin recortes; la última acción pasó a una segunda línea. Mediciones mostró sus pasos, las tres pasadas sintéticas y la tarjeta de referencia. En Modo Partida se abrió la ficha de Geometry Dash y se inspeccionó el editor del perfil sin guardar preferencias ni aplicar ajustes.

La ficha expuso una detección incorrecta de ejecutables auxiliares: Apex Legends apuntaba a `EAAntiCheat.Installer.exe`, Geometry Dash a `CrystalDiskInfo9_9_5Aoi.exe` y Wallpaper Engine a `unittestsceneeditor32.exe`. El detector ahora omite instaladores, anti-cheat, herramientas, editores de prueba y carpetas de repeticiones, prefiere los binarios de juego en la raíz y respeta la ruta de lanzamiento declarada. Una prueba con carpetas sintéticas reproduce esos tres casos y confirma los ejecutables adecuados; la suite Rust completa pasó (30 aprobadas, 8 ignoradas) y Clippy terminó sin advertencias.

La matriz visual automatizada se amplió a 931 × 700 px, el tamaño de la captura reportada. En español e inglés, con el modo compacto activado y desactivado, el encabezado y la descripción de Respaldo ocupan el ancho disponible y las cinco acciones quedan debajo sin recortes. La captura de esa matriz se genera con datos simulados; no se manipula la ventana instalada porque se ejecuta elevada. No se aplicaron ajustes de Windows ni se guardaron preferencias reales durante esta revisión.

- `nic_power_off` y `nic_irq_mod_off` se omiten en GitHub Actions porque reinician la interfaz que mantiene conectado al runner. Ambos se probaron por separado en el equipo de desarrollo con elevación y reversión comprobada.
- El cierre forzado se prueba matando un proceso. En una comprobación separada, se reinició Windows con el diario real de Modo Partida pendiente y se verificó su recuperación al arrancar Optimaizer. No se simuló una pérdida eléctrica.
- GitHub usa una GPU virtual. La captura sobre una GPU real se comprobó por separado en el equipo de desarrollo, con elevación autorizada.
- Los paquetes de prueba se generan con la configuración CI. El script conserva los casos de versiones anteriores y actualmente prueba la actualización desde 1.1.0. Las publicaciones 1.0.2 y 1.1.0 se generaron por separado con la firma del actualizador.

La validación automática, la captura real de FPS, los dos ajustes de red y la recuperación tras reiniciar Windows quedaron aprobados. No se simuló una pérdida eléctrica durante una operación.
