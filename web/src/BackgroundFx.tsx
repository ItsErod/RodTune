import { useEffect, useRef } from "react";
import type { ThemeId } from "./theme";
import { prefersReducedMotion } from "./scanProgress";

export function BackgroundFx({ theme }: { theme: ThemeId }) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const reduced = prefersReducedMotion();
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    let frame = 0;
    let running = true;
    const particles = Array.from({ length: theme === "minimal" ? 0 : 42 }, () => ({
      x: Math.random(),
      y: Math.random(),
      r: 0.6 + Math.random() * 1.8,
      s: 0.0004 + Math.random() * 0.0012
    }));

    const resize = () => {
      canvas.width = window.innerWidth;
      canvas.height = window.innerHeight;
    };
    resize();
    window.addEventListener("resize", resize);

    const draw = () => {
      if (!running) return;
      ctx.clearRect(0, 0, canvas.width, canvas.height);
      if (theme === "glass" || theme === "bold") {
        const g = ctx.createLinearGradient(0, 0, canvas.width, canvas.height);
        if (theme === "glass") {
          g.addColorStop(0, "#c4b5fd");
          g.addColorStop(0.45, "#f9a8d4");
          g.addColorStop(1, "#67e8f9");
        } else {
          g.addColorStop(0, "#ede9fe");
          g.addColorStop(1, "#ffedd5");
        }
        ctx.fillStyle = g;
        ctx.fillRect(0, 0, canvas.width, canvas.height);
      }
      if (!reduced && theme !== "minimal") {
        ctx.fillStyle = theme === "retro" ? "rgba(74, 222, 128, 0.55)" : theme === "glass" ? "rgba(255,255,255,0.55)" : "rgba(34, 211, 238, 0.55)";
        for (const p of particles) {
          p.y -= p.s;
          if (p.y < 0) p.y = 1;
          ctx.beginPath();
          ctx.arc(p.x * canvas.width, p.y * canvas.height, p.r, 0, Math.PI * 2);
          ctx.fill();
        }
        if (theme === "neon" || theme === "retro") {
          ctx.strokeStyle = theme === "retro" ? "rgba(34,197,94,0.25)" : "rgba(232,121,249,0.28)";
          ctx.beginPath();
          for (let x = 0; x < canvas.width; x += 8) {
            const y = canvas.height * 0.78 + Math.sin((x + frame) / 28) * 10;
            if (x === 0) ctx.moveTo(x, y);
            else ctx.lineTo(x, y);
          }
          ctx.stroke();
        }
      }
      frame += 1;
      if (!reduced) requestAnimationFrame(draw);
    };
    draw();
    return () => {
      running = false;
      window.removeEventListener("resize", resize);
    };
  }, [theme]);

  return <canvas ref={canvasRef} className="rt-bg" aria-hidden="true" />;
}
