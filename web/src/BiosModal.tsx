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
      <div className="rt-card rt-card-pad max-h-[90vh] w-full max-w-2xl overflow-auto">
        <div className="flex items-start justify-between gap-3">
          <div>
            <p className="text-sm uppercase tracking-[0.18em] rt-muted">BIOS guide</p>
            <h2 className="mt-1 text-xl font-semibold">{topic.toUpperCase()}</h2>
          </div>
          <button className="rt-btn rt-btn-ghost" onClick={onClose}>Close</button>
        </div>
        <p className="mt-4">Board: {board}</p>
        <p>BIOS: {biosVersion} ({biosDate})</p>
        <p className="mt-2 rt-muted">Enter BIOS with {biosKey(brand)}.</p>
        <div className="mt-4 flex flex-wrap gap-2">
          {BIOS_BRANDS.map((item) => (
            <button key={item.id} className={item.id === brand ? "rt-btn" : "rt-btn rt-btn-ghost"} onClick={() => onBrand(item.id)}>
              {item.label}
            </button>
          ))}
        </div>
        <p className="mt-4 leading-7">{biosSteps(topic, brand)}</p>
        <div className="mt-4 flex flex-col gap-4 md:flex-row md:items-start">
          {qr && <img src={qr} alt="QR code for this BIOS guide" className="h-36 w-36 rounded bg-white p-2" />}
          <div className="rt-muted">
            <p>Open this on your phone while you are in BIOS:</p>
            <a className="mt-1 block break-all underline" href={link}>{link}</a>
            <div className="mt-3 flex flex-wrap gap-2">
              <button className="rt-btn" onClick={onDiscord}>Send to me on Discord</button>
              <button className="rt-btn rt-btn-ghost" onClick={onRestart}>Restart into BIOS</button>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
