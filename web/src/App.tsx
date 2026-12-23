import { useEffect, useMemo, useState, type ReactNode } from "react";
import { AnimatePresence, motion } from "motion/react";
import {
  applyAll,
  applyFix,
  cleanupHelper,
  deleteHistory,
  listBackups,
  listHistory,
  loadConfig,
  loadIdentity,
  pairWithCode,
  pingHelper,
  saveHelperName,
  saveHistoryScan,
  scanPc,
  sendReport,
  undoBackup,
  type HelperTarget
} from "./api";
import { diffBaseline, loadBaseline, resetBaseline, saveBaseline, stillNeedsBios, type BaselineSnapshot } from "./baseline";
import { demoHistory, demoReport } from "./demo";
import {
  clearLocalHistory,
  loadLocalHistory,
  loadPendingHistory,
  loadRememberedName,
  loadStoredHistoryKey,
  localScanFromPayload,
  mergeHistory,
  rememberName,
  saveHistoryKey,
  saveLocalHistory,
  savePendingHistory
} from "./history";
import { HistoryPanel } from "./HistoryPanel";
import { formatBytes } from "./privacy";
import { buildReportPayload, fixName, payloadMarkdown, severityLabel, severityRank } from "./report";
import type { BackupItem, GuideCard, HistoryScan, ReportPayload, ScanReport, SiteConfig } from "./types";

const defaultConfig: SiteConfig = {
  autoSendReport: true,
  reportEndpoint: "/api/report",
  helperDownloadUrl: "https://github.com/ItsErod/RodTune/releases/latest/download/RodTune-Helper.exe",
  discordClientId: "1585326949662859286",
  historyEndpoint: "/api/history",
  adminEndpoint: "/api/admin"
};

const spring = { type: "spring", stiffness: 420, damping: 34 } as const;

