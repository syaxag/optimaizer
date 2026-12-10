"""Textos en inglés del catálogo de ajustes (Fase 7). gen_catalog.py los mezcla al escribir tweaks.json.

Clave: id de la categoría o del ajuste. Cada ajuste lleva "name" y "description", y "warning" si el
español tiene aviso. Glosario: docs/GLOSARIO-EN.md. Si falta algo, gen_catalog.py se niega a generar.
"""

CATEGORIES_EN = {
    "juegos": "Games",
    "energia": "Power & CPU",
    "rendimiento": "System performance",
    "privacidad": "Privacy & background processes",
    "servicios": "Services",
    "red": "Network",
    "estabilidad": "Stability",
    "seguridad": "Performance vs. security",
    "interfaz": "Windows personalization",
}

TWEAKS_EN = {
    # ───────── Juegos ─────────
    "game_dvr_off": {
        "name": "Turn off background recording (Game DVR)",
        "description": "Stops the Xbox Game Bar from recording/capturing in the background while you play. The Game Bar (Win+G) keeps working.",
    },
    "game_mode_on": {
        "name": "Windows Game Mode on",
        "description": "Makes sure Game Mode is on (it is the Windows default). It usually improves your minimum FPS (1% lows) when there are programs running in the background.",
    },
    "windowed_opt": {
        "name": "Optimizations for windowed games",
        "description": "Uses the 'flip' model in DirectX 10/11 games running windowed or borderless windowed: less latency, and it allows VRR/G-Sync.",
    },
    "hags_on": {
        "name": "Hardware-accelerated GPU scheduling (HAGS)",
        "description": "Required for DLSS Frame Generation. It is almost neutral for average FPS; it slightly improves your minimum FPS on modern GPUs.",
        "warning": "On older GPUs (GTX 10xx or earlier) it may perform slightly worse. If you notice stutters, revert it.",
    },
    "sticky_keys_off": {
        "name": "No Sticky Keys prompt when you press Shift 5 times",
        "description": "Stops the Sticky Keys window from popping up in the middle of a match.",
    },
    "mouse_accel_off": {
        "name": "Turn off mouse acceleration",
        "description": "Turns off 'Enhance pointer precision' so movement is 1:1 (consistent aim outside games that use raw input).",
    },
    "gamebar_button_off": {
        "name": "The controller's Xbox button doesn't open the Game Bar",
        "description": "Stops the Game Bar from popping up over your game when you press the controller's center button (also with PlayStation controllers through Steam). The Game Bar still opens with Win+G.",
    },
    "keyboard_fast": {
        "name": "Faster key repeat",
        "description": "Lowers the delay before a held key starts repeating to the Windows minimum (250 ms instead of 500 ms), with the repeat rate at maximum. You notice it when typing and in menus.",
    },
    "mmcss_games": {
        "name": "Multimedia priority (MMCSS) for games",
        "description": "Raises the GPU and CPU priority that Windows gives to tasks registered as games.",
    },
    "priority_sep": {
        "name": "Priority to the foreground program (Win32PrioritySeparation)",
        "description": "Gives shorter, variable CPU time slices that favor the active window (value 0x26). Experimental: no solid benchmarks.",
    },
    "mpo_off": {
        "name": "Turn off Multiplane Overlay (MPO)",
        "description": "Only as a fix: it solves flickering and stutters on some NVIDIA/AMD PCs with multiple monitors. It doesn't increase FPS.",
        "warning": "Apply it only if you have flickering or stutter on the desktop/browser.",
    },
    "fso_off": {
        "name": "Turn off fullscreen optimizations (global)",
        "description": "Forces classic exclusive fullscreen. Mixed results: it helps in some older games and makes others worse.",
    },

    # ───────── Energía ─────────
    "power_ultimate": {
        "name": "Ultimate Performance power plan",
        "description": "Creates and activates a plan based on 'Ultimate Performance' (no core parking, no aggressive power saving). Reduces micro-latencies.",
        "warning": "Increases power use and temperature at idle.",
    },
    "power_mode_best": {
        "name": "'Best performance' power mode (laptops)",
        "description": "Turns on 'Best performance' in the Windows power mode slider. It is the safe way to get more performance on laptops.",
        "warning": "On battery, battery life drops. Ideally, use it plugged in.",
    },
    "core_parking_off": {
        "name": "Turn off core parking (AC power)",
        "description": "Keeps all CPU cores available in the current plan when you are plugged in.",
    },
    "power_throttling_off": {
        "name": "Turn off Power Throttling (EcoQoS)",
        "description": "Stops Windows from slowing down background processes to save power (useful with streaming/OBS + game).",
    },
    "pcie_aspm_off": {
        "name": "No power saving on PCIe or disks (plugged in)",
        "description": "Turns off PCI Express bus sleep (ASPM), which puts the graphics card, the NVMe SSD and the network card to sleep when they are idle, and stops Windows from turning off the disks. It removes the wait when they wake up and is a known fix for 'GPU has fallen off the bus' type crashes. It doesn't raise average FPS. Plugged-in mode only.",
        "warning": "The PC uses a few more watts at idle.",
    },
    "hibernation_off": {
        "name": "Turn off hibernation and Fast startup",
        "description": "Frees several GB of disk space (hiberfil.sys) and makes 'Shut down' a full shutdown (avoids accumulated driver problems).",
    },

    # ───────── Rendimiento ─────────
    "visual_fx": {
        "name": "Visual effects in performance mode",
        "description": "Removes animations, shadows and transitions (keeps font smoothing). Most noticeable on modest PCs and laptops. Part of the change applies when you sign out or restart.",
    },
    "transparency_off": {
        "name": "Turn off transparency effects",
        "description": "Removes the transparency/acrylic effects from the taskbar and menus.",
    },
    "menu_delay": {
        "name": "Faster menus",
        "description": "Cuts the delay when opening submenus from 400 ms to 100 ms.",
    },
    "startup_delay_off": {
        "name": "Remove the startup program delay",
        "description": "Windows waits a few seconds before launching startup programs; this removes that wait.",
    },
    "bg_apps_off": {
        "name": "Block Store apps in the background",
        "description": "Stops Microsoft Store apps from running in the background (less RAM and CPU in use).",
        "warning": "Store apps (e.g. WhatsApp from the Store) will stop showing notifications while the app is closed.",
    },
    "last_access_off": {
        "name": "Don't record the last access date (NTFS)",
        "description": "Avoids an extra disk write every time a file is read.",
    },
    "ntfs_8dot3_off": {
        "name": "Don't create 8.3 short names (NTFS)",
        "description": "Windows creates a second MS-DOS style name (PROGRA~1) for every new file. Microsoft recommends turning it off: it speeds up folders with many files (game caches, shaders, downloads).",
        "warning": "Only affects new files. A very old installer (from the 90s) might need it.",
    },
    "folder_discovery_off": {
        "name": "Large folders open instantly (no 'Working on it…')",
        "description": "File Explorer scans the contents of each folder to decide how to show it (pictures, music…). In large folders like Downloads, that causes the green 'Working on it…' bar. With this, all folders open as general folders. Only affects folders that don't have a saved view yet.",
    },
    "search_index_off": {
        "name": "Turn off Windows Search indexing",
        "description": "Stops the indexer that reads the disk in the background.",
        "warning": "Search in the Start menu and in Outlook will be slower.",
    },
    "sysmain_off": {
        "name": "Turn off SysMain (Superfetch)",
        "description": "Preloads apps into RAM. On an SSD it adds very little and creates background activity.",
        "warning": "Don't apply it if Windows is installed on a mechanical hard drive (HDD).",
    },

    # ───────── Privacidad / segundo plano ─────────
    "telemetry_off": {
        "name": "Reduce Windows telemetry",
        "description": "Turns off the telemetry service (DiagTrack), the advertising ID and tailored experiences.",
    },
    "activity_off": {
        "name": "Turn off activity history",
        "description": "Windows stops recording and uploading your activity (doesn't affect clipboard history).",
    },
    "ads_off": {
        "name": "No ads, suggestions or promoted apps",
        "description": "Stops Windows from installing sponsored apps (Candy Crush, etc.) and showing 'tips' and suggestions.",
    },
    "web_search_off": {
        "name": "Remove Bing results from the Start menu",
        "description": "Start menu search only searches your PC: faster, and it doesn't send what you type.",
    },
    "delivery_opt_off": {
        "name": "Turn off Delivery Optimization (P2P)",
        "description": "Windows stops uploading updates to other PCs over the internet using your connection.",
    },
    "copilot_off": {
        "name": "Turn off Copilot and Recall",
        "description": "Turns off Recall's screen captures (AI) and the Copilot built into Windows. The new Copilot app from the Store ignores this option: if you don't use it, remove it in Tools → Preinstalled apps.",
    },
    "widgets_off": {
        "name": "Turn off Widgets / News and interests",
        "description": "Removes the widgets panel, which keeps browser processes (WebView2) open. If Windows blocks the policy on your PC, it at least removes the taskbar button so the panel doesn't load.",
    },
    "wer_off": {
        "name": "Turn off Windows Error Reporting",
        "description": "Doesn't create or send reports when an app closes unexpectedly.",
    },
    "telemetry_tasks_off": {
        "name": "Turn off telemetry scheduled tasks",
        "description": "Turns off the tasks that collect and upload usage data: the 'Compatibility Appraiser' (CompatTelRunner, known for CPU and disk spikes), the Customer Experience Improvement Program, and the disk and feedback diagnostics.",
    },
    "more_tasks_off": {
        "name": "Turn off more background tasks",
        "description": "Turns off tasks that wake up on their own and use CPU or disk: another app inventory (it launches CompatTelRunner again), the error report queue, the Maps tasks, the WinSAT test from maintenance and the power diagnostics (a 60-second trace).",
    },
    "nags_off": {
        "name": "No 'finish setting up Windows' prompts",
        "description": "Removes the 'Let's make Windows even better' screen after updates, the what's-new welcome, the Microsoft account notifications and the app recommendations in the Start menu.",
    },
    "input_collection_off": {
        "name": "Don't send what you type or your feedback",
        "description": "Windows stops collecting samples of what you type and handwrite to 'personalize' the keyboard, and stops asking for your feedback.",
    },
    "ms_apps_telemetry_off": {
        "name": "No Office, PowerShell or .NET telemetry",
        "description": "Office stops sending usage data, and PowerShell 7 and the .NET tools stop sending statistics. It doesn't change how they work.",
    },
    "location_off": {
        "name": "Turn off location",
        "description": "Neither apps nor Windows can know where you are.",
        "warning": "Weather, Maps and 'Find my device' won't be able to use your location.",
    },
    "edge_debloat": {
        "name": "Edge without sidebar, shopping or recommendations",
        "description": "Removes the Copilot sidebar, the shopping assistant, Microsoft Rewards, the recommendations and the welcome screen from Edge, and stops it from sending browsing data to personalize ads.",
        "warning": "Edge will show 'Your browser is managed by your organization': that's normal, it's how these settings are applied.",
    },
    "edge_bg_off": {
        "name": "Edge doesn't stay open in the background",
        "description": "By default, Edge leaves processes open when Windows starts ('Startup boost') and after you close it. This removes them: less RAM and CPU in use even if you don't use Edge.",
        "warning": "If you use Edge every day, it will take a second longer to open.",
    },

    # ───────── Servicios ─────────
    "services_trim": {
        "name": "Unneeded services set to 'Manual'",
        "description": "Offline maps, link tracking, store demo mode, fax and remote registry are set to manual/disabled. They start on their own if something needs them.",
    },
    "services_trim_more": {
        "name": "More Windows services set to 'Manual'",
        "description": "Diagnostics collector, parental controls, the Insider program, NFC payments, phone link, compatibility assistant and Edge updaters are set to manual. They still start on their own if something asks for them.",
    },
    "svchost_split": {
        "name": "Group svchost processes",
        "description": "With a lot of RAM, Windows splits each service into its own svchost.exe. Grouping them reduces the number of processes.",
    },
    "spooler_off": {
        "name": "Turn off printing (if you don't have a printer)",
        "description": "Stops and disables the print spooler and printer notifications. It frees a service that is always running and closes a common attack path (PrintNightmare).",
        "warning": "You won't be able to print or save as PDF with 'Microsoft Print to PDF' until you revert it.",
    },
    "services_trim_extra": {
        "name": "Device and location services set to 'Manual'",
        "description": "Connected Devices (CDP), geolocation, Windows Wallet and the old AllJoyn no longer start with Windows. They start on their own when an app asks for them.",
    },
    "xbox_services_off": {
        "name": "Turn off Xbox services (if you don't use Xbox or Game Pass)",
        "description": "Turns off Xbox Live sign-in, Xbox cloud saves, Xbox networking and Xbox accessories. They don't usually run on their own: this stops them from being started.",
        "warning": "Game Pass, the Xbox app, cloud saves for Microsoft games and Xbox controller settings will stop working until you revert it.",
    },
    "file_sharing_off": {
        "name": "Turn off file sharing (if you don't share folders)",
        "description": "Turns off the Server service (LanmanServer), which always runs so other PCs on your network can access your shared folders and printers. If you don't share anything, you don't need it. You can still access folders on other PCs.",
        "warning": "No one will be able to open shared folders or printers from this PC until you revert it.",
    },

    # ───────── Red ─────────
    "dns_cloudflare": {
        "name": "Fast DNS (Cloudflare 1.1.1.1)",
        "description": "Changes the DNS of your active adapters to Cloudflare. It can speed up loading websites and launchers; it doesn't change your in-game ping.",
        "warning": "When you revert it, each adapter goes back to the DNS it had (your fixed one or the router's automatic one).",
    },
    "nic_power_off": {
        "name": "Network card without power saving",
        "description": "Turns off Green Ethernet, Energy-Efficient Ethernet, Gigabit Lite and the network card's power saving mode. With them on, the connection goes to sleep and causes ping spikes when it wakes up, and Gigabit Lite can limit the speed. It only changes what your card has.",
        "warning": "The connection drops for 2–3 seconds when you apply it and when you revert it.",
    },
    "nic_irq_mod_off": {
        "name": "No interrupt moderation on the network card",
        "description": "The card notifies the processor of each packet as soon as it arrives, instead of grouping them. Intel recommends it when latency matters. The improvement is tenths of a millisecond: don't expect to see lower ping, but game packets are processed sooner.",
        "warning": "Uses somewhat more CPU with large downloads. The connection drops for 2–3 seconds when you apply it.",
    },

    # ───────── Estabilidad ─────────
    "trim_on": {
        "name": "TRIM on for SSDs",
        "description": "Makes sure Windows tells the SSD about deleted blocks. Without TRIM, the SSD gets slower and wears out sooner. It's the default, but some programs turn it off.",
    },
    "wu_no_auto_reboot": {
        "name": "Windows Update doesn't restart the PC on its own",
        "description": "Asks Windows Update not to restart the PC while someone is signed in. On Windows Home and Pro, Windows may not always respect it: also set your 'Active hours' in Windows Update to be safe.",
    },
    "wu_drivers_off": {
        "name": "Windows Update doesn't change your drivers",
        "description": "Stops Windows Update from replacing your graphics driver or others with generic or older versions, a common cause of blue screens, stutters and games that stop opening.",
        "warning": "Update your drivers from the Drivers section of Optimaizer or from the manufacturer's website.",
    },
    "fast_startup_off": {
        "name": "Turn off Fast startup",
        "description": "With Fast startup, 'Shut down' actually hibernates the Windows kernel, and drivers never fully restart. Turning it off gives you a clean boot every time: fewer odd glitches building up, and updates install properly.",
        "warning": "Turning the PC on from a shutdown takes a few seconds longer.",
    },
    "wake_timers_off": {
        "name": "The PC doesn't turn itself on in the middle of the night",
        "description": "Turns off wake timers: Windows no longer wakes the PC from sleep for maintenance or updates. Those tasks run the next time you use it.",
    },
    "usb_suspend_off": {
        "name": "Don't put USB ports to sleep (plugged in)",
        "description": "Windows turns off USB ports it thinks are idle to save power. It's the usual cause of mice, keyboards or headsets that disconnect for a second. Only changes plugged-in mode.",
    },

    # ───────── Seguridad vs rendimiento ─────────
    "hvci_off": {
        "name": "Turn off Memory integrity (VBS/HVCI)",
        "description": "The tweak with the biggest measured impact: between 4% and 10% more average FPS in CPU-limited games, especially on laptops and brand-name PCs that ship with it on.",
        "warning": "Reduces protection against kernel malware. Some anti-cheats (Valorant's Vanguard, FACEIT) may require it on. Microsoft considers turning it off acceptable for gaming, but it's your call.",
    },
    "vmp_off": {
        "name": "Turn off Virtual Machine Platform",
        "description": "Turns off Virtual Machine Platform if you don't use virtual machines. Together with HVCI, it completes the VBS gain (~3% more in some tests). If you have Hyper-V, Sandbox or memory integrity on, the hypervisor still starts.",
        "warning": "Breaks WSL2, Docker, Hyper-V-based BlueStacks/Android emulators and virtual machines.",
    },

    # ───────── Personalización ─────────
    "dark_mode": {
        "name": "Dark mode",
        "description": "Dark theme for Windows and apps.",
    },
    "show_ext": {
        "name": "Show file extensions",
        "description": "You see '.exe', '.pdf', etc. Helps you spot malicious files in disguise.",
    },
    "show_hidden": {
        "name": "Show hidden files",
        "description": "Shows folders like AppData.",
    },
    "classic_menu": {
        "name": "Classic context menu (Windows 11)",
        "description": "Right-click shows all options without having to click 'Show more options'.",
    },
    "taskbar_left": {
        "name": "Taskbar aligned to the left",
        "description": "Puts the Start button in the corner, like in Windows 10.",
    },
    "end_task": {
        "name": "'End task' on the taskbar",
        "description": "Right-click a program on the taskbar → End task. Ideal for frozen games.",
    },
    "explorer_this_pc": {
        "name": "File Explorer opens to 'This PC'",
        "description": "Instead of Home/Quick access.",
    },
    "clock_seconds": {
        "name": "Seconds on the taskbar clock",
        "description": "Shows seconds on the clock.",
    },
    "lockscreen_tips_off": {
        "name": "Lock screen without ads",
        "description": "Removes 'fun facts' and suggestions from the lock screen.",
    },
}
