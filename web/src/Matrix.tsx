import { useEffect, useRef, useState } from "react";
import { prefersReducedMotion } from "./scanProgress";

const GLYPHS = "アイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワン0123456789";
const CELL = 18;
const FRAME_MS = 55;

function glyph() {
  return GLYPHS[Math.floor(Math.random() * GLYPHS.length)];
}

// Falling code behind the page. Drawn at low resolution and about 18 frames a second,
// and stopped while the tab is hidden, so it costs a gaming PC next to nothing.
export function MatrixRain({ fast }: { fast: boolean }) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const fastRef = useRef(fast);

  useEffect(() => {
    fastRef.current = fast;
  }, [fast]);

  useEffect(() => {
    const canvas = canvasRef.current;
    const ctx = canvas?.getContext("2d");
    if (!canvas || !ctx || prefersReducedMotion()) return;
    let drops: { y: number; speed: number }[] = [];
    let frame = 0;
    let last = 0;

    const resize = () => {
      if (drops.length > 0 && canvas.width === window.innerWidth && canvas.height === window.innerHeight) return;
      canvas.width = window.innerWidth;
      canvas.height = window.innerHeight;
      const rows = canvas.height / CELL;
      drops = Array.from({ length: Math.ceil(canvas.width / CELL) }, () => ({ y: Math.random() * rows * 1.6 - rows * 0.6, speed: 0.3 + Math.random() * 0.5 }));
    };

    const draw = (now: number) => {
      frame = requestAnimationFrame(draw);
      if (now - last < FRAME_MS) return;
      last = now;
      ctx.globalCompositeOperation = "destination-out";
      ctx.fillStyle = "rgba(0, 0, 0, 0.09)";
      ctx.fillRect(0, 0, canvas.width, canvas.height);
      ctx.globalCompositeOperation = "source-over";
      ctx.font = `${CELL - 3}px "MS Gothic", "Cascadia Mono", Consolas, monospace`;
      const boost = fastRef.current ? 2.6 : 1;
      drops.forEach((drop, column) => {
        const before = Math.floor(drop.y);
        drop.y += drop.speed * boost;
        for (let row = before + 1; row <= Math.floor(drop.y); row++) {
          ctx.fillStyle = Math.random() < 0.12 ? "#d8ffe6" : "#22e06f";
          ctx.fillText(glyph(), column * CELL, row * CELL);
        }
        if (drop.y * CELL > canvas.height && Math.random() < 0.04 * boost) drop.y = -Math.random() * 12;
      });
    };

    const onVisibility = () => {
      cancelAnimationFrame(frame);
      if (!document.hidden) frame = requestAnimationFrame(draw);
    };

    resize();
    onVisibility();
    window.addEventListener("resize", resize);
    document.addEventListener("visibilitychange", onVisibility);
    return () => {
      cancelAnimationFrame(frame);
      window.removeEventListener("resize", resize);
      document.removeEventListener("visibilitychange", onVisibility);
    };
  }, []);

  return <canvas ref={canvasRef} className={`matrix-rain ${fast ? "matrix-rain-fast" : ""}`} aria-hidden="true" />;
}

// Text that resolves out of random glyphs. Screen readers only ever get the real words.
export function Decode({ text }: { text: string }) {
  const [shown, setShown] = useState(text);

  useEffect(() => {
    if (prefersReducedMotion()) return;
    const start = performance.now();
    const duration = Math.min(1100, 350 + text.length * 22);
    const timer = window.setInterval(() => {
      const solved = Math.floor(((performance.now() - start) / duration) * text.length);
      if (solved >= text.length) {
        window.clearInterval(timer);
        setShown(text);
        return;
      }
      setShown([...text].map((char, index) => (index < solved || char === " " ? char : "01<>/=+*#$%&"[Math.floor(Math.random() * 12)])).join(""));
    }, 40);
    return () => window.clearInterval(timer);
  }, [text]);

  return (
    <>
      <span className="sr-only">{text}</span>
      <span aria-hidden="true">{shown.length === text.length ? shown : text}</span>
    </>
  );
}
