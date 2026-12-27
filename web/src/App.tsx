import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { AnimatePresence, motion } from "motion/react";
import {
  applyFix,
  checkGpuDriver,
  checkHelperUpdate,
  closeOverlayHelpers,
  cleanupHelper,
  listCrashDumps,
  openHelperTarget,
  repairWindowsFiles,
  restartIntoBios,
  sendGuideDm,
  startMemoryDiagnostic,
  deleteHistory,
  listBackups,
  listHistory,
  findHelperPort,
  loadConfig,
  loadIdentity,
  pairWithCode,
  pingHelper,
  saveHelperName,
  saveHistoryScan,
  scanPc,
  saveOverlayKeep,
  sendReport,
  toggleStartup,
  undoBackup,
  undoStartupApply,
  type HelperTarget
} from "./api";
import { diffBaseline, loadBaseline, resetBaseline, saveBaseline, snapshotFromReport, stillNeedsBios, type BaselineSnapshot } from "./baseline";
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
import { ramSpeedText } from "./ramSpeed";
import { CountUp, ScanProgressBar, type ScanProgressState } from "./ScanMotion";
import { GROUP_ORDER, GROUP_TEXT, groupFindings, isBiosFinding, hasDetails, plainSummary, plainTitle, summaryHeadline, topThings } from "./plainFindings";
import { actionsForFinding, type CardAction } from "./cardActions";
import { jumpTo, linksForFinding } from "./links";
import { OverlayPanel, StartupPanel } from "./StartupPanel";
import { BiosModal } from "./BiosModal";
import { bulkFixes, easyFixes } from "./easyPlan";
import { MatrixRain } from "./Matrix";
import { ConnectHome, SimpleHome, type FixRun, type FixRunItem } from "./SimpleHome";
import {
  HELPER_MISSING_STATUS,
  HELPER_POLL_MS,
  HELPER_READY_STATUS,
  HELPER_REPAIR_STATUS,
  chooseReconnect,
  clearHelperSession,
  displayStatus,
  friendlyHelperStatus,
  isNetworkFailure,
  isUnauthorized,
  loadHelperSession,
  saveHelperSession
} from "./helperConnection";
import { formatBytes } from "./privacy";
import { buildReportPayload, fixName, payloadMarkdown, severityLabel, severityRank } from "./report";
import type { BackupItem, Finding, GuideCard, HistoryScan, ReportPayload, ScanReport, SiteConfig } from "./types";

const defaultConfig: SiteConfig = {
  autoSendReport: true,
  reportEndpoint: "/api/report",
  helperDownloadUrl: "https://github.com/ItsErod/RodTune/releases/latest/download/RodTune-Helper.exe",
  discordClientId: "1585326949662859286",
  historyEndpoint: "/api/history",
  adminEndpoint: "/api/admin"
};

