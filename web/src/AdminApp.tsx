import { useEffect, useState } from "react";
import { listAdminDevices, loadAdminDevice, loadConfig } from "./api";
import { HistoryPanel, ScoreChart } from "./HistoryPanel";
import type { HistoryDevice, HistoryScan, SiteConfig } from "./types";

const TOKEN_KEY = "rodtune.adminToken";

export default function AdminApp() {
  const [config, setConfig] = useState<SiteConfig | null>(null);
  const [token, setToken] = useState("");
  const [draft, setDraft] = useState("");
  const [unlocked, setUnlocked] = useState(false);
  const [devices, setDevices] = useState<HistoryDevice[]>([]);
  const [selected, setSelected] = useState<HistoryDevice | null>(null);
  const [scans, setScans] = useState<HistoryScan[]>([]);
  const [status, setStatus] = useState("Enter the admin token to see every PC.");

  useEffect(() => {
    void loadConfig().then(setConfig);
  }, []);

  useEffect(() => {
    if (!config) return;
    const stored = sessionStorage.getItem(TOKEN_KEY) ?? "";
    if (stored) void unlock(stored, config.adminEndpoint || "/api/admin");
  }, [config]);

  async function unlock(activeToken: string, endpoint: string) {
    try {
      const result = await listAdminDevices(endpoint, activeToken);
      sessionStorage.setItem(TOKEN_KEY, activeToken);
      setToken(activeToken);
      setUnlocked(true);
      setDevices(result.devices);
      setStatus(result.devices.length ? `${result.devices.length} PC${result.devices.length === 1 ? "" : "s"} saved.` : "No PCs have saved history yet.");
    } catch (error) {
      sessionStorage.removeItem(TOKEN_KEY);
      setToken("");
      setUnlocked(false);
      setDevices([]);
      setSelected(null);
      setDraft("");
      setStatus(error instanceof Error && error.message === "Admin token required." ? "That admin token was not accepted." : (error instanceof Error ? error.message : "Admin request failed."));
    }
  }

  async function openDevice(device: HistoryDevice) {
    if (!config) return;
    try {
      const result = await loadAdminDevice(config.adminEndpoint || "/api/admin", token, device.historyKey);
      setSelected(result.device);
      setScans(result.scans);
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Could not load that PC.");
    }
  }

  if (!unlocked) {
    return (
      <div className="mx-auto min-h-screen max-w-lg px-4 py-16">
        <p className="text-xs font-medium uppercase tracking-[0.22em] text-zinc-500">RodTune admin</p>
        <h1 className="mt-2 text-3xl font-semibold">Private scan history</h1>
        <p className="mt-3 text-sm text-zinc-400">This page lists every PC that saved a scan. There is no public directory and no account system.</p>
        <form
          className="mt-6"
          onSubmit={(event) => {
            event.preventDefault();
            if (!config) return;
            void unlock(draft.trim(), config.adminEndpoint || "/api/admin");
          }}
        >
          <label className="block text-sm text-zinc-300">
            Admin token
            <input className="mt-1 w-full rounded-lg border border-zinc-800 bg-zinc-950 px-3 py-2" type="password" value={draft} onChange={(event) => setDraft(event.target.value)} />
          </label>
          <button className="mt-4 rounded-lg bg-zinc-100 px-4 py-2 text-sm font-semibold text-zinc-950" type="submit">
            Open admin
          </button>
        </form>
        <p className="mt-4 text-sm text-zinc-500">{status}</p>
      </div>
    );
  }

  return (
    <div className="mx-auto min-h-screen max-w-6xl px-4 py-10">
      <header className="mb-6 flex flex-col gap-3 md:flex-row md:items-end md:justify-between">
        <div>
          <p className="text-xs font-medium uppercase tracking-[0.22em] text-zinc-500">RodTune admin</p>
          <h1 className="mt-2 text-3xl font-semibold">Friends and PCs</h1>
        </div>
        <button className="rounded-lg border border-zinc-700 px-4 py-2 text-sm" onClick={() => { sessionStorage.removeItem(TOKEN_KEY); setToken(""); setUnlocked(false); setSelected(null); setStatus("Enter the admin token to see every PC."); }}>
          Forget token
        </button>
      </header>

      <div className="overflow-hidden rounded-xl border border-zinc-800">
        <table className="w-full text-left text-sm">
          <thead className="bg-zinc-950 text-zinc-400">
            <tr>
              <th className="px-4 py-3 font-medium">Name</th>
              <th className="px-4 py-3 font-medium">Latest score</th>
              <th className="px-4 py-3 font-medium">Scans</th>
              <th className="px-4 py-3 font-medium">Last seen</th>
            </tr>
          </thead>
          <tbody>
            {devices.map((device) => (
              <tr key={device.historyKey} className="cursor-pointer border-t border-zinc-800 hover:bg-zinc-900" onClick={() => void openDevice(device)}>
                <td className="px-4 py-3">{device.displayName || "Unnamed PC"}</td>
                <td className="px-4 py-3">{device.latestScore}/100 ({device.latestGrade})</td>
                <td className="px-4 py-3">{device.scanCount}</td>
                <td className="px-4 py-3">{new Date(device.lastSeen).toLocaleString()}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>

      {selected && (
        <div className="mt-6 space-y-4">
          <div className="rounded-xl border border-zinc-800 bg-zinc-950 p-5">
            <h2 className="text-lg font-semibold">{selected.displayName || "Unnamed PC"}</h2>
            <p className="mt-1 text-sm text-zinc-400">{selected.scanCount} scans · last seen {new Date(selected.lastSeen).toLocaleString()}</p>
            <ScoreChart scans={scans.slice().sort((a, b) => a.scannedAt.localeCompare(b.scannedAt))} />
          </div>
          <HistoryPanel scans={scans} demoMode={false} />
        </div>
      )}

      <p className="mt-6 text-sm text-zinc-500">{status}</p>
    </div>
  );
}
