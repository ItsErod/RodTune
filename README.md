# FPSTune

FPSTune helps a gaming PC run smoother. Version 3.2.0 is a Windows desktop app with a tray icon. The site at [https://fpstune.erod.dev](https://fpstune.erod.dev) is the download page and the phone BIOS guides. The old address [https://rodtune.erod.dev](https://rodtune.erod.dev) redirects there.

The product name lives in `product.json`. Change that file, then rebuild, when the public name changes.

## How the pieces fit

- **Desktop app (`helper-rs/`)**: A Rust Windows app. The UI is native egui. The tray icon keeps a light helper running. Existing v2 users auto-update into this same `FPSTune.exe`.
- **Download site (`web/`)**: Download buttons plus phone-friendly BIOS guides at `/g/xmp`, `/g/rebar`, and `/g/secureboot`.
- **Cloudflare Worker (`functions/`)**: History, admin, feedback, and guide helpers stay available for Ethan. The public site no longer talks to a local helper API.

## What the app does

- One Optimize button scans the PC, creates a Windows restore point, then applies only safe fixes.
- Results are one plain-English line per fix, with a Safe mark on automatic changes.
- Undo everything and per-fix Undo restore the saved backups.
- A 60 second built-in benchmark runs before and after fixes. No game is required.
- Share to Discord posts a before and after card after a one-time webhook setup.
- BIOS items such as XMP, EXPO, Resizable BAR, and Secure Boot are detected only. The app never writes BIOS settings. A QR code opens the matching phone guide, then Restart to BIOS uses `shutdown /r /fw`.
- While a game is open, the tray runs a tiny logger for frame times, ping, and hitch causes. It logs only. Fixes wait until the game closes.
- Frame times can be recorded without running the tray as admin. The first time, Windows may ask for one approval. FPSTune then adds this account to Performance Log Users and installs a small on-demand task named FPSTuneFrameTrace. The group change takes effect after you sign out and sign back in. You do not need to sign out to get frame times now, because the task starts the trace. Uninstall removes the task and undoes the group change FPSTune made.
- GPU temperatures come from NVAPI or AMD ADL first, then nvidia-smi and LibreHardwareMonitor-style sensor fallbacks. CPU temperatures use the same sensor fallbacks, then Windows thermal zones. Readings stay in C.
- Ping tries ICMP first. If ICMP is blocked, FPSTune times a TCP connection and then an HTTPS request so a real PC still shows a ping.
- Play tools cover stutter detective, the after-game report, reversible profiles for Fortnite, Valorant, CS2, and Overwatch 2, input lag, ping and DNS, driver watch, cleanup, and an opt-in weekly leaderboard. The leaderboard stays marked offline until the Cloudflare deploy is live.
- The tray hosts a localhost API for GrokKick on `127.0.0.1:8749`. Hitch blame is `pc`, `network`, `server`, or `unknown`. Profile apply and undo wait until the game closes.

## GrokKick local API

The tray listens only on `http://127.0.0.1:8749`. It creates a token at `%APPDATA%\FPSTune\api.token` if that file is missing. GrokKick reads that file and sends the token on every request as `Authorization: Bearer <token>` or `X-FPSTune-Token: <token>`. A missing or wrong token returns HTTP 401.

All responses are JSON.

### GET /v1/live

```json
{
  "gameExe": "cs2.exe",
  "gameName": "CS2",
  "fps": 236.0,
  "frametimeMs": 4.2,
  "onePercentLow": 148.0,
  "pingMs": 18.0,
  "cpuPercent": 42.0,
  "gpuPercent": 88.0,
  "gpuTempC": 68.0
}
```

Any field can be `null` when that sample is not available. Temperatures are Celsius.

### GET /v1/events?since=<ts>

`since` is a Unix timestamp in milliseconds. Omit it to read from 0. Only events with `ts` greater than `since` are returned.

```json
{
  "events": [
    {
      "ts": 1730000000000,
      "gameExe": "cs2.exe",
      "gameName": "CS2",
      "cause": "pc",
      "reason": "GPU hit 99% and VRAM was full.",
      "frameMs": 48.0,
      "pingMs": 22.0
    }
  ]
}
```

`cause` is one of `pc`, `network`, `server`, or `unknown`.

- `pc`: a frame-time spike with local CPU, GPU, RAM, disk, thermal, or driver pressure.
- `network`: a ping, jitter, or packet loss spike.
- `server`: a frame-time spike while the local PC and network looked fine.
- `unknown`: a hitch with no clear local, network, or server signal.

### GET /v1/game

```json
{
  "detected": true,
  "gameExe": "cs2.exe",
  "gameName": "CS2",
  "profileId": "cs2",
  "profileExists": true,
  "profileTitle": "CS2"
}
```

Profiles exist for Fortnite, Valorant, CS2, and Overwatch 2.

### POST /v1/profile/apply

Body: `{ "game": "cs2" }`. `game` is optional. If omitted, FPSTune uses the current game, then the last saved session, then the last applied profile.

The call uses the existing profile backup, so undo can restore the original file. If a game is open, the API returns HTTP 409 and changes nothing.

```json
{
  "ok": true,
  "game": "cs2",
  "changed": ["Applied the cs2 profile. Undo restores the original file."],
  "message": "Applied the cs2 profile. Undo restores the original file."
}
```

### POST /v1/profile/undo

Reverts the last applied profile from its backup. If a game is open, the API returns HTTP 409 and changes nothing.

```json
{
  "ok": true,
  "game": "cs2",
  "message": "Restored the original cs2 config."
}
```

## Benchmark

The test is identical before and after, and it pauses while a game is running.

1. GPU, 40 seconds: a fixed wgpu scene rendered offscreen at 1280 by 720. The app records average FPS, 1 percent low FPS, and frame-time consistency from the gap between median and 99th percentile frame times.
2. CPU, 10 seconds: a fixed integer mix loop. The result is operations per second.
3. Memory, 10 seconds: sequential copy bandwidth plus pointer-chase latency. Slow RAM, including XMP or EXPO left off, shows up here.

Each part is scaled to a 0 to 100 component score. The combined score uses these weights:

- GPU average FPS: 40 percent
- GPU 1 percent low: 25 percent
- Frame-time consistency: 15 percent
- CPU: 10 percent
- Memory: 10 percent

Headline FPS, 1 percent lows, and the combined score appear on the share card.

## Safe fixes and tap-to-apply fixes

Safe fixes can run from Optimize and from the background helper when no game is open:

- High performance power plan
- Windows Game Mode
- Hardware GPU scheduling
- Xbox background recording and Game Bar capture
- Unnecessary startup apps, never Discord, Steam, Afterburner, or anti-cheat
- Monitor refresh rate when Windows is below the panel maximum

These wait for a tap:

- Mouse acceleration
- Shader cache and Temp cleanup
- Defender game-folder exclusions
- Ethernet, PCIe, and NIC latency tweaks
- NVIDIA and AMD driver profile tweaks
- Fullscreen optimizations, MPO, timer requests, visual effects
- Search, Start menu, taskbar, audio, clock, and system file repairs

FPSTune never closes Discord or other apps people use. It never touches MSI Afterburner overclock profiles. Temperatures stay in C. RAM speed is labeled as MT/s with the MHz clock beside it.

## Safety model

- A restore point is requested before any change. Per-fix backups still save even if Windows restore is unavailable.
- Every automatic change is reversible from History.
- The background helper stays idle while a fullscreen app or known game process is running.
- Commands remain a fixed allowlist. The site never sends a raw command string.

## Build and deploy

Desktop app on Windows:

```powershell
.\scripts\build-helper.ps1
```

Web UI:

```bash
cd web
npm install
npm run build
```

Deploy the existing Cloudflare Pages project with `web/dist`. Keep `fpstune.erod.dev` and `rodtune.erod.dev` attached.

## Friends leaderboard

The friends leaderboard is the Pages Function at `/api/leaderboard`. Scores stay on the `rodtune-history` D1 database. The desktop app shows `Leaderboard offline` until this deploy is live.

```powershell
npm run build --prefix web
npx wrangler d1 migrations apply rodtune-history --remote
npx wrangler pages deploy web/dist --project-name rodtune
```

`wrangler.toml` already binds D1 as `DB` and points migrations at `migrations/`, including `0003_leaderboard.sql`. Do not deploy until Cloudflare is connected again.

The release exe is built on a Windows PC. Do not cut the GitHub release from CI. When ready to upload:

```powershell
.\scripts\build-helper.ps1 -Upload -Tag v3.2.0
```

Auto-update still reads releases from ItsErod/RodTune. It accepts `FPSTune.exe` and also the older `RodTune-Helper.exe` asset name. v2 starts the new exe with `--no-browser`, which v3 accepts. Settings, history, and undo backups stay in Local AppData under `RodTune`.

## License

MIT. See [LICENSE](LICENSE).
