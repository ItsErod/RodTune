import { biosBrandLabel, biosInsideSteps, biosTitle, bootKeyTip } from "./biosGuides";

export default function GuidePage() {
  const topic = window.location.pathname.split("/").filter(Boolean)[1] || "xmp";
  const brand = new URLSearchParams(window.location.search).get("brand") || "generic";
  return (
    <div className="mx-auto min-h-screen max-w-lg px-4 py-8">
      <p className="text-sm text-zinc-400">RodTune guide for {biosBrandLabel(brand)}</p>
      <h1 className="rt-title rt-title-small mt-2">{biosTitle(topic)}</h1>
      <p className="mt-4 text-lg leading-8 text-zinc-300">Keep this open on your phone while you use the startup screen (BIOS) on your PC.</p>
      <ol className="rt-steps mt-6 text-lg leading-8">
        {biosInsideSteps(topic, brand).map((step) => <li key={step}>{step}</li>)}
      </ol>
      <p className="mt-6 text-zinc-400">{bootKeyTip(brand)}</p>
    </div>
  );
}
