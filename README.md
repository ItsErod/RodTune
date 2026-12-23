# RodTune

RodTune is an open-source gaming PC health check. The dashboard lives on the web at [https://rodtune.erod.dev](https://rodtune.erod.dev). The Windows download is a quiet local helper, `RodTune-Helper.exe`, that scans the PC, applies anti-cheat-safe fixes, and can remove itself when you are done.

A friend can double-click the helper. Their browser opens the site already paired, the scan starts, and they get a plain-English FPS and 1% low report.

## How the pieces fit

- **Web UI (`web/`)**: React dashboard for connect, scan results, fixes, undo, History, Demo Mode, and Send Report to Erod.
- **Local helper (`helper/`)**: A self-contained Windows exe that binds only to `127.0.0.1`, shows a tray icon, and serves a token-protected local API.
- **Cloudflare Worker / Pages Functions (`functions/`)**: `/api/report` forwards a sanitized report. `/api/history` stores sanitized scan history in D1. `/api/admin` is a private list of saved PCs.

The helper never listens on a public interface. The site talks to it over localhost after pairing.

## Security model

- The helper binds to `127.0.0.1` on port `47821`, with fallback ports if that one is busy.
- Browser calls must come from `https://rodtune.erod.dev`, `http://localhost:*`, or `http://127.0.0.1:*`.
- Every scan, fix, undo, identity, and cleanup call needs the per-session pairing token.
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

RodTune can enable High Performance power, Game Mode, and HAGS, disable Game DVR and mouse acceleration, clean shader caches and Temp folders, add Defender exclusions for game libraries, and disable startup apps you do not keep. Shader caches and Temp folders warn only when the combined size is over 25 GB. Overlay close is limited to dedicated helper processes you tick. Discord and other user apps are never closed.

It never uses registry priority or IFEO hacks, timer-resolution hacks, a global Defender disable, blind MPO disable, or game-file edits. Vanguard and other anti-cheat services are never touched. Cache cleaning never touches Downloads or Documents.

Before every fix, the helper writes a timestamped JSON backup to `%LOCALAPPDATA%\RodTune\backups\`. Undo restores that state. Cache cleaning cannot restore deleted files.

BIOS, driver, overlay, and refresh-rate items stay as manual guide cards.

## Names on reports and history

RodTune fills the name field automatically so reports and history always have a name:

1. If Discord desktop is running and `discordClientId` is set, the helper does a Discord IPC handshake on `\\.\pipe\discord-ipc-0` through `discord-ipc-9`, reads `global_name` or `username` from the READY event, then closes the pipe. It does not set Rich Presence. The handshake times out in about 1 second and fails silently.
2. Otherwise it uses the Windows account display name, then the Windows username, then the PC name.

The site shows the source (Discord, Windows account, or PC name). The user can edit the name. The chosen name is stored with the per-PC history key.

RodTune never reads Discord local files, LevelDB, tokens, cookies, or browser data.

### Discord application ID

The official RodTune Discord application already exists. `web/public/config.json` sets `discordClientId` to the public Application ID `1585326949662859286`. That value is safe to commit. Do not put a bot token, client secret, or user token in config.

If you fork RodTune and want a separate Discord application:

1. Open [https://discord.com/developers/applications](https://discord.com/developers/applications) and sign in.
2. Click **New Application**, name it, and create it.
3. Copy the **Application ID**. That value is the public client ID.
4. Put that Application ID in `web/public/config.json` as `discordClientId`.
5. Optional: the helper can also read the same field from `%LOCALAPPDATA%\RodTune\config.json`.

No Discord bot, OAuth redirect, or Rich Presence setup is required.

## Scan history

Returning users see past scans with no account. On first run the helper creates a random 64-character history key and stores it in `%LOCALAPPDATA%\RodTune\history-key.txt`. The site also keeps that key in `localStorage`. When the helper pairs, the site loads history for that key, so a different browser on the same PC still sees the same scans.

Every scan is saved automatically, even when auto-send to Erod is off. The saved record is the same sanitized report used for Discord: date, score, grade, hardware summary, issues, applied fixes, undone fixes, and before/after lines. The History view shows a timeline, a score trend, and a diff between any two scans.

If the history API is unreachable, the site keeps scans in `localStorage` and syncs later.

**Delete my history** wipes server records for that key and clears the local history copy.

**Done & Clean Up** deletes `RodTune-Helper.exe`. It keeps `%LOCALAPPDATA%\RodTune\history-key.txt` and the saved display name. Undo backups stay unless the cleanup checkbox is selected.

## Send Report to Erod

After a scan, the site can send a sanitized report to Erod. Friends can edit the filled name, preview the exact payload, and turn auto-send off. The payload includes hardware, health score, top issues, and applied fixes. It does not include an IP address, serial number, or personal file path.

`POST /api/report` validates size and schema, sanitizes again, and forwards the report:

- Discord webhook URLs receive a rich embed
- `CHAT_WEBHOOK_URL` receives clean JSON, signed with `X-RodTune-Signature: t=<unix_seconds>,v1=<hex HMAC-SHA256(CHAT_WEBHOOK_SECRET, "<t>.<raw body>")>` when `CHAT_WEBHOOK_SECRET` is set
- Any other webhook (`REPORT_WEBHOOK_URL`) receives clean JSON, with `Authorization: Bearer <REPORT_WEBHOOK_SECRET>` when that secret is set

When both `DISCORD_WEBHOOK_URL` and `CHAT_WEBHOOK_URL` are set, every report is sent to both.

If `REPORT_WEBHOOK_URL` is missing, the function returns a friendly fallback and the site offers **Copy Report**.

## Admin page

`/admin` lists every PC that saved history: name, latest score, scan count, and last seen. Opening a row shows that PC's scans and score trend. The page asks for `ADMIN_TOKEN` once and keeps it in that browser session. The Worker compares the token in constant time. There is no account system, and the admin API stays closed when `ADMIN_TOKEN` is unset.

## One-time D1 and admin setup

Do these steps once on the Cloudflare account that hosts the `rodtune` Worker. This repository does not create the database or secrets for you.

```bash
npx wrangler d1 create rodtune-history
```

Copy the printed `database_id` into `wrangler.toml`, replacing `REPLACE_WITH_DATABASE_ID`.

```bash
npx wrangler d1 migrations apply rodtune-history --remote
npx wrangler secret put ADMIN_TOKEN
```

Keep the D1 binding name `DB` in `wrangler.toml`. After the next deploy, history saves to D1 and `/admin` accepts the secret you entered.

## Helper lifetime and updates

The helper removes itself after 1 hour of no use or when you restart. Your history and undo backups stay. If the helper is gone when you return, or this tab still has an old pairing token, the site shows **RodTune helper isn't running** with the download button and short steps. It keeps checking localhost every 2.5 seconds and connects again when the helper appears. A rejected token asks you to pair again. Undo still works after you download the helper again.

Browsers sometimes save the download as `RodTune-Helper(1).exe` or `RodTune-Helper (1).exe`. Self-delete, RunOnce cleanup, and auto-update use the running helper path after checking that the file name looks like `RodTune-Helper*.exe` and the file is a RodTune build. Older verified `RodTune-Helper*.exe` copies in the same folder are removed. Other files are left alone.

On startup, and when the site connects, the helper checks the latest ItsErod/RodTune GitHub release. If a newer `RodTune-Helper.exe` is published with a matching `RodTune-Helper.exe.sha256` file, the helper downloads it over HTTPS, verifies the hash, swaps the exe, and relaunches. A failed hash or download leaves the current helper running. Updates wait until no scan or fix is running, and the update check does not keep the idle timer alive.

## Done and clean up

**Done & Clean Up** tells the helper to quit and delete the running helper file, including a browser-renamed copy such as `RodTune-Helper(1).exe`. A checkbox chooses whether to keep or delete the undo backup folder. The history key, remembered name, keep choices, and undo backups stay unless you choose to delete backups.

## Demo Mode

Demo Mode shows a sample dashboard and sample scan history with no helper, so anyone can preview the site.

## Local development

Web UI:

```bash
cd web
npm install
npm run dev
```

Local `npm run dev` keeps history in memory. Set `ADMIN_TOKEN` if you want to open `/admin` against the dev server. The default local admin token is `dev-admin-token`.

Helper on Windows, using .NET SDK 8 or newer. The helper still targets `net8.0` and publishes a self-contained win-x64 `RodTune-Helper.exe`. `global.json` asks for SDK 8.0.100 and rolls forward to the latest installed major SDK. `scripts/build-helper.ps1` sets `DOTNET_ROLL_FORWARD=LatestMajor` so `dotnet test` can run on a PC that only has a newer runtime, such as .NET 10. A failed restore, test, or publish stops the script with a non-zero exit.

```powershell
.\scripts\build-helper.ps1
.\publish\RodTune-Helper.exe --local-url http://localhost:5173
```

To publish a release from a Windows PC after the helper and web UI are built:

```powershell
.\scripts\build-helper.ps1 -Upload -Tag v1.3.2
```

Cloudflare should build `web`, publish `web/dist`, and keep `functions/` plus the D1 binding. Set `DISCORD_WEBHOOK_URL` and `CHAT_WEBHOOK_URL`, plus optional `CHAT_WEBHOOK_SECRET`. `REPORT_WEBHOOK_URL` still works as a single fallback webhook.

## BIOS guides and Discord DMs

BIOS cards open a popup for the detected motherboard brand. The popup shows the board model, BIOS version, the key to enter BIOS, and the menu path for that brand. Tabs switch brand if detection is wrong. **Restart into BIOS** runs `shutdown /r /fw /t 0` after a confirm dialog. If that firmware restart is not supported, use Shift + Restart, Troubleshoot, Advanced options, UEFI Firmware Settings.

The same steps are on a phone page such as `https://rodtune.erod.dev/g/xmp?brand=asus`. The URL has no personal data. The popup also shows a QR code for that page.

**Send to me on Discord** asks the Worker to DM the guide link. The helper reads the Discord user id from the local IPC READY event. The Worker uses secret `DISCORD_BOT_TOKEN`. If the token is missing or Discord returns 403 or 50007, the site shows the QR code and link instead.

Ethan needs to set this up. This repo does not create the bot:

1. Open the existing RodTune application `1585326949662859286` at [https://discord.com/developers/applications](https://discord.com/developers/applications).
2. Open **Bot**, create a bot if needed, and copy the bot token. Do not commit the token.
3. Store it with `npx wrangler secret put DISCORD_BOT_TOKEN`.
4. Under **OAuth2**, URL Generator, enable scope `bot`. No privileged gateway intents are required for a DM.
5. Invite the bot to a Discord server that Ethan and the friend both share, or have the friend install the RodTune app to their account. Discord only allows a bot DM when the user shares a server with the bot or has the app user-installed.
6. Redeploy the Worker after the secret is set.

The DM contains only the guide title and the public guide link.

## License

MIT. See [LICENSE](LICENSE).