export default function App() {
  const [config, setConfig] = useState<SiteConfig>(defaultConfig);
  const [configReady, setConfigReady] = useState(false);
  const [displayName, setDisplayName] = useState("");
  const [nameSource, setNameSource] = useState("");
  const [demoMode, setDemoMode] = useState(false);
  const [view, setView] = useState<"dashboard" | "history">("dashboard");
  const [historyKey, setHistoryKey] = useState<string | null>(null);
  const [historyScans, setHistoryScans] = useState<HistoryScan[]>([]);
  const [undoneFixes, setUndoneFixes] = useState<string[]>([]);
  const [autoSend, setAutoSend] = useState(false);
  const [pairingCode, setPairingCode] = useState("");
  const [port, setPort] = useState(47821);
  const [target, setTarget] = useState<HelperTarget | null>(null);
  const [report, setReport] = useState<ScanReport | null>(null);
  const [status, setStatus] = useState("Download the helper, or open this page from RodTune-Helper.exe to pair automatically.");
  const [busy, setBusy] = useState(false);
  const [previewOpen, setPreviewOpen] = useState(false);
  const [tipsOpen, setTipsOpen] = useState(false);
  const [selectedStartup, setSelectedStartup] = useState<string[]>([]);
  const [backups, setBackups] = useState<BackupItem[]>([]);
  const [deleteBackups, setDeleteBackups] = useState(false);
  const [copyFallback, setCopyFallback] = useState(false);
  const [restorePoint, setRestorePoint] = useState(false);
  const [baseline, setBaseline] = useState<BaselineSnapshot | null>(null);
  const [diffLines, setDiffLines] = useState<string[]>([]);
  const [biosLeft, setBiosLeft] = useState<string[]>([]);
  const [vendorTabs, setVendorTabs] = useState<Record<string, string>>({});

  const payload = useMemo(
    () => (report ? buildReportPayload(report, displayName, report.appliedFixes.length ? "updated" : "scan", diffLines) : null),
    [report, displayName, diffLines]
  );

  useEffect(() => {
    let cancelled = false;
    void (async () => {
      const loaded = await loadConfig();
      if (cancelled) return;
      setConfig(loaded);
      setAutoSend(loaded.autoSendReport);
      setConfigReady(true);
      setBaseline(loadBaseline());
      const stored = loadBaseline();
      if (stored?.displayName) setDisplayName(stored.displayName);
      const storedKey = loadStoredHistoryKey();
      if (storedKey) {
        setHistoryKey(storedKey);
        const remembered = loadRememberedName(storedKey);
        if (remembered) {
          setDisplayName(remembered);
          setNameSource("Saved on this PC");
        }
        void refreshHistory(storedKey, loaded.historyEndpoint || "/api/history");
      }

      const params = new URLSearchParams(window.location.search);
      const urlPort = Number(params.get("port") || "47821");
      const urlToken = params.get("token");
      setPort(urlPort);
      if (urlToken) {
        await connect({ port: urlPort, token: urlToken }, true, loaded.autoSendReport, loaded);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, []);

  async function connect(next: HelperTarget, scanAfter: boolean, send = autoSend, activeConfig = config) {
    setBusy(true);
    try {
      const alive = await pingHelper(next.port);
      if (!alive) throw new Error("RodTune Helper is not running on this PC.");
      setTarget(next);
      setDemoMode(false);
      const identity = await hydrateIdentity(next, activeConfig);
      setStatus("Connected to the local helper.");
      if (scanAfter) await runScan(next, send, identity.name, identity.key);
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Could not connect.");
    } finally {
      setBusy(false);
    }
  }

  function applyBaseline(next: ScanReport) {
    const existing = loadBaseline();
    if (!existing) {
      setBaseline(saveBaseline(next, displayName));
      setDiffLines([]);
      setBiosLeft(stillNeedsBios(next));
      return;
    }
    setBaseline(existing);
    setDiffLines(diffBaseline(existing, next));
    setBiosLeft(stillNeedsBios(next));
  }

  async function runScan(active = target, send = autoSend, name = displayName, key = historyKey) {
    if (demoMode || !active) {
      const next = structuredClone(demoReport);
      setReport(next);
      applyBaseline(next);
      setHistoryScans(structuredClone(demoHistory));
      setStatus("Demo Mode is showing a sample gaming PC. Auto-send stays off for sample data.");
      return;
    }

    setBusy(true);
    setStatus("Scanning hardware, Windows gaming settings, and caches...");
    try {
      const next = await scanPc(active);
      setReport(next);
      setBackups(await listBackups(active));
      applyBaseline(next);
      await persistScan(next, name, key, undoneFixes);
      setStatus(`Scan finished. Health ${next.healthScore}/100 (${next.healthGrade}).`);
      if (send && configReady) {
        const resolved = name.trim() || (await ensureReportName(next));
        await submitReport(next, "scan", resolved);
      }
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Scan failed.");
    } finally {
      setBusy(false);
    }
  }

  async function ensureReportName(current: ScanReport) {
    if (displayName.trim()) return displayName.trim();
    const typed = window.prompt("Add your name or Discord handle before sending the report. Leave blank to use the detected name.");
    const chosen = (typed || current.pcName || "this PC").trim();
    await applyChosenName(chosen, "Edited");
    return chosen;
  }

  async function submitReport(current: ScanReport, kind: "scan" | "updated", name = displayName) {
    const resolved = name.trim() || current.pcName || "this PC";
    const body = buildReportPayload(current, resolved, kind, diffLines);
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
      if (paired.historyKey) {
        saveHistoryKey(paired.historyKey);
        setHistoryKey(paired.historyKey);
      }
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
    setDisplayName("Demo Friend");
    setNameSource("Discord");
    setHistoryScans(structuredClone(demoHistory));
    setView("dashboard");
    applyBaseline(next);
    setStatus("Demo Mode is on. This sample PC is not your hardware. Auto-send stays off for sample data.");
  }

  async function onFix(fix: string) {
    if (!report) return;
    setBusy(true);
    try {
      if (demoMode) {
        const next = applyDemoFix(report, fix, selectedStartup);
        setReport(next);
        applyBaseline(next);
        setStatus("Demo fix applied. Use Send Report if you want to share the new result.");
      } else if (target) {
        const result = await applyFix(target, fix, selectedStartup, restorePoint);
        setStatus(result.message);
        await runScan(target, false);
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
          if (name !== "None" && name !== "DisableStartupApps") next = applyDemoFix(next, name, []);
        }
        setReport(next);
        applyBaseline(next);
        setStatus("Demo safe fixes applied.");
      } else if (target) {
        await applyAll(target, restorePoint);
        await runScan(target, false);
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
      setUndoneFixes((current) => [...current, result.message]);
      setStatus(result.message);
      await runScan(target, false);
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
      setStatus("Helper asked to shut down and remove itself. The history key stays on this PC so returning scans still match.");
    } catch (error) {
      setStatus(error instanceof Error ? error.message : "Cleanup failed.");
    } finally {
      setBusy(false);
    }
  }

  async function refreshHistory(key: string, endpoint: string) {
    const local = loadLocalHistory(key);
    try {
      await syncPending(key, endpoint);
      const remote = await listHistory(endpoint, key);
      const merged = mergeHistory(remote.scans ?? [], local);
      setHistoryScans(merged);
      saveLocalHistory(key, merged);
    } catch {
      setHistoryScans(local);
    }
  }

  async function syncPending(key: string, endpoint: string) {
    const pending = loadPendingHistory(key);
    if (pending.length === 0) return;
    const leftover: ReportPayload[] = [];
    for (const payload of pending) {
      try {
        await saveHistoryScan(endpoint, key, payload);
      } catch {
        leftover.push(payload);
      }
    }
    savePendingHistory(key, leftover);
  }

  async function hydrateIdentity(next: HelperTarget, activeConfig: SiteConfig) {
    const identity = await loadIdentity(next, activeConfig.discordClientId);
    saveHistoryKey(identity.historyKey);
    setHistoryKey(identity.historyKey);
    const remembered = identity.savedName || loadRememberedName(identity.historyKey);
    const name = remembered || identity.detectedName;
    const source = remembered ? "Saved on this PC" : identity.nameSource;
    setDisplayName(name);
    setNameSource(source);
    rememberName(identity.historyKey, name);
    await refreshHistory(identity.historyKey, activeConfig.historyEndpoint || "/api/history");
    return { key: identity.historyKey, name };
  }

  async function applyChosenName(name: string, source: string) {
    setDisplayName(name);
    setNameSource(source);
    rememberName(historyKey, name);
    if (target) {
      try {
        await saveHelperName(target, name);
      } catch {
        // Local history still keeps the chosen name.
      }
    }
  }

  async function persistScan(current: ScanReport, name: string, key: string | null, undone: string[]) {
    if (!key) return;
    const existing = loadBaseline();
    const beforeAfter = existing ? diffBaseline(existing, current) : [];
    const payload = { ...buildReportPayload(current, name || current.pcName || "this PC", current.appliedFixes.length ? "updated" : "scan", beforeAfter), undoneFixes: undone };
    const local = mergeHistory([localScanFromPayload(payload)], loadLocalHistory(key));
    saveLocalHistory(key, local);
    setHistoryScans(local);
    try {
      await saveHistoryScan(config.historyEndpoint || "/api/history", key, payload);
      await refreshHistory(key, config.historyEndpoint || "/api/history");
    } catch {
      savePendingHistory(key, [...loadPendingHistory(key), payload]);
    }
  }

  async function onDeleteHistory() {
    if (demoMode) {
      setHistoryScans([]);
      setStatus("Demo history cleared.");
      return;
    }
    if (historyKey) {
      try {
        await deleteHistory(config.historyEndpoint || "/api/history", historyKey);
      } catch {
        // Local wipe still happens if the server is unreachable.
      }
      clearLocalHistory(historyKey);
    }
    setHistoryScans([]);
    setStatus("History deleted from this browser and from RodTune storage for this PC key.");
  }

  const connected = Boolean(target) || demoMode;

  return (
    <div className="mx-auto min-h-screen max-w-6xl px-4 py-10">
      <header className="mb-8 flex flex-col gap-4 md:flex-row md:items-end md:justify-between">
        <div>
          <p className="text-xs font-medium uppercase tracking-[0.22em] text-zinc-500">RodTune</p>
          <h1 className="mt-2 text-4xl font-semibold tracking-tight">FPS and 1% low health, in plain English.</h1>
          <p className="mt-3 max-w-2xl text-sm leading-6 text-zinc-400">
            The website is the dashboard. A quiet local helper scans this PC, applies anti-cheat-safe Windows fixes, and can remove itself when you are done.
          </p>
        </div>
        <label className="flex items-center gap-2 text-sm text-zinc-300">
          <input type="checkbox" checked={demoMode} onChange={(event) => (event.target.checked ? startDemo() : onCleanup())} />
          Demo Mode
        </label>
      </header>

      <div className="mb-6 flex flex-wrap gap-2">
        <button className={`rounded-lg px-4 py-2 text-sm ${view === "dashboard" ? "bg-zinc-100 font-semibold text-zinc-950" : "border border-zinc-700"}`} onClick={() => setView("dashboard")}>Dashboard</button>
        <button className={`rounded-lg px-4 py-2 text-sm ${view === "history" ? "bg-zinc-100 font-semibold text-zinc-950" : "border border-zinc-700"}`} onClick={() => setView("history")}>History</button>
      </div>

      {view === "history" && (
        <HistoryPanel scans={historyScans} demoMode={demoMode} onDelete={() => void onDeleteHistory()} />
      )}

      {view === "dashboard" && !connected && (
        <motion.section initial={{ opacity: 0, y: 10 }} animate={{ opacity: 1, y: 0 }} transition={spring} className="grid gap-4 md:grid-cols-2">
          <Card>
            <h2 className="text-lg font-semibold">What RodTune checks</h2>
            <ul className="mt-3 space-y-2 text-sm text-zinc-300">
              <li>CPU, BIOS, RAM speed, GPU, PCIe link, and monitor Hz</li>
              <li>Drive type, HDD game installs, DXCache, and Temp bloat</li>
              <li>Game Mode, HAGS, VRR, Game DVR, overlays, and uptime</li>
              <li>Network adapter, DNS, thermals, startup apps, and Defender exclusions</li>
            </ul>
          </Card>
          <Card>
            <h2 className="text-lg font-semibold">Connect this PC</h2>
              <label className="mt-4 block text-sm text-zinc-300">
              Your name or Discord handle (needed before auto-send)
              <input className="mt-1 w-full rounded-lg border border-zinc-800 bg-zinc-950 px-3 py-2" value={displayName} onChange={(event) => void applyChosenName(event.target.value, "Edited")} placeholder="Name or Discord handle" />
              {nameSource && <span className="mt-1 block text-xs text-zinc-500">Filled from {nameSource}. You can edit this.</span>}
            </label>
            <a className="mt-4 inline-flex rounded-lg bg-zinc-100 px-4 py-2 text-sm font-semibold text-zinc-950" href={config.helperDownloadUrl}>Download Helper</a>
            <p className="mt-3 text-sm text-zinc-500">Double-click RodTune-Helper.exe. It opens this site already paired. If you opened the site first, enter the 6-character code from the tray tooltip.</p>
            <div className="mt-4 flex gap-2">
              <input className="w-28 rounded-lg border border-zinc-800 bg-zinc-950 px-3 py-2 uppercase" maxLength={6} value={pairingCode} onChange={(event) => setPairingCode(event.target.value.toUpperCase())} placeholder="ABC123" />
              <button className="rounded-lg border border-zinc-700 px-4 py-2 text-sm" disabled={busy || !configReady} onClick={() => void onPair()}>Pair helper</button>
            </div>
            <label className="mt-4 flex items-center gap-2 text-sm text-zinc-300">
              <input type="checkbox" checked={autoSend} onChange={(event) => setAutoSend(event.target.checked)} />
              Auto-send scan report to Erod
            </label>
            <p className="mt-3 text-sm text-zinc-500">Every scan is also saved to this PC history, even if auto-send is off. You can delete that history later.</p>
          </Card>
        </motion.section>
      )}

      {view === "dashboard" && connected && report && (
        <motion.div initial={{ opacity: 0 }} animate={{ opacity: 1 }} className="space-y-4">
          {(diffLines.length > 0 || biosLeft.length > 0) && (
            <Card>
              <div className="flex items-start justify-between gap-3">
                <div>
                  <p className="text-xs uppercase tracking-[0.18em] text-zinc-500">Before and after</p>
                  <h2 className="mt-1 text-lg font-semibold">{baseline ? `Baseline ${baseline.healthScore}/${baseline.healthGrade}` : "Baseline saved"}</h2>
                </div>
                <button className="rounded-lg border border-zinc-700 px-3 py-1 text-sm" onClick={() => { resetBaseline(); setBaseline(null); setDiffLines([]); }}>Reset Baseline</button>
              </div>
              <ul className="mt-3 space-y-1 text-sm text-zinc-300">
                {diffLines.map((line) => <li key={line}>{line}</li>)}
              </ul>
              {biosLeft.length > 0 && (
                <p className="mt-3 text-sm text-amber-300">Still needs help in BIOS: {biosLeft.join(", ")}</p>
              )}
            </Card>
          )}

          <div className="grid gap-4 md:grid-cols-[220px_1fr]">
            <Card>
              <ScoreRing score={report.healthScore} grade={report.healthGrade} />
            </Card>
            <Card>
              <div className="grid gap-3 text-sm text-zinc-300 md:grid-cols-2">
                <p>CPU: {report.hardware.cpuName}</p>
                <p title={report.hardware.gpuVramMib ? `${report.hardware.gpuVramMib} MiB` : undefined}>GPU: {report.hardware.gpuName}, {Math.round(report.hardware.gpuVramGb)} GB, driver {report.hardware.gpuDriverDisplay || report.hardware.gpuDriverVersion}</p>
                <p>RAM: {report.hardware.totalRamGb.toFixed(0)} GB {report.hardware.ramType} @ {report.hardware.ramConfiguredMhz} MHz</p>
                <p>Power: {report.hardware.powerPlanName}</p>
                <p>ReBAR: {report.hardware.resizableBarStatus}</p>
                <p>PCIe: {report.pcie?.currentWidth ? `x${report.pcie.currentWidth} Gen ${report.pcie.currentGeneration}` : "Unknown"}</p>
                <p>Temps: GPU {report.thermals?.gpuCelsius == null ? "N/A" : `${report.thermals.gpuCelsius} °C`}, CPU {report.thermals?.cpuCelsius == null ? "N/A" : `${report.thermals.cpuCelsius} °C`}</p>
                <p>Network: {report.network?.adapterType ?? "Unknown"} {report.network?.linkSpeed ?? ""} · DNS {report.network?.dnsLabel ?? "Unknown"}</p>
                <p>Uptime: {report.uptime?.hours ?? 0} hours</p>
                <p>Caches: {formatBytes(report.hardware.caches.totalBytes)}</p>
              </div>
              <div className="mt-4 space-y-1 text-sm text-zinc-400">
                {report.hardware.monitors.map((monitor) => (
                  <p key={monitor.name}>{monitor.name}{monitor.isPrimary ? " (primary)" : ""}: {monitor.currentHz} / {monitor.maxHz} Hz</p>
                ))}
              </div>
            </Card>
          </div>

          <Card>
            <div className="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
              <label className="text-sm text-zinc-300">
                Name or Discord handle
                <input className="ml-2 rounded-lg border border-zinc-800 bg-zinc-950 px-3 py-2" value={displayName} onChange={(event) => void applyChosenName(event.target.value, "Edited")} placeholder="Name or Discord handle" />
                {nameSource && <span className="mt-1 block text-xs text-zinc-500">Filled from {nameSource}. You can edit this.</span>}
              </label>
              <label className="flex items-center gap-2 text-sm text-zinc-300">
                <input type="checkbox" checked={demoMode ? false : autoSend} disabled={demoMode} onChange={(event) => setAutoSend(event.target.checked)} />
                Auto-send scan report to Erod
              </label>
            <p className="mt-2 text-sm text-zinc-500">Each scan is saved to History automatically, even when auto-send is off.</p>
            </div>
            <div className="mt-4 flex flex-wrap gap-2">
              <button className="rounded-lg bg-zinc-100 px-4 py-2 text-sm font-semibold text-zinc-950" disabled={busy} onClick={() => void runScan()}>Scan PC</button>
              <button className="rounded-lg border border-zinc-700 px-4 py-2 text-sm" disabled={busy} onClick={() => void onFixAll()}>Fix All Safe Items</button>
              <button className="rounded-lg border border-zinc-700 px-4 py-2 text-sm" disabled={busy || !payload} onClick={() => report && void ensureReportName(report).then((name) => submitReport(report, report.appliedFixes.length ? "updated" : "scan", name))}>
                {report.appliedFixes.length ? "Resend Updated Report" : "Send Report"}
              </button>
              <button className="rounded-lg border border-zinc-700 px-4 py-2 text-sm" onClick={() => setPreviewOpen((open) => !open)}>Preview payload</button>
              {copyFallback && payload && (
                <button className="rounded-lg border border-zinc-700 px-4 py-2 text-sm" onClick={() => void navigator.clipboard.writeText(payloadMarkdown(payload))}>Copy Report</button>
              )}
              <button className="rounded-lg border border-zinc-700 px-4 py-2 text-sm" disabled={busy} onClick={() => void onUndo()}>Undo / Restore</button>
            </div>
            <label className="mt-3 flex items-center gap-2 text-sm text-zinc-500">
              <input type="checkbox" checked={restorePoint} onChange={(event) => setRestorePoint(event.target.checked)} />
              Create a Windows System Restore point before elevated fixes
            </label>
            <AnimatePresence>
              {previewOpen && payload && (
                <motion.pre initial={{ height: 0, opacity: 0 }} animate={{ height: "auto", opacity: 1 }} exit={{ height: 0, opacity: 0 }} className="mt-4 overflow-auto rounded-lg bg-zinc-950 p-4 text-xs text-zinc-300">
                  {JSON.stringify(payload, null, 2)}
                </motion.pre>
              )}
            </AnimatePresence>
          </Card>

          <section className="space-y-3">
            {report.findings.slice().sort((a, b) => severityRank(b.severity) - severityRank(a.severity)).map((finding, index) => (
              <motion.div key={finding.id} initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} transition={{ ...spring, delay: index * 0.03 }}>
                <Card>
                  <div className="flex flex-col gap-3 md:flex-row md:items-start md:justify-between">
                    <div>
                      <p className={severityClass(finding.severity)}>{severityLabel(finding.severity)}</p>
                      <h3 className="mt-1 text-base font-semibold">{finding.title}</h3>
                      <p className="mt-1 text-sm text-zinc-400">{finding.detail}</p>
                    </div>
                    {fixName(finding.fix) !== "None" && fixName(finding.fix) !== "DisableStartupApps" && (
                      <button className="rounded-lg bg-zinc-100 px-4 py-2 text-sm font-semibold text-zinc-950" disabled={busy} onClick={() => void onFix(fixName(finding.fix))}>
                        {finding.requiresAdmin ? "Fix (admin)" : "Fix"}
                      </button>
                    )}
                  </div>
                </Card>
              </motion.div>
            ))}
          </section>

          <Card>
            <h2 className="text-lg font-semibold">Display and driver stability</h2>
            <p className="mt-2 text-sm text-zinc-400">
              Last 14 days: TDR {report.displayStability?.tdrCount ?? 0}, NVIDIA {report.displayStability?.nvidiaDriverErrorCount ?? 0}, AMD {report.displayStability?.amdDriverErrorCount ?? 0}. Unexpected restarts (Kernel-Power 41): {report.displayStability?.kernelPowerCount ?? 0}.
              Latest hang: {formatStamp(report.displayStability?.mostRecentHangUtc)}. Latest unexpected restart: {formatStamp(report.displayStability?.mostRecentKernelPowerUtc)}.
            </p>
          </Card>

          {(report.overlays?.length ?? 0) > 0 && (
            <Card>
              <h2 className="text-lg font-semibold">Overlays and background hogs</h2>
              <div className="mt-3 space-y-2 text-sm text-zinc-300">
                {report.overlays?.map((overlay) => (
                  <p key={overlay.name}><span className="font-medium text-zinc-100">{overlay.name}</span>: {overlay.note}</p>
                ))}
              </div>
            </Card>
          )}

          {(report.gameTips?.length ?? 0) > 0 && (
            <Card>
              <button className="text-lg font-semibold" onClick={() => setTipsOpen((open) => !open)}>Tips for Your Games</button>
              <AnimatePresence>
                {tipsOpen && (
                  <motion.div initial={{ height: 0, opacity: 0 }} animate={{ height: "auto", opacity: 1 }} exit={{ height: 0, opacity: 0 }} className="mt-3 space-y-3 overflow-hidden">
                    {report.gameTips?.map((tip) => (
                      <div key={tip.gameId}>
                        <p className="font-medium">{tip.gameName}</p>
                        <ul className="mt-1 list-disc pl-5 text-sm text-zinc-400">{tip.tips.map((line) => <li key={line}>{line}</li>)}</ul>
                      </div>
                    ))}
                  </motion.div>
                )}
              </AnimatePresence>
            </Card>
          )}

          <Card>
            <h2 className="text-lg font-semibold">Startup apps you can disable</h2>
            <p className="mt-1 text-sm text-zinc-500">Vanguard and other anti-cheat services are never listed as disable targets.</p>
            <div className="mt-3 space-y-2">
              {report.startupApps.filter((app) => app.isOffender && !app.isProtected).map((app) => (
                <label key={app.id} className="flex items-start gap-2 text-sm">
                  <input type="checkbox" checked={selectedStartup.includes(app.id)} onChange={(event) => setSelectedStartup((current) => event.target.checked ? [...current, app.id] : current.filter((id) => id !== app.id))} />
                  <span>{app.displayName}<span className="mt-0.5 block text-xs text-zinc-500">{app.valueName || app.id}</span></span>
                </label>
              ))}
            </div>
            <button className="mt-3 rounded-lg border border-zinc-700 px-4 py-2 text-sm" disabled={busy || selectedStartup.length === 0} onClick={() => void onFix("DisableStartupApps")}>Disable selected startup apps</button>
          </Card>

          <Card>
            <h2 className="text-lg font-semibold">Manual guide cards</h2>
            <div className="mt-3 grid gap-3 md:grid-cols-2">
              {report.guides.map((guide) => (
                <GuidePanel key={guide.id} guide={guide} selected={vendorTabs[guide.id] || guide.selectedVendor || ""} onSelect={(id) => setVendorTabs((current) => ({ ...current, [guide.id]: id }))} />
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
                    <button className="rounded-md border border-zinc-700 px-3 py-1" onClick={() => void onUndo(backup.id)}>Restore</button>
                  </div>
                ))}
              </div>
            </Card>
          )}

          <Card>
            <h2 className="text-lg font-semibold">Done and clean up</h2>
            <p className="mt-2 text-sm text-zinc-400">Cleanup deletes RodTune-Helper.exe. It keeps the per-PC history key and, unless you check the box below, the Undo backups.</p>
            <label className="mt-3 flex items-center gap-2 text-sm text-zinc-300">
              <input type="checkbox" checked={deleteBackups} onChange={(event) => setDeleteBackups(event.target.checked)} />
              Also delete the undo backups in Local AppData
            </label>
            <button className="mt-3 rounded-lg bg-rose-500 px-4 py-2 text-sm font-semibold" disabled={busy} onClick={() => void onCleanup()}>Done & Clean Up</button>
          </Card>
        </motion.div>
      )}

      <p className="mt-8 text-sm text-zinc-500">{status}</p>
    </div>
  );
}

function formatStamp(value?: string | null) {
  if (!value) return "none";
  const date = new Date(value);
  return Number.isNaN(date.getTime()) ? value : date.toLocaleString();
}

function Card({ children }: { children: ReactNode }) {
  return <section className="rounded-xl border border-zinc-800 bg-zinc-950 p-5">{children}</section>;
}

function ScoreRing({ score, grade }: { score: number; grade: string }) {
  const radius = 42;
  const circ = 2 * Math.PI * radius;
  const offset = circ - (score / 100) * circ;
  return (
    <div className="flex flex-col items-center">
      <svg width="120" height="120" viewBox="0 0 120 120">
        <circle cx="60" cy="60" r={radius} fill="none" stroke="#27272a" strokeWidth="8" />
        <motion.circle cx="60" cy="60" r={radius} fill="none" stroke="#f4f4f5" strokeWidth="8" strokeLinecap="round" strokeDasharray={circ} initial={{ strokeDashoffset: circ }} animate={{ strokeDashoffset: offset }} transition={spring} transform="rotate(-90 60 60)" />
        <text x="60" y="66" textAnchor="middle" fill="#f4f4f5" fontSize="22" fontWeight="600">{score}</text>
      </svg>
      <p className="mt-1 text-sm text-zinc-400">Grade {grade}</p>
    </div>
  );
}

function GuidePanel({ guide, selected, onSelect }: { guide: GuideCard; selected: string; onSelect: (id: string) => void }) {
  const active = guide.vendors?.find((vendor) => vendor.id === selected) ?? guide.vendors?.[0];
  return (
    <div className="rounded-lg border border-zinc-800 p-3">
      <h3 className="font-semibold">{guide.title}</h3>
      {guide.vendors && guide.vendors.length > 0 && (
        <div className="mt-2 flex flex-wrap gap-1">
          {guide.vendors.map((vendor) => (
            <button key={vendor.id} aria-pressed={vendor.id === (active?.id ?? "")} className={`rounded-md px-2 py-1 text-xs ${vendor.id === (active?.id ?? "") ? "bg-zinc-100 text-zinc-950" : "border border-zinc-700 text-zinc-300"}`} onClick={() => onSelect(vendor.id)}>
              {vendor.label}
            </button>
          ))}
        </div>
      )}
      <p className="mt-2 text-sm text-zinc-400">{active?.body || guide.body}</p>
    </div>
  );
}

function severityClass(severity: ScanReport["findings"][number]["severity"]) {
  const rank = severityRank(severity);
  if (rank === 3) return "text-xs font-semibold uppercase tracking-wide text-rose-400";
  if (rank === 2) return "text-xs font-semibold uppercase tracking-wide text-amber-300";
  if (rank === 1) return "text-xs font-semibold uppercase tracking-wide text-sky-300";
  return "text-xs font-semibold uppercase tracking-wide text-emerald-300";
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
    DisableStartupApps: "Selected startup apps were disabled",
    SetMonitorMaxHz: "Monitors are using their highest refresh rate"
  };
  return titles[fix] || "This item was fixed in demo";
}

