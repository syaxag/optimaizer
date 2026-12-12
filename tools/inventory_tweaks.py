"""Generate the scope and recovery inventory from the declarative catalog."""
import json
from pathlib import Path

root = Path(__file__).resolve().parent.parent
catalog = json.loads((root / "src-tauri/catalog/tweaks.json").read_text(encoding="utf-8"))


def cell(value):
    return str(value).replace("|", "\\|").replace("\n", " ")


lines = [
    "# Inventario de alcance y recuperación",
    "",
    "Generado con tools/inventory_tweaks.py desde el catálogo. Los impactos son "
    "estimaciones del catálogo y deben comprobarse con mediciones. Los ajustes de Windows "
    "pueden afectar a otras aplicaciones. Las preferencias de GPU y prioridad de una ficha "
    "se vinculan al ejecutable y se administran desde esa ficha.",
    "",
    "Antes de aplicar se guarda el valor original. Un fallo al recuperar se mantiene visible "
    "y conserva el respaldo para reintentar. Las limpiezas eliminan archivos y quedan fuera "
    "de esta recuperación. Una operación interrumpida requiere revisión individual.",
    "",
    "| ID | Ajuste y efecto | Riesgo | Impacto estimado | Reinicio | Recuperación | Aviso del catálogo |",
    "|---|---|---|---|---|---|---|",
]
for tweak in catalog["tweaks"]:
    actions = tweak["actions"]
    methods = sorted({a["t"] for a in actions})
    recoverable = all(a["t"] != "ps" or a.get("read") for a in actions)
    recovery = "Valor previo guardado" if recoverable else "Revisar acciones sin lectura previa"
    restart = "Windows" if tweak.get("reboot") else "Explorador" if tweak.get("restart_explorer") else "No previsto"
    lines.append("| " + " | ".join(map(cell, [
        tweak["id"], tweak["name"] + ". " + tweak["description"], tweak["risk"],
        tweak.get("evidence", "Sin medir"), restart,
        recovery + " (" + ", ".join(methods) + ")",
        tweak.get("warning") or "Sin aviso específico. Revisar compatibilidad y alcance antes de aplicar.",
    ])) + " |")
(root / "docs/AJUSTES-ALCANCE.md").write_text("\n".join(lines) + "\n", encoding="utf-8")
