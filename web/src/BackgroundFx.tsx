import { useEffect, useRef } from "react";
import type { ThemeId } from "./theme";
import { isSmoothMode } from "./smoothMode";

export function BackgroundFx({ theme }: { theme: ThemeId }) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const themeRef = useRef(theme);
  useEffect(() => {
    themeRef.current = theme;
  }, [theme]);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d", { alpha: true });
    if (!ctx) return;

    let frame = 0;
    let raf = 0;
    let running = true;
    let idleTimer = 0;
    const particles = Array.from({ length: 16 }, () => ({
      x: Math.random(),
      y: Math.random(),
      r: 0.7 + Math.random() * 1.2,
      s: 0.00035 + Math.random() * 0.0007
    }));

    const resize = () => {
      const dpr = Math.min(1.5, window.devicePixelRatio || 1);
      canvas.width = Math.floor(window.innerWidth * dpr);
      canvas.height = Math.floor(window.innerHeight * dpr);
      canvas.style.width = window.innerWidth + "px";
      canvas.style.height = window.innerHeight + "px";
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    };

    const paintStatic = () => {
      ctx.clearRect(0, 0, window.innerWidth, window.innerHeight);
    };

    const draw = () => {
      if (!running) return;
      const theme = themeRef.current;
      if (document.hidden || isSmoothMode() || theme === "minimal") {
        paintStatic();
        raf = 0;
        return;
      }
      const width = window.innerWidth;
      const height = window.innerHeight;
      ctx.clearRect(0, 0, width, height);
      ctx.fillStyle = theme === "retro" ? "rgba(74, 222, 128, 0.42)" : theme === "glass" ? "rgba(255,255,255,0.4)" : "rgba(34, 211, 238, 0.42)";
      for (const p of particles) {
        p.y -= p.s;
        if (p.y < 0) p.y = 1;
        ctx.fillRect(p.x * width, p.y * height, p.r, p.r);
      }
      if ((theme === "neon" || theme === "retro") && frame % 2 === 0) {
        ctx.strokeStyle = theme === "retro" ? "rgba(34,197,94,0.22)" : "rgba(232,121,249,0.22)";
        ctx.beginPath();
        for (let x = 0; x < width; x += 16) {
          const y = height * 0.82 + Math.sin((x + frame) / 36) * 8;
          if (x === 0) ctx.moveTo(x, y);
          else ctx.lineTo(x, y);
        }
        ctx.stroke();
      }
      frame += 1;
      raf = requestAnimationFrame(draw);
    };

    const stop = () => {
      if (raf) cancelAnimationFrame(raf);
      raf = 0;
    };

    const start = () => {
      if (!running || raf || document.hidden || isSmoothMode()) return;
      raf = requestAnimationFrame(draw);
    };

    const markActive = () => {
      window.clearTimeout(idleTimer);
      start();
      idleTimer = window.setTimeout(() => {
        stop();
        paintStatic();
      }, 4000);
    };

    const onVisibility = () => {
      if (document.hidden) stop();
      else markActive();
    };

    resize();
    paintStatic();
    markActive();
    window.addEventListener("resize", resize);
    window.addEventListener("pointermove", markActive, { passive: true });
    window.addEventListener("scroll", markActive, { passive: true });
    window.addEventListener("keydown", markActive);
    document.addEventListener("visibilitychange", onVisibility);
    const smoothWatch = window.setInterval(() => {
      if (isSmoothMode()) {
        stop();
        paintStatic();
      }
    }, 500);

    return () => {
      running = false;
      stop();
      window.clearTimeout(idleTimer);
      window.clearInterval(smoothWatch);
      window.removeEventListener("resize", resize);
      window.removeEventListener("pointermove", markActive);
      window.removeEventListener("scroll", markActive);
      window.removeEventListener("keydown", markActive);
      document.removeEventListener("visibilitychange", onVisibility);
    };
  }, []);

  return <canvas ref={canvasRef} className="rt-bg" aria-hidden="true" />;
}
