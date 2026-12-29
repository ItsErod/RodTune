import { motion } from "motion/react";
import { prefersReducedMotion } from "./scanProgress";

export function SpeedGauge({ value, label, size = 168, rev = false }: { value: number; label?: string; size?: number; rev?: boolean }) {
  const reduced = prefersReducedMotion();
  const clamped = Math.max(0, Math.min(100, value));
  const angle = -120 + (clamped / 100) * 240;
  const needleRad = ((angle - 90) * Math.PI) / 180;
  const needleX = 60 + Math.cos(needleRad) * 32;
  const needleY = 60 + Math.sin(needleRad) * 32;
  const ticks = Array.from({ length: 13 }, (_, i) => i);
  return (
    <div className={"speed-gauge" + (rev ? " speed-gauge-rev" : "")} style={{ width: size }}>
      <svg viewBox="0 0 120 100" width={size} height={size * 0.84} aria-label={label || `Gauge ${Math.round(clamped)}`}>
        <path d="M22 86 A46 46 0 1 1 98 86" fill="none" stroke="color-mix(in srgb, var(--muted) 35%, transparent)" strokeWidth="8" strokeLinecap="round" />
        <motion.path
          d="M22 86 A46 46 0 1 1 98 86"
          fill="none"
          stroke="var(--ring)"
          strokeWidth="8"
          strokeLinecap="round"
          pathLength={1}
          initial={{ pathLength: reduced ? clamped / 100 : 0 }}
          animate={{ pathLength: clamped / 100 }}
          transition={{ duration: reduced ? 0 : 0.45, ease: "easeOut" }}
        />
        {ticks.map((tick) => {
          const a = ((-120 + (tick / 12) * 240) * Math.PI) / 180;
          const lit = tick / 12 <= clamped / 100;
          return <line key={tick} x1={60 + Math.cos(a) * 34} y1={60 + Math.sin(a) * 34} x2={60 + Math.cos(a) * 40} y2={60 + Math.sin(a) * 40} stroke={lit ? "var(--accent-2)" : "var(--muted)"} strokeWidth="2" opacity={lit ? 1 : 0.35} />;
        })}
        <motion.line
          x1="60"
          y1="60"
          stroke="var(--text)"
          strokeWidth="3"
          strokeLinecap="round"
          initial={false}
          animate={{ x2: needleX, y2: needleY }}
          transition={{ type: reduced ? "tween" : "spring", stiffness: 120, damping: 16 }}
        />
        <circle cx="60" cy="60" r="5" fill="var(--accent)" />
      </svg>
      <p className="speed-gauge-value">{Math.round(clamped)}</p>
      {label && <p className="mt-1 text-sm rt-muted">{label}</p>}
    </div>
  );
}
