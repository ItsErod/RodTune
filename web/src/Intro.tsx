import { useEffect, useRef, useState } from "react";
import { AnimatePresence, motion } from "motion/react";
import { PRODUCT_NAME } from "./brand";
import { prefersReducedMotion } from "./scanProgress";
import { SpeedGauge, type GaugeHandle } from "./SpeedGauge";

const FLAG = "fpstune.intro.seen";

export function introSeen(): boolean {
  try {
    return window.localStorage.getItem(FLAG) === "1";
  } catch {
    return false;
  }
}

export function markIntroSeen() {
  try {
    window.localStorage.setItem(FLAG, "1");
  } catch {
    // Intro can play again if storage is blocked.
  }
}

export function Intro({ onDone }: { onDone: () => void }) {
  const reduced = prefersReducedMotion();
  const [phase, setPhase] = useState<"sweep" | "rev" | "brand">("sweep");
  const [leaving, setLeaving] = useState(false);
  const gaugeRef = useRef<GaugeHandle | null>(null);
  const fpsRef = useRef<HTMLParagraphElement | null>(null);
  const leavingRef = useRef(false);
  const phaseRef = useRef(phase);

  useEffect(() => {
    if (reduced) {
      const timer = window.setTimeout(() => finish(), 400);
      return () => window.clearTimeout(timer);
    }
    const start = performance.now();
    let frame = 0;
    const tick = (now: number) => {
      const t = now - start;
      let nextPhase: "sweep" | "rev" | "brand" = "brand";
      let gauge = 100;
      let fps = 240;
      if (t < 1400) {
        nextPhase = "sweep";
        gauge = Math.min(72, (t / 1400) * 72);
        fps = Math.round((t / 1400) * 144);
      } else if (t < 2400) {
        nextPhase = "rev";
        gauge = 72 + ((t - 1400) / 1000) * 28;
        fps = 144 + Math.round(((t - 1400) / 1000) * 96);
      }
      gaugeRef.current?.set(gauge);
      if (fpsRef.current) fpsRef.current.textContent = fps + " FPS";
      if (phaseRef.current !== nextPhase) {
        phaseRef.current = nextPhase;
        setPhase(nextPhase);
      }
      if (t < 3200) frame = requestAnimationFrame(tick);
      else finish();
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, [reduced]);

  function finish() {
    if (leavingRef.current) return;
    leavingRef.current = true;
    markIntroSeen();
    setLeaving(true);
    window.setTimeout(onDone, reduced ? 0 : 180);
  }

  return (
    <motion.div className={"intro-screen intro-" + phase} initial={{ opacity: 1 }} animate={{ opacity: 1 }} exit={{ opacity: 1 }} role="dialog" aria-label={PRODUCT_NAME + " intro"}>
      {!leaving && (
        <>
          <button className="rt-btn rt-btn-ghost intro-skip" onClick={finish}>Skip</button>
          <SpeedGauge ref={gaugeRef} value={reduced ? 100 : 0} size={220} rev={phase === "rev"} />
          <p ref={fpsRef} className="intro-fps">{reduced ? "240 FPS" : "0 FPS"}</p>
          <AnimatePresence>
            {phase === "brand" && (
              <motion.div className="intro-wordmark" initial={{ opacity: 0, scale: 0.86, y: 12 }} animate={{ opacity: 1, scale: 1, y: 0 }} transition={{ type: "spring", stiffness: 260, damping: 18 }}>
                <img src="/icon-48.png" alt="" width="48" height="48" />
                <span><span className="word-fps">FPS</span><span className="word-tune">Tune</span></span>
              </motion.div>
            )}
          </AnimatePresence>
        </>
      )}
    </motion.div>
  );
}
