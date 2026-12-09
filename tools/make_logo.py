"""Logo de Optimaizer: tres piezas que encajan formando un hexágono (la comunidad: cada uno
aporta su parte y juntas forman una sola pieza) y un rayo recortado en el centro (rendimiento).

Uso:  python -I tools/make_logo.py ui/logo.svg app-icon.svg
  - 1.ª salida: solo la marca (fondo transparente), para la interfaz.
  - 2.ª salida: marca sobre cuadrado oscuro, para el icono de la app.
"""
import math
import sys

C = 256.0
R = 200.0
GAP = 9.0  # separación entre piezas


def v(deg, r=R):
    a = math.radians(deg)
    return (C + r * math.cos(a), C + r * math.sin(a))


def shrink(pts, d):
    """Encoge un polígono hacia su centro para dejar una separación limpia entre piezas."""
    cx = sum(p[0] for p in pts) / len(pts)
    cy = sum(p[1] for p in pts) / len(pts)
    out = []
    for x, y in pts:
        dx, dy = x - cx, y - cy
        L = math.hypot(dx, dy)
        out.append((x - dx / L * d, y - dy / L * d))
    return out


def poly(pts):
    return " ".join(f"{x:.1f},{y:.1f}" for x, y in pts)


V = [v(-90), v(-30), v(30), v(90), v(150), v(210)]
O = (C, C)
FACES = [  # (puntos, degradado)
    ([O, V[5], V[0], V[1]], "gt"),  # arriba
    ([O, V[1], V[2], V[3]], "gr"),  # derecha
    ([O, V[3], V[4], V[5]], "gl"),  # izquierda
]
GRADS = {
    "gt": ("#5dffc9", "#00e5a0"),
    "gr": ("#00d6b0", "#0098c7"),
    "gl": ("#00a58a", "#5b3fd6"),
}
# Rayo recortado, centrado e inclinado
BOLT = [(26, -104), (-52, 16), (-6, 16), (-26, 104), (54, -18), (8, -18)]


def svg(with_bg):
    defs = "".join(
        f'<linearGradient id="{k}" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient>'
        for k, (a, b) in GRADS.items()
    )
    bolt = poly([(C + x, C + y) for x, y in BOLT])
    seams = "".join(f'<line x1="{C}" y1="{C}" x2="{V[i][0]:.1f}" y2="{V[i][1]:.1f}"/>' for i in (1, 3, 5))
    defs += (
        '<mask id="cut"><rect width="512" height="512" fill="#fff"/>'
        f'<g stroke="#000" stroke-width="{GAP * 2}" stroke-linecap="round">{seams}</g>'
        f'<polygon points="{bolt}" fill="#000" stroke="#000" stroke-width="30" stroke-linejoin="round"/></mask>'
    )
    faces = "".join(f'<polygon points="{poly(p)}" fill="url(#{g})" stroke="url(#{g})" stroke-width="14" stroke-linejoin="round"/>' for p, g in FACES)
    mark = f'<g mask="url(#cut)">{faces}</g><polygon points="{bolt}" fill="#ffffff"/>'
    bg = ""
    if with_bg:
        defs += '<linearGradient id="bg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#161a21"/><stop offset="1" stop-color="#0a0c10"/></linearGradient>'
        bg = '<rect x="8" y="8" width="496" height="496" rx="108" fill="url(#bg)" stroke="#262c37" stroke-width="5"/>'
        mark = f'<g transform="translate(256 256) scale(.74) translate(-256 -256)">{mark}</g>'
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" width="512" height="512"><defs>{defs}</defs>{bg}{mark}</svg>\n'


if __name__ == "__main__":
    open(sys.argv[1], "w", encoding="utf-8").write(svg(False))
    open(sys.argv[2], "w", encoding="utf-8").write(svg(True))
