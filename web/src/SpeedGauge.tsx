import { forwardRef, useEffect, useImperativeHandle, useLayoutEffect, useRef } from "react";
import { prefersReducedMotion } from "./scanProgress";

export type GaugeHandle = { set: (value: number) => void };

function needlePoint(value: number) {
  const clamped = Math.max(0, Math.min(100, value));
  const angle = -120 + (clamped / 100) * 240;
  const needleRad = ((angle - 90) * Math.PI) / 180;
  return {
    clamped,
    x: 60 + Math.cos(needleRad) * 32,
    y: 60 + Math.sin(needleRad) * 32
  };
}

export const SpeedGauge = forwardRef<GaugeHandle, { value: number; label?: string; size?: number; rev?: boolean; idle?: boolean }>(function SpeedGauge(
  { value, label, size = 168, rev = false, idle = false },
  ref
) {
  const needleRef = useRef<SVGGElement | null>(null);
  const arcRef = useRef<SVGPathElement | null>(null);
  const valueRef = useRef<HTMLParagraphElement | null>(null);
  const shown = useRef(idle ? 0 : value);

  const paint = (next: number) => {
    const point = needlePoint(next);
    shown.current = point.clamped;
    if (needleRef.current) {
      const angle = -120 + (point.clamped / 100) * 240;
      needleRef.current.setAttribute("transform", `rotate(${angle + 90} 60 60)`);
    }
    if (arcRef.current) arcRef.current.style.strokeDashoffset = String(1 - point.clamped / 100);
    if (valueRef.current) valueRef.current.textContent = idle ? "Ready" : String(Math.round(point.clamped));
  };

  useImperativeHandle(ref, () => ({ set: paint }));
  useLayoutEffect(() => {
    paint(idle ? 18 : shown.current);
  });

  useEffect(() => {
    if (idle) {
      paint(18);
      return;
    }
    if (prefersReducedMotion()) {
      paint(value);
      return;
    }
    const from = shown.current;
    const start = performance.now();
    let frame = 0;
    const tick = (now: number) => {
      const t = Math.min(1, (now - start) / 420);
      const eased = 1 - Math.pow(1 - t, 3);
      paint(from + (value - from) * eased);
      if (t < 1) frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, [value, idle]);

  const ticks = Array.from({ length: 13 }, (_, i) => i);
  const start = needlePoint(idle ? 18 : value);

  return (
    <div className={"speed-gauge" + (rev ? " speed-gauge-rev" : "") + (idle ? " speed-gauge-idle" : "")} style={{ width: size }}>
      <svg viewBox="0 0 120 100" width={size} height={size * 0.84} aria-label={idle ? "Ready to scan" : label || `Gauge ${Math.round(value)}`}>
        <path d="M22 86 A46 46 0 1 1 98 86" fill="none" stroke="color-mix(in srgb, var(--muted) 35%, transparent)" strokeWidth="8" strokeLinecap="round" />
        <path
          ref={arcRef}
          d="M22 86 A46 46 0 1 1 98 86"
          fill="none"
          stroke="var(--ring)"
          strokeWidth="8"
          strokeLinecap="round"
          pathLength={1}
          strokeDasharray="1"
          strokeDashoffset={idle ? 0.82 : 1 - start.clamped / 100}
        />
        {ticks.map((tick) => {
          const a = ((-120 + (tick / 12) * 240) * Math.PI) / 180;
          return <line key={tick} x1={60 + Math.cos(a) * 34} y1={60 + Math.sin(a) * 34} x2={60 + Math.cos(a) * 40} y2={60 + Math.sin(a) * 40} stroke="var(--muted)" strokeWidth="2" opacity="0.45" />;
        })}
        <g ref={needleRef} transform={`rotate(${(idle ? -120 + 0.18 * 240 : -120 + (start.clamped / 100) * 240) + 90} 60 60)`}>
          <line x1="60" y1="60" x2="60" y2="28" stroke="var(--text)" strokeWidth="3" strokeLinecap="round" />
        </g>
        <circle cx="60" cy="60" r="5" fill="var(--accent)" />
      </svg>
      <p ref={valueRef} className="speed-gauge-value">{idle ? "Ready" : Math.round(value)}</p>
      {label && <p className="mt-1 text-sm rt-muted">{label}</p>}
    </div>
  );
});
