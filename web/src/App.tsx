import { useEffect, useMemo, useRef, useState } from "react";
import { AnimatePresence, motion } from "motion/react";
import {
  applyAll,
  applyFix,
  checkHelperUpdate,
  cleanupHelper,
  closeOverlayHelpers,
  findHelperPort,
  jobStatus,
  listBackups,
  listCommands,
  listHistory,
  loadConfig,
  loadIdentity,
  pairWithCode,
  pingHelper,
  runCommand,
  saveHelperName,
  saveHelperTheme,
  saveHistoryScan,
  saveOverlayKeep,
  scanPc,
  sendReport,
  toggleStartup,
  undoBackup,
  undoStartupApply,
  type HelperTarget
} from "./api";
import { BackgroundFx } from "./BackgroundFx";
import { BiosModal } from "./BiosModal";
import { DOWNLOAD_URL, PRODUCT_NAME } from "./brand";
import { Intro, introSeen } from "./Intro";
import { SpeedGauge } from "./SpeedGauge";
import { friendlySummary, friendlyTitle, impactLabel, jargonLine, scoreWord } from "./copy";
import { demoHistory, demoReport } from "./demo";
import {
  loadLocalHistory,
  loadRememberedName,
  loadStoredHistoryKey,
  localScanFromPayload,
  mergeHistory,
  rememberName,
  saveHistoryKey,
  saveLocalHistory
} from "./history";
import { HistoryPanel } from "./HistoryPanel";
import {
  HELPER_MISSING_STATUS,
  HELPER_MISSING_TITLE,
  HELPER_POLL_MS,
  HELPER_READY_STATUS,
  chooseReconnect,
  clearHelperSession,
  friendlyHelperStatus,
  loadHelperSession,
  saveHelperSession
} from "./helperConnection";
import { ramSpeedText } from "./ramSpeed";
import { buildReportPayload, fixName, severityRank } from "./report";
import { prefersReducedMotion } from "./scanProgress";
import { ScoreRing } from "./ScoreRing";
import { OverlayPanel, StartupPanel } from "./StartupPanel";
import { applyTheme, loadTheme, saveTheme, THEMES, type ThemeId } from "./theme";
import type { BackupItem, Finding, HelperCommand, HistoryScan, ScanReport, SiteConfig } from "./types";

const defaultConfig: SiteConfig = {
  autoSendReport: true,
  reportEndpoint: "/api/report",
  helperDownloadUrl: DOWNLOAD_URL,
  discordClientId: "1585326949662859286",
  historyEndpoint: "/api/history",
  adminEndpoint: "/api/admin",
  latestHelperVersion: "2.0.0"
};

type View = "dashboard" | "health" | "games" | "history" | "settings";
type Stage = "idle" | "scan" | "success";

const SCAN_STEPS = [
  "Checking your graphics card",
  "Checking Windows game settings",
  "Looking for background apps slowing games",
  "Finding your installed games",
  "Checking your PC's health"
];

