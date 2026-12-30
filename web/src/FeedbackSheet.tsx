import { useEffect, useState } from "react";
import { AnimatePresence, motion } from "motion/react";
import { APP_VERSION, PRODUCT_NAME } from "./brand";

export type FeedbackKind = "idea" | "bug" | "other";

const KINDS: { id: FeedbackKind; label: string }[] = [
  { id: "idea", label: "Idea" },
  { id: "bug", label: "Bug" },
  { id: "other", label: "Other" }
];

export function FeedbackSheet({
  open,
  defaultName,
  specs,
  onClose
}: {
  open: boolean;
  defaultName: string;
  specs: string;
  onClose: () => void;
}) {
  const [kind, setKind] = useState<FeedbackKind>("idea");
  const [message, setMessage] = useState("");
  const [name, setName] = useState(defaultName);
  const [includeSpecs, setIncludeSpecs] = useState(true);
  const [company, setCompany] = useState("");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [sent, setSent] = useState(false);

  useEffect(() => {
    if (!open) return;
    setName(defaultName);
    setError("");
    setSent(false);
  }, [open, defaultName]);

  useEffect(() => {
    if (!open) return;
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, onClose]);

  async function send() {
    const trimmed = message.trim();
    if (trimmed.length < 10) {
      setError("Write at least 10 characters.");
      return;
    }
    if (trimmed.length > 2000) {
      setError("Keep the message under 2000 characters.");
      return;
    }
    setBusy(true);
    setError("");
    try {
      const response = await fetch("/api/feedback", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          type: kind,
          message: trimmed,
          name: name.trim(),
          specs: includeSpecs ? specs : "",
          appVersion: APP_VERSION,
          company
        })
      });
      const payload = await response.json().catch(() => ({ ok: false, error: "Could not send that note." })) as { ok?: boolean; error?: string };
      if (!response.ok || !payload.ok) {
        setError(payload.error || "Could not send that note. Try again in a moment.");
        return;
      }
      setSent(true);
      setMessage("");
    } catch {
      setError("Could not reach FPSTune. Check the connection and try again.");
    } finally {
      setBusy(false);
    }
  }

  return (
    <AnimatePresence>
      {open && (
        <motion.div className="feedback-backdrop" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }} onClick={onClose}>
          <motion.div
            className="rt-card feedback-sheet"
            role="dialog"
            aria-modal="true"
            aria-labelledby="feedback-title"
            initial={{ opacity: 0, y: 28 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: 18 }}
            transition={{ type: "spring", stiffness: 280, damping: 26 }}
            onClick={(event) => event.stopPropagation()}
          >
            {sent ? (
              <motion.div className="feedback-success" initial={{ opacity: 0, scale: 0.92 }} animate={{ opacity: 1, scale: 1 }}>
                <motion.div className="feedback-check" initial={{ scale: 0.4 }} animate={{ scale: 1 }} transition={{ type: "spring", stiffness: 320, damping: 16 }}>✓</motion.div>
                <h2 id="feedback-title">Sent! Ethan reads every one.</h2>
                <p className="rt-muted">Thanks for helping make {PRODUCT_NAME} better.</p>
                <button className="rt-btn" onClick={onClose}>Close</button>
              </motion.div>
            ) : (
              <>
                <div className="feedback-head">
                  <div>
                    <h2 id="feedback-title">Send feedback</h2>
                    <p className="rt-muted">Ideas and bugs go to Ethan. Nothing is built until he approves it.</p>
                  </div>
                  <button className="rt-btn rt-btn-ghost" onClick={onClose}>Close</button>
                </div>
                <div className="feedback-kinds" role="group" aria-label="Feedback type">
                  {KINDS.map((item) => (
                    <button key={item.id} type="button" className={"rt-btn " + (kind === item.id ? "" : "rt-btn-ghost")} aria-pressed={kind === item.id} onClick={() => setKind(item.id)}>
                      {item.label}
                    </button>
                  ))}
                </div>
                <label className="feedback-field">
                  Message
                  <textarea className="feedback-message" value={message} maxLength={2000} onChange={(event) => setMessage(event.target.value)} placeholder="What should change, or what went wrong?" />
                  <span className="rt-muted">{message.trim().length}/2000</span>
                </label>
                <label className="feedback-field">
                  Name or Discord handle, optional
                  <input value={name} maxLength={80} onChange={(event) => setName(event.target.value)} />
                </label>
                <label className="feedback-checkrow">
                  <input type="checkbox" checked={includeSpecs} onChange={(event) => setIncludeSpecs(event.target.checked)} />
                  Include my PC specs
                </label>
                <p className="rt-muted feedback-specs">{includeSpecs ? (specs || "App version " + APP_VERSION + ". Connect FPSTune to attach PC specs.") : "App version " + APP_VERSION + " still goes with the note."}</p>
                <label className="feedback-hp" aria-hidden="true">
                  Company
                  <input tabIndex={-1} autoComplete="off" value={company} onChange={(event) => setCompany(event.target.value)} />
                </label>
                {error && <p className="feedback-error" role="alert">{error}</p>}
                <button className="rt-btn" disabled={busy} onClick={() => void send()}>{busy ? "Sending..." : "Send feedback"}</button>
              </>
            )}
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
