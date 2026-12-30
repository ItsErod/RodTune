# FPSTune

FPSTune helps a gaming PC run smoother. The dashboard lives at [https://fpstune.erod.dev](https://fpstune.erod.dev). The old address [https://rodtune.erod.dev](https://rodtune.erod.dev) redirects there. The Windows download is a small tray app, `FPSTune.exe`, that stays on the PC, scans when you click it, and applies safe fixes you can undo.

The product name lives in `product.json`. Change that file, then rebuild, when the public name changes.

## How the pieces fit

- **Web UI (`web/`)**: Dashboard for game boosts, PC Health, history, Demo Mode, feedback, and Send Report to Erod. Five themes can be switched live.
- **Local helper (`helper-rs/`)**: A Rust Windows tray app that binds only to `127.0.0.1` and serves a token-protected local API.
- **Cloudflare Worker (`functions/`)**: `/api/report` forwards a sanitized report. `/api/history` stores scan history in D1. `/api/admin` lists saved PCs. `/api/feedback` stores ideas and bug reports in D1, then forwards them when the feedback secrets are set.

## Security model

- The helper binds to `127.0.0.1` on port `47821`, with fallback ports if that one is busy.
- Browser calls must come from `https://fpstune.erod.dev`, `https://rodtune.erod.dev`, `http://localhost:*`, or `http://127.0.0.1:*`.
- Every scan, fix, undo, identity, and command call needs the per-session pairing token.
- Opening FPSTune from the tray opens the site with the port and token so pairing and a fresh scan are automatic.
- Commands are a fixed allowlist inside the helper. The site never sends a raw command string.

## Build and deploy

Web UI:

```bash
cd web
npm install
npm run build
```

Helper on Windows:

```powershell
.\scripts\build-helper.ps1
.\publish\FPSTune.exe --local-url http://localhost:5173
```

Deploy the existing Cloudflare Worker with `web/dist`. Add the custom domain `fpstune.erod.dev` on that Worker. Keep `rodtune.erod.dev` attached so the redirect can run. DNS for `fpstune.erod.dev` must point at the same Worker.

Apply the D1 migration before the feedback form can save notes:

```bash
npx wrangler d1 migrations apply rodtune-history --remote
```

Feedback forwarding uses two secrets. Set them on the Worker. Do not put the values in the repo.

- `FEEDBACK_WEBHOOK_URL`
- `FEEDBACK_WEBHOOK_SECRET`

The Worker signs each forwarded note with `X-FPSTune-Signature: t=<unix seconds>,v1=<hex>`. The `v1` value is HMAC-SHA256 of `<t>.<exact JSON body>`. The key is the UTF-8 bytes of `FEEDBACK_WEBHOOK_SECRET`, used as-is and not hex-decoded. Requests use `Content-Type: application/json` and do not send an Authorization header.

```bash
npx wrangler pages secret put FEEDBACK_WEBHOOK_URL
npx wrangler pages secret put FEEDBACK_WEBHOOK_SECRET
```

If either secret is unset, the Worker still stores the note and skips forwarding.

The release exe is built on a Windows PC. Do not cut the GitHub release from CI. When ready to upload:

```powershell
.\scripts\build-helper.ps1 -Upload -Tag v2.0.0
```

Auto-update still reads releases from ItsErod/RodTune. It accepts `FPSTune.exe` and also the older `RodTune-Helper.exe` asset name.

## Migration from v1.x

See [MIGRATION.md](MIGRATION.md).

## License

MIT. See [LICENSE](LICENSE).
