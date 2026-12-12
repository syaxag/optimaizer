# Historial de cambios

## 1.0.2 · Candidato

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

