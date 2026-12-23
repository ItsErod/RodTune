import { useEffect, useMemo, useState, type ReactNode } from "react";
import { AnimatePresence, motion } from "motion/react";
import {
  applyAll,
  applyFix,
  cleanupHelper,
  listBackups,
  loadConfig,
  pairWithCode,
  pingHelper,
  scanPc,
  sendReport,
  undoBackup,
  type HelperTarget
} from "./api";
import { demoReport } from "./demo";
import { formatBytes } from "./privacy";
import { buildReportPayload, fixName, payloadMarkdown, severityLabel, severityRank } from "./report";
import type { BackupItem, ScanReport, SiteConfig } from "./types";

const defaultConfig: SiteConfig = {
  autoSendReport: true,
  reportEndpoint: "/api/report",
  helperDownloadUrl: "https://github.com/ItsErod/RodTune/releases/latest/download/RodTune-Helper.exe"
};

export default function App() {
  const [config, setConfig] = useState<SiteConfig>(defaultConfig);
  const [displayName, setDisplayName] = useState("");
  const [demoMode, setDemoMode] = useState(false);
  const [autoSend, setAutoSend] = useState(true);
  const [pairingCode, setPairingCode] = useState("");
  const [port, setPort] = useState(47821);
  const [target, setTarget] = useState<HelperTarget | null>(null);
  const [report, setReport] = useState<ScanReport | null>(null);
  const [status, setStatus] = useState("Download the helper, or open this page from RodTune-Helper.exe to pair automatically.");
  const [busy, setBusy] = useState(false);
  const [previewOpen, setPreviewOpen] = useState(false);
  const [selectedStartup, setSelectedStartup] = useState<string[]>([]);
  const [backups, setBackups] = useState<BackupItem[]>([]);
  const [deleteBackups, setDeleteBackups] = useState(false);
  const [copyFallback, setCopyFallback] = useState(false);
  const [restorePoint, setRestorePoint] = useState(false);

  const payload = useMemo(
    () => (report ? buildReportPayload(report, displayName, report.appliedFixes.length ? "updated" : "scan") : null),
    [report, displayName]
  );

  useEffect(() => {
    void loadConfig().then((loaded) => {
      setConfig(loaded);
      setAutoSend(loaded.autoSendReport);
    });

    const params = new URLSearchParams(window.location.search);
    const urlPort = Number(params.get("port") || "47821");
    const urlToken = params.get("token");
    setPort(urlPort);
    if (urlToken) {
      void connect({ port: urlPort, token: urlToken }, true);
    }
  }, []);

  async function connect(next: HelperTarget, scanAfter: boolean) {
    setBusy(true);
    try {
      const alive = await pingHelper(next.port);
      if (!alive) {
        throw new Error("RodTune Helper is not running on this PC.");
      }
      setTarget(next);
      setDemoMode(false);
      setStatus("Connected to the local helper.");
      if (scanAfter) {
        await runScan(next);
      }
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Could not connect.");
    } finally {
      setBusy(false);
    }
  }

  async function runScan(active = target) {
    if (demoMode || !active) {
      const next = structuredClone(demoReport);
      setReport(next);
      setStatus("Demo Mode is showing a sample gaming PC. Auto-send stays off for sample data.");
      return;
    }

    setBusy(true);
    setStatus("Scanning hardware, Windows gaming settings, and caches...");
    try {
      const next = await scanPc(active);
      setReport(next);
      setBackups(await listBackups(active));
      setStatus(`Scan finished. Health ${next.healthScore}/100 (${next.healthGrade}).`);
      if (autoSend) {
        await submitReport(next, "scan");
      }
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Scan failed.");
    } finally {
      setBusy(false);
    }
  }

  async function submitReport(current: ScanReport, kind: "scan" | "updated") {
    const body = buildReportPayload(current, displayName, kind);
    try {
      const result = await sendReport(config.reportEndpoint, body);
      if (result.delivered) {
        setCopyFallback(false);
        setStatus(result.message || "Report sent to Erod.");
      } else {
        setCopyFallback(true);
        setStatus(result.message || "Webhook is not configured. Copy the report instead.");
      }
    } catch {
      setCopyFallback(true);
      setStatus("Could not reach the report endpoint. Copy the report instead.");
    }
  }

  async function onPair() {
    setBusy(true);
    try {
      const paired = await pairWithCode(port, pairingCode);
      await connect(paired, true);
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Pairing failed.");
      setBusy(false);
    }
  }

  function startDemo() {
    setDemoMode(true);
    setTarget(null);
    const next = structuredClone(demoReport);
    setReport(next);
    setStatus("Demo Mode is on. This sample PC is not your hardware. Auto-send stays off for sample data.");
  }

  async function onFix(fix: string) {
    if (!report) return;
    setBusy(true);
    try {
      if (demoMode) {
        const next = applyDemoFix(report, fix, selectedStartup);
        setReport(next);
        setStatus("Demo fix applied. Use Send Report if you want to share the new result.");
      } else if (target) {
        const result = await applyFix(target, fix, selectedStartup, restorePoint);
        setStatus(result.message);
        await runScan(target);
      }
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Fix failed.");
    } finally {
      setBusy(false);
    }
  }

  async function onFixAll() {
    if (!report) return;
    setBusy(true);
    try {
      if (demoMode) {
        let next = report;
        for (const finding of report.findings) {
          const name = fixName(finding.fix);
          if (name !== "None" && name !== "DisableStartupApps") {
            next = applyDemoFix(next, name, []);
          }
        }
        setReport(next);
        setStatus("Demo safe fixes applied.");
      } else if (target) {
        await applyAll(target, restorePoint);
        await runScan(target);
      }
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Fix All failed.");
    } finally {
      setBusy(false);
    }
  }

  async function onUndo(backupId?: string) {
    if (demoMode && report) {
      setReport(structuredClone(demoReport));
      setStatus("Demo Mode restored the sample scan.");
      return;
    }
    if (!target) return;
    setBusy(true);
    try {
      const result = await undoBackup(target, backupId);
      setStatus(result.message);
      await runScan(target);
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Undo failed.");
    } finally {
      setBusy(false);
    }
  }

  async function onCleanup() {
    if (demoMode) {
      setReport(null);
      setDemoMode(false);
      setStatus("Demo Mode closed.");
      return;
    }
    if (!target) return;
    setBusy(true);
    try {
      await cleanupHelper(target, deleteBackups);
      setTarget(null);
      setReport(null);
      setStatus("Helper asked to shut down and remove itself.");
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Cleanup failed.");
    } finally {
      setBusy(false);
    }
  }

  const connected = Boolean(target) || demoMode;

  return (
    <div className="mx-auto min-h-screen max-w-6xl px-4 py-8">
      <header className="mb-8 flex flex-col gap-4 md:flex-row md:items-end md:justify-between">
        <div>
          <p className="text-sm uppercase tracking-[0.2em] text-emerald-300">RodTune</p>
          <h1 className="mt-2 text-4xl font-semibold">FPS and 1% low health, in plain English.</h1>
          <p className="mt-3 max-w-2xl text-slate-400">
            The website is the dashboard. A quiet local helper scans this PC, applies anti-cheat-safe Windows fixes, and can remove itself when you are done.
          </p>
        </div>
        <label className="flex items-center gap-2 text-sm text-slate-300">
          <input type="checkbox" checked={demoMode} onChange={(event) => (event.target.checked ? startDemo() : onCleanup())} />
          Demo Mode
        </label>
      </header>

      {!connected && (
        <motion.section initial={{ opacity: 0, y: 12 }} animate={{ opacity: 1, y: 0 }} className="grid gap-4 md:grid-cols-2">
          <Card>
            <h2 className="text-xl font-semibold">What RodTune checks</h2>
            <ul className="mt-3 space-y-2 text-sm text-slate-300">
              <li>CPU, BIOS, and desktop power plan</li>
              <li>RAM speed and likely XMP or EXPO misses</li>
              <li>GPU driver, Resizable BAR, and monitor refresh rate</li>
              <li>Drive free space, DXCache, and Temp bloat</li>
              <li>Game Mode, HAGS, Game DVR, mouse acceleration, startup apps, and Defender game-folder exclusions</li>
            </ul>
            <p className="mt-4 text-sm text-slate-400">
              Every automatic fix is a normal Windows setting. RodTune never patches game files, never touches Vanguard or other anti-cheat services, and never writes BIOS values.
            </p>
          </Card>
          <Card>
            <h2 className="text-xl font-semibold">Connect this PC</h2>
            <label className="mt-4 block text-sm text-slate-300">
              Your name or Discord handle (optional)
              <input className="mt-1 w-full rounded-xl border border-slate-700 bg-slate-950 px-3 py-2" value={displayName} onChange={(event) => setDisplayName(event.target.value)} placeholder="Name or Discord handle" />
            </label>
            <a className="mt-4 inline-flex rounded-xl bg-emerald-400 px-4 py-2 font-semibold text-slate-950" href={config.helperDownloadUrl}>
              Download Helper
            </a>
            <p className="mt-3 text-sm text-slate-400">
              Double-click RodTune-Helper.exe. It opens this site already paired. If you opened the site first, enter the 6-character code from the tray tooltip.
            </p>
            <div className="mt-4 flex gap-2">
              <input className="w-28 rounded-xl border border-slate-700 bg-slate-950 px-3 py-2 uppercase" maxLength={6} value={pairingCode} onChange={(event) => setPairingCode(event.target.value.toUpperCase())} placeholder="ABC123" />
              <button className="rounded-xl bg-slate-700 px-4 py-2" disabled={busy} onClick={() => void onPair()}>Pair helper</button>
            </div>
            <label className="mt-4 flex items-center gap-2 text-sm text-slate-300">
              <input type="checkbox" checked={autoSend} onChange={(event) => setAutoSend(event.target.checked)} />
              Auto-send scan report to Erod
            </label>
          </Card>
        </motion.section>
      )}

      {connected && report && (
        <motion.div initial={{ opacity: 0 }} animate={{ opacity: 1 }} className="space-y-4">
          <div className="grid gap-4 md:grid-cols-[220px_1fr]">
            <Card>
              <p className="text-sm text-slate-400">Health score</p>
              <p className="mt-2 text-5xl font-semibold text-emerald-300">{report.healthScore}</p>
              <p className="mt-1">Grade {report.healthGrade}</p>
            </Card>
            <Card>
              <div className="grid gap-3 md:grid-cols-2 text-sm text-slate-300">
                <p>CPU: {report.hardware.cpuName} ({report.hardware.cpuCores}c/{report.hardware.cpuThreads}t)</p>
                <p>GPU: {report.hardware.gpuName}, {report.hardware.gpuVramGb.toFixed(1)} GB</p>
                <p>RAM: {report.hardware.totalRamGb.toFixed(1)} GB {report.hardware.ramType} @ {report.hardware.ramConfiguredMhz} MHz</p>
                <p>Power: {report.hardware.powerPlanName}</p>
                <p>BIOS: {report.hardware.biosVersion} ({report.hardware.biosDate})</p>
                <p>ReBAR: {report.hardware.resizableBarStatus}</p>
                <p>Display: {report.hardware.monitors.map((m) => `${m.currentHz}/${m.maxHz} Hz`).join(", ") || "none"}</p>
                <p>Caches: {formatBytes(report.hardware.caches.totalBytes)}</p>
              </div>
            </Card>
          </div>

          <Card>
            <div className="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
              <label className="text-sm text-slate-300">
                Name or Discord handle
                <input className="ml-2 rounded-xl border border-slate-700 bg-slate-950 px-3 py-2" value={displayName} onChange={(event) => setDisplayName(event.target.value)} placeholder="Name or Discord handle" />
              </label>
              <label className="flex items-center gap-2 text-sm text-slate-300">
                <input type="checkbox" checked={demoMode ? false : autoSend} disabled={demoMode} onChange={(event) => setAutoSend(event.target.checked)} />
                Auto-send scan report to Erod
              </label>
            </div>
            <div className="mt-4 flex flex-wrap gap-2">
              <button className="rounded-xl bg-emerald-400 px-4 py-2 font-semibold text-slate-950" disabled={busy} onClick={() => void runScan()}>Scan PC</button>
              <button className="rounded-xl bg-slate-700 px-4 py-2" disabled={busy} onClick={() => void onFixAll()}>Fix All Safe Items</button>
              <button className="rounded-xl bg-slate-700 px-4 py-2" disabled={busy || !payload} onClick={() => report && void submitReport(report, report.appliedFixes.length ? "updated" : "scan")}>
                {report.appliedFixes.length ? "Resend Updated Report" : "Send Report"}
              </button>
              <button className="rounded-xl bg-slate-700 px-4 py-2" onClick={() => setPreviewOpen((open) => !open)}>Preview payload</button>
              {copyFallback && payload && (
                <button className="rounded-xl bg-slate-700 px-4 py-2" onClick={() => void navigator.clipboard.writeText(payloadMarkdown(payload))}>Copy Report</button>
              )}
              <button className="rounded-xl bg-slate-700 px-4 py-2" disabled={busy} onClick={() => void onUndo()}>Undo / Restore</button>
            </div>
            <label className="mt-3 flex items-center gap-2 text-sm text-slate-400">
              <input type="checkbox" checked={restorePoint} onChange={(event) => setRestorePoint(event.target.checked)} />
              Create a Windows System Restore point before elevated fixes
            </label>
            <AnimatePresence>
              {previewOpen && payload && (
                <motion.pre initial={{ height: 0, opacity: 0 }} animate={{ height: "auto", opacity: 1 }} exit={{ height: 0, opacity: 0 }} className="mt-4 overflow-auto rounded-xl bg-slate-950 p-4 text-xs text-slate-300">
                  {JSON.stringify(payload, null, 2)}
                </motion.pre>
              )}
            </AnimatePresence>
          </Card>

          <section className="space-y-3">
            {report.findings
              .slice()
              .sort((a, b) => severityRank(b.severity) - severityRank(a.severity))
              .map((finding) => (
                <Card key={finding.id}>
                  <div className="flex flex-col gap-3 md:flex-row md:items-start md:justify-between">
                    <div>
                      <p className={severityClass(finding.severity)}>{severityLabel(finding.severity)}</p>
                      <h3 className="mt-1 text-lg font-semibold">{finding.title}</h3>
                      <p className="mt-1 text-sm text-slate-400">{finding.detail}</p>
                    </div>
                    {fixName(finding.fix) !== "None" && fixName(finding.fix) !== "DisableStartupApps" && (
                      <button className="rounded-xl bg-emerald-400 px-4 py-2 font-semibold text-slate-950" disabled={busy} onClick={() => void onFix(fixName(finding.fix))}>
                        {finding.requiresAdmin ? "Fix (admin)" : "Fix"}
                      </button>
                    )}
                  </div>
                </Card>
              ))}
          </section>

          <Card>
            <h2 className="text-lg font-semibold">Startup apps you can disable</h2>
            <p className="mt-1 text-sm text-slate-400">Vanguard and other anti-cheat services are never listed as disable targets.</p>
            <div className="mt-3 space-y-2">
              {report.startupApps.filter((app) => app.isOffender && !app.isProtected).map((app) => (
                <label key={app.id} className="flex items-center gap-2 text-sm">
                  <input
                    type="checkbox"
                    checked={selectedStartup.includes(app.id)}
                    onChange={(event) => setSelectedStartup((current) => event.target.checked ? [...current, app.id] : current.filter((id) => id !== app.id))}
                  />
                  {app.displayName} ({app.location})
                </label>
              ))}
            </div>
            <button className="mt-3 rounded-xl bg-slate-700 px-4 py-2" disabled={busy || selectedStartup.length === 0} onClick={() => void onFix("DisableStartupApps")}>
              Disable selected startup apps
            </button>
          </Card>

          <Card>
            <h2 className="text-lg font-semibold">Manual guide cards</h2>
            <div className="mt-3 grid gap-3 md:grid-cols-2">
              {report.guides.map((guide) => (
                <div key={guide.id} className="rounded-xl border border-slate-800 p-3">
                  <h3 className="font-semibold">{guide.title}</h3>
                  <p className="mt-1 text-sm text-slate-400">{guide.body}</p>
                </div>
              ))}
            </div>
          </Card>

          {backups.length > 0 && (
            <Card>
              <h2 className="text-lg font-semibold">Backups</h2>
              <div className="mt-3 space-y-2">
                {backups.map((backup) => (
                  <div key={backup.id} className="flex items-center justify-between gap-3 text-sm">
                    <span>{backup.description}</span>
                    <button className="rounded-lg bg-slate-700 px-3 py-1" onClick={() => void onUndo(backup.id)}>Restore</button>
                  </div>
                ))}
              </div>
            </Card>
          )}

          <Card>
            <h2 className="text-lg font-semibold">Done and clean up</h2>
            <label className="mt-3 flex items-center gap-2 text-sm text-slate-300">
              <input type="checkbox" checked={deleteBackups} onChange={(event) => setDeleteBackups(event.target.checked)} />
              Also delete the undo backups in Local AppData
            </label>
            <button className="mt-3 rounded-xl bg-rose-500 px-4 py-2 font-semibold" disabled={busy} onClick={() => void onCleanup()}>
              Done & Clean Up
            </button>
          </Card>
        </motion.div>
      )}

      <p className="mt-8 text-sm text-slate-500">{status}</p>
    </div>
  );
}

