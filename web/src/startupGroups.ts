import type { StartupApp } from "./types";

export interface StartupGroup {
  key: string;
  name: string;
  apps: StartupApp[];
  enabled: boolean;
  locked: boolean;
  requiresAdmin: boolean;
  sources: string[];
}

const knownPackages: Record<string, string> = {
  claude: "Claude",
  "microsoft.windowsterminal": "Windows Terminal",
  "microsoft.commandpalette": "Command Palette",
  "microsoft.gamingapp": "Xbox",
  "microsoft.xboxgamingoverlay": "Xbox Game Bar",
  msteams: "Microsoft Teams",
  microsoftteams: "Microsoft Teams",
  "openai.codex": "Codex",
  "lgelectronics.lgmonitorapp": "LG Monitor App",
  "spotifyab.spotifymusic": "Spotify"
};

/** Plain names for package ids, also applied to older helpers that still send raw ids. */
export function friendlyStartupName(raw: string): string {
  let name = (raw || "").trim();
  if (!name) return "Startup app";
  const moz = /^Mozilla-([A-Za-z]+)-[0-9A-Fa-f]{8,}$/.exec(name);
  if (moz) return moz[1];
  const pkg = /^([A-Za-z0-9.-]+)_([a-z0-9]{13})$/.exec(name);
  if (pkg) {
    const family = pkg[1];
    const known = knownPackages[family.toLowerCase()];
    if (known) return known;
    const last = family.includes(".") ? family.slice(family.lastIndexOf(".") + 1) : family;
    return last.replace(/([a-z])([A-Z])/g, "$1 $2");
  }
  name = name.replace(/\.(lnk|url)$/i, "");
  if (name.toLowerCase() === "securityhealth") return "Windows Security";
  if (name.toLowerCase().startsWith("electron.app.")) return name.slice("electron.app.".length);
  return name;
}

export function isHiddenStartupEntry(app: StartupApp): boolean {
  const file = (app.valueName || app.displayName || "").toLowerCase();
  return file === "desktop.ini" || file === "thumbs.db" || app.displayName.toLowerCase() === "desktop";
}

/** Groups duplicates (same app listed in more than one startup place) into one row. Enabled rows come first. */
export function groupStartupApps(apps: StartupApp[]): StartupGroup[] {
  const map = new Map<string, StartupGroup>();
  for (const app of apps) {
    if (isHiddenStartupEntry(app)) continue;
    const name = friendlyStartupName(app.displayName);
    const key = name.toLowerCase();
    const source = app.source || app.location || "";
    const existing = map.get(key);
    if (existing) {
      existing.apps.push(app);
      if (source && !existing.sources.includes(source)) existing.sources.push(source);
      existing.enabled = existing.enabled || app.enabled !== false;
      existing.locked = existing.locked || !!app.locked;
      existing.requiresAdmin = existing.requiresAdmin || !!app.requiresAdmin;
    } else {
      map.set(key, {
        key,
        name,
        apps: [app],
        enabled: app.enabled !== false,
        locked: !!app.locked,
        requiresAdmin: !!app.requiresAdmin,
        sources: source ? [source] : []
      });
    }
  }
  return [...map.values()].sort((a, b) => {
    if (a.enabled !== b.enabled) return a.enabled ? -1 : 1;
    return a.name.localeCompare(b.name);
  });
}
