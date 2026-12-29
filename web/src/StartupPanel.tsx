import { useMemo, useState } from "react";
import type { OverlayProcess, StartupApp } from "./types";
import { groupStartupApps, type StartupGroup } from "./startupGroups";

function Switch({ on, pending, disabled, label, onFlip }: { on: boolean; pending: boolean; disabled: boolean; label: string; onFlip: () => void }) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={on}
      aria-label={label}
      disabled={disabled || pending}
      onClick={onFlip}
      className={`relative inline-flex h-7 w-12 shrink-0 items-center rounded-full border transition-colors duration-200 ${on ? "border-emerald-400 bg-emerald-500" : "border-zinc-600 bg-zinc-800"} ${disabled ? "cursor-not-allowed opacity-60" : "cursor-pointer"}`}
    >
      <span className={`inline-flex h-5 w-5 items-center justify-center rounded-full bg-white shadow transition-transform duration-200 ${on ? "translate-x-6" : "translate-x-1"}`}>
        {pending && <span className="h-3 w-3 animate-spin rounded-full border-2 border-zinc-400 border-t-transparent" aria-hidden="true" />}
      </span>
    </button>
  );
}

export function StartupPanel({
  apps,
  busy,
  onToggle,
  onUndo
}: {
  apps: StartupApp[];
  busy: boolean;
  onToggle: (ids: string[], enabled: boolean) => Promise<{ ok: boolean; message?: string }>;
  onUndo: () => void;
}) {
  const groups = useMemo(() => groupStartupApps(apps), [apps]);
  const [pending, setPending] = useState<Record<string, boolean>>({});
  const [optimistic, setOptimistic] = useState<Record<string, boolean>>({});
  const [errors, setErrors] = useState<Record<string, string>>({});
  const [open, setOpen] = useState<Record<string, boolean>>({});

  async function flip(group: StartupGroup) {
    const current = optimistic[group.key] ?? group.enabled;
    const want = !current;
    setErrors((e) => ({ ...e, [group.key]: "" }));
    setPending((p) => ({ ...p, [group.key]: true }));
    setOptimistic((o) => ({ ...o, [group.key]: want }));
    try {
      const result = await onToggle(group.apps.map((app) => app.id), want);
      if (!result.ok) {
        setOptimistic((o) => ({ ...o, [group.key]: current }));
        setErrors((e) => ({ ...e, [group.key]: result.message || "Could not change this. It was put back." }));
      }
    } catch (error) {
      setOptimistic((o) => ({ ...o, [group.key]: current }));
      setErrors((e) => ({ ...e, [group.key]: error instanceof Error ? error.message : "Could not change this. It was put back." }));
    } finally {
      setPending((p) => ({ ...p, [group.key]: false }));
      setOptimistic((o) => {
        const next = { ...o };
        delete next[group.key];
        return next;
      });
    }
  }

  const onCount = groups.filter((g) => g.enabled).length;

  return (
    <section id="startup-apps" className="rt-card scroll-mt-6 p-5">
      <div className="flex items-start justify-between gap-3">
        <div>
          <h2 className="text-lg font-semibold">Startup apps</h2>
          <p className="mt-1 text-sm rt-muted">Flip a switch to choose what starts with Windows. Changes apply right away and can be undone. Anti-cheat, drivers, and Windows Security stay locked.</p>
          <p className="mt-1 text-xs rt-muted">{onCount} of {groups.length} on at startup</p>
        </div>
      </div>
      <div className="mt-3 rounded-lg border" style={{ borderColor: "var(--card-border)" }}>
        {groups.map((group) => {
          const on = optimistic[group.key] ?? group.enabled;
          const isPending = !!pending[group.key];
          const details = [...group.sources, group.requiresAdmin ? "Needs admin" : "", group.locked ? "Locked for safety" : ""].filter(Boolean).join(" \u00b7 ");
          return (
            <div key={group.key} className="flex items-center justify-between gap-3 border-b px-3 py-2.5 text-sm last:border-b-0" style={{ borderColor: "var(--card-border)" }}>
              <div className="min-w-0">
                <div className="flex flex-wrap items-center gap-2">
                  <span className="font-medium">{group.name}</span>
                  <span className="text-xs rt-muted">{isPending ? "Saving..." : on ? "On" : "Off"}</span>
                  {group.locked && <span className="rounded border px-1.5 text-[10px] uppercase tracking-wide rt-muted" style={{ borderColor: "var(--card-border)" }}>Locked</span>}
                </div>
                <button type="button" className="mt-0.5 text-[11px] rt-muted underline decoration-dotted" onClick={() => setOpen((o) => ({ ...o, [group.key]: !o[group.key] }))} title={details}>
                  Details
                </button>
                {open[group.key] && <p className="mt-0.5 text-[11px] rt-muted">{details}{group.apps.length > 1 ? ` \u00b7 ${group.apps.length} entries, switched together` : ""}</p>}
                {errors[group.key] && <p className="mt-0.5 text-xs" style={{ color: "var(--danger)" }} role="alert">{errors[group.key]}</p>}
              </div>
              {group.locked ? (
                <Switch on={on} pending={false} disabled label={`${group.name} is locked`} onFlip={() => undefined} />
              ) : (
                <Switch on={on} pending={isPending} disabled={busy && !isPending} label={`${group.name} starts with Windows`} onFlip={() => void flip(group)} />
              )}
            </div>
          );
        })}
        {groups.length === 0 && <p className="px-3 py-3 text-sm rt-muted">No startup apps were found.</p>}
      </div>
      <div className="mt-3">
        <button className="rt-btn rt-btn-ghost" disabled={busy} onClick={onUndo}>Undo last change</button>
      </div>
    </section>
  );
}