function Card({ children }: { children: ReactNode }) {
  return <section className="rounded-2xl border border-slate-800 bg-slate-900/80 p-5 shadow-xl shadow-black/20">{children}</section>;
}

function severityClass(severity: ScanReport["findings"][number]["severity"]) {
  const rank = severityRank(severity);
  if (rank === 3) return "text-sm font-semibold text-rose-400";
  if (rank === 2) return "text-sm font-semibold text-amber-300";
  if (rank === 1) return "text-sm font-semibold text-sky-300";
  return "text-sm font-semibold text-emerald-300";
}

function demoFixedTitle(fix: string): string {
  const titles: Record<string, string> = {
    EnableHighPerformancePowerPlan: "Power plan is set to High Performance",
    EnableGameMode: "Windows Game Mode is on",
    EnableHags: "Hardware-Accelerated GPU Scheduling is on",
    DisableGameDvr: "Xbox Game DVR background recording is off",
    DisableMouseAcceleration: "Enhance Pointer Precision is off",
    CleanCaches: "Shader caches and Temp folders were cleaned",
    AddDefenderExclusions: "Game libraries are excluded from Defender scanning",
    DisableStartupApps: "Selected startup apps were disabled"
  };
  return titles[fix] || "This item was fixed in demo";
}

function applyDemoFix(report: ScanReport, fix: string, startupIds: string[]): ScanReport {
  const next = structuredClone(report);
  const messages: Record<string, string> = {
    EnableHighPerformancePowerPlan: "Power plan set to High Performance.",
    EnableGameMode: "Windows Game Mode is on.",
    EnableHags: "HAGS is enabled. Restart Windows for the change to take effect.",
    DisableGameDvr: "Xbox Game DVR background recording is off.",
    DisableMouseAcceleration: "Mouse acceleration is off.",
    CleanCaches: "Cleaned shader caches and Temp folders.",
    AddDefenderExclusions: "Added Defender exclusions for detected game libraries.",
    DisableStartupApps: `Disabled ${startupIds.length} startup app(s).`
  };
  next.appliedFixes = [...next.appliedFixes, messages[fix] || `Applied ${fix}`];
  next.findings = next.findings.map((finding) => {
    if (fixName(finding.fix) === fix) {
      return { ...finding, severity: "Good", fix: "None", title: demoFixedTitle(fix), detail: "This demo item was marked fixed." };
    }
    return finding;
  });
  next.healthScore = Math.min(100, next.healthScore + 12);
  next.healthGrade = next.healthScore >= 90 ? "A" : next.healthScore >= 80 ? "B" : next.healthScore >= 70 ? "C" : next.healthScore >= 60 ? "D" : "F";
  return next;
}
