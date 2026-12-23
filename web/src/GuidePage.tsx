import { BIOS_BRANDS, biosKey, biosSteps } from "./biosGuides";

export default function GuidePage() {
  const topic = window.location.pathname.split("/").filter(Boolean)[1] || "xmp";
  const brand = new URLSearchParams(window.location.search).get("brand") || "generic";
  const label = BIOS_BRANDS.find((item) => item.id === brand)?.label || "Other boards";
  return (
    <div className="mx-auto min-h-screen max-w-lg px-4 py-8">
      <p className="text-xs uppercase tracking-[0.18em] text-zinc-500">RodTune BIOS guide</p>
      <h1 className="mt-2 text-2xl font-semibold">{topic.toUpperCase()}</h1>
      <p className="mt-2 text-sm text-zinc-400">{label}. Enter BIOS with {biosKey(brand)}.</p>
      <p className="mt-4 text-base leading-7 text-zinc-200">{biosSteps(topic, brand)}</p>
    </div>
  );
}
