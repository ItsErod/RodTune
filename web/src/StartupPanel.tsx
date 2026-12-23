import type { OverlayProcess, StartupApp } from "./types";

export function StartupPanel({
  apps,
  keepIds,
  busy,
  onKeepChange,
  onApply,
  onToggle,
  onUndo
}: {
  apps: StartupApp[];
  keepIds: string[];
  busy: boolean;
  onKeepChange: (ids: string[]) => void;
  onApply: () => void;
  onToggle: (id: string, enabled: boolean) => void;
  onUndo: () => void;
}) {
  const keep = new Set(keepIds);
  return (
    <section id="startup-apps" className="scroll-mt-6 rounded-xl border border-zinc-800 bg-zinc-950 p-5">
      <div className="flex items-start justify-between gap-3">
        <div>
          <h2 className="text-lg font-semibold">Choose startup apps to keep</h2>
          <p className="mt-1 text-sm text-zinc-500">Checked apps stay enabled. Apply disables every unchecked app with the same StartupApproved flags Task Manager uses. Anti-cheat, drivers, and Windows Security stay locked.</p>
        </div>
        <a className="text-xs text-zinc-500 underline" href="#top">Back to top</a>
      </div>
      <div className="mt-3 flex flex-wrap gap-2">
        <button className="rounded-lg border border-zinc-700 px-3 py-1 text-sm" onClick={() => onKeepChange(apps.map((app) => app.id))}>Keep all</button>
        <button className="rounded-lg border border-zinc-700 px-3 py-1 text-sm" onClick={() => onKeepChange(apps.filter((app) => app.keepByDefault || app.locked).map((app) => app.id))}>Keep essentials only</button>
      </div>
      <div className="mt-3 space-y-2">
        {apps.map((app) => (
          <div key={app.id} className="flex flex-col gap-2 rounded-lg border border-zinc-800 p-3 text-sm md:flex-row md:items-center md:justify-between">
            <label className="flex items-start gap-2">
              <input
                type="checkbox"
                disabled={app.locked}
                checked={app.locked || keep.has(app.id)}
                onChange={(event) => onKeepChange(event.target.checked ? [...keepIds, app.id] : keepIds.filter((id) => id !== app.id))}
              />
              <span>
                <span className="font-medium text-zinc-100">{app.displayName}</span>
                <span className="mt-0.5 block text-xs text-zinc-500">{app.publisher || app.valueName} · {app.source || app.location} · {app.enabled === false ? "Disabled" : "Enabled"}{app.locked ? " · Locked" : ""}{app.requiresAdmin ? " · Needs admin" : ""}</span>
              </span>
            </label>
            {!app.locked && (
              <button className="rounded-md border border-zinc-700 px-3 py-1 text-xs" disabled={busy} onClick={() => onToggle(app.id, app.enabled === false)}>
                {app.enabled === false ? "Turn on" : "Turn off"}
              </button>
            )}
          </div>
        ))}
        {apps.length === 0 && <p className="text-sm text-zinc-500">No startup entries were found.</p>}
      </div>
      <div className="mt-3 flex flex-wrap gap-2">
        <button className="rounded-lg bg-zinc-100 px-4 py-2 text-sm font-semibold text-zinc-950" disabled={busy} onClick={onApply}>Apply</button>
        <button className="rounded-lg border border-zinc-700 px-4 py-2 text-sm" disabled={busy} onClick={onUndo}>Undo last apply</button>
      </div>
    </section>
  );
}

export function OverlayPanel({
  overlays,
  closeNames,
  busy,
  onCloseChange,
  onClose
}: {
  overlays: OverlayProcess[];
  closeNames: string[];
  busy: boolean;
  onCloseChange: (names: string[]) => void;
  onClose: () => void;
}) {
  const selected = new Set(closeNames);
  return (
    <section id="overlays" className="scroll-mt-6 rounded-xl border border-zinc-800 bg-zinc-950 p-5">
      <div className="flex items-start justify-between gap-3">
        <div>
          <h2 className="text-lg font-semibold">Overlays and background hogs</h2>
          <p className="mt-1 text-sm text-zinc-500">Nothing is closed unless you tick a dedicated overlay helper. Discord, Steam, launchers, browsers, and other user apps are never closed.</p>
        </div>
        <a className="text-xs text-zinc-500 underline" href="#top">Back to top</a>
      </div>
      <div className="mt-3 space-y-2">
        {overlays.map((overlay) => (
          overlay.canClose ? (
            <label key={overlay.processName} className="flex items-start gap-2 text-sm text-zinc-300">
              <input
                type="checkbox"
                checked={selected.has(overlay.processName)}
                onChange={(event) => onCloseChange(event.target.checked ? [...closeNames, overlay.processName] : closeNames.filter((name) => name !== overlay.processName))}
              />
              <span><span className="font-medium text-zinc-100">{overlay.name}</span>: {overlay.note}</span>
            </label>
          ) : (
            <p key={overlay.processName} className="text-sm text-zinc-300">
              <span className="font-medium text-zinc-100">{overlay.name}</span>: {overlay.note}
              {overlay.processName.toLowerCase().startsWith("discord") && <> <a className="underline" href="#guide-discord">Open Discord guide</a></>}
            </p>
          )
        ))}
      </div>
      <button className="mt-3 rounded-lg border border-zinc-700 px-4 py-2 text-sm" disabled={busy || closeNames.length === 0} onClick={onClose}>Close ticked overlay helpers</button>
    </section>
  );
}
