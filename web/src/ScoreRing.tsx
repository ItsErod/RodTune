import { useEffect, useRef, useState } from "react";
import { motion } from "motion/react";
import { prefersReducedMotion } from "./scanProgress";

export function ScoreRing({ value, label, size = 132 }: { value: number; label?: string; size?: number }) {
  const radius = 46;
  const circ = 2 * Math.PI * radius;
  const clamped = Math.max(0, Math.min(100, value));
  const offset = circ - (clamped / 100) * circ;
  const reduced = prefersReducedMotion();
  const [shown, setShown] = useState(reduced ? clamped : 0);
  const shownRef = useRef(shown);
  useEffect(() => {
    if (reduced) {
      shownRef.current = clamped;
      setShown(clamped);
      return;
    }
    let frame = 0;
    const start = performance.now();
    const from = shownRef.current;
    const tick = (now: number) => {
      const t = Math.min(1, (now - start) / 900);
      const eased = 1 - Math.pow(1 - t, 3);
      const next = Math.max(0, Math.min(100, from + (clamped - from) * eased));
      shownRef.current = next;
      setShown(next);
      if (t < 1) frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, [clamped, reduced]);
  return (
    <div className="flex flex-col items-center">
      <svg width={size} height={size} viewBox="0 0 120 120" aria-label={label || `Score ${value}`}>
        <circle cx="60" cy="60" r={radius} fill="none" stroke="color-mix(in srgb, var(--muted) 35%, transparent)" strokeWidth="8" />
        <motion.circle
          cx="60"
          cy="60"
          r={radius}
          fill="none"
          stroke="var(--ring)"
          strokeWidth="8"
          strokeLinecap="round"
          strokeDasharray={circ}
          initial={{ strokeDashoffset: reduced ? offset : circ }}
          animate={{ strokeDashoffset: offset }}
          transition={{ duration: reduced ? 0 : 0.9, ease: [0.22, 1, 0.36, 1] }}
          transform="rotate(-90 60 60)"
        />
        <circle cx="60" cy="60" r={radius} fill="none" stroke="var(--ring-2)" strokeWidth="3" strokeDasharray={`${circ * 0.18} ${circ}`} opacity="0.7" transform="rotate(-90 60 60)" />
        <text x="60" y="66" textAnchor="middle" fill="var(--text)" fontSize="24" fontWeight="700">{Math.round(Math.max(0, Math.min(100, shown)))}</text>
      </svg>
      {label && <p className="mt-1 text-sm rt-muted">{label}</p>}
    </div>
  );
}