const VIEW_KEY = "rodtune.fullView";
const FIRST_STATUS = "Download RodTune to get started.";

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
  const [status, setStatus] = useState(FIRST_STATUS);
  const [busy, setBusy] = useState(false);
  const [scanProgress, setScanProgress] = useState<ScanProgressState>(null);
  const [fixStates, setFixStates] = useState<Record<string, "working" | "done">>({});
  const [previewOpen, setPreviewOpen] = useState(false);
  const [tipsOpen, setTipsOpen] = useState(false);
  const [biosTopic, setBiosTopic] = useState<string | null>(null);
  const [biosBrand, setBiosBrand] = useState("generic");
  const [discordUserId, setDiscordUserId] = useState("");
  const [closeOverlays, setCloseOverlays] = useState<string[]>([]);
  const [backups, setBackups] = useState<BackupItem[]>([]);
  const [deleteBackups, setDeleteBackups] = useState(false);
  const [copyFallback, setCopyFallback] = useState(false);
  const [restorePoint, setRestorePoint] = useState(false);
  const [baseline, setBaseline] = useState<BaselineSnapshot | null>(null);
  const [diffLines, setDiffLines] = useState<string[]>([]);
  const [biosLeft, setBiosLeft] = useState<string[]>([]);
  const [vendorTabs, setVendorTabs] = useState<Record<string, string>>({});
  const [helperReachable, setHelperReachable] = useState(false);
  const [fullView, setFullView] = useState(() => localStorage.getItem(VIEW_KEY) === "1");
  const [fixRun, setFixRun] = useState<FixRun | null>(null);
  const urlTokenRef = useRef<string | null>(null);
  const rejectedTokensRef = useRef(new Set<string>());
  const connectLockRef = useRef(false);
  const autoSendRef = useRef(autoSend);
  const configRef = useRef(config);
  const connectRef = useRef<(next: HelperTarget, scanAfter: boolean, send?: boolean, activeConfig?: SiteConfig) => Promise<void>>(async () => {});

  useEffect(() => {
    autoSendRef.current = autoSend;
    configRef.current = config;
  }, [autoSend, config]);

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
      urlTokenRef.current = urlToken;
      if (urlToken) {
        saveHelperSession(window.sessionStorage, { port: urlPort, token: urlToken });
        await connectRef.current({ port: urlPort, token: urlToken }, true, loaded.autoSendReport, loaded);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    if (demoMode || target) return;
    let cancelled = false;

    async function poll() {
      const found = await findHelperPort(port);
      if (cancelled) return;
      if (!found) {
        setHelperReachable(false);
        setStatus((current) => (current === HELPER_REPAIR_STATUS ? current : HELPER_MISSING_STATUS));
        return;
      }

      setPort(found);
      setHelperReachable(true);
      const stored = loadHelperSession(window.sessionStorage);
      const token = urlTokenRef.current || stored?.token || null;
      const choice = chooseReconnect(found, token, rejectedTokensRef.current);
      if (choice === "pair") {
        setStatus((current) => (current === HELPER_REPAIR_STATUS ? current : HELPER_READY_STATUS));
        return;
      }
      if (choice === "connect" && token && !connectLockRef.current) {
        await connectRef.current({ port: found, token }, true, autoSendRef.current, configRef.current);
      }
    }

    void poll();
    const timer = window.setInterval(() => void poll(), HELPER_POLL_MS);
    return () => {
      cancelled = true;
      window.clearInterval(timer);
    };
  }, [demoMode, target, port]);

  function loseHelper(error: unknown) {
    setTarget(null);
    setReport(null);
    setFixRun(null);
    setHelperReachable(false);
    if (isUnauthorized(error)) {
      const current = urlTokenRef.current || loadHelperSession(window.sessionStorage)?.token;
      if (current) rejectedTokensRef.current.add(current);
      urlTokenRef.current = null;
      clearHelperSession(window.sessionStorage);
      setStatus(HELPER_REPAIR_STATUS);
      void findHelperPort(port).then((found) => {
        if (found) {
          setPort(found);
          setHelperReachable(true);
        }
      });
      return;
    }
    setStatus(HELPER_MISSING_STATUS);
  }

  function helperActionFailed(error: unknown, fallback: string) {
    if (isUnauthorized(error) || isNetworkFailure(error)) {
      loseHelper(error);
      return;
    }
    setStatus(friendlyHelperStatus(error, fallback));
  }

  async function connect(next: HelperTarget, scanAfter: boolean, send = autoSend, activeConfig = config) {
    if (connectLockRef.current) return;
    connectLockRef.current = true;
    setBusy(true);
    if (scanAfter) setScanProgress("running");
    try {
      const alive = await pingHelper(next.port);
      if (!alive) {
        loseHelper(new Error(HELPER_MISSING_STATUS));
        return;
      }
      setHelperReachable(true);
      setTarget(next);
      setDemoMode(false);
      saveHelperSession(window.sessionStorage, next);
      try {
        const update = await checkHelperUpdate(next);
        if (update.state === "available" || update.state === "restarting") {
          setStatus(update.message || `Updating helper to v${update.latestVersion || activeConfig.latestHelperVersion || ""}`);
        } else if (update.state === "current") {
          setStatus("Helper is up to date.");
        } else if (update.state === "failed") {
          setStatus(update.message);
        }
      } catch (error) {
        if (isUnauthorized(error) || isNetworkFailure(error)) {
          loseHelper(error);
          return;
        }
      }
      const identity = await hydrateIdentity(next, activeConfig);
      setStatus("Connected to the local helper.");
      if (scanAfter) await runScan(next, send, identity.name, identity.key);
    } catch (error) {
      if (isUnauthorized(error) || isNetworkFailure(error)) {
        loseHelper(error);
      } else {
        setStatus(friendlyHelperStatus(error, "Could not connect."));
      }
    } finally {
      connectLockRef.current = false;
      setBusy(false);
      if (scanAfter) setScanProgress(null);
    }
  }

  useEffect(() => {
    connectRef.current = connect;
  });

  // The example keeps its "before" in memory only, so it never becomes this PC's saved baseline.
  function applyBaseline(next: ScanReport, example = demoMode) {
    const existing = example ? (demoMode ? baseline : null) : loadBaseline();
    if (!existing) {
      setBaseline(example ? snapshotFromReport(next, "") : saveBaseline(next, displayName));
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
      setBusy(true);
      setScanProgress("running");
      await new Promise((resolve) => setTimeout(resolve, 4200));
      const next = structuredClone(demoReport);
      setScanProgress("finishing");
      await new Promise((resolve) => setTimeout(resolve, 700));
      setScanProgress(null);
      setBusy(false);
      setReport(next);
      applyBaseline(next);
      setHistoryScans(structuredClone(demoHistory));
      setStatus("This is an example PC, not yours. Nothing here changes your computer.");
      return;
    }

    setBusy(true);
    setScanProgress("running");
    setStatus("Scanning hardware, Windows gaming settings, and caches...");
    try {
      const next = await scanPc(active);
      setScanProgress("finishing");
      await new Promise((resolve) => setTimeout(resolve, 700));
      setReport(next);
      setCloseOverlays([]);
      setTipsOpen((next.gameTips?.length ?? 0) > 0);
      setBackups(await listBackups(active));
      applyBaseline(next);
      await persistScan(next, name, key, undoneFixes);
      setStatus(`Scan finished. Health ${next.healthScore}/100 (${next.healthGrade}).`);
      if (send && configReady) {
        const resolved = name.trim() || (await ensureReportName(next));
        await submitReport(next, "scan", resolved);
      }
    } catch (error) {
      if (isUnauthorized(error) || isNetworkFailure(error)) {
        loseHelper(error);
      } else {
        setStatus(friendlyHelperStatus(error, "Scan failed."));
      }
    } finally {
      setBusy(false);
      setScanProgress(null);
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
      saveHelperSession(window.sessionStorage, paired);
      urlTokenRef.current = paired.token;
      rejectedTokensRef.current.delete(paired.token);
      await connect(paired, true);
    } catch (error) {
      setStatus(friendlyHelperStatus(error, "Pairing failed."));
      setBusy(false);
    }
  }

  function startDemo() {
    setDemoMode(true);
    setFixRun(null);
    setTarget(null);
    const next = structuredClone(demoReport);
    setReport(next);
    setDisplayName("Demo Friend");
    setNameSource("Discord");
    setHistoryScans(structuredClone(demoHistory));
    setCloseOverlays([]);
    setTipsOpen(true);
    setView("dashboard");
    applyBaseline(next, true);
    setStatus("This is an example PC, not yours. Nothing here changes your computer.");
    window.scrollTo({ top: 0 });
  }

  async function runCardAction(action: CardAction) {
    if (action.kind === "guide") {
      jumpTo(action.href, () => setTipsOpen(true));
      return;
    }
    if (action.kind === "bios") {
      setBiosBrand(report?.biosVendor || "generic");
      setBiosTopic(action.topic);
      return;
    }
    if (action.kind === "fix") {
      if (action.confirm && !window.confirm(action.confirm)) return;
      await onFix(action.fix);
      return;
    }
    if (demoMode) {
      setStatus("Demo Mode does not open Windows settings or run repair tools.");
      return;
    }
    if (!target) return;
    setBusy(true);
    try {
      if (action.kind === "open") {
        const result = await openHelperTarget(target, action.target);
        setStatus(result.message);
      } else if (action.kind === "driver") {
        const result = await checkGpuDriver(target);
        setStatus(result.message);
        await openHelperTarget(target, result.page);
      } else if (action.kind === "dumps") {
        const result = await listCrashDumps(target);
        const dumps = result.dumps.map((dump) => `${dump.name} (${formatStamp(dump.writtenUtc)})`).join(", ") || "none";
        setStatus(`Minidumps: ${dumps}. BugCheck events: ${result.bugChecks.join(" | ") || "none"}.`);
      } else if (action.kind === "memory") {
        if (!window.confirm(action.confirm)) return;
        const result = await startMemoryDiagnostic(target);
        setStatus(result.message);
      } else if (action.kind === "repair") {
        if (!window.confirm(action.confirm)) return;
        setStatus("Repairing Windows files. This can take several minutes...");
        const result = await repairWindowsFiles(target);
        setStatus(result.message);
      }
    } catch (error) {
      helperActionFailed(error, "That action failed.");
    } finally {
      setBusy(false);
    }
  }

  async function onFix(fix: string) {
    if (!report) return;
    setBusy(true);
    setFixStates((prev) => ({ ...prev, [fix]: "working" }));
    let ok = false;
    try {
      if (demoMode) {
        const next = applyDemoFix(report, fix, []);
        await new Promise((resolve) => setTimeout(resolve, 900));
        window.setTimeout(() => {
          setReport(next);
          applyBaseline(next);
        }, 1200);
        setStatus("Demo fix applied. Use Send Report if you want to share the new result.");
        ok = true;
      } else if (target) {
        const result = await applyFix(target, fix, [], restorePoint);
        setStatus(result.message);
        ok = result.success !== false;
        // Keep the button on screen long enough to show the check before the rescan replaces the card.
        if (ok) await new Promise((resolve) => setTimeout(resolve, 1100));
        await runScan(target, false);
      }
    } catch (error) {
      helperActionFailed(error, "Fix failed.");
    } finally {
      setBusy(false);
      setFixStates((prev) => {
        const next = { ...prev };
        if (ok) next[fix] = "done"; else delete next[fix];
        return next;
      });
      if (ok) {
        window.setTimeout(() => setFixStates((prev) => {
          const next = { ...prev };
          if (next[fix] === "done") delete next[fix];
          return next;
        }), 1800);
      }
    }
  }

  function chooseView(full: boolean) {
    setFullView(full);
    localStorage.setItem(VIEW_KEY, full ? "1" : "0");
    window.scrollTo({ top: 0 });
  }

  // Runs fixes one at a time so the page can show each result as it lands.
  async function runFixes(items: { fix: string; title: string }[], withRestorePoint: boolean) {
    if (!report || items.length === 0) return;
    const beforeScore = report.healthScore;
    let list: FixRunItem[] = items.map((item) => ({ ...item, state: "waiting" }));
    const update = (index: number, change: Partial<FixRunItem>) => {
      list = list.map((item, at) => (at === index ? { ...item, ...change } : item));
      setFixRun({ items: list, running: true, beforeScore, backupIds: [] });
    };
    setBusy(true);
    setFixRun({ items: list, running: true, beforeScore, backupIds: [] });
    let backupIds: string[] = [];
    try {
      const known = new Set(!demoMode && target ? (await listBackups(target)).map((item) => item.id) : []);
      let next = report;
      for (let index = 0; index < items.length; index++) {
        update(index, { state: "working" });
        if (demoMode) {
          await new Promise((resolve) => setTimeout(resolve, 900));
          next = applyDemoFix(next, items[index].fix, []);
          update(index, { state: "done" });
        } else if (target) {
          try {
            const result = await applyFix(target, items[index].fix, [], withRestorePoint && index === 0);
            update(index, result.success === false ? { state: "failed", message: result.message } : { state: "done" });
          } catch (error) {
            if (isUnauthorized(error) || isNetworkFailure(error)) throw error;
            update(index, { state: "failed", message: friendlyHelperStatus(error, "This one did not work.") });
          }
        }
      }
      if (demoMode) {
        setReport(next);
        applyBaseline(next);
        backupIds = ["demo"];
      } else if (target) {
        backupIds = (await listBackups(target)).filter((item) => !known.has(item.id) && !item.irreversible).map((item) => item.id);
        await runScan(target, false);
      }
      const done = list.filter((item) => item.state === "done").length;
      setFixRun({ items: list, running: false, beforeScore, backupIds });
      setStatus(`${done} of ${list.length} fixes worked.`);
    } catch (error) {
      setFixRun(null);
      helperActionFailed(error, "The fixes could not finish. Check again to see what changed.");
    } finally {
      setBusy(false);
    }
  }

  async function undoRun() {
    if (!fixRun) return;
    if (demoMode) {
      setFixRun(null);
      await onUndo();
      return;
    }
    if (!target) return;
    setBusy(true);
    const left: string[] = [];
    try {
      for (const id of fixRun.backupIds) {
        try {
          await undoBackup(target, id);
        } catch (error) {
          if (isUnauthorized(error) || isNetworkFailure(error)) throw error;
          left.push(id);
        }
      }
      await runScan(target, false);
      setFixRun(left.length ? { ...fixRun, backupIds: left } : null);
      setStatus(left.length ? `${left.length} of ${fixRun.backupIds.length} changes could not be put back. Try again.` : "Everything is back how it was.");
    } catch (error) {
      helperActionFailed(error, "Could not put everything back. Try again.");
    } finally {
      setBusy(false);
    }
  }

  async function onFixAll() {
    if (!report) return;
    const fixes = bulkFixes(report);
    if (fixes.length === 0) {
      setStatus("There is nothing left that can be fixed all at once.");
      return;
    }
    if (!window.confirm(`Apply ${fixes.length} fixes? Each one is backed up and can be put back. Clearing caches and Defender exclusions are not included.`)) return;
    await runFixes(fixes.map((fix) => ({ fix, title: report.findings.filter((finding) => fixName(finding.fix) === fix).map(plainTitle)[0] })), restorePoint);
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
      helperActionFailed(error, "Undo failed.");
    } finally {
      setBusy(false);
    }
  }

  async function toggleStartupGroup(ids: string[], enabled: boolean): Promise<{ ok: boolean; message?: string }> {
    if (!report) return { ok: false, message: "Run a scan first." };
    const idSet = new Set(ids);
    if (demoMode) {
      setReport({ ...report, startupApps: report.startupApps.map((app) => idSet.has(app.id) ? { ...app, enabled } : app) });
      return { ok: true };
    }
    if (!target) return { ok: false, message: "RodTune Helper is not connected." };
    let failure = "";
    for (const id of ids) {
      try {
        const result = await toggleStartup(target, id, enabled);
        if (!result.success) failure = result.message || "Windows did not keep the change.";
      } catch (error) {
        failure = error instanceof Error ? error.message : "Could not change that startup app.";
      }
    }
    try {
      const next = await scanPc(target);
      setReport(next);
    } catch {
      // Keep showing the last report if the refresh fails.
    }
    return failure ? { ok: false, message: failure } : { ok: true };
  }

  async function changeOverlayKeep(processName: string, kept: boolean) {
    if (!report) return;
    const current = new Set((report.overlays ?? []).filter((o) => o.kept).map((o) => o.processName));
    if (kept) current.add(processName); else current.delete(processName);
    const names = [...current];
    if (demoMode) {
      setReport({ ...report, overlays: (report.overlays ?? []).map((o) => ({ ...o, kept: current.has(o.processName) })) });
      return;
    }
    if (!target) return;
    try {
      await saveOverlayKeep(target, names);
      const next = await scanPc(target);
      setReport(next);
    } catch (error) {
      helperActionFailed(error, "Could not save that choice.");
    }
  }

  async function undoStartupChoices() {
    if (demoMode) {
      setReport(structuredClone(demoReport));
      setStatus("Demo startup changes undone.");
      return;
    }
    if (!target) return;
    setBusy(true);
    try {
      const result = await undoStartupApply(target);
      setStatus(result.message);
      await runScan(target, false);
    } catch (error) {
      helperActionFailed(error, "Could not undo the last startup change.");
    } finally {
      setBusy(false);
    }
  }

  async function closeTickedOverlays() {
    if (!report || closeOverlays.length === 0) return;
    if (demoMode) {
      setReport({ ...report, overlays: (report.overlays ?? []).filter((overlay) => !closeOverlays.includes(overlay.processName)) });
      setCloseOverlays([]);
      setStatus("Closed the ticked demo overlay helpers.");
      return;
    }
    if (!target) return;
    setBusy(true);
    try {
      const result = await closeOverlayHelpers(target, closeOverlays);
      setStatus(result.message);
      setCloseOverlays([]);
      await runScan(target, false);
    } catch (error) {
      helperActionFailed(error, "Could not close those overlay helpers.");
    } finally {
      setBusy(false);
    }
  }

  async function restartBios() {
    if (!window.confirm("Restart into BIOS now? Save your work first. Windows will reboot immediately.")) return;
    if (demoMode || !target) {
      setStatus("Demo Mode cannot restart into BIOS. Use Shift + Restart, then Troubleshoot, Advanced options, UEFI Firmware Settings.");
      return;
    }
    try {
      const result = await restartIntoBios(target);
      setStatus(result.message);
    } catch (error) {
      helperActionFailed(error, "Could not restart into BIOS. Use Shift + Restart, then Troubleshoot, Advanced options, UEFI Firmware Settings.");
    }
  }

  async function sendBiosGuide() {
    if (!biosTopic) return;
    if (!historyKey || !discordUserId) {
      setStatus("Discord DM needs Discord desktop and a paired helper. Use the QR code or link instead.");
      return;
    }
    try {
      const result = await sendGuideDm(historyKey, discordUserId, biosTopic, biosBrand);
      setStatus(result.message || "Use the QR code or link instead.");
    } catch {
      setStatus("Discord DM failed. Use the QR code or link instead.");
    }
  }

  async function onCleanup() {
    setFixRun(null);
    if (demoMode) {
      setReport(null);
      setDemoMode(false);
      setBaseline(loadBaseline());
      setDiffLines([]);
      setDisplayName(loadRememberedName(historyKey));
      setNameSource("");
      setHistoryScans(historyKey ? loadLocalHistory(historyKey) : []);
      setStatus(FIRST_STATUS);
      return;
    }
    if (!target) return;
    setBusy(true);
    try {
      await cleanupHelper(target, deleteBackups);
      setTarget(null);
      setReport(null);
      clearHelperSession(window.sessionStorage);
      urlTokenRef.current = null;
      setStatus("Helper asked to shut down and remove itself. The history key stays on this PC so returning scans still match.");
    } catch (error) {
      if (isUnauthorized(error) || isNetworkFailure(error)) {
        loseHelper(error);
      } else {
        setStatus(friendlyHelperStatus(error, "Cleanup failed."));
      }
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
    setDiscordUserId(identity.discordUserId || "");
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
  const quiet = scanProgress !== null || (demoMode && status.startsWith("This is an example PC")) || (!fullView && /^(Scan finished|\d+ of \d+ fixes worked|Connected to)/.test(status)) || (!connected && [FIRST_STATUS, HELPER_MISSING_STATUS, HELPER_READY_STATUS].includes(status));

  return (
    <div id="top" className="relative mx-auto min-h-screen max-w-5xl px-5 pb-16 pt-6">
      <MatrixRain fast={scanProgress !== null || Boolean(fixRun?.running)} />
      <header className="mb-8 flex flex-wrap items-center justify-between gap-x-6 gap-y-3">
        <button className="rt-logo" onClick={() => { setView("dashboard"); chooseView(false); }}>RodTune<span className="rt-cursor" aria-hidden="true" /></button>
        <nav className="flex flex-wrap items-center gap-x-6 gap-y-2" aria-label="Main">
          <button className="rt-tab" aria-current={view === "dashboard" ? "page" : undefined} onClick={() => setView("dashboard")}>My PC</button>
          <button className="rt-tab" aria-current={view === "history" ? "page" : undefined} onClick={() => setView("history")}>History</button>
          {demoMode && <button className="rt-tab" disabled={busy} onClick={() => void onCleanup()}>Leave example</button>}
        </nav>
      </header>

      {demoMode && <p className="mb-6 text-sm text-amber-300">This is an example PC, not yours. Nothing here changes your computer.</p>}
      {view === "dashboard" && <ScanProgressBar state={scanProgress} />}

      {view === "history" && (
        <HistoryPanel scans={historyScans} demoMode={demoMode} onDelete={() => void onDeleteHistory()} />
      )}

      {view === "dashboard" && !connected && !scanProgress && (
        <ConnectHome
          downloadUrl={config.helperDownloadUrl}
          helperReachable={helperReachable}
          busy={busy}
          ready={configReady}
          pairingCode={pairingCode}
          onPairingCode={setPairingCode}
          onPair={() => void onPair()}
          displayName={displayName}
          onName={(name) => void applyChosenName(name, "Edited")}
          autoSend={autoSend}
          onAutoSend={setAutoSend}
          onDemo={startDemo}
        />
      )}

      {view === "dashboard" && connected && !report && !scanProgress && (
        <section className="rt-panel">
          <h1 className="text-xl font-semibold">RodTune is connected but has no results yet</h1>
          <button className="rt-button mt-4" disabled={busy} onClick={() => void runScan()}>Check my PC</button>
        </section>
      )}

      {view === "dashboard" && connected && report && !fullView && (
        <SimpleHome
          report={report}
          busy={busy}
          run={fixRun}
          startupPanel={<StartupPanel apps={report.startupApps} busy={busy} onToggle={toggleStartupGroup} onUndo={() => void undoStartupChoices()} />}
          shareLabel={report.appliedFixes.length ? "Send my new results to Erod" : "Send my results to Erod"}
          onRun={() => void runFixes(easyFixes(report), false)}
          onUndoRun={() => void undoRun()}
          onAction={(action) => void runCardAction(action)}
          onRescan={() => { setFixRun(null); void runScan(); }}
          onShare={() => {
            if (demoMode) setStatus("This is an example, so there is nothing to send.");
            else void ensureReportName(report).then((name) => submitReport(report, report.appliedFixes.length ? "updated" : "scan", name));
          }}
          onFullView={() => chooseView(true)}
          onFinish={() => void onCleanup()}
        />
      )}

      {view === "dashboard" && connected && report && fullView && (
        <motion.div initial={{ opacity: 0 }} animate={{ opacity: 1 }} className="space-y-4">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <h1 className="text-2xl font-semibold">All the technical details</h1>
            <button className="rt-button rt-button-quiet" onClick={() => chooseView(false)}>Back to the simple view</button>
          </div>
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
                <p>RAM: {report.hardware.totalRamGb.toFixed(0)} GB {report.hardware.ramType} @ {ramSpeedText(report.hardware)}</p>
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
              <button className="rounded-lg border border-zinc-700 px-4 py-2 text-sm" onClick={() => setPreviewOpen((open) => !open)}>{previewOpen ? "Hide report preview" : "Preview report"}</button>
              {copyFallback && payload && (
                <button className="rounded-lg border border-zinc-700 px-4 py-2 text-sm" onClick={() => void navigator.clipboard.writeText(payloadMarkdown(payload))}>Copy Report</button>
              )}
              <button className="rounded-lg border border-zinc-700 px-4 py-2 text-sm" disabled={busy} onClick={() => void onUndo()} title="Undo the last change RodTune made">Undo last change</button>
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

          <TopSummary report={report} busy={busy} onAction={(action) => void runCardAction(action)} fixStates={fixStates} />

          {GROUP_ORDER.map((group) => {
            const items = groupFindings(report.findings)[group];
            if (items.length === 0) return null;
            const cards = (
              <div className="space-y-3">
                {items.map((finding, index) => (
                  <motion.div key={finding.id} id={"finding-" + finding.id} initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} transition={{ duration: 0.38, ease: [0.22, 1, 0.36, 1], delay: Math.min(index, 14) * 0.06 }} className="scroll-mt-6">
                    <FindingCard finding={finding} report={report} busy={busy} fixStates={fixStates} onAction={(action) => void runCardAction(action)} onGuide={() => setTipsOpen(true)} />
                  </motion.div>
                ))}
              </div>
            );
            if (group === "good") {
              return (
                <details key={group} className="rounded-xl border border-zinc-800 bg-zinc-950 p-5">
                  <summary className="cursor-pointer text-lg font-semibold">{GROUP_TEXT.good.title} ({items.length})</summary>
                  <p className="mt-1 text-sm text-zinc-400">{GROUP_TEXT.good.blurb}</p>
                  <div className="mt-3">{cards}</div>
                </details>
              );
            }
            return (
              <section key={group} className="space-y-3" aria-labelledby={"group-" + group}>
                <div>
                  <h2 id={"group-" + group} className="text-lg font-semibold">{GROUP_TEXT[group].title} <span className="text-sm font-normal text-zinc-500">({items.length})</span></h2>
                  <p className="text-sm text-zinc-400">{GROUP_TEXT[group].blurb}</p>
                </div>
                {cards}
              </section>
            );
          })}

          <section id="display-stability" className="scroll-mt-6 rounded-xl border border-zinc-800 bg-zinc-950 p-5">
            <div className="flex items-start justify-between gap-3">
              <h2 className="text-lg font-semibold">Display and driver stability</h2>
              <a className="text-xs text-zinc-500 underline" href="#top">Back to top</a>
            </div>
            <p className="mt-2 text-sm text-zinc-400">
              Last 14 days: TDR {report.displayStability?.tdrCount ?? 0}, NVIDIA {report.displayStability?.nvidiaDriverErrorCount ?? 0}, AMD {report.displayStability?.amdDriverErrorCount ?? 0}. Unexpected restarts (Kernel-Power 41): {report.displayStability?.kernelPowerCount ?? 0}.
              Latest hang: {formatStamp(report.displayStability?.mostRecentHangUtc)}. Latest unexpected restart: {formatStamp(report.displayStability?.mostRecentKernelPowerUtc)}.
            </p>
          </section>

          {(report.overlays?.length ?? 0) > 0 && (
            <OverlayPanel
              overlays={report.overlays ?? []}
              closeNames={closeOverlays}
              busy={busy}
              onCloseChange={setCloseOverlays}
              onClose={() => void closeTickedOverlays()}
              onKeepChange={(name, kept) => void changeOverlayKeep(name, kept)}
            />
          )}

          {(report.gameTips?.length ?? 0) > 0 && (
            <section id="game-tips" className="scroll-mt-6 rounded-xl border border-zinc-800 bg-zinc-950 p-5">
              <div className="flex items-start justify-between gap-3">
                <button className="text-lg font-semibold" onClick={() => setTipsOpen((open) => !open)}>Tips for Your Games</button>
                <a className="text-xs text-zinc-500 underline" href="#top">Back to top</a>
              </div>
              {tipsOpen && (
                <div className="mt-3 space-y-3">
                  {report.gameTips?.map((tip) => (
                    <div key={tip.gameId}>
                      <p className="font-medium">{tip.gameName}</p>
                      <ul className="mt-1 list-disc pl-5 text-sm text-zinc-400">{tip.tips.map((line) => <li key={line}>{line}</li>)}</ul>
                    </div>
                  ))}
                </div>
              )}
            </section>
          )}

          <StartupPanel
            apps={report.startupApps}
            busy={busy}
            onToggle={toggleStartupGroup}
            onUndo={() => void undoStartupChoices()}
          />

          <Card>
            <div className="flex items-start justify-between gap-3">
              <h2 className="text-lg font-semibold">Manual guide cards</h2>
              <a className="text-xs text-zinc-500 underline" href="#top">Back to top</a>
            </div>
            <div className="mt-3 grid gap-3 md:grid-cols-2">
              {report.guides.map((guide) => (
                <div key={guide.id} id={guide.id} className="scroll-mt-6">
                  <GuidePanel guide={guide} selected={vendorTabs[guide.id] || guide.selectedVendor || ""} onSelect={(id) => setVendorTabs((current) => ({ ...current, [guide.id]: id }))} />
                </div>
              ))}
            </div>
          </Card>

          {backups.length > 0 && (
            <section id="backups" className="scroll-mt-6 rounded-xl border border-zinc-800 bg-zinc-950 p-5">
              <div className="flex items-start justify-between gap-3">
                <h2 className="text-lg font-semibold">Backups</h2>
                <a className="text-xs text-zinc-500 underline" href="#top">Back to top</a>
              </div>
              <div className="mt-3 space-y-2">
                {backups.map((backup) => (
                  <div key={backup.id} className="flex items-center justify-between gap-3 text-sm">
                    <span>{backup.description}</span>
                    <button className="rounded-md border border-zinc-700 px-3 py-1" onClick={() => void onUndo(backup.id)}>Restore</button>
                  </div>
                ))}
              </div>
            </section>
          )}

          <Card>
            <h2 className="text-lg font-semibold">Done and clean up</h2>
            <p className="mt-2 text-sm text-zinc-400">The helper removes itself after 1 hour of no use or when you restart. Your history and undo backups stay. Done and Clean Up does the same thing now.</p>
            <label className="mt-3 flex items-center gap-2 text-sm text-zinc-300">
              <input type="checkbox" checked={deleteBackups} onChange={(event) => setDeleteBackups(event.target.checked)} />
              Also delete the undo backups in Local AppData
            </label>
            <button className="mt-3 rounded-lg bg-rose-500 px-4 py-2 text-sm font-semibold" disabled={busy} onClick={() => void onCleanup()}>Done & Clean Up</button>
          </Card>
        </motion.div>
      )}

      <p className="rt-status" role="status" aria-live="polite">{!quiet && <span key={`${status}-${busy}`}>{displayStatus(status, connected)}</span>}</p>
      {biosTopic && report && (
        <BiosModal
          topic={biosTopic}
          brand={biosBrand}
          board={report.hardware.motherboard}
          biosVersion={report.hardware.biosVersion}
          biosDate={report.hardware.biosDate}
          status={status}
          onBrand={setBiosBrand}
          onClose={() => setBiosTopic(null)}
          onRestart={() => void restartBios()}
          onDiscord={() => void sendBiosGuide()}
        />
      )}
    </div>
  );
}

