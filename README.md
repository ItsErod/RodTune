# RodTune

RodTune helps a gaming PC run smoother. The dashboard lives at [https://rodtune.erod.dev](https://rodtune.erod.dev). The Windows download is a small tray app, `RodTune-Helper.exe`, that stays on the PC, scans when you click it, and applies safe fixes you can undo.

A friend can double-click RodTune. The site opens, a scan starts, and they get a short list of ways to boost games, plus a PC Health check.

## How the pieces fit

- **Web UI (`web/`)**: Dashboard for game boosts, PC Health, history, Demo Mode, and Send Report to Erod. Five themes can be switched live.
- **Local helper (`helper-rs/`)**: A Rust Windows tray app that binds only to `127.0.0.1` and serves a token-protected local API.
- **Cloudflare Worker (`functions/`)**: `/api/report` forwards a sanitized report. `/api/history` stores scan history in D1. `/api/admin` lists saved PCs.

The helper never listens on a public interface. The site talks to it over localhost after pairing.

## Security model

- The helper binds to `127.0.0.1` on port `47821`, with fallback ports if that one is busy.
- Browser calls must come from `https://rodtune.erod.dev`, `http://localhost:*`, or `http://127.0.0.1:*`.
- Every scan, fix, undo, identity, and command call needs the per-session pairing token.
- Opening RodTune from the tray opens `https://rodtune.erod.dev/?port=47821&token=...&scan=1` so pairing and a fresh scan are automatic.
- A 6-letter tray code is available if the site was opened first.
- Commands are a fixed allowlist inside the helper. The site never sends a raw command string.
- Local development can start the helper with `--local-url http://localhost:5173`.

Scanning does not need administrator rights. Windows asks for permission only when a fix writes a machine-wide setting.

## What RodTune checks

Game boosts come first: power plan, monitor refresh rate, Game Mode, hardware GPU scheduling, Xbox background recording, mouse acceleration, NVIDIA and AMD graphics options, shader cache size, overlays, startup apps, RAM speed, cable and PCIe link, thermals in C, and network latency tweaks.

PC Health is a separate quiet check. It only flags real problems: Windows search, Start menu, taskbar, disabled network adapter, bad DNS, drive health, low space on the Windows drive, Visual C++ and DirectX runtimes, .NET, pending update restart, graphics driver hangs, audio, clock sync, and system file repair.

RAM speed is read as MT/s. The clock in MHz is half of that. Example: 3200 MT/s (1600 MHz clock).

## Safe fixes, backups, and undo

Each Fix is backed up to `%LOCALAPPDATA%\RodTune\backups\`. Undo restores that state. Cache cleaning cannot restore deleted files.

RodTune never closes Discord or other apps people use. Overlay close is limited to dedicated helper processes you tick. Anti-cheat services are never touched. Cache cleaning never touches Downloads or Documents.

## Tray app

RodTune stays in the tray. It does not delete itself after an hour.

Tray menu:

- Open RodTune
- Scan now
- Start with Windows (off by default)
- Check for updates
- Quit

On startup, and when you choose Check for updates, RodTune looks at the latest ItsErod/RodTune GitHub release. If a newer `RodTune-Helper.exe` is published with a matching hash file, it downloads over HTTPS, checks the hash, swaps the exe, and relaunches.

## Names, history, reports, and admin

Discord name autofill still uses a local Discord IPC handshake. RodTune never reads Discord files, tokens, or cookies.

Scan history still uses the per-PC history key and D1. `/admin` still asks for `ADMIN_TOKEN`. Reports still go through `/api/report`.

## Migration from v1.x

v2 replaces the old helper. Friends should:

1. Quit the old helper if it is still running.
2. Download the new `RodTune-Helper.exe`.
3. Double-click it. It stays in the tray.
4. Open the site from the tray icon. History and undo backups stay in Local AppData.

The old helper deleted itself after about an hour. The new one stays until Quit.

## Local development

Web UI:

```bash
cd web
npm install
npm run dev
```

Helper on Windows, with Rust installed:

```powershell
.\scripts\build-helper.ps1
.\publish\RodTune-Helper.exe --local-url http://localhost:5173
```

The release exe is built on a Windows PC with that script, not by GitHub Actions. CI still builds and tests the helper.

To upload a release after the helper and web UI are built:

```powershell
.\scripts\build-helper.ps1 -Upload -Tag v2.0.0
```

Do not cut the GitHub release from this change until Ethan is ready.

## Command allowlist

Game boosts: `clear-shader-cache`, `flush-dns`, `open-nvidia-panel`, `open-amd-software`.

Troubleshooting: `sfc-scannow`, `dism-restore-health`, `reregister-windows-search`, `rebuild-search-index`, `winsock-reset`, `ip-reset`.

## License

MIT. See [LICENSE](LICENSE).
