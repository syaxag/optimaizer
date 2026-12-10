# Avisos de terceros

Parte del catálogo de ajustes (valores de registro de telemetría, historial de actividad,
ConsumerFeatures y el formato "valor original para revertir") está basado en:

**Chris Titus Tech's Windows Utility (winutil)** — https://github.com/ChrisTitusTech/winutil
Copyright (c) 2022 CT Tech Group LLC. Licencia MIT.

Referencias de investigación (solo hechos técnicos, sin código): valleyofdoom/PC-Tuning (GPL-3.0),
farag2/Sophia-Script-for-Windows (MIT), Raphire/Win11Debloat (MIT), itsfatduck/optimizerDuck (GPL-3.0),
hellzerg/optimizer (GPL-3.0), bleachbit (GPL-3.0), henrypp/memreduct (GPL-3.0).

## PresentMon (incluido en Optimaizer)

Optimaizer lleva dentro, sin modificar, **PresentMon 2.6.1** (versión de consola) de Intel, para medir los FPS de
tus juegos. https://github.com/GameTechDev/PresentMon · Copia de su licencia y avisos en `src-tauri/vendor/presentmon/`.

```
Copyright (C) 2017-2024 Intel Corporation

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"),
to deal in the Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, sublicense,
and/or sell copies of the Software, and to permit persons to whom
the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included
in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL
THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES
OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE,
ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE
OR OTHER DEALINGS IN THE SOFTWARE.
```

PresentMon incluye a su vez interfaces de AMD (ADL) y NVIDIA (NVAPI) con licencia MIT: ver
`src-tauri/vendor/presentmon/THIRD_PARTY.txt`.

## Fuente tipográfica

- **Chakra Petch** — Copyright 2018 The Chakra Petch Project Authors. SIL Open Font License 1.1 (texto completo en `ui/fonts/OFL.txt`).

## Lista de apps preinstaladas

- Basada en **Win11Debloat** (Raphire, MIT). Nunca se incluyen Xbox ni Game Bar.