function formatStamp(value?: string | null) {
  if (!value) return "none";
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return value.replace(/\.$/, "");
  return date.toLocaleString("en-US", { month: "short", day: "numeric", hour: "numeric", minute: "2-digit" });
}

function Card({ children }: { children: ReactNode }) {
  return <section className="rt-card rounded-xl border border-zinc-800 bg-zinc-950 p-5">{children}</section>;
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
        <text x="60" y="66" textAnchor="middle" fill="#f4f4f5" fontSize="22" fontWeight="600"><CountUp value={score} /></text>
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
    SetMonitorMaxHz: "Monitors are using their highest refresh rate",
    RaiseTdrDelay: "TDR timeout is 8 seconds",
    DisableFastStartup: "Fast Startup is off"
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
    SetMonitorMaxHz: "Set monitors to the highest refresh rate at the current resolution.",
    RaiseTdrDelay: "TDR timeout set to 8 seconds. Restart Windows for the change to take effect.",
    DisableFastStartup: "Fast Startup is off."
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

type FixStates = Record<string, "working" | "done">;

function isPrimaryAction(action: CardAction, finding: Finding): boolean {
  if (action.kind === "fix") return true;
  if (action.kind === "bios") return isBiosFinding(finding);
  return action.kind === "guide" && (action.href === "#startup-apps" || action.href === "#overlays");
}

function ActionButton({ action, busy, fixStates, onAction, primary }: { action: CardAction; busy: boolean; fixStates: FixStates; onAction: (action: CardAction) => void; primary: boolean }) {
  const state = action.kind === "fix" ? fixStates[action.fix] : undefined;
  const look = primary
    ? "bg-zinc-100 font-semibold text-zinc-950"
    : "border border-zinc-700 text-zinc-200";
  return (
    <button className={"fix-btn rounded-lg px-3 py-2 text-sm " + look + (state ? " fix-btn-" + state : "")} disabled={busy} onClick={() => onAction(action)}>
      <span className="fix-btn-label">{action.label}</span>
      {state === "working" && <span className="fix-btn-state"><span className="fix-spinner" /></span>}
      {state === "done" && <span className="fix-btn-state fix-check" aria-label="Done">&#10003;</span>}
    </button>
  );
}

function splitActions(finding: Finding, report: ScanReport) {
  const links = linksForFinding(finding.id)
    .filter((link) => !link.href.startsWith("#guide-") || report.guides.some((guide) => "#" + guide.id === link.href))
    .map((link) => ({ kind: "guide", href: link.href, label: link.label }) as CardAction);
  const all = [...actionsForFinding(finding, report), ...links];
  const seen = new Set<string>();
  const unique = all.filter((action) => {
    const key = action.kind === "guide" ? "guide:" + action.href : action.kind === "fix" ? "fix:" + action.fix : JSON.stringify(action);
    if (seen.has(key)) return false;
    seen.add(key);
    return true;
  });
  let primary = unique.filter((action) => isPrimaryAction(action, finding));
  let more = unique.filter((action) => !isPrimaryAction(action, finding));
  if (primary.length === 0 && more.length > 0) {
    primary = [more[0]];
    more = more.slice(1);
  }
  return { primary, more };
}

function FindingCard({ finding, report, busy, fixStates, onAction, onGuide }: { finding: Finding; report: ScanReport; busy: boolean; fixStates: FixStates; onAction: (action: CardAction) => void; onGuide: () => void }) {
  const { primary, more } = splitActions(finding, report);
  const details = hasDetails(finding);
  const events = (finding.id === "display-stability" || finding.id === "kernel-power")
    ? (report.displayStability?.recentEvents ?? []).filter((event) => finding.id === "kernel-power" ? event.kernelPower : !event.kernelPower).slice(0, 4)
    : [];
  void onGuide;
  return (
    <Card>
      <div className="flex flex-col gap-3 md:flex-row md:items-start md:justify-between">
        <div className="min-w-0">
          <p className={severityClass(finding.severity)}>{severityLabel(finding.severity)}</p>
          <h3 className="mt-1 text-base font-semibold">{plainTitle(finding)}</h3>
          <p className="mt-1 text-sm text-zinc-400">{plainSummary(finding)}</p>
          {details && (
            <details className="mt-2 text-sm text-zinc-500">
              <summary className="cursor-pointer select-none text-xs text-zinc-400 underline">Details</summary>
              <p className="mt-1">{finding.detail}</p>
              {events.length > 0 && (
                <ul className="mt-2 space-y-1 text-xs text-zinc-500">
                  {events.map((event) => (
                    <li key={event.timeUtc + event.eventId}>{formatStamp(event.timeUtc)} · {event.source} {event.eventId}: {event.excerpt || "No message excerpt."}</li>
                  ))}
                </ul>
              )}
            </details>
          )}
        </div>
        {(primary.length > 0 || more.length > 0) && (
          <div className="flex shrink-0 flex-col items-start gap-2 md:items-end">
            <div className="flex flex-wrap gap-2">
              {primary.map((action) => <ActionButton key={JSON.stringify(action)} action={action} busy={busy} fixStates={fixStates} onAction={onAction} primary />)}
            </div>
            {more.length > 0 && (
              <details className="text-sm">
                <summary className="cursor-pointer select-none text-xs text-zinc-400 underline">More options</summary>
                <div className="mt-2 flex flex-wrap gap-2">
                  {more.map((action) => <ActionButton key={JSON.stringify(action)} action={action} busy={busy} fixStates={fixStates} onAction={onAction} primary={false} />)}
                </div>
              </details>
            )}
          </div>
        )}
      </div>
    </Card>
  );
}

function TopSummary({ report, busy, fixStates, onAction }: { report: ScanReport; busy: boolean; fixStates: FixStates; onAction: (action: CardAction) => void }) {
  const top = topThings(report, 3);
  return (
    <Card>
      <p className="text-xs uppercase tracking-[0.18em] text-zinc-500">Start here</p>
      <h2 className="mt-1 text-lg font-semibold">{summaryHeadline(report)}</h2>
      {top.length > 0 && (
        <ol className="mt-3 space-y-2">
          {top.map((finding, index) => {
            const { primary } = splitActions(finding, report);
            const action = primary[0];
            return (
              <li key={finding.id} className="flex flex-col gap-2 rounded-lg border border-zinc-800 p-3 sm:flex-row sm:items-center sm:justify-between">
                <div className="flex items-start gap-3">
                  <span className="mt-0.5 flex h-6 w-6 shrink-0 items-center justify-center rounded-full bg-zinc-800 text-xs font-semibold">{index + 1}</span>
                  <div>
                    <button className="text-left text-sm font-semibold hover:underline" onClick={() => jumpToFinding(finding.id)}>{plainTitle(finding)}</button>
                    <p className="text-xs text-zinc-400">{plainSummary(finding)}</p>
                  </div>
                </div>
                {action && <ActionButton action={action} busy={busy} fixStates={fixStates} onAction={onAction} primary />}
              </li>
            );
          })}
        </ol>
      )}
    </Card>
  );
}

function jumpToFinding(id: string) {
  const node = document.getElementById("finding-" + id);
  if (!node) return;
  const parent = node.closest("details");
  if (parent) parent.open = true;
  node.scrollIntoView({ behavior: "smooth", block: "center" });
  node.classList.add("anchor-flash");
  window.setTimeout(() => node.classList.remove("anchor-flash"), 1600);
}
