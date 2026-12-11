"""Genera src-tauri/catalog/tweaks.json (escrito en Python para no pelear con el escapado de JSON)."""
import json, os, sys

def reg(path, name, value, kind="dword"):
    return {"t": "reg", "path": path, "name": name, "kind": kind, "value": value}

def svc(name, start):
    return {"t": "svc", "name": name, "start": start}

def ps(apply, revert, check, read="", prev_default=""):
    return {"t": "ps", "apply": apply, "revert": revert, "check": check, "read": read, "prev_default": prev_default}

def T(id, cat, name, desc, level, risk, evidence, actions, **kw):
    d = {"id": id, "category": cat, "name": name, "description": desc, "level": level, "risk": risk,
         "evidence": evidence, "actions": actions}
    d.update(kw)
    return d

GCS = r"HKCU\System\GameConfigStore"
ADV = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced"
CDM = r"HKCU\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager"
SYSPROF = r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile"
OUR_PLAN = "3f6c1a2e-7b1d-4c55-9a51-0e7a11a0f001"
USB_SUB = "2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226"
# Tareas programadas que solo recogen y suben datos de uso (CompatTelRunner es famoso por picos de CPU y disco).
TELEMETRY_TASKS = [
    r"\Microsoft\Windows\Application Experience\Microsoft Compatibility Appraiser",
    r"\Microsoft\Windows\Application Experience\ProgramDataUpdater",
    r"\Microsoft\Windows\Customer Experience Improvement Program\Consolidator",
    r"\Microsoft\Windows\Customer Experience Improvement Program\UsbCeip",
    r"\Microsoft\Windows\Autochk\Proxy",
    r"\Microsoft\Windows\DiskDiagnostic\Microsoft-Windows-DiskDiagnosticDataCollector",
    r"\Microsoft\Windows\Feedback\Siuf\DmClient",
    r"\Microsoft\Windows\Feedback\Siuf\DmClientOnScenarioDownload",
]
def tasks_ps(lst):
    return ("$l=@(" + ",".join("'" + t + "'" for t in lst) + ");"
            "$k=@(foreach($x in $l){ $i=$x.LastIndexOf([char]92); Get-ScheduledTask -TaskPath $x.Substring(0,$i+1) -TaskName $x.Substring($i+1) -EA SilentlyContinue });")

def tasks_action(pre):
    """Desactiva las tareas y, al revertir, reactiva solo las que estaban activas antes
    (las copias de versiones antiguas no guardaban la lista: entonces se reactivan todas)."""
    return ps(pre + "$k | Disable-ScheduledTask -EA SilentlyContinue | Out-Null",
              pre + "$s='{prev}'; if ($s -eq 'ninguna') { $k=@() } elseif ($s) { $w=$s -split ';'; $k=@($k | Where-Object { $w -contains ($_.TaskPath + $_.TaskName) }) }; "
              "$k | Enable-ScheduledTask -EA SilentlyContinue | Out-Null",
              pre + "$k.Count -gt 0 -and -not ($k | Where-Object { $_.State -ne 'Disabled' })",
              read=pre + "$a=@($k | Where-Object { $_.State -ne 'Disabled' } | ForEach-Object { $_.TaskPath + $_.TaskName }); if ($a.Count) { $a -join ';' } else { 'ninguna' }")
TASKS_PS = tasks_ps(TELEMETRY_TASKS)
# Más tareas que se despiertan solas: inventario de apps (CompatTelRunner otra vez), cola de informes de error,
# mapas, la prueba WinSAT del mantenimiento y el diagnóstico de energía (traza de 60 s).
MORE_TASKS = [
    r"\Microsoft\Windows\Application Experience\MareBackup",
    r"\Microsoft\Windows\Application Experience\PcaPatchDbTask",
    r"\Microsoft\Windows\Windows Error Reporting\QueueReporting",
    r"\Microsoft\Windows\Maps\MapsToastTask",
    r"\Microsoft\Windows\Maps\MapsUpdateTask",
    r"\Microsoft\Windows\Maintenance\WinSAT",
    r"\Microsoft\Windows\Power Efficiency Diagnostics\AnalyzeSystem",
    r"\Microsoft\Windows\Flighting\FeatureConfig\UsageDataReporting",
]
MORE_TASKS_PS = tasks_ps(MORE_TASKS)

DXK = "$k='HKCU:\\Software\\Microsoft\\DirectX\\UserGpuPreferences'; "

def pval(subset, idx="ac"):
    """Valor actual (enchufado o batería) de un ajuste de powercfg en el plan activo, o nada si el plan no lo define.
    Las dos últimas líneas de /qh son los índices de corriente alterna y continua; si faltan, powercfg pone
    'DESCONOCIDO' y no hay que confundirlos con los valores de rango de más arriba."""
    i = "-2" if idx == "ac" else "-1"
    return ("(& { $l=@(powercfg /qh scheme_current " + subset + " | Where-Object { $_.Trim() }); "
            "if ($l.Count -ge 2 -and $l[" + i + "] -match ':\\s*(0x[0-9a-fA-F]+)\\s*$') { [Convert]::ToInt64($Matches[1],16) } })")

PLAN_GUID = "$g=[regex]::Match((powercfg /getactivescheme | Out-String),'[0-9a-fA-F]{8}(-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12}').Value;"

def pwr(subset, idx="ac", want=0, default="1"):
    """Ajuste de powercfg en el plan activo. Guarda 'plan|valor' para revertir en ese mismo plan aunque luego
    se cambie de plan (p. ej. al revertir el plan de máximo rendimiento antes que este ajuste)."""
    v = pval(subset, idx)
    cmd = "/setacvalueindex" if idx == "ac" else "/setdcvalueindex"
    read = PLAN_GUID + "$v=" + v + "; if ($g -and $null -ne $v) { $g + '|' + $v }"
    revert = ("$s='{prev}'; $g='scheme_current'; $v=$s; "
              "if ($s -match '^([0-9a-fA-F-]{36})\\|(\\d+)$') { $g=$Matches[1]; $v=$Matches[2] }; "
              "if ($v -notmatch '^\\d+$') { $v='" + default + "' }; "
              f"powercfg {cmd} $g {subset} $v; powercfg /setactive scheme_current")
    return ps(f"powercfg {cmd} scheme_current {subset} {want}; powercfg /setactive scheme_current",
              revert, v + f" -eq {want}", read=read, prev_default=default)

# Opciones de ahorro de energía de la tarjeta de red (estándar *EEE y las de Realtek/Intel). 0 = desactivado en todas.
NIC_SAVE = ["*EEE", "AdvancedEEE", "EnableGreenEthernet", "PowerSavingMode", "GigaLite",
            "EEELinkAdvertisement", "ReduceSpeedOnPowerDown", "ULPMode"]
