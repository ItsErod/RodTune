// Scan progress stages. The helper answers a scan in one call, so the site
// moves through the real stages on a timer and holds below 100% until the
// scan has actually finished. Only a finished scan reaches 100%.

export type ScanStage = { label: string; percent: number; holdMs: number };

export const SCAN_STAGES: ScanStage[] = [
  { label: "Connecting to RodTune", percent: 6, holdMs: 400 },
  { label: "Looking at your PC's parts", percent: 24, holdMs: 1400 },
  { label: "Checking Windows settings", percent: 44, holdMs: 1600 },
  { label: "Looking for leftover files", percent: 62, holdMs: 1600 },
  { label: "Checking what opens at startup", percent: 78, holdMs: 1400 },
  { label: "Getting your results ready", percent: 90, holdMs: 0 },
];

export const MAX_WAITING_PERCENT = 92;

export function stageForElapsed(elapsedMs: number): number {
  let total = 0;
  for (let i = 0; i < SCAN_STAGES.length - 1; i++) {
    total += SCAN_STAGES[i].holdMs;
    if (elapsedMs < total) return i;
  }
  return SCAN_STAGES.length - 1;
}

// Eases toward the next stage target, then creeps slowly but never past MAX_WAITING_PERCENT.
export function waitingPercent(elapsedMs: number): number {
  const stage = stageForElapsed(elapsedMs);
  const target = SCAN_STAGES[stage].percent;
  if (stage < SCAN_STAGES.length - 1) {
    let start = 0;
    for (let i = 0; i < stage; i++) start += SCAN_STAGES[i].holdMs;
    const from = stage === 0 ? 0 : SCAN_STAGES[stage - 1].percent;
    const t = Math.min(1, Math.max(0, (elapsedMs - start) / SCAN_STAGES[stage].holdMs));
    return from + (target - from) * (1 - Math.pow(1 - t, 2));
  }
  let start = 0;
  for (let i = 0; i < stage; i++) start += SCAN_STAGES[i].holdMs;
  const creep = MAX_WAITING_PERCENT - target;
  return target + creep * (1 - Math.exp(-(elapsedMs - start) / 6000));
}

export function prefersReducedMotion(): boolean {
  return typeof window !== "undefined" && typeof window.matchMedia === "function" && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}
