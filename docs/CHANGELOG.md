# Historial de cambios

## 1.1.4 · 18 de diciembre de 2026

- Optimaizer ya no envía nada: se quitan el permiso «Compartir mis resultados», el envío de mediciones y fallos, y el servidor que los recibía. Las mediciones antes/después siguen funcionando igual, solo en tu PC.

## 1.1.3 · 18 de diciembre de 2026

- Optimaizer reconoce bien cuándo se ejecuta como administrador; antes podía mostrar «Sin admin» con permisos.

- Los archivos de datos (respaldo, historial, operaciones, configuración, mediciones) se escriben de forma atómica con copia previa; si uno se daña, se recupera la versión anterior en lugar de empezar de cero.
- Restaurar reconoce lecturas que Windows devuelve con otro formato (estados «Pending», DNS, plan de energía, listas por adaptador) y ya no las marca como fallo.
- Modo Partida guarda el valor original por juego, no repite la activación si ya estaba activa y se restaura al cerrar sesión o apagar Windows.
- La prioridad persistente rechaza ejecutables genéricos (java, python, launcher…), y la detección de ayudantes ya no descarta juegos con palabras como «crash» o «setup» en el nombre.
- La limpieza protege la raíz de los discos y las carpetas del usuario, respeta lo modificado en las últimas 24 h y no vacía la caché de Windows Update con una actualización pendiente.
- SFC lee el informe CBS.log para decir si reparó, no pudo reparar o no encontró daños; un resultado desconocido ya no sale en verde.
- PresentMon trabaja en una carpeta protegida cuando corre como administrador, se cierra con la app y avisa si Ctrl+Mayús+F10 está ocupado.
- Las tareas programadas solo piden permisos altos si la app está instalada en Archivos de programa.
- La actualización se aplaza, sin mostrar error, mientras hay una operación o el recorrido en marcha.
- La interfaz bloquea operaciones simultáneas (perfil, restaurar, quitar apps, inicio), recuerda las apps marcadas, muestra errores que antes quedaban en silencio y pregunta antes de sobrescribir un cambio externo.
- El recorrido obligatorio no se puede saltar con el teclado ni con Ctrl+K; Esc cierra solo el diálogo de arriba.
- Servidor: un mismo equipo ya no repite el aviso en Discord el mismo día y el panel lee los envíos más recientes.

## 1.1.2 · 13 de diciembre de 2026

- La lista de juegos ignora instaladores, sistemas anti-cheat, herramientas y editores de prueba; evita carpetas de repeticiones y prioriza los ejecutables reales en la raíz del juego.
- Las preferencias de GPU y prioridad se vinculan al binario principal del juego en lugar de a herramientas incluidas junto a él.

## 1.1.1 · 12 de diciembre de 2026

- PresentMon solo indica que está listo cuando recibe un fotograma con un instante válido.
- La interfaz conserva el estado de procesamiento hasta publicar el resultado de la captura y evita iniciar otra durante el cierre.
- Las capturas con menos del 80 % del intervalo previsto en datos de fotogramas se rechazan como incompletas.
- La prueba de GPU espera a que termine la publicación del resultado antes de comprobarlo.
- La actualización automática se aplaza durante la espera, la grabación y el procesamiento de FPS, con una comprobación adicional en el motor.

## 1.1.0 · 12 de diciembre de 2026

- Los ajustes explican su alcance y recuperación. El impacto se presenta como estimado y la limpieza advierte que elimina archivos.
- Cada aplicación de perfil guarda una operación local con sus valores previos. Respaldo permite deshacer sus ajustes globales sin sobrescribir cambios externos. Los pasos interrumpidos quedan para revisión individual.
- Mediciones permite fijar grupos de referencia y compararlos con nuevas pasadas del mismo juego y contexto, mostrando variación y resultados inconclusos.
- Las fichas de juegos permiten guardar, editar, duplicar y eliminar perfiles con preferencias del ejecutable y ajustes globales revisables.
- Las tareas fallidas permiten preparar diagnósticos con estados y códigos normalizados, sin incluir títulos o rutas personales.
- El ensayo de paquetes comprueba la actualización desde 1.0.2.

## 1.0.2 · 12 de diciembre de 2026

- Respaldo mantiene el título y la descripción a todo el ancho. Sus acciones se distribuyen debajo y se ajustan a la ventana sin recortarse.
- La matriz de interfaz comprueba el ancho interno de Respaldo e incluye el límite de 1101 píxeles.
- La prueba de paquetes permite comprobar actualizaciones desde 1.0.1 y conservar el caso de 1.0.0.

## 1.0.1 · 12 de diciembre de 2026

- La bandeja incorpora acceso a Mediciones, Herramientas, Inicio de Windows y Limpieza en el build publicado.
- Mediciones de juegos presenta la mediana de hasta tres pasadas recientes del mismo juego y escena, para reducir el efecto de resultados atípicos.
- La interfaz oculta la ruta de navegación cuando el ancho mínimo no deja espacio y valida sus 18 vistas en español e inglés con varios tamaños y escalados.
- El ensayo en Windows desechable instala el release público anterior, actualiza sobre él, comprueba que los datos sobrevivan y verifica que el desinstalador quite tareas programadas.
- El proceso de release comprueba UI, Rust y servidor; evita publicar desde una rama que no sea `main` y asocia el tag al commit exacto que se publica.
- El servicio de recepción de mediciones reduce sus dependencias y queda sin alertas en `npm audit`.

