import { useEffect, useState } from "react";
import { AnimatePresence, motion } from "motion/react";
import { PRODUCT_NAME } from "./brand";
import { prefersReducedMotion } from "./scanProgress";
import { SpeedGauge } from "./SpeedGauge";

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
  const [gauge, setGauge] = useState(reduced ? 100 : 0);
  const [fps, setFps] = useState(reduced ? 240 : 0);
  const [leaving, setLeaving] = useState(false);

  useEffect(() => {
    if (reduced) {
      const timer = window.setTimeout(() => finish(), 400);
      return () => window.clearTimeout(timer);
    }
    const start = performance.now();
    let frame = 0;
    const tick = (now: number) => {
      const t = now - start;
      if (t < 1400) {
        setPhase("sweep");
        setGauge(Math.min(72, (t / 1400) * 72));
        setFps(Math.round((t / 1400) * 144));
      } else if (t < 2400) {
        setPhase("rev");
        setGauge(72 + ((t - 1400) / 1000) * 28);
        setFps(144 + Math.round(((t - 1400) / 1000) * 96));
      } else {
        setPhase("brand");
        setGauge(100);
        setFps(240);
      }
      if (t < 3200) frame = requestAnimationFrame(tick);
      else finish();
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, [reduced]);

  function finish() {
    if (leaving) return;
    markIntroSeen();
    setLeaving(true);
    window.setTimeout(onDone, reduced ? 0 : 180);
  }

  return (
    <motion.div className={"intro-screen intro-" + phase} initial={{ opacity: 1 }} animate={{ opacity: 1 }} exit={{ opacity: 1 }} role="dialog" aria-label={PRODUCT_NAME + " intro"}>
      {!leaving && (
        <>
          <button className="rt-btn rt-btn-ghost intro-skip" onClick={finish}>Skip</button>
          <SpeedGauge value={gauge} size={220} rev={phase === "rev"} />
          <p className="intro-fps">{fps} FPS</p>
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
