import { useEffect, useRef, useState } from "react";
import { AnimatePresence, motion } from "motion/react";
import { SCAN_STAGES, prefersReducedMotion, stageForElapsed, waitingPercent } from "./scanProgress";

export type ScanProgressState = "running" | "finishing" | null;

export function ScanProgressBar({ state }: { state: ScanProgressState }) {
  const [stage, setStage] = useState(0);
  const startRef = useRef(0);
  const fillRef = useRef<HTMLDivElement | null>(null);
  const percentRef = useRef<HTMLSpanElement | null>(null);

  useEffect(() => {
    if (state !== "running") return;
    startRef.current = performance.now();
    setStage(0);
    let frame = 0;
    const tick = () => {
      const elapsed = performance.now() - startRef.current;
      const percent = Math.min(92, waitingPercent(elapsed));
      if (fillRef.current) fillRef.current.style.transform = `scaleX(${percent / 100})`;
      if (percentRef.current) percentRef.current.textContent = Math.round(percent) + "%";
      const nextStage = stageForElapsed(elapsed);
      setStage((current) => current === nextStage ? current : nextStage);
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, [state]);

  const done = state === "finishing";
  const shownStage = done ? SCAN_STAGES.length - 1 : stage;
  const percent = done ? 100 : 0;
  const label = done ? "Scan complete" : SCAN_STAGES[shownStage].label;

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
              <span ref={percentRef} className="scan-percent tabular-nums">{Math.round(percent)}%</span>
            </div>
            <div className="scan-track" aria-hidden="true">
              <div ref={fillRef} className={`scan-fill ${done ? "scan-fill-done" : ""}`} style={{ transform: `scaleX(${percent / 100})` }}>
                <span className="scan-shimmer" />
                <span className="scan-head" />
              </div>
            </div>
            <ol className="scan-steps" aria-hidden="true">
              {SCAN_STAGES.slice(1).map((item, index) => {
                const realIndex = index + 1;
                const stepState = done || realIndex < shownStage ? "done" : realIndex === shownStage ? "active" : "todo";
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
  const ref = useRef<HTMLSpanElement | null>(null);
  useEffect(() => {
    const paint = (next: number) => {
      if (ref.current) ref.current.textContent = String(next);
    };
    if (prefersReducedMotion()) {
      paint(value);
      return;
    }
    let frame = 0;
    const start = performance.now();
    const duration = 1100;
    const tick = (now: number) => {
      const t = Math.min(1, (now - start) / duration);
      const eased = 1 - Math.pow(1 - t, 3);
      paint(Math.round(value * eased));
      if (t < 1) frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, [value]);
  return <span ref={ref}>{prefersReducedMotion() ? value : 0}</span>;
}