export default function App() {
  const [theme, setTheme] = useState<ThemeId>(() => loadTheme());
  const [config, setConfig] = useState<SiteConfig>(defaultConfig);
  const [view, setView] = useState<View>("dashboard");
  const [stage, setStage] = useState<Stage>("idle");
  const [scanPercent, setScanPercent] = useState(0);
  const [scanStep, setScanStep] = useState(0);
  const [demoMode, setDemoMode] = useState(false);
  const [target, setTarget] = useState<HelperTarget | null>(null);
  const [report, setReport] = useState<ScanReport | null>(null);
  const [status, setStatus] = useState("Open FPSTune on this PC, or try Demo Mode.");
  const [busy, setBusy] = useState(false);
  const [displayName, setDisplayName] = useState("");
  const [nameSource, setNameSource] = useState("");
  const [historyKey, setHistoryKey] = useState<string | null>(null);
  const [historyScans, setHistoryScans] = useState<HistoryScan[]>([]);
  const [pairingCode, setPairingCode] = useState("");
  const [port, setPort] = useState(47821);
  const [helperReachable, setHelperReachable] = useState(false);
  const [showDetails, setShowDetails] = useState(false);
  const [commands, setCommands] = useState<HelperCommand[]>([]);
  const [backups, setBackups] = useState<BackupItem[]>([]);
  const [jobMessage, setJobMessage] = useState("");
  const [beforeScore, setBeforeScore] = useState<number | null>(null);
  const [biosTopic, setBiosTopic] = useState<string | null>(null);
  const [autoSend, setAutoSend] = useState(true);
  const [showIntro, setShowIntro] = useState(() => {
    const params = new URLSearchParams(window.location.search);
    return params.get("intro") === "1" || (!introSeen() && params.get("skipIntro") !== "1");
  });
  const [overlayClose, setOverlayClose] = useState<string[]>([]);
  const urlTokenRef = useRef<string | null>(null);
  const connectLock = useRef(false);

  useEffect(() => {
    applyTheme(theme);
  }, [theme]);

  useEffect(() => {
    const params = new URLSearchParams(window.location.search);
    if (params.get("demo") === "1") startDemo();
    void loadConfig().then((loaded) => {
      setConfig(loaded);
      setAutoSend(loaded.autoSendReport);
    });
    const storedKey = loadStoredHistoryKey();
    if (storedKey) {
      setHistoryKey(storedKey);
      const remembered = loadRememberedName(storedKey);
      if (remembered) setDisplayName(remembered);
    }
    const urlPort = Number(params.get("port") || "47821");
    const urlToken = params.get("token");
    setPort(urlPort);
    urlTokenRef.current = urlToken;
    if (urlToken) {
      saveHelperSession(window.sessionStorage, { port: urlPort, token: urlToken });
      void connect({ port: urlPort, token: urlToken }, true);
    }
  }, []);

  useEffect(() => {
    if (demoMode || target) return;
    let cancelled = false;
    async function poll() {
      const found = await findHelperPort(port);
      if (cancelled) return;
      if (!found) {
        setHelperReachable(false);
        setStatus(HELPER_MISSING_STATUS);
        return;
      }
      setPort(found);
      setHelperReachable(true);
      const stored = loadHelperSession(window.sessionStorage);
      const token = urlTokenRef.current || stored?.token || null;
      const choice = chooseReconnect(found, token);
      if (choice === "pair") {
        setStatus(HELPER_READY_STATUS);
        return;
      }
      if (choice === "connect" && token && !connectLock.current) {
        await connect({ port: found, token }, true);
      }
    }
    void poll();
    const timer = window.setInterval(() => void poll(), HELPER_POLL_MS);
    return () => {
      cancelled = true;
      window.clearInterval(timer);
    };
  }, [demoMode, target, port]);

  const boosts = useMemo(() => {
    if (!report) return [];
    return report.findings
      .filter((finding) => severityRank(finding.severity) > 0 && finding.section !== "audit" && finding.category !== "Audit")
      .sort((a, b) => severityRank(b.severity) - severityRank(a.severity));
  }, [report]);

  async function connect(next: HelperTarget, scanAfter: boolean) {
    if (connectLock.current) return;
    connectLock.current = true;
    setBusy(true);
    try {
      if (!(await pingHelper(next.port))) {
        setStatus(HELPER_MISSING_STATUS);
        return;
      }
      setTarget(next);
      setDemoMode(false);
      saveHelperSession(window.sessionStorage, next);
      try {
        const update = await checkHelperUpdate(next);
        if (update.message) setStatus(update.message);
      } catch {
        // Update check is optional.
      }
      const identity = await loadIdentity(next, config.discordClientId);
      saveHistoryKey(identity.historyKey);
      setHistoryKey(identity.historyKey);
      const name = identity.savedName || loadRememberedName(identity.historyKey) || identity.detectedName;
      setDisplayName(name);
      setNameSource(identity.savedName ? "Saved on this PC" : identity.nameSource);
      rememberName(identity.historyKey, name);
      if (identity.theme === "neon" || identity.theme === "minimal" || identity.theme === "glass" || identity.theme === "retro" || identity.theme === "bold") {
        setTheme(identity.theme);
        saveTheme(identity.theme);
      }
      try {
        setCommands(await listCommands(next));
        setBackups(await listBackups(next));
      } catch {
        setCommands([]);
      }
      if (scanAfter) await runScan(next, name, identity.historyKey);
    } catch (error) {
      setStatus(friendlyHelperStatus(error, "Could not connect."));
    } finally {
      connectLock.current = false;
      setBusy(false);
    }
  }

  async function runScan(active = target, name = displayName, key = historyKey) {
    setBusy(true);
    setStage("scan");
    setScanPercent(8);
    setScanStep(0);
    const reduced = prefersReducedMotion();
    const started = Date.now();
    const tick = window.setInterval(() => {
      const elapsed = Date.now() - started;
      setScanPercent(Math.min(92, 8 + elapsed / 70));
      setScanStep(Math.min(SCAN_STEPS.length - 1, Math.floor(elapsed / 900)));
    }, reduced ? 400 : 80);
    try {
      const next = demoMode || !active ? structuredClone(demoReport) : await scanPc(active);
      if (demoMode || !active) await wait(reduced ? 200 : 1800);
      window.clearInterval(tick);
      setScanPercent(100);
      setScanStep(SCAN_STEPS.length - 1);
      await wait(reduced ? 50 : 350);
      setReport(next);
      setStage("idle");
      setStatus("Scan finished. Here is what we can do.");
      if (key) await persistScan(next, name, key);
      if (active && !demoMode) {
        setBackups(await listBackups(active));
        if (autoSend) await submitReport(next, name);
      }
    } catch (error) {
      window.clearInterval(tick);
      setStage("idle");
      setStatus(friendlyHelperStatus(error, "Scan failed."));
    } finally {
      setBusy(false);
    }
  }

  async function persistScan(current: ScanReport, name: string, key: string) {
    const payload = buildReportPayload(current, name || current.pcName || "this PC", current.appliedFixes.length ? "updated" : "scan");
    const local = mergeHistory([localScanFromPayload(payload)], loadLocalHistory(key));
    saveLocalHistory(key, local);
    setHistoryScans(local);
    try {
      await saveHistoryScan(config.historyEndpoint || "/api/history", key, payload);
      const remote = await listHistory(config.historyEndpoint || "/api/history", key);
      setHistoryScans(mergeHistory(remote.scans ?? [], local));
    } catch {
      // Local history still works offline.
    }
  }

  async function submitReport(current: ScanReport, name: string) {
    try {
      await sendReport(config.reportEndpoint, buildReportPayload(current, name || "this PC", "scan"));
    } catch {
      // Report sending is optional.
    }
  }

  function startDemo() {
    setDemoMode(true);
    setTarget(null);
    setReport(structuredClone(demoReport));
    setDisplayName("Demo Friend");
    setNameSource("Discord");
    setHistoryScans(structuredClone(demoHistory));
    setCommands([
      { id: "clear-shader-cache", title: "Clear saved game graphics", plain: "Deletes leftover graphics files games rebuild later.", jargonHint: "Shader cache, saved game graphics data", needsAdmin: true, section: "fps", confirm: "Clear saved game graphics files? Games rebuild them later." },
      { id: "flush-dns", title: "Refresh internet name lookup", plain: "Clears a stale list Windows uses to find game servers.", jargonHint: "DNS, internet name lookup", needsAdmin: false, section: "fps", confirm: "Refresh the internet name lookup list?" },
      { id: "sfc-scannow", title: "Check Windows system files", plain: "Asks Windows to find and repair broken system files.", jargonHint: "SFC, Windows file checker", needsAdmin: true, section: "audit", confirm: "Check Windows system files now?" }
    ]);
    setStatus("Demo Mode is showing a sample gaming PC.");
    setView("dashboard");
    setStage("idle");
  }

  async function onFix(finding: Finding) {
    if (!report) return;
    const fix = fixName(finding.fix);
    if (fix === "None") {
      if (finding.biosOnly) setBiosTopic(finding.id === "rebar" ? "rebar" : "xmp");
      return;
    }
    setBusy(true);
    setBeforeScore(report.healthScore);
    setJobMessage("Working on that change. You can undo it later.");
    try {
      if (demoMode) {
        await wait(prefersReducedMotion() ? 80 : 900);
        const next = structuredClone(report);
        next.findings = next.findings.map((item) => item.id === finding.id ? { ...item, severity: "Good", fix: "None", plainTitle: "Done", title: "Done" } : item);
        next.healthScore = Math.min(100, next.healthScore + 8);
        next.appliedFixes = [...next.appliedFixes, friendlyTitle(finding)];
        setReport(next);
        setStage("success");
      } else if (target) {
        const poll = window.setInterval(() => {
          void jobStatus(target).then((job) => setJobMessage(job.message || "Working...")).catch(() => undefined);
        }, 400);
        const result = await applyFix(target, fix);
        window.clearInterval(poll);
        setJobMessage(result.message);
        if (result.success !== false) {
          await runScan(target, displayName, historyKey);
          setStage("success");
        }
      }
    } catch (error) {
      setStatus(friendlyHelperStatus(error, "That change did not finish."));
    } finally {
      setBusy(false);
      setJobMessage("");
    }
  }

  async function onFixAll() {
    if (!report) return;
    if (!window.confirm("Apply the recommended changes? Each one is saved first, so you can undo it.")) return;
    setBusy(true);
    setBeforeScore(report.healthScore);
    try {
      if (demoMode) {
        await wait(prefersReducedMotion() ? 80 : 1100);
        const next = structuredClone(report);
        next.healthScore = 89;
        next.healthGrade = "B";
        next.appliedFixes = ["Recommended changes applied."];
        setReport(next);
        setStage("success");
      } else if (target) {
        await applyAll(target);
        await runScan(target, displayName, historyKey);
        setStage("success");
      }
    } catch (error) {
      setStatus(friendlyHelperStatus(error, "Could not apply every change."));
    } finally {
      setBusy(false);
    }
  }

  async function onCommand(command: HelperCommand) {
    if (command.confirm && !window.confirm(command.confirm + " You can keep using the PC.")) return;
    setBusy(true);
    setJobMessage(command.plain);
    try {
      if (demoMode) {
        await wait(prefersReducedMotion() ? 80 : 1000);
        setStatus(command.title + " finished in Demo Mode.");
        setStage("success");
        setBeforeScore(report?.healthScore ?? 72);
      } else if (target) {
        const result = await runCommand(target, command.id);
        setStatus(result.message);
        setStage("success");
        setBeforeScore(report?.healthScore ?? null);
      }
    } catch (error) {
      setStatus(friendlyHelperStatus(error, "That action did not finish."));
    } finally {
      setBusy(false);
      setJobMessage("");
    }
  }

  async function onUndo() {
    if (demoMode) {
      setReport(structuredClone(demoReport));
      setStage("idle");
      setStatus("Demo changes were put back.");
      return;
    }
    if (!target) return;
    setBusy(true);
    try {
      const result = await undoBackup(target);
      setStatus(result.message);
      await runScan(target, displayName, historyKey);
    } catch (error) {
      setStatus(friendlyHelperStatus(error, "Undo did not finish."));
    } finally {
      setBusy(false);
    }
  }

  async function onPair() {
    setBusy(true);
    try {
      const paired = await pairWithCode(port, pairingCode);
      await connect(paired, true);
    } catch (error) {
      setStatus(friendlyHelperStatus(error, "That code did not match."));
      setBusy(false);
    }
  }

  async function onStartupToggle(ids: string[], enabled: boolean) {
    if (demoMode && report) {
      setReport({
        ...report,
        startupApps: report.startupApps.map((app) => ids.includes(app.id) ? { ...app, enabled } : app)
      });
      return { ok: true };
    }
    if (!target) return { ok: false, message: "Connect FPSTune first." };
    for (const id of ids) {
      const result = await toggleStartup(target, id, enabled);
      if (!result.success) return { ok: false, message: result.message };
    }
    await runScan(target, displayName, historyKey);
    return { ok: true };
  }

  async function onStartupUndo() {
    if (demoMode) {
      setReport(structuredClone(demoReport));
      setStatus("Demo startup changes were put back.");
      return;
    }
    if (!target) return;
    setBusy(true);
    try {
      const result = await undoStartupApply(target);
      setStatus(result.message);
      await runScan(target, displayName, historyKey);
    } catch (error) {
      setStatus(friendlyHelperStatus(error, "Undo did not finish."));
    } finally {
      setBusy(false);
    }
  }

  async function onOverlayKeep(processName: string, kept: boolean) {
    if (!report) return;
    const next = {
      ...report,
      overlays: (report.overlays ?? []).map((overlay) => overlay.processName === processName ? { ...overlay, kept } : overlay)
    };
    setReport(next);
    if (demoMode || !target) return;
    const keepNames = (next.overlays ?? []).filter((overlay) => overlay.kept).map((overlay) => overlay.processName);
    try {
      await saveOverlayKeep(target, keepNames);
    } catch (error) {
      setStatus(friendlyHelperStatus(error, "Could not save that keep choice."));
    }
  }

  async function onOverlayClose() {
    if (demoMode && report) {
      setReport({
        ...report,
        overlays: (report.overlays ?? []).filter((overlay) => !overlayClose.includes(overlay.processName) || !overlay.canClose)
      });
      setOverlayClose([]);
      setStatus("Demo overlay helpers were closed.");
      return;
    }
    if (!target) return;
    setBusy(true);
    try {
      const result = await closeOverlayHelpers(target, overlayClose);
      setStatus(result.message);
      setOverlayClose([]);
      await runScan(target, displayName, historyKey);
    } catch (error) {
      setStatus(friendlyHelperStatus(error, "Could not close those helpers."));
    } finally {
      setBusy(false);
    }
  }

  function chooseTheme(next: ThemeId) {
    setTheme(next);
    saveTheme(next);
    if (target) void saveHelperTheme(target, next).catch(() => undefined);
  }

  const connected = Boolean(target) || demoMode;

  return (
    <div className={"rt-shell retro-scanlines theme-" + theme}>
      <AnimatePresence>{showIntro && <Intro onDone={() => setShowIntro(false)} />}</AnimatePresence>
      <BackgroundFx theme={theme} />
      <div className="rt-app mx-auto flex min-h-screen max-w-6xl flex-col px-4 py-5 md:flex-row md:gap-5">
        <aside className="rt-card mb-4 w-full p-4 md:mb-0 md:w-56">
          <div className="flex items-center gap-2">
            <img src="/icon-32.png" alt="" width="32" height="32" className="brand-icon" />
            <strong className="wordmark"><span className="word-fps">FPS</span><span className="word-tune">Tune</span></strong>
          </div>
          <nav className="mt-5 grid gap-1 text-sm">
            {([
              ["dashboard", "Dashboard"],
              ["games", "Game boosts"],
              ["health", "PC Health"],
              ["history", "History"],
              ["settings", "Settings"]
            ] as [View, string][]).map(([id, label]) => (
              <button key={id} className={"rounded-xl px-3 py-2 text-left " + (view === id ? "rt-btn" : "rt-btn-ghost")} onClick={() => setView(id)}>{label}</button>
            ))}
          </nav>
          <p className="mt-6 text-xs rt-muted">Safe to try. You can undo changes.</p>
        </aside>

        <main className="min-w-0 flex-1">
          <header className="mb-4 flex flex-wrap items-center justify-end gap-3">
            <div className="theme-picker" aria-label="Theme picker">
              {THEMES.map((item) => (
                <button
                  key={item.id}
                  className="theme-swatch"
                  title={item.name}
                  aria-label={item.name}
                  aria-pressed={theme === item.id}
                  style={{ background: `linear-gradient(135deg, ${item.swatches[0]}, ${item.swatches[1]})` }}
                  onClick={() => chooseTheme(item.id)}
                />
              ))}
            </div>
            <div className="flex flex-wrap gap-2">
              <button className="rt-btn rt-btn-ghost" onClick={() => setShowDetails((open) => !open)}>{showDetails ? "Hide details" : "Show details"}</button>
              <button className="rt-btn" disabled={busy} onClick={() => connected ? void runScan() : startDemo()}>{connected ? "Scan again" : "Try Demo Mode"}</button>
            </div>
          </header>

          <AnimatePresence mode="wait">
            {stage === "scan" && (
              <motion.section key="scan" initial={{ opacity: 0, y: 12 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} className="rt-card p-6">
                <h1 className="text-3xl font-semibold">Getting to know your PC.</h1>
                <p className="mt-2 rt-muted">This only takes a moment.</p>
                <div className="mt-6 grid gap-6 md:grid-cols-[180px_1fr]">
                  <SpeedGauge value={scanPercent} label="Checking" />
                  <div>
                    <p className="font-semibold">Here's what we're checking</p>
                    <ul className="mt-3 space-y-2">
                      {SCAN_STEPS.map((step, index) => (
                        <li key={step} className="flex items-center gap-2 text-sm">
                          <span>{index < scanStep ? "Done" : index === scanStep ? "Now" : "Next"}</span>
                          <span>{step}</span>
                        </li>
                      ))}
                    </ul>
                    <div className="skeleton mt-4 h-3 w-full" />
                  </div>
                </div>
                <p className="mt-4 text-sm rt-muted">Nothing changes until you choose a Fix.</p>
              </motion.section>
            )}

            {stage === "success" && report && (
              <motion.section key="success" initial={{ opacity: 0, scale: 0.98 }} animate={{ opacity: 1, scale: 1 }} className="rt-card p-8 text-center">
                <motion.div initial={{ scale: 0.4, opacity: 0 }} animate={{ scale: 1, opacity: 1 }} className="mx-auto flex h-16 w-16 items-center justify-center rounded-full text-3xl" style={{ background: "var(--good)", color: "#052e16" }}>✓</motion.div>
                <h1 className="mt-4 text-3xl font-semibold">You're ready to play!</h1>
                <p className="mt-2 rt-muted">That change is done. You can undo any time.</p>
                <div className="mt-6 flex items-center justify-center gap-6">
                  <ScoreRing value={beforeScore ?? 72} label="Before" size={110} />
                  <span className="text-2xl">→</span>
                  <ScoreRing value={report.healthScore} label={scoreWord(report.healthScore)} size={120} />
                </div>
                <div className="mt-6 flex justify-center gap-2">
                  <button className="rt-btn" onClick={() => setStage("idle")}>Back to my PC</button>
                  <button className="rt-btn rt-btn-ghost" onClick={() => void onUndo()}>Undo these changes</button>
                </div>
              </motion.section>
            )}

            {stage === "idle" && view === "dashboard" && !connected && (
              <motion.section key="welcome" initial={{ opacity: 0, y: 10 }} animate={{ opacity: 1, y: 0 }} className="grid gap-4 md:grid-cols-2">
                <div className="rt-card p-5">
                  <h1 className="text-3xl font-semibold">Let's make your games faster.</h1>
                  <p className="mt-3 rt-muted">Open {PRODUCT_NAME} on this PC. It stays in the tray, scans when you click it, and walks you through easy fixes.</p>
                  <a className="rt-btn mt-4 inline-flex" href={config.helperDownloadUrl}>Download {PRODUCT_NAME}</a>
                </div>
                <div className="rt-card p-5">
                  <h2 className="text-lg font-semibold">{helperReachable ? PRODUCT_NAME + " is open" : HELPER_MISSING_TITLE}</h2>
                  <p className="mt-2 text-sm rt-muted">If this page does not connect, enter the 6-letter code from the tray icon.</p>
                  <div className="mt-4 flex gap-2">
                    <input className="w-28 rounded-xl border px-3 py-2 uppercase" style={{ borderColor: "var(--card-border)", background: "transparent", color: "var(--text)" }} maxLength={6} value={pairingCode} onChange={(event) => setPairingCode(event.target.value.toUpperCase())} placeholder="ABC123" />
                    <button className="rt-btn" disabled={busy} onClick={() => void onPair()}>Connect</button>
                  </div>
                  <button className="rt-btn rt-btn-ghost mt-3" onClick={startDemo}>Try Demo Mode</button>
                </div>
              </motion.section>
            )}

            {stage === "idle" && view === "dashboard" && connected && report && (
              <motion.div key="dash" initial={{ opacity: 0 }} animate={{ opacity: 1 }} className="space-y-4">
                <section className="rt-card hero-card p-5" style={{ background: "var(--hero)" }}>
                  <div className="grid gap-4 md:grid-cols-[160px_1fr_auto] md:items-center">
                    <ScoreRing value={report.healthScore} label={scoreWord(report.healthScore)} />
                    <div className="hero-copy">
                      <h1 className="text-3xl font-semibold">{theme === "bold" ? "Let's play without the lag." : theme === "minimal" ? "A smoother game starts here." : theme === "glass" ? "Ready for a smoother game?" : theme === "retro" ? "Let's get you playing." : "Let's make your games faster."}</h1>
                      <p className="mt-2 rt-muted">More speed. Less waiting.</p>
                    </div>
                    <button className="rt-btn" disabled={busy} onClick={() => void onFixAll()}>Fix everything recommended</button>
                  </div>
                </section>

                <section className="space-y-3">
                  <div className="flex items-end justify-between">
                    <h2 className="text-lg font-semibold">Ways to boost your games</h2>
                    <span className="text-sm rt-muted">{boosts.length} things we can improve</span>
                  </div>
                  {boosts.map((finding, index) => (
                    <motion.article key={finding.id} initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} transition={{ delay: Math.min(index, 8) * 0.05 }} className="rt-card flex flex-col gap-3 p-4 md:flex-row md:items-center md:justify-between">
                      <div>
                        <p className="text-xs font-semibold uppercase tracking-wide rt-accent">{impactLabel(finding)}</p>
                        <h3 className="mt-1 font-semibold">{friendlyTitle(finding)}</h3>
                        <p className="text-sm rt-muted">{friendlySummary(finding)}</p>
                        {jargonLine(finding) && <p className="mt-1 text-xs rt-muted">{jargonLine(finding)}</p>}
                        {showDetails && <p className="mt-2 text-xs rt-muted">{finding.detail}</p>}
                      </div>
                      <button className="rt-btn" disabled={busy} onClick={() => void onFix(finding)}>{finding.fix && fixName(finding.fix) !== "None" ? "Fix" : finding.biosOnly ? "Show me how" : "See steps"}</button>
                    </motion.article>
                  ))}
                </section>

                <section className="rt-card p-4">
                  <h2 className="font-semibold">Quick actions</h2>
                  <div className="mt-3 flex flex-wrap gap-2">
                    {commands.filter((command) => command.section === "fps").map((command) => (
                      <button key={command.id} className="rt-btn rt-btn-ghost" disabled={busy} onClick={() => void onCommand(command)} title={command.jargonHint || command.plain}>{command.title}</button>
                    ))}
                  </div>
                </section>

                {(report.detectedGames?.length ?? 0) > 0 && (
                  <section className="rt-card p-4">
                    <h2 className="font-semibold">Your games</h2>
                    <div className="mt-3 flex flex-wrap gap-2">
                      {report.detectedGames?.map((game) => (
                        <button key={game.id} className="rt-btn rt-btn-ghost" onClick={() => setView("games")}>{game.name}</button>
                      ))}
                    </div>
                  </section>
                )}

                {(report.startupApps?.length ?? 0) > 0 && (
                  <StartupPanel
                    apps={report.startupApps}
                    busy={busy}
                    onToggle={onStartupToggle}
                    onUndo={() => void onStartupUndo()}
                  />
                )}

                {(report.overlays?.length ?? 0) > 0 && (
                  <OverlayPanel
                    overlays={report.overlays ?? []}
                    closeNames={overlayClose}
                    busy={busy}
                    onCloseChange={setOverlayClose}
                    onClose={() => void onOverlayClose()}
                    onKeepChange={(processName, kept) => void onOverlayKeep(processName, kept)}
                  />
                )}
              </motion.div>
            )}

            {stage === "idle" && view === "health" && report && (
              <motion.section key="health" initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} className="space-y-3">
                <div className="rt-card p-5">
                  <h1 className="text-2xl font-semibold">PC Health</h1>
                  <p className="mt-2 rt-muted">{report.audit?.summary || "No health check yet. Scan this PC first."}</p>
                </div>
                {(report.audit?.problems ?? []).map((finding) => (
                  <article key={finding.id} className="rt-card p-4">
                    <h3 className="font-semibold">{friendlyTitle(finding)}</h3>
                    <p className="text-sm rt-muted">{friendlySummary(finding)}</p>
                    {finding.guideSteps && finding.guideSteps.length > 0 && (
                      <details className="mt-2 text-sm">
                        <summary>Show steps</summary>
                        <ol className="mt-2 list-decimal pl-5">{finding.guideSteps.map((step) => <li key={step}>{step}</li>)}</ol>
                      </details>
                    )}
                    {fixName(finding.fix) !== "None" && <button className="rt-btn mt-3" disabled={busy} onClick={() => void onFix(finding)}>Fix</button>}
                  </article>
                ))}
                <div className="rt-card p-4">
                  <h2 className="font-semibold">Troubleshooting</h2>
                  <div className="mt-3 flex flex-wrap gap-2">
                    {commands.filter((command) => command.section === "audit").map((command) => (
                      <button key={command.id} className="rt-btn rt-btn-ghost" disabled={busy} onClick={() => void onCommand(command)}>{command.title}</button>
                    ))}
                  </div>
                </div>
              </motion.section>
            )}

            {stage === "idle" && view === "games" && report && (
              <motion.section key="games" className="space-y-3">
                {(report.gameTips ?? []).map((tip) => (
                  <article key={tip.gameId} className="rt-card p-4">
                    <h2 className="text-lg font-semibold">{tip.gameName}</h2>
                    <ul className="mt-2 list-disc pl-5 text-sm rt-muted">{tip.tips.map((line) => <li key={line}>{line}</li>)}</ul>
                    {tip.settings && <ul className="mt-2 list-disc pl-5 text-sm">{tip.settings.map((line) => <li key={line}>{line}</li>)}</ul>}
                  </article>
                ))}
              </motion.section>
            )}

            {stage === "idle" && view === "history" && (
              <HistoryPanel scans={historyScans} demoMode={demoMode} onDelete={() => setHistoryScans([])} />
            )}

            {stage === "idle" && view === "settings" && (
              <section className="rt-card space-y-3 p-5">
                <h1 className="text-2xl font-semibold">Settings</h1>
                <label className="block text-sm">
                  Your name or Discord handle
                  <input className="mt-1 w-full rounded-xl border px-3 py-2" style={{ borderColor: "var(--card-border)", background: "transparent", color: "var(--text)" }} value={displayName} onChange={(event) => {
                    setDisplayName(event.target.value);
                    rememberName(historyKey, event.target.value);
                    if (target) void saveHelperName(target, event.target.value);
                  }} />
                  {nameSource && <span className="mt-1 block text-xs rt-muted">Filled from {nameSource}.</span>}
                </label>
                {showDetails && report && (
                  <div className="text-sm rt-muted">
                    <p>CPU: {report.hardware.cpuName}</p>
                    <p>GPU: {report.hardware.gpuName}</p>
                    <p>RAM: {report.hardware.totalRamGb.toFixed(0)} GB {report.hardware.ramType} at {ramSpeedText(report.hardware)}</p>
                    <p>Temps: GPU {report.thermals?.gpuCelsius == null ? "N/A" : `${report.thermals.gpuCelsius} C`}, CPU {report.thermals?.cpuCelsius == null ? "N/A" : `${report.thermals.cpuCelsius} C`}</p>
                  </div>
                )}
                <label className="flex items-center gap-2 text-sm">
                  <input type="checkbox" checked={demoMode} onChange={(event) => event.target.checked ? startDemo() : setDemoMode(false)} />
                  Demo Mode
                </label>
                <label className="flex items-center gap-2 text-sm">
                  <input type="checkbox" checked={autoSend} onChange={(event) => setAutoSend(event.target.checked)} />
                  Send a scan report to Erod
                </label>
                {backups.length > 0 && (
                  <div>
                    <h2 className="font-semibold">Undo a change</h2>
                    {backups.map((backup) => (
                      <div key={backup.id} className="mt-2 flex items-center justify-between gap-2 text-sm">
                        <span>{backup.description}</span>
                        <button className="rt-btn rt-btn-ghost" onClick={() => void onUndo()}>Undo</button>
                      </div>
                    ))}
                  </div>
                )}
                <button className="rt-btn rt-btn-ghost" onClick={() => setShowIntro(true)}>Replay intro</button>
                {target && (
                  <button className="rt-btn rt-btn-ghost" disabled={busy} onClick={() => void cleanupHelper(target, false).then(() => { setTarget(null); setReport(null); clearHelperSession(window.sessionStorage); setStatus(PRODUCT_NAME + " closed. Your history stays."); })}>Quit {PRODUCT_NAME}</button>
                )}
              </section>
            )}
          </AnimatePresence>

          {jobMessage && <p className="mt-4 text-sm rt-muted">{jobMessage}</p>}
          <p className="mt-6 text-sm rt-muted" role="status">{status}</p>
        </main>
      </div>
      {biosTopic && report && (
        <BiosModal
          topic={biosTopic}
          brand={report.biosVendor || "generic"}
          board={report.hardware.motherboard}
          biosVersion={report.hardware.biosVersion}
          biosDate={report.hardware.biosDate}
          onBrand={() => undefined}
          onClose={() => setBiosTopic(null)}
          onRestart={() => undefined}
          onDiscord={() => undefined}
        />
      )}
    </div>
  );
}

function wait(ms: number) {
  return new Promise((resolve) => window.setTimeout(resolve, ms));
}
