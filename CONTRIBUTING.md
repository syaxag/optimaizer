# Cómo aportar a Optimaizer

¡Gracias por querer ayudar! Optimaizer crece con lo que aporta la comunidad.

## Aportes bienvenidos

- Herramientas y ajustes nuevos (siempre reversibles).
- Arreglos de errores.
- Placas base nuevas en la guía de BIOS (XMP/EXPO, TPM, Secure Boot).
- Textos más claros, traducciones y documentación.
- Datos de FPS antes y después.

## Lo que no se cambia

Estas partes son la identidad del proyecto y solo las cambia el titular. Un pull request que las toque se cerrará:

- El nombre **Optimaizer**, el logo y los iconos (`app-icon.*`, `ui/logo.svg`, `ui/rycerz-logo.svg`, `ui/rycerz-icon.svg`, `src-tauri/icons/`).
- La colaboración con **Rycerz eSports**: la sección de la app, los créditos y los enlaces.
- La sección *Acerca de*, el aviso de copyright y los créditos.
- `LICENSE`, `TRADEMARKS.md`, `NOTICE.md` y este archivo.
- La configuración de actualizaciones y de publicación: `src-tauri/tauri.conf.json` (nombre, identificador, clave pública, dirección de actualizaciones), `tools/release.ps1`, `tools/comprobar-marca.ps1` y `.github/`.

`tools/comprobar-marca.ps1` comprueba todo esto en cada pull request y antes de cada versión.

## Pasos

1. Abre un [issue](https://github.com/syaxag/optimaizer/issues) contando qué quieres cambiar, para hablarlo antes de programar.
2. Haz un fork y crea una rama.
3. Comprueba que todo pasa:
   ```powershell
   cd src-tauri; cargo test; cd ..
   powershell -ExecutionPolicy Bypass -File tools\comprobar-marca.ps1
   ```
4. Abre el pull request. Todos los cambios los revisa y aprueba [@syaxag](https://github.com/syaxag).

Al enviar un aporte aceptas el punto 3 de la [licencia](LICENSE): concedes al proyecto el derecho a usar tu aporte, y tu nombre puede aparecer en los créditos.

¿Dudas? Discord **syax.ag** o el [Discord de Rycerz eSports](https://discord.gg/NHBNk6B5Q).