def nic_ps(keys):
    kl = "@(" + ",".join("'" + k + "'" for k in keys) + ")"
    props = ("$p=@(Get-NetAdapter -Physical | Get-NetAdapterAdvancedProperty -AllProperties -EA SilentlyContinue | "
             "Where-Object { " + kl + " -contains $_.RegistryKeyword -and $_.RegistryValue });")
    apply = (props + "$p | Where-Object { $_.RegistryValue[0] -ne '0' } | ForEach-Object { "
             "Set-NetAdapterAdvancedProperty -Name $_.Name -RegistryKeyword $_.RegistryKeyword -RegistryValue 0 -EA SilentlyContinue }")
    read = props + "($p | ForEach-Object { $_.Name.Replace([string][char]39, [string][char]39 + [char]39) + '|' + $_.RegistryKeyword + '|' + $_.RegistryValue[0] }) -join ';'"
    revert = ("$s='{prev}'; foreach($e in ($s -split ';')){ $f=$e -split '\\|'; if($f.Count -eq 3 -and $f[2] -ne '0'){ "
              "Set-NetAdapterAdvancedProperty -Name $f[0] -RegistryKeyword $f[1] -RegistryValue $f[2] -EA SilentlyContinue } }")
    check = props + "$p.Count -gt 0 -and -not ($p | Where-Object { $_.RegistryValue[0] -ne '0' })"
    return ps(apply, revert, check, read=read)

categories = [
    {"id": "juegos", "name": "Juegos", "icon": "🎮"},
    {"id": "energia", "name": "Energía y CPU", "icon": "⚡"},
    {"id": "rendimiento", "name": "Rendimiento del sistema", "icon": "🚀"},
    {"id": "privacidad", "name": "Privacidad y procesos en segundo plano", "icon": "🛡️"},
    {"id": "servicios", "name": "Servicios", "icon": "⚙️"},
    {"id": "red", "name": "Red", "icon": "🌐"},
    {"id": "estabilidad", "name": "Estabilidad", "icon": "🧱"},
    {"id": "seguridad", "name": "Rendimiento vs. seguridad", "icon": "⚠️"},
    {"id": "interfaz", "name": "Personalización de Windows", "icon": "🎨"},
]

