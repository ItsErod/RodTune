import type { BackupItem, HelperIdentity, HistoryDevice, HistoryScan, ReportPayload, ScanReport, SiteConfig } from "./types";
import { HelperAuthError, HelperNetworkError, helperPorts } from "./helperConnection";

export interface HelperTarget {
  port: number;
  token: string;
  historyKey?: string;
}

async function helperFetch<T>(target: HelperTarget, path: string, init?: RequestInit): Promise<T> {
  let response: Response;
  try {
    response = await fetch(`http://127.0.0.1:${target.port}${path}`, {
      ...init,
      headers: {
        "Content-Type": "application/json",
        "X-RodTune-Token": target.token,
        ...(init?.headers ?? {})
      }
    });
  } catch {
    throw new HelperNetworkError();
  }

  let data: { error?: string; message?: string } = {};
  try {
    data = await response.json();
  } catch {
    if (response.status === 401) {
      throw new HelperAuthError();
    }
    throw new Error("Helper request failed.");
  }

  if (response.status === 401) {
    throw new HelperAuthError(data.error || data.message || undefined);
  }
  if (!response.ok) {
    throw new Error(data.error || data.message || "Helper request failed.");
  }
  return data as T;
}

export async function pingHelper(port: number): Promise<boolean> {
  try {
    const response = await fetch(`http://127.0.0.1:${port}/api/ping`);
    return response.ok;
  } catch {
    return false;
  }
}

export async function findHelperPort(preferred = 47821): Promise<number | null> {
  for (const port of helperPorts(preferred)) {
    if (await pingHelper(port)) return port;
  }
  return null;
}

export async function checkHelperUpdate(target: HelperTarget) {
  return helperFetch<{ currentVersion: string; latestVersion?: string; state: string; message: string }>(target, "/api/update", { method: "POST" });
}

export async function pairWithCode(port: number, code: string): Promise<HelperTarget> {
  let response: Response;
  try {
    response = await fetch(`http://127.0.0.1:${port}/api/pair`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ code })
    });
  } catch {
    throw new HelperNetworkError();
  }
  let data: { error?: string; port?: number; token?: string; historyKey?: string } = {};
  try {
    data = await response.json();
  } catch {
    throw new Error("Pairing failed.");
  }
  if (!response.ok) {
    throw new Error(data.error || "Pairing failed.");
  }
  return { port: data.port ?? port, token: data.token || "", historyKey: data.historyKey };
}

export function scanPc(target: HelperTarget): Promise<ScanReport> {
  return helperFetch<ScanReport>(target, "/api/scan", { method: "POST" });
}

export function loadIdentity(target: HelperTarget, discordClientId?: string): Promise<HelperIdentity> {
  const query = discordClientId ? `?discordClientId=${encodeURIComponent(discordClientId)}` : "";
  return helperFetch<HelperIdentity>(target, `/api/identity${query}`);
}

export function saveHelperName(target: HelperTarget, displayName: string) {
  return helperFetch<{ ok: boolean; savedName?: string | null }>(target, "/api/identity", {
    method: "POST",
    body: JSON.stringify({ displayName })
  });
}

export function saveHelperTheme(target: HelperTarget, theme: string) {
  return helperFetch<{ ok: boolean; theme?: string | null }>(target, "/api/identity", {
    method: "POST",
    body: JSON.stringify({ theme })
  });
}

export function applyFix(target: HelperTarget, fix: string, startupIds: string[] = [], createRestorePoint = false) {
  return helperFetch<{ success: boolean; message: string; requiresReboot?: boolean }>(target, "/api/fix", {
    method: "POST",
    body: JSON.stringify({ fix, startupIds, createRestorePoint })
  });
}

export function applyAll(target: HelperTarget, createRestorePoint = false) {
  return helperFetch<{ results: { success: boolean; message: string }[] }>(target, "/api/fix-all", {
    method: "POST",
    body: JSON.stringify({ createRestorePoint })
  });
}

export function listBackups(target: HelperTarget): Promise<BackupItem[]> {
  return helperFetch<BackupItem[]>(target, "/api/backups");
}

export function undoBackup(target: HelperTarget, backupId?: string) {
  return helperFetch<{ success: boolean; message: string }>(target, "/api/undo", {
    method: "POST",
    body: JSON.stringify({ backupId })
  });
}

export function saveStartupKeep(target: HelperTarget, keepIds: string[]) {
  return helperFetch<{ ok: boolean }>(target, "/api/startup/keep", {
    method: "POST",
    body: JSON.stringify({ keepIds })
  });
}

export function applyStartupKeep(target: HelperTarget, keepIds: string[]) {
  return helperFetch<{ success: boolean; message: string; disabledNames?: string[] }>(target, "/api/startup/apply", {
    method: "POST",
    body: JSON.stringify({ keepIds })
  });
}

export function toggleStartup(target: HelperTarget, id: string, enabled: boolean) {
  return helperFetch<{ success: boolean; message: string }>(target, "/api/startup/toggle", {
    method: "POST",
    body: JSON.stringify({ id, enabled })
  });
}

export function saveOverlayKeep(target: HelperTarget, keepNames: string[]) {
  return helperFetch<{ ok: boolean }>(target, "/api/overlays/keep", {
    method: "POST",
    body: JSON.stringify({ keepNames })
  });
}

export function closeOverlayHelpers(target: HelperTarget, processNames: string[]) {
  return helperFetch<{ success: boolean; message: string }>(target, "/api/overlays/close", {
    method: "POST",
    body: JSON.stringify({ processNames })
  });
}

export function undoStartupApply(target: HelperTarget) {
  return helperFetch<{ success: boolean; message: string }>(target, "/api/startup/undo", { method: "POST" });
}