export function OverlayPanel({
  overlays,
  closeNames,
  busy,
  onCloseChange,
  onClose,
  onKeepChange
}: {
  overlays: OverlayProcess[];
  closeNames: string[];
  busy: boolean;
  onCloseChange: (names: string[]) => void;
  onClose: () => void;
  onKeepChange?: (processName: string, kept: boolean) => void;
}) {
  const selected = new Set(closeNames);
  return (
    <section id="overlays" className="rt-card scroll-mt-6 p-5">
      <div className="flex items-start justify-between gap-3">
        <div>
          <h2 className="text-lg font-semibold">Overlays and background apps</h2>
          <p className="mt-1 text-sm rt-muted">Tick "I use this, keep it" for apps you want running. Kept apps stop costing points and stay remembered. Nothing is closed unless you tick a dedicated overlay helper. Discord, Steam, launchers, browsers, and other user apps are never closed.</p>
        </div>
      </div>
      <div className="mt-3 space-y-2">
        {overlays.map((overlay) => (
          <div key={overlay.processName} className="flex flex-col gap-1 rounded-lg border p-3 text-sm md:flex-row md:items-start md:justify-between" style={{ borderColor: "var(--card-border)" }}>
            <div>
              {overlay.canClose ? (
                <label className="flex items-start gap-2">
                  <input
                    type="checkbox"
                    checked={selected.has(overlay.processName)}
                    onChange={(event) => onCloseChange(event.target.checked ? [...closeNames, overlay.processName] : closeNames.filter((name) => name !== overlay.processName))}
                  />
                  <span><span className="font-medium">{overlay.name}</span>: {overlay.note}</span>
                </label>
              ) : (
                <p>
                  <span className="font-medium">{overlay.name}</span>: {overlay.note}
                </p>
              )}
            </div>
            <label className="flex shrink-0 items-center gap-2 text-xs">
              <input
                type="checkbox"
                checked={!!overlay.kept}
                disabled={busy}
                onChange={(event) => onKeepChange?.(overlay.processName, event.target.checked)}
              />
              I use this, keep it
            </label>
          </div>
        ))}
      </div>
      <button className="rt-btn mt-3" disabled={busy || closeNames.length === 0} onClick={onClose}>Close ticked overlay helpers</button>
    </section>
  );
}
