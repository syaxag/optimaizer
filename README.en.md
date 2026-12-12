<div align="center">

<img src="app-icon.png" width="112" alt="Optimaizer Logo">

# Optimaizer

**The free, transparent Windows 10/11 gaming optimizer.**  
No ads, no tracking, no paid tier. Every single change can be undone.

Built with the community in collaboration with **[Rycerz eSports](https://www.instagram.com/rycerz_esports/)**

🇺🇸 **English** · 🇪🇸 **[Español](README.md)**

[![Download](https://img.shields.io/github/v/release/syaxag/optimaizer?label=Download&style=for-the-badge&color=2f8fff)](https://github.com/syaxag/optimaizer/releases/latest)
[![Discord](https://img.shields.io/badge/Discord-Rycerz%20eSports-5865F2?style=for-the-badge&logo=discord&logoColor=white)](https://discord.gg/NHBNk6B5Q)
[![License](https://img.shields.io/badge/license-all%20rights%20reserved-lightgrey?style=for-the-badge)](LICENSE)

<img src="docs/screenshots/panel.png" width="860" alt="Optimaizer Dashboard">

</div>

---

## Who is Optimaizer for?

| If you are… | Optimaizer helps you… |
|---|---|
| 🎮 **Competitive player** (Valorant, CS2, Fortnite, CoD, LoL…) | Eliminate stutters and input latency, run a pre-tournament readiness checklist, configure your Steam/Epic/Riot games in one click, and enable an automatic per-match boost. |
| 🖥️ **Everyday PC gamer** | Get smoother, more consistent FPS in one click without digging through dozens of Windows menus. |
| 💻 **Gaming laptop or prebuilt owner** | Remove factory bloatware, background recording, and idle resource hogs without wrecking battery life. |
| 🧠 **Unsure about BIOS settings** | Check whether your RAM runs at its rated **XMP/EXPO** speed, whether **Resizable BAR / SAM**, **TPM 2.0**, and **Secure Boot** are active, see **exact menu paths for your motherboard**, and reboot straight into UEFI. |
| 🛠️ **The team's PC troubleshooter** | Run 18 official Windows diagnostic & repair tools (BSOD/TDR crash analyzer, home router vs. ISP route check, Bluetooth audio latency check, anti-cheat doctor, VC++/DirectX runtimes, SSD health, SFC/DISM) and copy an anonymous Discord support report in one click. |

## Download & Install

1. Go to **[Releases](https://github.com/syaxag/optimaizer/releases/latest)** and download:
   - `Optimaizer-Setup.exe` → **Installer** (recommended, ~3 MB, supports signed automatic updates and clean uninstall).
   - `Optimaizer-Portable.exe` → **Portable**, single executable with no installation.
2. Launch it and accept the Administrator prompt (required to apply Windows system tweaks).
3. If Windows SmartScreen shows *"Windows protected your PC"*, click **More info → Run anyway**. This appears because we don't yet pay for a commercial EV certificate; every Release includes **`SHA256SUMS.txt`** and, when a scan is uploaded, a direct **VirusTotal** link, plus the auditable source code in this repository.

> Requirements: 64-bit Windows 10 or Windows 11 (~3–4 MB download using Windows' built-in WebView2). Languages: **English** and **Spanish** (auto-detected or switchable in *About*).

### 🔄 Signed Automatic Updates
With the **installer**, Optimaizer checks GitHub Releases on launch (never interrupting an active game) and updates itself in seconds. Every update is **cryptographically signed with Minisign**—tampered binaries are rejected automatically.

---

## Key Features (v1.0)

### 🏠 Dashboard & Global `Ctrl+K` Search
Detects your CPU, dedicated GPU (cleanly separated from integrated graphics on modern Ryzen/Intel systems) with real VRAM size, RAM speed, system drive, **all connected monitors with current vs. maximum Hz**, Windows build, and chassis type.
- **Optimization Score** with `Before → Now` progression.
- **What's costing you performance**, ranked by real-world impact with **1-click fix buttons** right on the dashboard.
- **Global `Ctrl+K` Command Palette** to jump to any of the **71 settings**, **18 tools**, or views immediately.

### 📏 Before & After Benchmark + Real In-Game FPS (PresentMon)
- **Built-in ~35s Benchmark:** 1080p uncapped WebGL raymarching render test (median average FPS and *1% lows* across 3 passes), single/multi-core CPU, memory bandwidth & latency, CPU scheduling stalls, process count, and boot time—with **proportional comparison bars** and noise-floor filtering (`≈`).
- **Real In-Game FPS (Intel PresentMon 2.6.1 bundled):** press **Ctrl+Shift+F10** inside your match to record 60 seconds with **zero game process injection** (anti-cheat safe). Displays a **per-second SVG stability sparkline** and identifies your bottleneck (**`Bound: CPU`**, **`Bound: GPU`**, or **`V-Sync / Cap`**).

### 🎯 Smart Hardware-Aware Profiles
Three evidence-backed profiles (*Standard*, *Moderate*, *Extreme*) that create a System Restore point and back up every original registry/service/power value before touching anything:
- **Laptops:** skips power settings that hurt battery life or sleep states.
- **Dual-CCD AMD Ryzen 9 X3D** (`7900X3D`, `7950X3D`, `9900X3D`, `9950X3D`…): preserves the *Balanced* power plan and core parking so 3D V-Cache CCD scheduling works properly.
- **Intel Hybrid CPUs (12th–14th Gen P+E & Core Ultra):** protects *EcoQoS / Power Throttling* and Thread Director scheduling so background tasks stay on E-cores instead of invading P-cores.
- **Active software protection:** detects **Riot Vanguard**, printers, shared folders, **Xbox app**, and **WSL / Docker**, automatically omitting tweaks that would break features you actually use.

### 🎮 Match Mode & Auto-Detected Game Library
- **My Installed Games:** automatically finds games across **Steam, Epic Games, Riot Games, Xbox, and Battle.net** so you can pre-configure **Dedicated GPU** and **Above-Normal CPU Priority** (avoiding audio/input starvation) in one click without launching the game first.
- **Anti-cheat & Power-loss resilient:** accurately tracks games protected by **Easy Anti-Cheat** and **BattlEye**, and persists your original power scheme on disk so even a sudden PC power loss restores your exact plan on next boot.
- **Optional Auto Match Mode (< 0.01% CPU):** sits quietly in the system tray and boosts/restores automatically whenever one of your games opens or closes.

### 🧠 Standby RAM Optimizer · 🧹 Safe Junk Cleaner
- **RAM Optimizer:** manual ISLC-style standby list purge plus an optional in-game auto-purge that flushes **only low-priority standby pages** when truly free RAM drops below 300 MB—never evicting active game assets.
- **Safe Cleaner:** clears temp folders (recursively preserving `< 24h` active files), Windows Update cache, crash dumps, browser caches, and **Discord / Steam / Epic Games / Spotify** web caches **without deleting your cookies or logging you out**.

### 🧠 BIOS, RAM & Resizable BAR Assistant
- Reads your RAM modules' part numbers to verify **XMP / EXPO / DOCP** speed.
- Checks **Resizable BAR / Smart Access Memory** on RTX 30/40/50, RX 6000+, and Intel Arc GPUs.
- Checks **TPM 2.0**, **Secure Boot**, and **UEFI** mode without requiring Administrator rights.
- Shows exact step-by-step BIOS paths for **ASUS, MSI, Gigabyte/AORUS, and ASRock**, plus a 1-click **Restart into UEFI** button.

### 🧰 18 Official Diagnostic & Repair Tools
- **Check:** *Crash & BSOD Analyzer* (14-day GPU TDR, WHEA hardware errors, BSODs, app crashes), *Home Network vs. ISP Route Check* (detects damaged 100 Mbps Ethernet cables & router vs. ISP lag), *Ping & Jitter Test*, *Competitive Audio Check* (flags high-latency Bluetooth *Hands-Free* profile), *SSD/Disk Health*, *Laptop Battery Report*.
- **Apps & Maintenance:** *Game Runtimes (Visual C++ 2015–2022 x64/x86 & DirectX)*, *Update All Apps (`winget`)*, *Repair Microsoft Store*, *SSD TRIM*, *WinSxS Update Cleanup*, *Flush DNS*.
- **Repair:** *Anti-Cheat & Xbox Services Status* (Vanguard, EAC, BattlEye, GamingServices, TPM/SB), *Live Graphics Driver Restart* (PnP + DWM), *SFC*, *DISM*, *Network Stack Reset*, *System Restore*.

### ♻️ Portable Backup & 1-Click Discord Support Report
Undo tweaks individually or all at once, **export/import your settings as `.json`** across PCs (automatically filtering hardware-incompatible tweaks on the target machine), and copy a **100% anonymous technical summary** formatted for Discord support.

---

## Integrity Verification (SHA-256 & VirusTotal)

Every [GitHub Release](https://github.com/syaxag/optimaizer/releases/latest) publishes `SHA256SUMS.txt`; when a scan is uploaded, it also includes a direct **VirusTotal** link. Verify your download in PowerShell with:

```powershell
Get-FileHash .\Optimaizer-Setup.exe -Algorithm SHA256
```

---

## License

**© 2026 Syax ([@syaxag](https://github.com/syaxag)), in collaboration with Rycerz eSports. All rights reserved.**

Optimaizer is free to use, with public source code for full transparency, security auditing, and community contributions—**not for redistribution or rebranding**. See [LICENSE](LICENSE), [TRADEMARKS.md](TRADEMARKS.md), [CONTRIBUTING.md](CONTRIBUTING.md), and [NOTICE.md](NOTICE.md).

<div align="center"><sub>Made with 💜 for the gaming community · Optimaizer × Rycerz eSports</sub></div>
