import type { BackupItem, ScanReport, SiteConfig } from "./types";

export interface HelperTarget {
  port: number;
  token: string;
}

async function helperFetch<T>(target: HelperTarget, path: string, init?: RequestInit): Promise<T> {
  const response = await fetch(`http://127.0.0.1:${target.port}${path}`, {
    ...init,
    headers: {
      "Content-Type": "application/json",
      "X-RodTune-Token": target.token,
      ...(init?.headers ?? {})
    }
  });
  const data = await response.json();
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

export async function pairWithCode(port: number, code: string): Promise<HelperTarget> {
  const response = await fetch(`http://127.0.0.1:${port}/api/pair`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ code })
  });
  const data = await response.json();
  if (!response.ok) {
    throw new Error(data.error || "Pairing failed.");
  }
  return { port: data.port ?? port, token: data.token };
}

export function scanPc(target: HelperTarget): Promise<ScanReport> {
  return helperFetch<ScanReport>(target, "/api/scan", { method: "POST" });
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
      return (await response.json()) as SiteConfig;
    }
  } catch {
    // Fall through to defaults.
  }
  return {
    autoSendReport: true,
    reportEndpoint: "/api/report",
    helperDownloadUrl: "https://github.com/ItsErod/RodTune/releases/latest/download/RodTune-Helper.exe"
  };
}

export async function sendReport(endpoint: string, payload: unknown) {
  const response = await fetch(endpoint, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(payload)
  });
  return (await response.json()) as { ok: boolean; delivered?: boolean; fallback?: boolean; message?: string; error?: string };
}
