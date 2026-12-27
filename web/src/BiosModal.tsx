import { useEffect, useState } from "react";
import { BIOS_BRANDS, biosBrandLabel, biosInsideSteps, biosTitle, bootKeyTip, guideShareUrl } from "./biosGuides";

export function BiosModal({
  topic,
  brand,
  board,
  biosVersion,
  biosDate,
  status,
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
  status: string;
  onBrand: (brand: string) => void;
  onClose: () => void;
  onRestart: () => void;
  onDiscord: () => void;
}) {
  const link = guideShareUrl(topic, brand);
  const [qr, setQr] = useState("");
  const [sent, setSent] = useState(false);

  useEffect(() => {
    let cancelled = false;
    void import("qrcode").then((QRCode) => QRCode.toDataURL(link, { margin: 1, width: 180 })).then((url) => {
      if (!cancelled) setQr(url);
    }).catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, [link]);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onClose]);

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/80 p-4" onClick={(event) => { if (event.target === event.currentTarget) onClose(); }}>
      <div className="rt-panel max-h-[90vh] w-full max-w-2xl overflow-auto" role="dialog" aria-modal="true" aria-labelledby="bios-title">
        <div className="flex items-start justify-between gap-4">
          <h2 id="bios-title" className="text-2xl font-semibold">{biosTitle(topic)}</h2>
          <button className="rt-link shrink-0" autoFocus onClick={onClose}>Close</button>
        </div>
        <p className="mt-3 leading-7 text-zinc-300">You change this on your PC's startup screen, called the BIOS. It opens before Windows does, so you'll need these steps on your phone. If you're unsure, do this one with a friend.</p>
        <ol className="rt-steps mt-6 leading-7">
          <li>
            <p>Point your phone's camera at this square to open the steps on your phone.</p>
            {qr && <img src={qr} alt="QR code that opens this guide on your phone" className="mt-3 h-40 w-40 rounded bg-white p-2" />}
            <p className="mt-2 text-sm text-zinc-400">No camera? <button className="rt-link" onClick={() => { setSent(true); onDiscord(); }}>Send it to me on Discord</button> or go to <a className="break-all underline" href={link}>{link.replace("https://", "")}</a></p>
            {sent && status && <p className="mt-2 text-sm text-emerald-400" role="status">{status}</p>}
          </li>
          <li>
            <p>Save anything you have open, then click this. Your PC restarts and opens the startup screen for you.</p>
            <button className="rt-button mt-3" onClick={() => { setSent(true); onRestart(); }}>Restart and take me there</button>
          </li>
          {biosInsideSteps(topic, brand).map((step) => <li key={step}>{step}</li>)}
        </ol>
        <details className="rt-fold mt-6">
          <summary>These steps are for {biosBrandLabel(brand)}. Not your PC?</summary>
          <div>
            <p>Your PC says its main board is {board}, with BIOS {biosVersion} ({biosDate}).</p>
            <div className="mt-3 flex flex-wrap gap-2">
              {BIOS_BRANDS.map((item) => (
                <button key={item.id} aria-pressed={item.id === brand} className={`rounded-md px-3 py-2 text-sm ${item.id === brand ? "bg-zinc-100 text-zinc-950" : "border border-zinc-700"}`} onClick={() => onBrand(item.id)}>
                  {item.label}
                </button>
              ))}
            </div>
            <p className="mt-3">{bootKeyTip(brand)}</p>
          </div>
        </details>
      </div>
    </div>
  );
}
