"use strict";
init().catch((e) => { hideSplash(); toast(T("Error al iniciar: {e}", { e }), true); });