tweaks = [
    # ───────── Juegos ─────────
    T("game_dvr_off", "juegos", "Desactivar grabación en segundo plano (Game DVR)",
      "Evita que la Xbox Game Bar grabe/capture en segundo plano mientras juegas. La Game Bar (Win+G) sigue funcionando.",
      1, "bajo", "media",
      [reg(r"HKCU\Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", 0),
       reg(GCS, "GameDVR_Enabled", 0)],
      sources=["https://github.com/valleyofdoom/PC-Tuning",
               "https://laptopmedia.com/news/game-dvr-fps-performance-impact-while-recording-at-different-settings/"]),
    T("game_mode_on", "juegos", "Modo Juego de Windows activado",
      "Garantiza que el Modo Juego esté activo (es el valor por defecto de Windows). Suele mejorar los mínimos (1% lows) cuando hay programas en segundo plano.",
      1, "bajo", "baja",
      [reg(r"HKCU\Software\Microsoft\GameBar", "AutoGameModeEnabled", 1),
       reg(r"HKCU\Software\Microsoft\GameBar", "AllowAutoGameMode", 1)]),
    T("windowed_opt", "juegos", "Optimizaciones para juegos en ventana",
      "Usa el modelo 'flip' en juegos DirectX 10/11 en ventana o ventana sin bordes: menos latencia y permite VRR/G-Sync.",
      1, "bajo", "media",
      [ps(DXK + "if (-not (Test-Path $k)) { New-Item $k -Force | Out-Null }; $v=[string](Get-ItemProperty $k -EA SilentlyContinue).DirectXUserGlobalSettings; "
          "Set-ItemProperty $k DirectXUserGlobalSettings ('SwapEffectUpgradeEnable=1;' + ($v -replace 'SwapEffectUpgradeEnable=\\d;','')) -Type String",
          DXK + "$v=([string](Get-ItemProperty $k -EA SilentlyContinue).DirectXUserGlobalSettings) -replace 'SwapEffectUpgradeEnable=\\d;',''; "
          "if ('{prev}' -match '^\\d$') { $v='SwapEffectUpgradeEnable={prev};' + $v }; "
          "if ($v) { Set-ItemProperty $k DirectXUserGlobalSettings $v -Type String } else { Remove-ItemProperty $k DirectXUserGlobalSettings -EA SilentlyContinue }",
          DXK + "[string](Get-ItemProperty $k -EA SilentlyContinue).DirectXUserGlobalSettings -match 'SwapEffectUpgradeEnable=1;'",
          read=DXK + "if ([string](Get-ItemProperty $k -EA SilentlyContinue).DirectXUserGlobalSettings -match 'SwapEffectUpgradeEnable=(\\d);') { $Matches[1] } else { 'no' }",
          prev_default="no")],
      min_build=22000,
      sources=["https://support.microsoft.com/en-us/topic/3f006843-2c7e-4ed0-9a5e-f9389e535952"]),
    T("hags_on", "juegos", "Programación de GPU acelerada por hardware (HAGS)",
      "Requerida para DLSS Frame Generation. En FPS medios es casi neutra; mejora ligeramente los mínimos en GPUs modernas.",
      2, "bajo", "media",
      [reg(r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode", 2)],
      reboot=True, min_build=19041,
      warning="En GPUs antiguas (GTX 10xx o anteriores) puede rendir un poco peor. Si notas tirones, reviértelo.",
      sources=["https://www.tomshardware.com/news/gpu-hardware-scheduling-tested"]),
    T("sticky_keys_off", "juegos", "Sin aviso de Teclas especiales al pulsar Shift 5 veces",
      "Evita que salte la ventana de Teclas especiales en mitad de una partida.",
      1, "bajo", "calidad",
      [reg(r"HKCU\Control Panel\Accessibility\StickyKeys", "Flags", "506", "string"),
       reg(r"HKCU\Control Panel\Accessibility\ToggleKeys", "Flags", "58", "string"),
       reg(r"HKCU\Control Panel\Accessibility\Keyboard Response", "Flags", "122", "string")],
      live=["sticky"]),
    T("mouse_accel_off", "juegos", "Desactivar aceleración del ratón",
      "Quita 'Mejorar precisión del puntero' para que el movimiento sea 1:1 (puntería consistente fuera de juegos con raw input).",
      2, "bajo", "calidad",
      [reg(r"HKCU\Control Panel\Mouse", "MouseSpeed", "0", "string"),
       reg(r"HKCU\Control Panel\Mouse", "MouseThreshold1", "0", "string"),
       reg(r"HKCU\Control Panel\Mouse", "MouseThreshold2", "0", "string")],
      live=["mouse"]),
    T("gamebar_button_off", "juegos", "El botón Xbox del mando no abre la Game Bar",
      "Evita que la Game Bar salte encima del juego al pulsar el botón central del mando (también con mandos de PlayStation vía Steam). La Game Bar sigue abriéndose con Win+G.",
      1, "bajo", "calidad",
      [reg(r"HKCU\Software\Microsoft\GameBar", "UseNexusForGameBarEnabled", 0)],
      sources=["https://www.elevenforum.com/t/enable-or-disable-open-game-bar-using-xbox-button-on-controller-in-windows-11.4290/"]),
    T("keyboard_fast", "juegos", "Repetición de teclas más rápida",
      "Baja el retardo antes de que una tecla mantenida empiece a repetirse al mínimo de Windows (250 ms en vez de 500 ms) con la velocidad de repetición al máximo. Se nota al escribir y en menús.",
      2, "bajo", "calidad",
      [reg(r"HKCU\Control Panel\Keyboard", "KeyboardDelay", "0", "string"),
       reg(r"HKCU\Control Panel\Keyboard", "KeyboardSpeed", "31", "string")],
      live=["keyboard"],
      sources=["https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfoa"]),
    T("mmcss_games", "juegos", "Prioridad de multimedia (MMCSS) para juegos",
      "Sube la prioridad de GPU y CPU que Windows asigna a las tareas registradas como juego.",
      2, "bajo", "baja",
      [reg(SYSPROF + r"\Tasks\Games", "GPU Priority", 8),
       reg(SYSPROF + r"\Tasks\Games", "Priority", 6),
       reg(SYSPROF + r"\Tasks\Games", "Scheduling Category", "High", "string"),
       reg(SYSPROF + r"\Tasks\Games", "SFIO Priority", "High", "string"),
       reg(SYSPROF, "SystemResponsiveness", 10)]),
    T("priority_sep", "juegos", "Prioridad al programa en primer plano (Win32PrioritySeparation)",
      "Da intervalos de CPU más cortos y variables favoreciendo la ventana activa (valor 0x26). Experimental: sin benchmarks sólidos.",
      3, "bajo", "baja",
      [reg(r"HKLM\SYSTEM\CurrentControlSet\Control\PriorityControl", "Win32PrioritySeparation", 38)],
      sources=["https://learn.microsoft.com/en-us/previous-versions/cc976120(v=technet.10)"]),
    T("mpo_off", "juegos", "Desactivar Multiplane Overlay (MPO)",
      "Solo como arreglo: soluciona parpadeos y tirones en algunos equipos NVIDIA/AMD con varios monitores. No aumenta FPS.",
      0, "medio", "media",
      [reg(r"HKLM\SOFTWARE\Microsoft\Windows\Dwm", "OverlayTestMode", 5)],
      reboot=True,
      warning="Aplícalo solo si tienes parpadeo o stutter en el escritorio/navegador.",
      sources=["https://github.com/valleyofdoom/PC-Tuning"]),
    T("fso_off", "juegos", "Desactivar optimizaciones de pantalla completa (global)",
      "Fuerza la pantalla completa exclusiva clásica. Resultados mixtos: en algunos juegos antiguos ayuda, en otros empeora.",
      0, "medio", "baja",
      [reg(GCS, "GameDVR_FSEBehaviorMode", 2), reg(GCS, "GameDVR_FSEBehavior", 2),
       reg(GCS, "GameDVR_HonorUserFSEBehaviorMode", 1), reg(GCS, "GameDVR_DXGIHonorFSEWindowsCompatible", 1)]),

    # ───────── Energía ─────────
    T("power_ultimate", "energia", "Plan de energía de máximo rendimiento",
      "Crea y activa un plan basado en 'Máximo rendimiento' (sin aparcar núcleos, sin ahorro agresivo). Reduce micro-latencias.",
      2, "medio", "media",
      [ps(f"$g='{OUR_PLAN}'; if (-not ((powercfg /l | Out-String) -match $g)) {{ powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61 $g | Out-Null; powercfg -changename $g 'Optimaizer Maximo Rendimiento' | Out-Null }}; powercfg -setactive $g",
          "powercfg -setactive {prev}",
          f"(powercfg /getactivescheme | Out-String) -match '{OUR_PLAN}'",
          read="if ((powercfg /getactivescheme | Out-String) -match '([0-9a-fA-F-]{36})') { $Matches[1] }",
          prev_default="381b4222-f694-41f0-9685-ff5bb260df2e")],
      laptop="skip",
      warning="Aumenta el consumo eléctrico y la temperatura en reposo.",
      sources=["https://www.howtogeek.com/368781/how-to-enable-ultimate-performance-power-plan-in-windows-10/"]),
    T("power_mode_best", "energia", "Modo de energía 'Mejor rendimiento' (portátiles)",
      "Activa el modo 'Mejor rendimiento' del control deslizante de energía de Windows. Es la forma segura de subir rendimiento en portátiles.",
      2, "bajo", "media",
      # Si el valor no existe, Windows está en el modo Equilibrado (GUID de ceros): se guarda así.
      # Borrar ese valor falló en la prueba de GitHub aun siendo administrador: no se intenta.
      [ps("powercfg /overlaysetactive ded574b5-45a0-4f42-8737-46345c09c238",
          "powercfg /overlaysetactive {prev}",
          "(Get-ItemProperty 'HKLM:\\SYSTEM\\CurrentControlSet\\Control\\Power\\User\\PowerSchemes').ActiveOverlayAcPowerScheme -eq 'ded574b5-45a0-4f42-8737-46345c09c238'",
          read="$v=(Get-ItemProperty 'HKLM:\\SYSTEM\\CurrentControlSet\\Control\\Power\\User\\PowerSchemes' -EA SilentlyContinue).ActiveOverlayAcPowerScheme; if ($v) { $v } else { '00000000-0000-0000-0000-000000000000' }",
          prev_default="00000000-0000-0000-0000-000000000000")],
      laptop="only",
      warning="Con batería, la duración baja. Lo ideal es usarlo enchufado."),
    T("core_parking_off", "energia", "Desactivar aparcamiento de núcleos (corriente alterna)",
      "Mantiene todos los núcleos de la CPU disponibles en el plan actual cuando estás enchufado.",
      3, "medio", "baja",
      [pwr("sub_processor CPMINCORES", "ac", 100, "5")],
      laptop="skip"),
    T("power_throttling_off", "energia", "Desactivar Power Throttling (EcoQoS)",
      "Impide que Windows ralentice procesos en segundo plano para ahorrar energía (útil con streaming/OBS + juego).",
      3, "medio", "baja",
      [reg(r"HKLM\SYSTEM\CurrentControlSet\Control\Power\PowerThrottling", "PowerThrottlingOff", 1)],
      laptop="skip", reboot=True),
    T("pcie_aspm_off", "energia", "Sin ahorro de energía en PCIe ni en discos (enchufado)",
      "Apaga el reposo del bus PCI Express (ASPM), que duerme la gráfica, el SSD NVMe y la tarjeta de red cuando están inactivos, y evita que Windows apague los discos. Quita la espera al despertarlos y es un arreglo conocido para cuelgues tipo 'la GPU se cayó del bus'. No sube los FPS medios. Solo modo enchufado.",
      2, "bajo", "calidad",
      [pwr("sub_pciexpress aspm", "ac", 0, "1"),
       pwr("sub_disk diskidle", "ac", 0, "1200")],
      warning="El PC gasta unos pocos vatios más en reposo.",
      sources=["https://forums.developer.nvidia.com/t/pcie-errors-after-enabling-aspm-power-saving-gpu-has-fallen-off-the-bus/257440",
               "https://learn.microsoft.com/en-us/windows-hardware/customize/power-settings/pci-express-settings-link-state-power-management"]),
    T("hibernation_off", "energia", "Desactivar hibernación e Inicio rápido",
      "Libera varios GB del disco (hiberfil.sys) y hace que 'Apagar' sea un apagado completo (evita problemas de drivers acumulados).",
      2, "bajo", "calidad",
      # 'ninguno' = el valor no existía (equipos sin hibernación): al revertir se deja igual, aunque
      # Windows no deje volver a activarla. Copias antiguas sin ese dato se tratan como '1'.
      [ps("powercfg /h off",
          r"$p='{prev}'; if ($p -eq '0') { return }; $o=cmd /c 'powercfg /h on 2>&1'; "
          r"if ($p -eq 'ninguno') { Remove-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Power' HibernateEnabled -EA SilentlyContinue } "
          r"elseif ($LASTEXITCODE -ne 0) { throw ($o -join ' ') }",
          "(Get-ItemProperty 'HKLM:\\SYSTEM\\CurrentControlSet\\Control\\Power').HibernateEnabled -eq 0",
          read=r"$v=(Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Power' -EA SilentlyContinue).HibernateEnabled; if ($null -eq $v) { 'ninguno' } else { [string]$v }",
          prev_default="1")],
      laptop="skip"),

    # ───────── Rendimiento ─────────
    T("visual_fx", "rendimiento", "Efectos visuales en modo rendimiento",
      "Quita animaciones, sombras y transiciones (mantiene el suavizado de fuentes). Se nota sobre todo en PCs y portátiles modestos. Parte del cambio se aplica al cerrar sesión o reiniciar.",
      2, "bajo", "calidad",
      [reg(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\VisualEffects", "VisualFXSetting", 3),
       reg(r"HKCU\Control Panel\Desktop", "UserPreferencesMask", "9012038010000000", "binary"),
       reg(r"HKCU\Control Panel\Desktop\WindowMetrics", "MinAnimate", "0", "string"),
       reg(ADV, "TaskbarAnimations", 0), reg(ADV, "ListviewAlphaSelect", 0), reg(ADV, "ListviewShadow", 0),
       reg(r"HKCU\Software\Microsoft\Windows\DWM", "EnableAeroPeek", 0)],
      restart_explorer=True),
    T("transparency_off", "rendimiento", "Desactivar transparencias",
      "Quita los efectos de transparencia/acrílico de la barra de tareas y menús.",
      2, "bajo", "calidad",
      [reg(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "EnableTransparency", 0)]),
    T("menu_delay", "rendimiento", "Menús más rápidos",
      "Reduce el retardo al abrir submenús de 400 ms a 100 ms.",
      1, "bajo", "calidad",
      [reg(r"HKCU\Control Panel\Desktop", "MenuShowDelay", "100", "string")],
      live=["menu"]),
    T("startup_delay_off", "rendimiento", "Quitar retardo de programas de inicio",
      "Windows espera unos segundos antes de lanzar los programas de inicio; esto lo elimina.",
      1, "bajo", "calidad",
      [reg(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize", "StartupDelayInMSec", 0),
       reg(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize", "WaitForIdleState", 0)]),
    T("bg_apps_off", "rendimiento", "Bloquear apps de la Tienda en segundo plano",
      "Impide que las apps de Microsoft Store se ejecuten en segundo plano (menos RAM y CPU ocupadas).",
      2, "bajo", "baja",
      [reg(r"HKCU\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications", "GlobalUserDisabled", 1),
       reg(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Search", "BackgroundAppGlobalToggle", 0)],
      warning="Las apps de la Tienda (p. ej. WhatsApp de la Store) dejarán de mostrar notificaciones con la app cerrada."),
    T("last_access_off", "rendimiento", "No registrar la última fecha de acceso (NTFS)",
      "Evita una escritura extra en disco cada vez que se lee un archivo.",
      2, "bajo", "baja",
      [reg(r"HKLM\SYSTEM\CurrentControlSet\Control\FileSystem", "NtfsDisableLastAccessUpdate", 2147483649)]),
    T("ntfs_8dot3_off", "rendimiento", "No crear nombres cortos 8.3 (NTFS)",
      "Windows crea un segundo nombre estilo MS-DOS (PROGRA~1) por cada archivo nuevo. Microsoft recomienda desactivarlo: acelera las carpetas con muchos archivos (cachés de juegos, shaders, descargas).",
      2, "bajo", "baja",
      [reg(r"HKLM\SYSTEM\CurrentControlSet\Control\FileSystem", "NtfsDisable8dot3NameCreation", 1)],
      warning="Solo afecta a archivos nuevos. Algún instalador muy antiguo (de los 90) podría necesitarlo.",
      sources=["https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/fsutil-8dot3name"]),
    T("folder_discovery_off", "rendimiento", "Carpetas grandes abren al instante (sin 'Trabajando en ello…')",
      "El Explorador analiza el contenido de cada carpeta para decidir cómo mostrarla (fotos, música…). En carpetas grandes como Descargas eso causa la barra verde de 'Trabajando en ello'. Con esto todas se abren como carpeta general. Solo afecta a carpetas que aún no tienen vista guardada.",
      1, "bajo", "calidad",
      [reg(r"HKCU\Software\Classes\Local Settings\Software\Microsoft\Windows\Shell\Bags\AllFolders\Shell", "FolderType", "NotSpecified", "string")],
      restart_explorer=True,
      sources=["https://www.winhelponline.com/blog/file-explorer-slow-working-green-progress-bar-foldertype/",
               "https://www.windowslatest.com/2024/03/04/windows-11-can-open-big-folders-in-file-explorer-faster-if-you-turn-off-folder-discovery/"]),
    T("search_index_off", "rendimiento", "Desactivar indexación de Windows Search",
      "Detiene el indexador que lee el disco en segundo plano.",
      3, "medio", "baja",
      [svc("WSearch", "disabled")],
      warning="La búsqueda del menú Inicio y de Outlook será más lenta."),
    T("sysmain_off", "rendimiento", "Desactivar SysMain (Superfetch)",
      "Precarga de apps en RAM. En SSD apenas aporta y genera actividad en segundo plano.",
      3, "medio", "baja",
      [svc("SysMain", "disabled")],
      requires="ssd",
      warning="No lo apliques si Windows está instalado en un disco duro mecánico (HDD)."),

    # ───────── Privacidad / segundo plano ─────────
    T("telemetry_off", "privacidad", "Reducir telemetría de Windows",
      "Desactiva el servicio de telemetría (DiagTrack), el ID de publicidad y las experiencias personalizadas.",
      1, "bajo", "baja",
      [reg(r"HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection", "AllowTelemetry", 0),
       reg(r"HKLM\SOFTWARE\Policies\Microsoft\Windows\DataCollection", "DoNotShowFeedbackNotifications", 1),
       svc("DiagTrack", "disabled"), svc("dmwappushservice", "disabled"),
       reg(r"HKCU\Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", 0),
       reg(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Privacy", "TailoredExperiencesWithDiagnosticDataEnabled", 0)],
      sources=["https://github.com/ChrisTitusTech/winutil"]),
    T("activity_off", "privacidad", "Desactivar historial de actividad",
      "Windows deja de registrar y subir tu actividad (no afecta al historial del portapapeles).",
      1, "bajo", "baja",
      [reg(r"HKLM\SOFTWARE\Policies\Microsoft\Windows\System", "EnableActivityFeed", 0),
       reg(r"HKLM\SOFTWARE\Policies\Microsoft\Windows\System", "PublishUserActivities", 0),
       reg(r"HKLM\SOFTWARE\Policies\Microsoft\Windows\System", "UploadUserActivities", 0)]),
    T("ads_off", "privacidad", "Sin anuncios, sugerencias ni apps promocionadas",
      "Evita que Windows instale apps patrocinadas (Candy Crush, etc.) y muestre 'consejos' y sugerencias.",
      1, "bajo", "calidad",
      [reg(r"HKLM\SOFTWARE\Policies\Microsoft\Windows\CloudContent", "DisableWindowsConsumerFeatures", 1),
       reg(CDM, "SilentInstalledAppsEnabled", 0), reg(CDM, "SystemPaneSuggestionsEnabled", 0),
       reg(CDM, "SoftLandingEnabled", 0), reg(CDM, "SubscribedContent-338388Enabled", 0),
       reg(CDM, "SubscribedContent-338389Enabled", 0), reg(CDM, "SubscribedContent-353694Enabled", 0),
       reg(CDM, "SubscribedContent-353696Enabled", 0)]),
    T("web_search_off", "privacidad", "Quitar resultados de Bing del menú Inicio",
      "La búsqueda del Inicio solo busca en tu PC: más rápida y sin enviar lo que escribes.",
      1, "bajo", "calidad",
      [reg(r"HKCU\Software\Policies\Microsoft\Windows\Explorer", "DisableSearchBoxSuggestions", 1)],
      restart_explorer=True),
    T("delivery_opt_off", "privacidad", "Desactivar Optimización de distribución (P2P)",
      "Windows deja de subir actualizaciones a otros PCs por internet usando tu conexión.",
      2, "bajo", "baja",
      [reg(r"HKLM\SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", "DODownloadMode", 0)]),
    T("copilot_off", "privacidad", "Desactivar Copilot y Recall",
      "Apaga la captura de pantallas de Recall (IA) y el Copilot integrado de Windows. La app nueva de Copilot de la Tienda no hace caso a esta opción: si no la usas, quítala en Herramientas → Apps preinstaladas.",
      2, "bajo", "calidad",
      [reg(r"HKCU\Software\Policies\Microsoft\Windows\WindowsCopilot", "TurnOffWindowsCopilot", 1),
       reg(r"HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsAI", "DisableAIDataAnalysis", 1),
       reg(r"HKCU\Software\Policies\Microsoft\Windows\WindowsAI", "DisableAIDataAnalysis", 1)],
      min_build=22000),
    T("widgets_off", "privacidad", "Desactivar Widgets / Noticias e intereses",
      "Elimina el panel de widgets, que mantiene procesos de navegador (WebView2) abiertos. Si Windows bloquea la directiva en tu PC, al menos quita el botón de la barra de tareas para que no se cargue.",
      2, "bajo", "baja",
      [reg(r"HKLM\SOFTWARE\Policies\Microsoft\Dsh", "AllowNewsAndInterests", 0),
       reg(r"HKLM\SOFTWARE\Policies\Microsoft\Windows\Windows Feeds", "EnableFeeds", 0),
       reg(ADV, "TaskbarDa", 0)],
      restart_explorer=True, any=True,
      sources=["https://learn.microsoft.com/windows/client-management/mdm/policy-csp-newsandinterests"]),
    T("wer_off", "privacidad", "Desactivar Informe de errores de Windows",
      "No genera ni envía informes cuando una app se cierra inesperadamente.",
      2, "bajo", "baja",
      [reg(r"HKLM\SOFTWARE\Microsoft\Windows\Windows Error Reporting", "Disabled", 1),
       svc("WerSvc", "disabled")]),

    T("telemetry_tasks_off", "privacidad", "Desactivar tareas programadas de telemetría",
      "Apaga las tareas que recogen y suben datos de uso: el 'Compatibility Appraiser' (CompatTelRunner, conocido por picos de CPU y disco), el Programa de mejora de la experiencia y los diagnósticos de disco y de opiniones.",
      1, "bajo", "baja",
      [tasks_action(TASKS_PS)],
      sources=["https://learn.microsoft.com/en-us/windows/privacy/manage-connections-from-windows-operating-system-components-to-microsoft-services",
               "https://github.com/ChrisTitusTech/winutil"]),
    T("more_tasks_off", "privacidad", "Desactivar más tareas en segundo plano",
      "Apaga tareas que se despiertan solas y gastan CPU o disco: otro inventario de apps (vuelve a lanzar CompatTelRunner), la cola de informes de error, las de Mapas, la prueba WinSAT del mantenimiento y el diagnóstico de energía (una traza de 60 segundos).",
      2, "bajo", "baja",
      [tasks_action(MORE_TASKS_PS)]),
    T("nags_off", "privacidad", "Sin avisos de 'termina de configurar Windows'",
      "Quita la pantalla de 'Saquemos aún más partido a Windows' tras las actualizaciones, la bienvenida de novedades, los avisos de la cuenta Microsoft y las recomendaciones de apps en el menú Inicio.",
      1, "bajo", "calidad",
      [reg(r"HKCU\Software\Microsoft\Windows\CurrentVersion\UserProfileEngagement", "ScoobeSystemSettingEnabled", 0),
       reg(CDM, "SubscribedContent-310093Enabled", 0),
       reg(ADV, "Start_IrisRecommendations", 0),
       reg(ADV, "Start_AccountNotifications", 0)],
      restart_explorer=True,
      sources=["https://www.elevenforum.com/t/enable-or-disable-suggest-ways-to-get-the-most-out-of-windows-and-finish-setting-up-this-device-in-windows-11.4212/"]),
    T("input_collection_off", "privacidad", "No enviar lo que escribes ni tus opiniones",
      "Windows deja de recoger muestras de lo que tecleas y escribes a mano para 'personalizar' el teclado, y deja de pedirte opiniones.",
      1, "bajo", "calidad",
      [reg(r"HKCU\Software\Microsoft\InputPersonalization", "RestrictImplicitTextCollection", 1),
       reg(r"HKCU\Software\Microsoft\InputPersonalization", "RestrictImplicitInkCollection", 1),
       reg(r"HKCU\Software\Microsoft\InputPersonalization\TrainedDataStore", "HarvestContacts", 0),
       reg(r"HKCU\Software\Microsoft\Siuf\Rules", "NumberOfSIUFInPeriod", 0)]),
    T("ms_apps_telemetry_off", "privacidad", "Sin telemetría de Office, PowerShell y .NET",
      "Office deja de enviar datos de uso y PowerShell 7 y las herramientas de .NET dejan de mandar estadísticas. No cambia cómo funcionan.",
      1, "bajo", "baja",
      [reg(r"HKCU\Software\Policies\Microsoft\office\16.0\common\clienttelemetry", "SendTelemetry", 3),
       reg(r"HKCU\Software\Policies\Microsoft\office\common\clienttelemetry", "DisableTelemetry", 1),
       reg(r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment", "POWERSHELL_TELEMETRY_OPTOUT", "1", kind="string"),
       reg(r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Environment", "DOTNET_CLI_TELEMETRY_OPTOUT", "1", kind="string")],
      sources=["https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_telemetry",
               "https://learn.microsoft.com/en-us/dotnet/core/tools/telemetry"]),
    T("location_off", "privacidad", "Desactivar la ubicación",
      "Ninguna app ni Windows puede saber dónde estás.",
      2, "bajo", "calidad",
      [reg(r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\location", "Value", "Deny", kind="string")],
      warning="El Tiempo, Mapas y 'Buscar mi dispositivo' no podrán usar tu ubicación."),
    T("edge_debloat", "privacidad", "Edge sin barra lateral, compras ni recomendaciones",
      "Quita de Edge la barra lateral con Copilot, el asistente de compras, Microsoft Rewards, las recomendaciones y la bienvenida, y le impide enviar datos de navegación para personalizar anuncios.",
      2, "bajo", "calidad",
      [reg(r"HKLM\SOFTWARE\Policies\Microsoft\Edge", n, v) for n, v in [
          ("HubsSidebarEnabled", 0), ("EdgeShoppingAssistantEnabled", 0), ("ShowMicrosoftRewards", 0),
          ("ShowRecommendationsEnabled", 0), ("SpotlightExperiencesAndRecommendationsEnabled", 0),
          ("PersonalizationReportingEnabled", 0), ("HideFirstRunExperience", 1), ("UserFeedbackAllowed", 0)]],
      warning="Edge mostrará 'Tu organización administra el explorador': es normal, así se aplican estos ajustes.",
      sources=["https://learn.microsoft.com/en-us/deployedge/microsoft-edge-policies"]),
    T("edge_bg_off", "privacidad", "Edge no se queda abierto en segundo plano",
      "Por defecto Edge deja procesos abiertos al arrancar Windows ('Aumento de inicio') y al cerrarlo. Esto los quita: menos RAM y CPU ocupadas aunque no uses Edge.",
      1, "bajo", "baja",
      [reg(r"HKLM\SOFTWARE\Policies\Microsoft\Edge", "StartupBoostEnabled", 0),
       reg(r"HKLM\SOFTWARE\Policies\Microsoft\Edge", "BackgroundModeEnabled", 0)],
      warning="Si usas Edge a diario, tardará un segundo más en abrirse.",
      sources=["https://learn.microsoft.com/en-us/deployedge/microsoft-edge-policies#startupboostenabled",
               "https://learn.microsoft.com/en-us/deployedge/microsoft-edge-policies#backgroundmodeenabled"]),

    # ───────── Servicios ─────────
    T("services_trim", "servicios", "Servicios innecesarios a 'Manual'",
      "Mapas sin conexión, seguimiento de vínculos, modo demo de tiendas, fax y registro remoto pasan a manual/desactivado. Arrancan solos si algo los necesita.",
      2, "bajo", "baja",
      [svc("MapsBroker", "manual"), svc("TrkWks", "manual"), svc("RetailDemo", "disabled"),
       svc("Fax", "manual"), svc("WMPNetworkSvc", "manual"), svc("RemoteRegistry", "disabled")]),
    T("services_trim_more", "servicios", "Más servicios de Windows a 'Manual'",
      "Recolector de diagnósticos, control parental, programa Insider, pagos NFC, enlace con el teléfono, asistente de compatibilidad y actualizadores de Edge pasan a manual. Siguen arrancando solos si algo los pide.",
      2, "bajo", "baja",
      [svc("diagnosticshub.standardcollector.service", "manual"), svc("WpcMonSvc", "manual"),
       svc("wisvc", "manual"), svc("SEMgrSvc", "manual"), svc("PhoneSvc", "manual"),
       svc("PcaSvc", "manual"), svc("edgeupdate", "manual"), svc("edgeupdatem", "manual")],
      sources=["https://github.com/ChrisTitusTech/winutil"]),
    T("svchost_split", "servicios", "Agrupar procesos svchost",
      "Con mucha RAM, Windows separa cada servicio en su propio svchost.exe. Agruparlos reduce el número de procesos.",
      3, "bajo", "baja",
      [ps("$kb=[int]((Get-CimInstance Win32_PhysicalMemory | Measure-Object Capacity -Sum).Sum/1KB); Set-ItemProperty 'HKLM:\\SYSTEM\\CurrentControlSet\\Control' SvcHostSplitThresholdInKB $kb -Type DWord",
          "Set-ItemProperty 'HKLM:\\SYSTEM\\CurrentControlSet\\Control' SvcHostSplitThresholdInKB {prev} -Type DWord",
          "(Get-ItemProperty 'HKLM:\\SYSTEM\\CurrentControlSet\\Control').SvcHostSplitThresholdInKB -ge [int]((Get-CimInstance Win32_PhysicalMemory | Measure-Object Capacity -Sum).Sum/1KB)",
          read="(Get-ItemProperty 'HKLM:\\SYSTEM\\CurrentControlSet\\Control').SvcHostSplitThresholdInKB",
          prev_default="3670016")],
      reboot=True),
    T("spooler_off", "servicios", "Desactivar impresión (si no tienes impresora)",
      "Detiene y desactiva la cola de impresión y las notificaciones de impresora. Libera un servicio que siempre está en marcha y cierra una vía habitual de ataques (PrintNightmare).",
      0, "medio", "baja",
      [svc("Spooler", "disabled"), svc("PrintNotify", "disabled")],
      warning="No podrás imprimir ni guardar como PDF con 'Microsoft Print to PDF' hasta revertirlo."),
    T("services_trim_extra", "servicios", "Servicios de dispositivos y ubicación a 'Manual'",
      "Dispositivos conectados (CDP), geolocalización, Cartera de Windows y el antiguo AllJoyn dejan de arrancar con Windows. Arrancan solos cuando una app los pide.",
      2, "bajo", "baja",
      [svc("CDPSvc", "manual"), svc("lfsvc", "manual"), svc("WalletService", "manual"),
       svc("AJRouter", "disabled")],
      sources=["https://github.com/ChrisTitusTech/winutil"]),
    T("xbox_services_off", "servicios", "Desactivar servicios de Xbox (si no usas Xbox ni Game Pass)",
      "Desactiva el inicio de sesión de Xbox Live, el guardado en la nube de Xbox, la red de Xbox y los accesorios de Xbox. Normalmente no se ejecutan solos: esto evita que se activen.",
      0, "medio", "baja",
      [svc("XblAuthManager", "disabled"), svc("XblGameSave", "disabled"),
       svc("XboxNetApiSvc", "disabled"), svc("XboxGipSvc", "disabled")],
      warning="Game Pass, la app Xbox, los guardados en la nube de juegos de Microsoft y la configuración de mandos Xbox dejarán de funcionar hasta revertirlo."),

    T("file_sharing_off", "servicios", "Desactivar compartir archivos (si no compartes carpetas)",
      "Desactiva el servicio Servidor (LanmanServer), que se ejecuta siempre para que otros equipos de tu red entren a tus carpetas e impresoras compartidas. Si no compartes nada, no hace falta. Tú sigues pudiendo entrar a carpetas de otros equipos.",
      0, "medio", "baja",
      [svc("LanmanServer", "disabled")],
      reboot=True,
      warning="Nadie podrá abrir carpetas ni impresoras compartidas desde este PC hasta revertirlo."),

    # ───────── Red ─────────
    T("dns_cloudflare", "red", "DNS rápido (Cloudflare 1.1.1.1)",
      "Cambia el DNS de tus adaptadores activos a Cloudflare. Puede acelerar la carga de webs y launchers; no cambia el ping en partida.",
      0, "bajo", "calidad",
      [ps("Get-NetAdapter -Physical | Where-Object { $_.Status -eq 'Up' -and (Get-DnsClientServerAddress -InterfaceIndex $_.ifIndex -EA SilentlyContinue) } | ForEach-Object { Set-DnsClientServerAddress -InterfaceIndex $_.ifIndex -ServerAddresses ('1.1.1.1','1.0.0.1') }",
          "$s='{prev}'; $m=@{}; foreach($e in ($s -split ';')){ $f=$e -split '=',2; if($f.Count -eq 2){ $m[$f[0]]=$f[1] } }; "
          "Get-NetAdapter -Physical | Where-Object { Get-DnsClientServerAddress -InterfaceIndex $_.ifIndex -EA SilentlyContinue } | ForEach-Object { $d=$m[[string]$_.InterfaceGuid]; "
          "if ($d) { Set-DnsClientServerAddress -InterfaceIndex $_.ifIndex -ServerAddresses ($d -split '[ ,]+' | Where-Object { $_ }) } "
          "else { Set-DnsClientServerAddress -InterfaceIndex $_.ifIndex -ResetServerAddresses } }",
          "[bool](Get-DnsClientServerAddress -AddressFamily IPv4 | Where-Object { $_.ServerAddresses -contains '1.1.1.1' })",
          read="(Get-NetAdapter -Physical | ForEach-Object { [string]$_.InterfaceGuid + '=' + "
               "[string](Get-ItemProperty ('HKLM:\\SYSTEM\\CurrentControlSet\\Services\\Tcpip\\Parameters\\Interfaces\\' + $_.InterfaceGuid) -EA SilentlyContinue).NameServer }) -join ';'")],
      warning="Al revertir, cada adaptador vuelve al DNS que tenía (el tuyo fijo o el automático del router)."),

    T("nic_power_off", "red", "Tarjeta de red sin ahorro de energía",
      "Desactiva Green Ethernet, Energy-Efficient Ethernet, Gigabit Lite y el modo de ahorro de la tarjeta de red. Con ellos la conexión entra en reposo y al despertar da picos de ping, y Gigabit Lite puede limitar la velocidad. Solo cambia lo que tu tarjeta tenga.",
      2, "bajo", "calidad",
      [nic_ps(NIC_SAVE)],
      warning="La conexión se corta 2–3 segundos al aplicarlo y al revertirlo.",
      sources=["https://www.dell.com/support/kbdoc/en-us/000134483/",
               "https://stealthoptional.com/article/gigabit-lite-what-should-you-enable-disable-it"]),
    T("nic_irq_mod_off", "red", "Sin moderación de interrupciones en la tarjeta de red",
      "La tarjeta avisa al procesador de cada paquete en cuanto llega, en vez de agruparlos. Intel lo recomienda cuando importa la latencia. La mejora es de décimas de milisegundo: no esperes ver menos ping, pero los paquetes del juego se procesan antes.",
      3, "bajo", "baja",
      [nic_ps(["*InterruptModeration"])],
      warning="Usa algo más de CPU con descargas grandes. La conexión se corta 2–3 segundos al aplicarlo.",
      sources=["https://edc.intel.com/content/www/us/en/design/products/ethernet/adapters-and-devices-user-guide/interrupt-moderation-rate"]),

    # ───────── Estabilidad ─────────
    T("trim_on", "estabilidad", "TRIM activado para SSD",
      "Garantiza que Windows avise al SSD de los bloques borrados. Sin TRIM el SSD se vuelve más lento y se desgasta antes. Es el valor por defecto, pero algunos programas lo apagan.",
      1, "bajo", "alta",
      [reg(r"HKLM\SYSTEM\CurrentControlSet\Control\FileSystem", "DisableDeleteNotification", 0)],
      sources=["https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/fsutil-behavior"]),
    T("wu_no_auto_reboot", "estabilidad", "Windows Update no reinicia el PC solo",
      "Pide a Windows Update que no reinicie el PC mientras hay una sesión abierta. En Windows Home y Pro, Windows puede no respetarlo siempre: configura también tus 'Horas activas' en Windows Update para ir sobre seguro.",
      1, "bajo", "calidad",
      [reg(r"HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU", "NoAutoRebootWithLoggedOnUsers", 1)],
      sources=["https://learn.microsoft.com/en-us/windows/deployment/update/waas-restart"]),
    T("wu_drivers_off", "estabilidad", "Windows Update no cambia tus drivers",
      "Evita que Windows Update sustituya el driver de tu gráfica u otros por versiones genéricas o antiguas, una causa típica de pantallazos, tirones y juegos que dejan de abrir.",
      2, "bajo", "calidad",
      [reg(r"HKLM\SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate", "ExcludeWUDriversInQualityUpdate", 1)],
      warning="Actualiza tus drivers desde la sección Drivers de Optimaizer o desde la web del fabricante.",
      sources=["https://learn.microsoft.com/en-us/windows/client-management/mdm/policy-csp-update#excludewudriversinqualityupdate"]),
    T("fast_startup_off", "estabilidad", "Desactivar el Inicio rápido",
      "Con el Inicio rápido, 'Apagar' en realidad hiberna el núcleo de Windows y los drivers nunca se reinician del todo. Desactivarlo hace un arranque limpio cada vez: menos fallos raros acumulados y las actualizaciones se aplican bien.",
      2, "bajo", "calidad",
      [reg(r"HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Power", "HiberbootEnabled", 0)],
      warning="Encender el PC desde apagado tarda unos segundos más.",
      sources=["https://learn.microsoft.com/en-us/troubleshoot/windows-client/setup-upgrade-and-drivers/fast-startup-causes-system-hibernation-shutdown-fail"]),
    T("wake_timers_off", "estabilidad", "El PC no se enciende solo de madrugada",
      "Desactiva los temporizadores de reactivación: Windows ya no despierta el PC de la suspensión para mantenimiento o actualizaciones. Las tareas se hacen la próxima vez que lo uses.",
      1, "bajo", "calidad",
      [pwr("sub_sleep rtcwake", "ac", 0, "1"),
       pwr("sub_sleep rtcwake", "dc", 0, "2")]),
    T("usb_suspend_off", "estabilidad", "No dormir los puertos USB (enchufado)",
      "Windows apaga los USB que cree inactivos para ahorrar energía. Es la causa habitual de ratones, teclados o cascos que se desconectan un segundo. Solo cambia el modo enchufado.",
      2, "bajo", "calidad",
      [pwr(USB_SUB, "ac", 0, "1")]),

    # ───────── Seguridad vs rendimiento ─────────
    T("hvci_off", "seguridad", "Desactivar Integridad de memoria (HVCI / VBS)",
      "El ajuste con más impacto medido: entre 4% y 10% más FPS de media en juegos limitados por CPU, sobre todo en portátiles y PCs de marca que lo traen activado.",
      3, "alto", "alta",
      [reg(r"HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity", "Enabled", 0)],
      reboot=True, confirm=True,
      warning="Reduce la protección frente a malware de kernel. Algunos anticheats (Vanguard de Valorant, FACEIT) pueden exigirlo activado. Microsoft lo considera aceptable para jugar, pero tú decides.",
      sources=["https://www.tomshardware.com/news/windows-11-gaming-benchmarks-performance-vbs-hvci-security",
               "https://www.computerbase.de/2023-03/windows-11-vbs-hvci-spiele-benchmarks/",
               "https://www.ghacks.net/2022/10/07/microsoft-turn-off-security-features-to-improve-windows-11-gaming-performance/"]),
    T("vmp_off", "seguridad", "Desactivar Plataforma de máquina virtual",
      "Apaga la Plataforma de máquina virtual si no usas máquinas virtuales. Junto con HVCI completa la ganancia de VBS (~3% adicional en algunas pruebas). Si tienes Hyper-V, Sandbox o la integridad de memoria activos, el hipervisor sigue arrancando.",
      0, "alto", "media",
      [ps("Disable-WindowsOptionalFeature -Online -FeatureName VirtualMachinePlatform -NoRestart | Out-Null",
          "if ('{prev}' -ne 'Disabled') { Enable-WindowsOptionalFeature -Online -FeatureName VirtualMachinePlatform -NoRestart | Out-Null }",
          "(Get-WindowsOptionalFeature -Online -FeatureName VirtualMachinePlatform).State -eq 'Disabled'",
          read="[string](Get-WindowsOptionalFeature -Online -FeatureName VirtualMachinePlatform).State",
          prev_default="Enabled")],
      reboot=True, confirm=True,
      warning="Rompe WSL2, Docker, BlueStacks/emuladores Android basados en Hyper-V y máquinas virtuales.",
      sources=["https://digitaltrends.com/computing/are-windows-11-security-features-killing-gaming-performance"]),

    # ───────── Personalización ─────────
    T("dark_mode", "interfaz", "Modo oscuro", "Tema oscuro para Windows y las apps.", 0, "bajo", "calidad",
      [reg(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "AppsUseLightTheme", 0),
       reg(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "SystemUsesLightTheme", 0)]),
    T("show_ext", "interfaz", "Mostrar extensiones de archivo",
      "Ves '.exe', '.pdf', etc. Ayuda a detectar archivos maliciosos disfrazados.", 0, "bajo", "calidad",
      [reg(ADV, "HideFileExt", 0)], restart_explorer=True),
    T("show_hidden", "interfaz", "Mostrar archivos ocultos", "Muestra carpetas como AppData.", 0, "bajo", "calidad",
      [reg(ADV, "Hidden", 1)], restart_explorer=True),
    T("classic_menu", "interfaz", "Menú contextual clásico (Windows 11)",
      "Clic derecho muestra todas las opciones sin tener que pulsar 'Mostrar más opciones'.", 0, "bajo", "calidad",
      [reg(r"HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32", "", "", "string")],
      min_build=22000, restart_explorer=True),
    T("taskbar_left", "interfaz", "Barra de tareas alineada a la izquierda",
      "Coloca el botón Inicio en la esquina como en Windows 10.", 0, "bajo", "calidad",
      [reg(ADV, "TaskbarAl", 0)], min_build=22000),
    T("end_task", "interfaz", "'Finalizar tarea' en la barra de tareas",
      "Clic derecho en un programa de la barra → Finalizar tarea. Ideal para juegos congelados.", 0, "bajo", "calidad",
      [reg(ADV + r"\TaskbarDeveloperSettings", "TaskbarEndTask", 1)], min_build=22631),
    T("explorer_this_pc", "interfaz", "El Explorador abre en 'Este equipo'",
      "En lugar de Inicio/Acceso rápido.", 0, "bajo", "calidad", [reg(ADV, "LaunchTo", 1)]),
    T("clock_seconds", "interfaz", "Segundos en el reloj de la barra", "Muestra los segundos en el reloj.",
      0, "bajo", "calidad", [reg(ADV, "ShowSecondsInSystemClock", 1)], restart_explorer=True),
    T("lockscreen_tips_off", "interfaz", "Pantalla de bloqueo sin anuncios",
      "Quita 'datos curiosos' y sugerencias de la pantalla de bloqueo.", 0, "bajo", "calidad",
      [reg(CDM, "RotatingLockScreenOverlayEnabled", 0), reg(CDM, "SubscribedContent-338387Enabled", 0)]),
]

ids = [t["id"] for t in tweaks]
assert len(ids) == len(set(ids)), "IDs duplicados"

# ───────── Inglés (Fase 7): tools/catalog_en.py ─────────
# Cada texto en español lleva su versión *_en justo al lado. Si falta alguna, o sobra una que ya no
# corresponde a nada, no se genera el catálogo.
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from catalog_en import CATEGORIES_EN, TWEAKS_EN

def with_en(d, en):
    """Copia de d con cada campo traducido seguido de su campo _en."""
    r = {}
    for k, v in d.items():
        r[k] = v
        if k in en:
            r[k + "_en"] = en[k]
    return r

errs = []
cat_ids = [c["id"] for c in categories]
errs += [f"categoría '{c}' sin inglés" for c in cat_ids if not str(CATEGORIES_EN.get(c, "")).strip()]
errs += [f"inglés de una categoría que no existe: '{c}'" for c in CATEGORIES_EN if c not in cat_ids]
for t in tweaks:
    en = TWEAKS_EN.get(t["id"])
    if en is None:
        errs.append(f"ajuste '{t['id']}' sin inglés")
        continue
    for f in ("name", "description"):
        if not str(en.get(f, "")).strip():
            errs.append(f"ajuste '{t['id']}': falta {f}_en")
    if t.get("warning", "").strip() and not str(en.get("warning", "")).strip():
        errs.append(f"ajuste '{t['id']}': tiene warning pero falta warning_en")
    if en.get("warning") and not t.get("warning", "").strip():
        errs.append(f"ajuste '{t['id']}': warning_en sin warning en español")
    extra = set(en) - {"name", "description", "warning"}
    if extra:
        errs.append(f"ajuste '{t['id']}': campos desconocidos {sorted(extra)}")
errs += [f"inglés de un ajuste que no existe: '{i}'" for i in TWEAKS_EN if i not in ids]
if errs:
    raise SystemExit("Faltan o sobran textos en inglés (tools/catalog_en.py):\n  " + "\n  ".join(errs))

categories = [with_en(c, {"name": CATEGORIES_EN[c["id"]]}) for c in categories]
tweaks = [with_en(t, TWEAKS_EN[t["id"]]) for t in tweaks]

out = {"categories": categories, "tweaks": tweaks}
rendered = json.dumps(out, ensure_ascii=False, indent=1)
args = sys.argv[1:]
check_only = "--check" in args
paths = [a for a in args if a != "--check"]
default_path = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "src-tauri", "catalog", "tweaks.json")
target = paths[0] if paths else default_path

if check_only:
    try:
        with open(target, "r", encoding="utf-8") as f:
            current = f.read()
    except FileNotFoundError:
        raise SystemExit(f"Falta el catálogo: {target}")
    if current != rendered:
        raise SystemExit(f"{target} no coincide con tools/gen_catalog.py. Ejecuta: py tools/gen_catalog.py")
    print(f"Catálogo al día ({len(tweaks)} ajustes)")
else:
    with open(target, "w", encoding="utf-8", newline="\n") as f:
        f.write(rendered)
    print(len(tweaks), "ajustes")
