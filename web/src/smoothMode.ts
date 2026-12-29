import { prefersReducedMotion } from "./scanProgress";

const KEY = "fpstune.smooth";

export function smoothPreferred(): boolean {
  try {
    if (new URLSearchParams(window.location.search).get("smooth") === "1") return true;
    if (window.localStorage.getItem(KEY) === "1") return true;
  } catch {
    // Fall through to motion preference.
  }
  return prefersReducedMotion();
}

export function applySmoothMode(on: boolean) {
  document.documentElement.dataset.smooth = on ? "1" : "0";
  try {
    window.localStorage.setItem(KEY, on ? "1" : "0");
  } catch {
    // Smooth mode still applies for this visit.
  }
}

export function watchFirstSecond() {
  if (smoothPreferred()) {
    applySmoothMode(true);
    return;
  }
  applySmoothMode(false);
  const start = performance.now();
  let last = start;
  let frames = 0;
  let slow = 0;
  const tick = (now: number) => {
    const delta = now - last;
    last = now;
    frames += 1;
    if (delta > 34) slow += 1;
    if (now - start < 1000) {
      requestAnimationFrame(tick);
      return;
    }
    if (frames < 42 || slow >= 4) applySmoothMode(true);
  };
  requestAnimationFrame(tick);
}

export function isSmoothMode(): boolean {
  return document.documentElement.dataset.smooth === "1" || prefersReducedMotion();
}
