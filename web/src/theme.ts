export type ThemeId = "neon" | "minimal" | "glass" | "retro" | "bold";

export const THEMES: { id: ThemeId; name: string; swatches: [string, string, string] }[] = [
  { id: "neon", name: "Dark neon gamer", swatches: ["#22d3ee", "#e879f9", "#0b1020"] },
  { id: "minimal", name: "Clean minimal", swatches: ["#111827", "#2563eb", "#f8fafc"] },
  { id: "glass", name: "Frosted glass", swatches: ["#7c3aed", "#22d3ee", "#f472b6"] },
  { id: "retro", name: "Retro terminal", swatches: ["#22c55e", "#f59e0b", "#052e16"] },
  { id: "bold", name: "Bold gradient", swatches: ["#7c3aed", "#ec4899", "#f97316"] }
];

const KEY = "rodtune.theme";

export function isThemeId(value: string | null | undefined): value is ThemeId {
  return THEMES.some((theme) => theme.id === value);
}

export function loadTheme(): ThemeId {
  try {
    const params = new URLSearchParams(window.location.search);
    const fromUrl = params.get("theme");
    if (isThemeId(fromUrl)) return fromUrl;
    const stored = window.localStorage.getItem(KEY);
    if (isThemeId(stored)) return stored;
  } catch {
    // Fall through to the default neon theme.
  }
  return "neon";
}

export function saveTheme(theme: ThemeId) {
  try {
    window.localStorage.setItem(KEY, theme);
  } catch {
    // Theme still applies for this visit.
  }
  document.documentElement.dataset.theme = theme;
}

export function applyTheme(theme: ThemeId) {
  document.documentElement.dataset.theme = theme;
}
