# RodTune

RodTune is a portable Windows 10/11 app that scans a gaming PC in a few seconds, explains what is hurting FPS and 1% lows in plain English, and applies one-click fixes that stay anti-cheat safe. Every automatic change is backed up first, and Undo restores the previous state.

Send `RodTune.exe` to a friend on Discord. They can scan without administrator rights, copy a clean hardware summary, and only see a UAC prompt if they click a fix that actually needs admin.

## What RodTune checks

The scan is read-only. It looks at the hardware and Windows settings that most often cost frames or 1% lows:

- **CPU and motherboard:** CPU model, cores and threads, BIOS version and date, and the active Windows power plan. Balanced or Power Saver is flagged on desktops.
- **RAM and XMP/EXPO:** Total memory, stick layout, and configured clock. DDR4 at or below 2666 MHz, or DDR5 at or below 4800 MHz, is treated as a likely XMP/EXPO miss.
- **GPU and display:** GPU model, VRAM, driver version and date, Resizable BAR when it can be detected, and each monitor's current refresh rate versus the highest rate Windows reports. A 120 Hz or faster panel stuck at 60 Hz is flagged.
- **Storage and caches:** Free space on fixed drives (flagged under 15% free), plus the size of NVIDIA `DXCache`, AMD `DxCache`, user Temp, and Windows Temp.
- **Windows gaming settings:** Game Mode, Hardware-Accelerated GPU Scheduling (HAGS), Xbox Game DVR background recording, Enhance Pointer Precision, common startup launchers, and whether detected game libraries are excluded from Defender real-time scanning.

The report is tailored to the machine in front of you. A Ryzen CPU gets a Curve Optimizer guide card. An X3D chip gets an extra stability note. Findings are color coded as Good, Warning, or Action Needed, with an overall health score and letter grade.

## One-click fixes

These changes are ordinary Windows gaming settings. They do not patch game files, inject into processes, or touch anti-cheat services.

- Enable High Performance (or Ultimate Performance) power plan
- Enable Windows Game Mode
- Enable HAGS (reboot required)
- Disable Xbox Game DVR and background capture
- Disable mouse acceleration (Enhance Pointer Precision)
- Clean NVIDIA/AMD shader caches and Temp folders (Downloads and Documents are never touched)
- Add Windows Defender exclusions for detected game library folders (Defender stays on)
- Disable selected startup apps with checkboxes, after backing up the original Run values

RodTune never includes registry priority or IFEO hacks, timer-resolution hacks, global Defender disable, blind MPO disable, or game-file edits. Those tricks are a common source of anti-cheat trouble and unstable systems.

## Why the fixes are anti-cheat safe

Vanguard, Easy Anti-Cheat, BattlEye, Javelin, Ricochet, and similar services look for tampering with the game, the kernel, or protected processes. RodTune only reads public Windows APIs and writes documented user or machine settings that Windows itself exposes:

- Power plans through `powercfg`
- Game Mode, Game DVR, mouse, and HAGS through their normal registry values
- Startup entries the user chooses, never Vanguard (`vgc`, `vgtray`, `vgk`) or other anti-cheat services
- Defender folder exclusions, which leave real-time protection running

BIOS items such as XMP/EXPO, Resizable BAR, and monitor refresh rate are guide cards only. RodTune does not write firmware.

## Backups and Undo

Before any fix, RodTune writes a timestamped JSON backup to:

```text
%LOCALAPPDATA%\RodTune\backups\
```

The backup stores the exact prior registry values, power plan GUID, startup commands, and any Defender exclusions RodTune added. **Undo / Restore** puts that state back.

Cache cleaning is the exception: deleted Temp and shader-cache files cannot be restored. Games rebuild shader caches on the next launch. The backup still records that the clean ran.

When an elevated fix is applied, you can optionally ask Windows to create a System Restore point first. That option needs administrator rights and a working System Restore configuration.

Scanning never asks for admin. UAC appears only when you click a fix that writes machine-wide settings, such as HAGS, Defender exclusions, or Windows Temp.

## Copy for Discord

**Copy for Discord** puts a compact Markdown summary on the clipboard: CPU, GPU, RAM speed, monitor Hz, health score, top issues, and what was fixed in this session. Usernames, IP addresses, serial numbers, and personal file paths are stripped.

## How to use

1. Download `RodTune.exe` or `RodTune-portable.zip` from [Releases](https://github.com/ItsErod/RodTune/releases). No .NET install is required.
2. Run the exe. RodTune scans on launch. Click **Scan PC** to refresh.
3. Read the health score and the Action Needed cards first.
4. Click **Fix** on a safe Windows item, or follow a manual guide card for BIOS and driver work.
5. Use **Undo / Restore** if you want the previous settings back.
6. Click **Copy for Discord** and paste the summary to a friend.

An optional installer, `RodTune-Setup.exe`, is published with each release. The portable exe is the main way to share RodTune.

## Build from source

You need the .NET 8 SDK on Windows.

```powershell
dotnet restore RodTune.sln
dotnet build RodTune.sln -c Release
dotnet test RodTune.sln -c Release
dotnet publish src/RodTune/RodTune.csproj -c Release -r win-x64 --self-contained true -p:PublishSingleFile=true -p:IncludeNativeLibrariesForSelfExtract=true -o publish
```

GitHub Actions builds and tests every push and pull request on `windows-latest`. Tags named `v*` publish `RodTune.exe`, `RodTune-portable.zip`, and `RodTune-Setup.exe`.

## License

MIT. See [LICENSE](LICENSE).