function demoFixedMessage(fix: string): string {
  const messages: Record<string, string> = {
    EnableHighPerformancePowerPlan: "Power plan set to High Performance.",
    EnableGameMode: "Windows Game Mode is on.",
    EnableHags: "HAGS is enabled. Restart Windows for the change to take effect.",
    DisableGameDvr: "Xbox Game DVR background recording is off.",
    DisableMouseAcceleration: "Mouse acceleration is off.",
    CleanCaches: "Cleaned shader caches and Temp folders.",
    AddDefenderExclusions: "Added Defender exclusions for detected game libraries.",
    DisableStartupApps: "Disabled selected startup apps.",
    SetMonitorMaxHz: "Set monitors to the highest refresh rate at the current resolution."
  };
  return messages[fix] || "Applied a demo fix.";
}

function applyDemoFix(report: ScanReport, fix: string, startupIds: string[]): ScanReport {
  const next = structuredClone(report);
  next.appliedFixes = [...next.appliedFixes, demoFixedMessage(fix)];
  next.findings = next.findings.map((finding) => fixName(finding.fix) === fix ? { ...finding, severity: "Good", fix: "None", title: demoFixedTitle(fix), detail: "This demo item was marked fixed." } : finding);
  if (fix === "SetMonitorMaxHz") {
    next.hardware.monitors = next.hardware.monitors.map((monitor) => ({ ...monitor, currentHz: monitor.maxHz, stuckBelowMax: false }));
  }
  next.healthScore = Math.min(100, next.healthScore + 12);
  next.healthGrade = next.healthScore >= 90 ? "A" : next.healthScore >= 80 ? "B" : next.healthScore >= 70 ? "C" : next.healthScore >= 60 ? "D" : "F";
  void startupIds;
  return next;
}
