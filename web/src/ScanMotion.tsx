import { useEffect, useRef, useState } from "react";
import { AnimatePresence, motion } from "motion/react";
import { SCAN_STAGES, prefersReducedMotion, stageForElapsed, waitingPercent } from "./scanProgress";

export type ScanProgressState = "running" | "finishing" | null;

export function ScanProgressBar({ state }: { state: ScanProgressState }) {
  const [elapsed, setElapsed] = useState(0);
  const startRef = useRef(0);

  useEffect(() => {
    if (state !== "running") return;
    startRef.current = performance.now();
    setElapsed(0);
    let frame = 0;
    const tick = () => {
      setElapsed(performance.now() - startRef.current);
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, [state]);

  const done = state === "finishing";
  const stage = done ? SCAN_STAGES.length - 1 : stageForElapsed(elapsed);
  const percent = done ? 100 : Math.min(92, waitingPercent(elapsed));
  const label = done ? "Scan complete" : SCAN_STAGES[stage].label;

  return (
    <AnimatePresence>
      {state && (
        <motion.div
          key="scan-progress"
          initial={{ opacity: 0, height: 0 }}
          animate={{ opacity: 1, height: "auto" }}
          exit={{ opacity: 0, height: 0 }}
          transition={{ duration: 0.28, ease: "easeOut" }}
          className="scan-progress-wrap overflow-hidden"
          role="status"
          aria-live="polite"
        >
          <div className="scan-progress-card">
            <div className="flex items-center justify-between text-sm">
              <span className="flex items-center gap-2">
                <span className={`scan-dot ${done ? "scan-dot-done" : ""}`} aria-hidden="true" />
                <AnimatePresence mode="wait" initial={false}>
                  <motion.span key={label} initial={{ opacity: 0, y: 6 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: -6 }} transition={{ duration: 0.18 }}>
                    {label}
                  </motion.span>
                </AnimatePresence>
              </span>
              <span className="scan-percent tabular-nums">{Math.round(percent)}%</span>
            </div>
            <div className="scan-track" aria-hidden="true">
              <div className={`scan-fill ${done ? "scan-fill-done" : ""}`} style={{ transform: `scaleX(${percent / 100})` }}>
                <span className="scan-shimmer" />
                <span className="scan-head" />
              </div>
            </div>
            <ol className="scan-steps" aria-hidden="true">
              {SCAN_STAGES.slice(1).map((item, index) => {
                const realIndex = index + 1;
                const stepState = done || realIndex < stage ? "done" : realIndex === stage ? "active" : "todo";
                return (
                  <li key={item.label} className={`scan-step scan-step-${stepState}`}>
                    {item.label.replace("Reading ", "").replace("Checking ", "").replace("Measuring ", "").replace("Saving ", "Saving ")}
                  </li>
                );
              })}
            </ol>
          </div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}

export function CountUp({ value }: { value: number }) {
  const [shown, setShown] = useState(prefersReducedMotion() ? value : 0);
  useEffect(() => {
    if (prefersReducedMotion()) {
      setShown(value);
      return;
    }
    let frame = 0;
    const start = performance.now();
    const duration = 1100;
    const tick = (now: number) => {
      const t = Math.min(1, (now - start) / duration);
      const eased = 1 - Math.pow(1 - t, 3);
      setShown(Math.round(value * eased));
      if (t < 1) frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, [value]);
  return <>{shown}</>;
}
