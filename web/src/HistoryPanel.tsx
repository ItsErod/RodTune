import { useMemo, useState } from "react";
import type { HistoryScan } from "./types";
import { diffScans } from "./history";

export function HistoryPanel({
  scans,
  onDelete,
  demoMode
}: {
  scans: HistoryScan[];
  onDelete?: () => void;
  demoMode: boolean;
}) {
  const ordered = useMemo(() => scans.slice().sort((a, b) => a.scannedAt.localeCompare(b.scannedAt)), [scans]);
  const newestFirst = useMemo(() => ordered.slice().reverse(), [ordered]);
  const [leftId, setLeftId] = useState(newestFirst[1]?.id ?? newestFirst[0]?.id ?? "");
  const [rightId, setRightId] = useState(newestFirst[0]?.id ?? "");
  const left = scans.find((scan) => scan.id === leftId) ?? newestFirst[1] ?? newestFirst[0];
  const right = scans.find((scan) => scan.id === rightId) ?? newestFirst[0];
  const diffs = left && right ? diffScans(left, right) : [];

  return (
    <section className="rt-stack">
      <div className="rt-card rt-card-pad">
        <div className="flex flex-col gap-4 md:flex-row md:items-start md:justify-between">
          <div>
            <p className="text-sm uppercase tracking-[0.18em] rt-muted">Scan history</p>
            <h2 className="mt-1 text-2xl font-semibold">Every scan from this PC</h2>
            <p className="mt-3 max-w-2xl rt-muted">
              FPSTune saves a sanitized copy of each scan so you can come back later with no account. History is saved even when auto-send to Erod is off. Done and Clean Up keeps the per-PC history key and Undo backups.
            </p>
          </div>
          {onDelete && (
            <button
              className="rt-btn rt-btn-ghost"
              onClick={() => {
                if (window.confirm("Delete every saved scan for this PC? This cannot be undone.")) onDelete();
              }}
            >
              Delete my history
            </button>
          )}
        </div>
        {demoMode && <p className="mt-4 rt-muted">Demo Mode is showing sample history, not a real PC.</p>}
      </div>

      <div className="rt-card rt-card-pad">
        <h3 className="text-lg font-semibold">Score trend</h3>
        <ScoreChart scans={ordered} />
      </div>

      <div className="rt-card rt-card-pad">
        <h3 className="text-lg font-semibold">Timeline</h3>
        <div className="mt-4 grid gap-3">
          {newestFirst.map((scan) => (
            <div key={scan.id} className="rounded-2xl border p-4" style={{ borderColor: "var(--card-border)" }}>
              <p className="font-medium">{formatWhen(scan.scannedAt)} · {scan.healthScore}/100 ({scan.healthGrade})</p>
              <p className="mt-1 rt-muted">{scan.payload.cpu} · {scan.payload.gpu}</p>
              <p className="mt-1 rt-muted">{scan.payload.issues[0] || "No top issue saved."}</p>
              {scan.payload.appliedFixes.length > 0 && <p className="mt-1">Applied: {scan.payload.appliedFixes.join("; ")}</p>}
              {(scan.payload.undoneFixes?.length ?? 0) > 0 && <p className="mt-1">Undone: {scan.payload.undoneFixes?.join("; ")}</p>}
            </div>
          ))}
          {newestFirst.length === 0 && (
            <div className="empty-state">
              <h3>No scans saved yet</h3>
              <p className="rt-muted">Run a scan and this PC's score trend will show up here.</p>
            </div>
          )}
        </div>
      </div>

      {newestFirst.length >= 2 && left && right && (
        <div className="rt-card rt-card-pad">
          <h3 className="text-lg font-semibold">Compare two scans</h3>
          <div className="mt-4 grid gap-4 md:grid-cols-2">
            <label>
              Earlier scan
              <select className="mt-2 w-full rounded-xl border px-3 py-3" style={{ borderColor: "var(--card-border)", background: "transparent", color: "var(--text)" }} value={left.id} onChange={(event) => setLeftId(event.target.value)}>
                {newestFirst.map((scan) => <option key={scan.id} value={scan.id}>{formatWhen(scan.scannedAt)} · {scan.healthScore}</option>)}
              </select>
            </label>
            <label>
              Later scan
              <select className="mt-2 w-full rounded-xl border px-3 py-3" style={{ borderColor: "var(--card-border)", background: "transparent", color: "var(--text)" }} value={right.id} onChange={(event) => setRightId(event.target.value)}>
                {newestFirst.map((scan) => <option key={scan.id} value={scan.id}>{formatWhen(scan.scannedAt)} · {scan.healthScore}</option>)}
              </select>
            </label>
          </div>
          <ul className="mt-4 grid gap-2">
            {diffs.map((line) => <li key={line}>{line}</li>)}
          </ul>
        </div>
      )}
    </section>
  );
}

export function ScoreChart({ scans }: { scans: HistoryScan[] }) {
  if (scans.length === 0) {
    return (
      <div className="empty-state mt-3">
        <h3>No score trend yet</h3>
        <p className="rt-muted">Scan this PC to start a score trend.</p>
      </div>
    );
  }

  const width = 560;
  const height = 188;
  const padX = 28;
  const padTop = 22;
  const padBottom = 36;
  const points = scans.map((scan, index) => {
    const x = scans.length === 1 ? width / 2 : padX + (index * (width - padX * 2)) / (scans.length - 1);
    const y = padTop + ((100 - scan.healthScore) / 100) * (height - padTop - padBottom);
    return { x, y, scan };
  });

  return (
    <svg className="mt-3 w-full" viewBox={`0 0 ${width} ${height}`} role="img" aria-label="Health score trend">
      <polyline fill="none" stroke="var(--text)" strokeWidth="3" points={points.map((point) => `${point.x},${point.y}`).join(" ")} />
      {points.map(({ x, y, scan }) => (
        <g key={scan.id}>
          <circle cx={x} cy={y} r="4" fill="var(--accent)" />
          <text x={x} y={y - 8} textAnchor="middle" fill="var(--text)" fontSize="14">{scan.healthScore}</text>
          <text x={x} y={height - 12} textAnchor="middle" fill="var(--muted)" fontSize="14">{shortDate(scan.scannedAt)}</text>
        </g>
      ))}
    </svg>
  );
}

function shortDate(value: string) {
  const date = new Date(value);
  return Number.isNaN(date.getTime()) ? value : date.toLocaleDateString();
}

function formatWhen(value: string) {
  const date = new Date(value);
  return Number.isNaN(date.getTime()) ? value : date.toLocaleString();
}
