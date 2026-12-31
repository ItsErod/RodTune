import { DOWNLOAD_URL, PRODUCT_NAME, SETUP_URL } from "./brand";

export default function DownloadPage() {
  return (
    <div className="download-shell">
      <header className="download-top">
        <div className="download-brand">
          <span className="download-mark" aria-hidden="true" />
          <strong>{PRODUCT_NAME}</strong>
        </div>
        <a className="download-link" href={DOWNLOAD_URL}>Download exe</a>
      </header>
      <main className="download-main">
        <p className="download-kicker">Windows gaming PC tune-up</p>
        <h1>Make your games run smoother.</h1>
        <p className="download-lead">
          FPSTune is a desktop app. One button scans your PC, creates a restore point, and applies only safe fixes.
          Existing tray users update automatically. Nobody needs to download again.
        </p>
        <div className="download-actions">
          <a className="download-primary" href={SETUP_URL}>Download FPSTune</a>
          <a className="download-secondary" href={DOWNLOAD_URL}>Get the portable exe</a>
        </div>
        <ul className="download-points">
          <li>Restore point first</li>
          <li>Undo anytime</li>
          <li>Never closes Discord or apps you use</li>
          <li>Temperatures in C</li>
        </ul>
      </main>
    </div>
  );
}
