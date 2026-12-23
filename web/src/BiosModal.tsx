import { useEffect, useState } from "react";
import { BIOS_BRANDS, biosKey, biosSteps, guideShareUrl } from "./biosGuides";

export function BiosModal({
  topic,
  brand,
  board,
  biosVersion,
  biosDate,
  onBrand,
  onClose,
  onRestart,
  onDiscord
}: {
  topic: string;
  brand: string;
  board: string;
  biosVersion: string;
  biosDate: string;
  onBrand: (brand: string) => void;
  onClose: () => void;
  onRestart: () => void;
  onDiscord: () => void;
}) {
  const link = guideShareUrl(topic, brand);
  const [qr, setQr] = useState("");

  useEffect(() => {
    let cancelled = false;
    void import("qrcode").then((QRCode) => QRCode.toDataURL(link, { margin: 1, width: 180 })).then((url) => {
      if (!cancelled) setQr(url);
    }).catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, [link]);

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4">
      <div className="max-h-[90vh] w-full max-w-2xl overflow-auto rounded-xl border border-zinc-800 bg-zinc-950 p-5">
        <div className="flex items-start justify-between gap-3">
          <div>
            <p className="text-xs uppercase tracking-[0.18em] text-zinc-500">BIOS guide</p>
            <h2 className="mt-1 text-xl font-semibold">{topic.toUpperCase()}</h2>
          </div>
          <button className="rounded-lg border border-zinc-700 px-3 py-1 text-sm" onClick={onClose}>Close</button>
        </div>
        <p className="mt-3 text-sm text-zinc-300">Board: {board}</p>
        <p className="text-sm text-zinc-300">BIOS: {biosVersion} ({biosDate})</p>
        <p className="mt-2 text-sm text-zinc-400">Enter BIOS with {biosKey(brand)}.</p>
        <div className="mt-3 flex flex-wrap gap-1">
          {BIOS_BRANDS.map((item) => (
            <button key={item.id} className={`rounded-md px-2 py-1 text-xs ${item.id === brand ? "bg-zinc-100 text-zinc-950" : "border border-zinc-700"}`} onClick={() => onBrand(item.id)}>
              {item.label}
            </button>
          ))}
        </div>
        <p className="mt-4 text-sm leading-6 text-zinc-300">{biosSteps(topic, brand)}</p>
        <div className="mt-4 flex flex-col gap-4 md:flex-row md:items-start">
          {qr && <img src={qr} alt="QR code for this BIOS guide" className="h-36 w-36 rounded bg-white p-2" />}
          <div className="text-sm text-zinc-400">
            <p>Open this on your phone while you are in BIOS:</p>
            <a className="mt-1 block break-all text-zinc-100 underline" href={link}>{link}</a>
            <div className="mt-3 flex flex-wrap gap-2">
              <button className="rounded-lg bg-zinc-100 px-3 py-2 text-sm font-semibold text-zinc-950" onClick={onDiscord}>Send to me on Discord</button>
              <button className="rounded-lg border border-zinc-700 px-3 py-2 text-sm" onClick={onRestart}>Restart into BIOS</button>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
