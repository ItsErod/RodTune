import { useMemo, useState } from "react";
import { BIOS_BRANDS, biosKey, guideSteps } from "./biosGuides";

export default function GuidePage() {
  const topic = window.location.pathname.split("/").filter(Boolean)[1] || "xmp";
  const params = new URLSearchParams(window.location.search);
  const brand = params.get("brand") || "generic";
  const label = BIOS_BRANDS.find((item) => item.id === brand)?.label || "Other boards";
  const steps = useMemo(() => guideSteps(topic, brand), [topic, brand]);
  const framed = params.get("frame") === "1";
  const start = Math.min(Math.max(Number(params.get("step") || "1") - 1, 0), Math.max(steps.length - 1, 0));
  const [index, setIndex] = useState(start);
  const step = steps[Math.min(index, steps.length - 1)];
  const last = index >= steps.length - 1;
  const title = topic === "rebar" ? "Fix Resizable BAR in BIOS" : topic === "secureboot" ? "Check Secure Boot in BIOS" : "Fix XMP in BIOS";

  const page = (
    <div className="guide-shell">
      <div className="guide-status" aria-hidden="true">
        <span>9:41</span>
        <span className="guide-status-icons">
          <span className="cam" />
          <svg className="sig" viewBox="0 0 18 12" aria-hidden="true">
            <rect x="0" y="8" width="3" height="4" rx="0.6" fill="#f4f7ff" />
            <rect x="5" y="5.5" width="3" height="6.5" rx="0.6" fill="#f4f7ff" />
            <rect x="10" y="3" width="3" height="9" rx="0.6" fill="#f4f7ff" />
            <rect x="15" y="0" width="3" height="12" rx="0.6" fill="#f4f7ff" />
          </svg>
          <svg className="wifi" viewBox="0 0 16 12" aria-hidden="true">
            <path d="M1.2 4.4c3.8-3.4 9.8-3.4 13.6 0" fill="none" stroke="#f4f7ff" strokeWidth="1.6" strokeLinecap="round" />
            <path d="M3.6 7c2.4-2.1 6.4-2.1 8.8 0" fill="none" stroke="#f4f7ff" strokeWidth="1.6" strokeLinecap="round" />
            <circle cx="8" cy="10.1" r="1.3" fill="#f4f7ff" />
          </svg>
          <svg className="batt" viewBox="0 0 26 12" aria-hidden="true">
            <rect x="0.7" y="0.7" width="21.2" height="10.6" rx="2.4" fill="none" stroke="#f4f7ff" strokeWidth="1.4" />
            <rect x="2.4" y="2.4" width="16.4" height="7.2" rx="1.2" fill="#f4f7ff" />
            <rect x="23" y="3.6" width="2.2" height="4.8" rx="0.8" fill="#f4f7ff" />
          </svg>
        </span>
      </div>
      <div className="guide-brand-row">
        <span className="guide-mark" aria-hidden="true">
          <svg viewBox="0 0 92 92">
            <path d="M18 62 A32 32 0 1 1 74 62" fill="none" stroke="#3ecbff" strokeWidth="8" strokeLinecap="round" />
            <path d="M46 50 L68 30" stroke="#8ae4ff" strokeWidth="6" strokeLinecap="round" />
            <circle cx="46" cy="50" r="6" fill="#3ecbff" />
          </svg>
        </span>
        <strong>FPSTune</strong>
      </div>
      <div className="guide-progress" aria-hidden="true">
        {steps.map((_, i) => (
          <span key={i} className={i <= index ? "on" : ""} />
        ))}
      </div>
      <p className="guide-step">Step {index + 1} of {steps.length}</p>
      <h1>{title}</h1>
      <div className="guide-diagram" data-diagram={step.diagram}>
        <div className="guide-monitor">
          <div className="guide-screen">
            <div className="guide-bar">
              <span className="guide-rog">
                <svg viewBox="0 0 72 44" aria-hidden="true">
                  <path d="M6 24c8-14 20-22 34-22 10 0 18 4 24 12 2 8-2 16-10 22-10 7-24 8-36 2C10 34 4 30 6 24z" fill="#ff2a4d" />
                  <path d="M16 24c6-9 14-14 24-14 7 0 12 3 16 8-1 6-5 11-12 14-8 3-18 2-26-3-3-2-4-3-2-5z" fill="#14080c" />
                  <path d="M28 23c3-5 8-8 14-8 4 0 7 2 9 5-1 4-4 7-8 8-5 1-10 0-14-3-1-1-1-1-1-2z" fill="#ff6a80" />
                  <path d="M10 30c8 6 20 8 32 4" fill="none" stroke="#ff2a4d" strokeWidth="3" strokeLinecap="round" />
                </svg>
                <span>REPUBLIC OF<br />GAMERS</span>
              </span>
              <span>UEFI BIOS Utility · Advanced Mode</span>
            </div>
            <div className="guide-tabs">
              <span>My Favorites</span>
              <span>Main</span>
              <span className="on">Ai Tweaker</span>
              <span>Advanced</span>
              <span>Monitor</span>
            </div>
            <div className="guide-row"><span>Target CPU Speed</span><span>5300 MHz</span></div>
            <div className="guide-row"><span>Target DRAM Frequency</span><span>6000 MHz</span></div>
            <div className="guide-row hot"><span>{step.diagram === "asus-aico" ? "Ai Overclock Tuner" : step.title}</span><span className="guide-value">Auto <i /></span></div>
            <div className="guide-row"><span>Memory Frequency</span><span className="guide-value">Auto <i /></span></div>
            <div className="guide-row"><span>FCLK Frequency</span><span className="guide-value">Auto <i /></span></div>
            <div className="guide-row"><span>CPU Core Ratio</span><span className="guide-value">Auto <i /></span></div>
            <div className="guide-row dim"><span>› DRAM Timing Control</span><span></span></div>
            <div className="guide-row dim"><span>› Precision Boost Overdrive</span><span></span></div>
          </div>
          <div className="guide-stand" />
        </div>
      </div>
      <p className="guide-sentence">{step.sentence}</p>
      {index === 0 ? <p className="guide-brand">{label}. Enter BIOS with {biosKey(brand)}.</p> : null}
      <button className="guide-next" onClick={() => setIndex(last ? 0 : index + 1)}>
        {last ? "Start over" : "Next →"}
      </button>
      <div className="guide-home" aria-hidden="true" />
    </div>
  );

  if (!framed) {
    return page;
  }
  return (
    <div className="guide-phone-stage">
      <div className="guide-phone">{page}</div>
    </div>
  );
}
