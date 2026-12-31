import { useMemo, useState } from "react";
import { BIOS_BRANDS, biosKey, guideSteps } from "./biosGuides";

export default function GuidePage() {
  const topic = window.location.pathname.split("/").filter(Boolean)[1] || "xmp";
  const brand = new URLSearchParams(window.location.search).get("brand") || "generic";
  const label = BIOS_BRANDS.find((item) => item.id === brand)?.label || "Other boards";
  const steps = useMemo(() => guideSteps(topic, brand), [topic, brand]);
  const [index, setIndex] = useState(0);
  const step = steps[Math.min(index, steps.length - 1)];
  const last = index >= steps.length - 1;
  const title = topic === "rebar" ? "Fix Resizable BAR in BIOS" : topic === "secureboot" ? "Check Secure Boot in BIOS" : "Fix XMP in BIOS";

  return (
    <div className="guide-shell">
      <p className="guide-kicker">FPSTune BIOS guide</p>
      <div className="guide-progress" aria-hidden="true">
        {steps.map((_, i) => (
          <span key={i} className={i <= index ? "on" : ""} />
        ))}
      </div>
      <p className="guide-step">Step {index + 1} of {steps.length}</p>
      <h1>{title}</h1>
      <p className="guide-brand">{label}. Enter BIOS with {biosKey(brand)}.</p>
      <div className="guide-diagram" data-diagram={step.diagram}>
        <div className="guide-screen">
          <div className="guide-bar">{label} BIOS</div>
          <p>{step.title}</p>
        </div>
      </div>
      <p className="guide-sentence">{step.sentence}</p>
      <button className="guide-next" onClick={() => setIndex(last ? 0 : index + 1)}>
        {last ? "Start over" : "Next"}
      </button>
    </div>
  );
}