export function restartIntoBios(target: HelperTarget) {
  return helperFetch<{ success: boolean; message: string }>(target, "/api/reboot-firmware", { method: "POST" });
}

export async function sendGuideDm(historyKey: string, discordUserId: string, topic: string, brand: string) {
  const response = await fetch("/api/guide-dm", {
    method: "POST",
    headers: { "Content-Type": "application/json", "X-RodTune-History-Key": historyKey },
    body: JSON.stringify({ discordUserId, topic, brand })
  });
  return (await response.json()) as { ok: boolean; delivered?: boolean; fallback?: boolean; message?: string; link?: string };
}

export function openHelperTarget(target: HelperTarget, page: string) {
  return helperFetch<{ success: boolean; message: string }>(target, "/api/open", {
    method: "POST",
    body: JSON.stringify({ target: page })
  });
}

export function listCrashDumps(target: HelperTarget) {
  return helperFetch<{ dumps: { name: string; writtenUtc: string }[]; bugChecks: string[] }>(target, "/api/crash-dumps");
}

export function startMemoryDiagnostic(target: HelperTarget) {
  return helperFetch<{ success: boolean; message: string }>(target, "/api/memory-diagnostic", { method: "POST" });
}

export function repairWindowsFiles(target: HelperTarget) {
  return helperFetch<{ success: boolean; message: string }>(target, "/api/repair-windows", { method: "POST" });
}

export function checkGpuDriver(target: HelperTarget) {
  return helperFetch<{ installed: string; vendor: string; page: string; message: string }>(target, "/api/driver-check");
}

export function listCommands(target: HelperTarget) {
  return helperFetch<import("./types").HelperCommand[]>(target, "/api/commands");
}

export function runCommand(target: HelperTarget, id: string) {
  return helperFetch<{ success: boolean; message: string }>(target, "/api/command", {
    method: "POST",
    body: JSON.stringify({ id })
  });
}

export function jobStatus(target: HelperTarget) {
  return helperFetch<import("./types").JobStatus>(target, "/api/job");
}

export function cleanupHelper(target: HelperTarget, deleteBackups: boolean) {
  return helperFetch<{ ok: boolean }>(target, "/api/cleanup", {
    method: "POST",
    body: JSON.stringify({ deleteBackups })
  });
}

export async function loadConfig(): Promise<SiteConfig> {
  try {
    const controller = new AbortController();
    const timer = window.setTimeout(() => controller.abort(), 1500);
    const response = await fetch("/config.json", { signal: controller.signal });
    window.clearTimeout(timer);
    if (response.ok) {
      const loaded = (await response.json()) as SiteConfig;
      return {
        autoSendReport: loaded.autoSendReport,
        reportEndpoint: loaded.reportEndpoint || "/api/report",
        helperDownloadUrl: loaded.helperDownloadUrl || "https://github.com/ItsErod/RodTune/releases/latest/download/FPSTune.exe",
        discordClientId: loaded.discordClientId,
        historyEndpoint: loaded.historyEndpoint || "/api/history",
        adminEndpoint: loaded.adminEndpoint || "/api/admin",
        latestHelperVersion: loaded.latestHelperVersion || "1.4.1"
      };
    }
  } catch {
    // Fall through to defaults.
  }
  return {
    autoSendReport: true,
    reportEndpoint: "/api/report",
    helperDownloadUrl: "https://github.com/ItsErod/RodTune/releases/latest/download/FPSTune.exe",
    discordClientId: "1585326949662859286",
    historyEndpoint: "/api/history",
    adminEndpoint: "/api/admin",
    latestHelperVersion: "1.4.1"
  };
}

async function historyFetch<T>(path: string, historyKey: string, init?: RequestInit): Promise<T> {
  const response = await fetch(path, {
    ...init,
    headers: {
      "Content-Type": "application/json",
      "X-RodTune-History-Key": historyKey,
      ...(init?.headers ?? {})
    }
  });
  const data = await response.json();
  if (!response.ok) {
    throw new Error(data.error || "History request failed.");
  }
  return data as T;
}

export function saveHistoryScan(endpoint: string, historyKey: string, payload: ReportPayload) {
  return historyFetch<{ ok: boolean; scan: HistoryScan }>(endpoint, historyKey, {
    method: "POST",
    body: JSON.stringify(payload)
  });
}

export function listHistory(endpoint: string, historyKey: string) {
  return historyFetch<{ ok: boolean; scans: HistoryScan[] }>(endpoint, historyKey);
}

export function deleteHistory(endpoint: string, historyKey: string) {
  return historyFetch<{ ok: boolean }>(endpoint, historyKey, { method: "DELETE" });
}

export async function listAdminDevices(endpoint: string, token: string) {
  const response = await fetch(endpoint, { headers: { Authorization: `Bearer ${token}` } });
  const data = await response.json();
  if (!response.ok) throw new Error(data.error || "Admin request failed.");
  return data as { ok: boolean; devices: HistoryDevice[] };
}

export async function loadAdminDevice(endpoint: string, token: string, historyKey: string) {
  const response = await fetch(`${endpoint}/${historyKey}`, { headers: { Authorization: `Bearer ${token}` } });
  const data = await response.json();
  if (!response.ok) throw new Error(data.error || "Admin request failed.");
  return data as { ok: boolean; device: HistoryDevice; scans: HistoryScan[] };
}

export async function sendReport(endpoint: string, payload: unknown) {
  const response = await fetch(endpoint, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(payload)
  });
  return (await response.json()) as { ok: boolean; delivered?: boolean; fallback?: boolean; message?: string; error?: string };
}
