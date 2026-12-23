# RodTune

RodTune is an open-source gaming PC health check. The dashboard lives on the web at [https://rodtune.erod.dev](https://rodtune.erod.dev). The Windows download is a quiet local helper, `RodTune-Helper.exe`, that scans the PC, applies anti-cheat-safe fixes, and can remove itself when you are done.

A friend can double-click the helper. Their browser opens the site already paired, the scan starts, and they get a plain-English FPS and 1% low report.

## How the pieces fit

- **Web UI (`web/`)**: React dashboard for connect, scan results, fixes, undo, Demo Mode, and Send Report to Erod.
- **Local helper (`helper/`)**: A self-contained Windows exe that binds only to `127.0.0.1`, shows a tray icon, and serves a token-protected local API.
- **Report function (`functions/api/report.ts`)**: Cloudflare Pages Function that forwards a sanitized report to `REPORT_WEBHOOK_URL`.

The helper never listens on a public interface. The site talks to it over localhost after pairing.

## Security model

- The helper binds to `127.0.0.1` on port `47821`, with fallback ports if that one is busy.
- Browser calls must come from `https://rodtune.erod.dev`, `http://localhost:*`, or `http://127.0.0.1:*`.
- Every scan, fix, undo, and cleanup call needs the per-session pairing token.
- Launching the helper opens `https://rodtune.erod.dev/?port=47821&token=...` so pairing is automatic.
- A 6-character tray code is available if the site was opened first.
- Local development can start the helper with `--local-url http://localhost:5173`.

Scanning does not need administrator rights. UAC appears only when a fix writes a machine-wide setting.

## What RodTune checks

- CPU, cores, threads, BIOS version and date, and the Windows power plan
- RAM size, stick layout, and configured speed, with a flag when XMP or EXPO looks off
- GPU, VRAM, driver version and date, Resizable BAR when detectable, and monitor Hz versus the highest supported rate
- Drive free space, NVIDIA `DXCache`, AMD `DxCache`, and Temp folder size
- Game Mode, HAGS, Xbox Game DVR, mouse acceleration, startup launchers, and Defender exclusions for detected game libraries

## Safe fixes, backups, and undo

RodTune can enable High Performance power, Game Mode, and HAGS, disable Game DVR and mouse acceleration, clean shader caches and Temp folders, add Defender exclusions for game libraries, and disable selected startup apps.

It never uses registry priority or IFEO hacks, timer-resolution hacks, a global Defender disable, blind MPO disable, or game-file edits. Vanguard and other anti-cheat services are never touched. Cache cleaning never touches Downloads or Documents.

Before every fix, the helper writes a timestamped JSON backup to `%LOCALAPPDATA%\RodTune\backups\`. Undo restores that state. Cache cleaning cannot restore deleted files.

BIOS, driver, overlay, and refresh-rate items stay as manual guide cards.

## Send Report to Erod

After a scan, the site can send a sanitized report to Erod. Friends can enter a name or Discord handle, preview the exact payload, and turn auto-send off. The payload includes hardware, health score, top issues, and applied fixes. It does not include a Windows username, IP address, serial number, or personal file path.

`POST /api/report` validates size and schema, sanitizes again, and forwards the report:

- Discord webhook URLs receive a rich embed
- `CHAT_WEBHOOK_URL` receives clean JSON, signed with `X-RodTune-Signature: t=<unix_seconds>,v1=<hex HMAC-SHA256(CHAT_WEBHOOK_SECRET, "<t>.<raw body>")>` when `CHAT_WEBHOOK_SECRET` is set
- Any other webhook (`REPORT_WEBHOOK_URL`) receives clean JSON, with `Authorization: Bearer <REPORT_WEBHOOK_SECRET>` when that secret is set

When both `DISCORD_WEBHOOK_URL` and `CHAT_WEBHOOK_URL` are set, every report is sent to both.

If `REPORT_WEBHOOK_URL` is missing, the function returns a friendly fallback and the site offers **Copy Report**.

## Done and clean up

**Done & Clean Up** tells the helper to quit and delete `RodTune-Helper.exe`. A checkbox chooses whether to keep or delete the undo backup folder.

## Demo Mode

Demo Mode shows a sample dashboard with no helper, so anyone can preview the site.

## Local development

Web UI:

```bash
cd web
npm install
npm run dev
```

Helper on Windows, using .NET SDK 8 or newer. The helper still targets `net8.0` and publishes a self-contained win-x64 `RodTune-Helper.exe`. `global.json` asks for SDK 8.0.100 and rolls forward to the latest installed major SDK.

```powershell
.\scripts\build-helper.ps1
.\publish\RodTune-Helper.exe --local-url http://localhost:5173
```

To publish a release from a Windows PC after the helper and web UI are built:

```powershell
.\scripts\build-helper.ps1 -Upload -Tag v1.1.0
```

Cloudflare Pages should build `web`, publish `web/dist`, and keep `functions/` at the repo root. Set `DISCORD_WEBHOOK_URL` and `CHAT_WEBHOOK_URL`, plus optional `CHAT_WEBHOOK_SECRET`. `REPORT_WEBHOOK_URL` still works as a single fallback webhook.

## License

MIT. See [LICENSE](LICENSE).
