import { sanitizeList, sanitizeText, validateAndSanitize, type ReportPayload } from "./reportShared.ts";

export const HISTORY_KEY_HEADER = "X-RodTune-History-Key";
export const MAX_HISTORY_BYTES = 32_768;
export const MAX_SCANS_PER_DEVICE = 100;
export const WRITE_LIMIT = 40;
export const READ_LIMIT = 120;
export const RATE_WINDOW_MS = 10 * 60 * 1000;

const HISTORY_KEY_PATTERN = /^[0-9a-f]{64}$/;

export type HistoryPayload = Required<ReportPayload> & {
  undoneFixes: string[];
};

export type HistoryScan = {
  id: string;
  scannedAt: string;
  healthScore: number;
  healthGrade: string;
  kind: string;
  payload: HistoryPayload;
};

export type HistoryDevice = {
  historyKey: string;
  displayName: string;
  latestScore: number;
  latestGrade: string;
  scanCount: number;
  lastSeen: string;
};

export type HistoryEnv = {
  DB?: D1DatabaseLike;
  ADMIN_TOKEN?: string;
};

export type D1DatabaseLike = {
  prepare(query: string): D1StatementLike;
};

export type D1StatementLike = {
  bind(...values: unknown[]): D1StatementLike;
  first<T = Record<string, unknown>>(): Promise<T | null>;
  all<T = Record<string, unknown>>(): Promise<{ results: T[] }>;
  run(): Promise<unknown>;
};

export type HistoryStore = {
  hitRateLimit(bucket: string, limit: number, windowMs: number, now?: number): Promise<boolean>;
  saveScan(historyKey: string, payload: HistoryPayload): Promise<HistoryScan>;
  listScans(historyKey: string): Promise<{ device: HistoryDevice | null; scans: HistoryScan[] }>;
  getScan(historyKey: string, id: string): Promise<HistoryScan | null>;
  deleteHistory(historyKey: string): Promise<void>;
  listDevices(): Promise<HistoryDevice[]>;
  getDevice(historyKey: string): Promise<{ device: HistoryDevice | null; scans: HistoryScan[] }>;
};

export function isHistoryKey(value: string | null | undefined): value is string {
  return Boolean(value && HISTORY_KEY_PATTERN.test(value));
}

export function historyKeyFrom(request: Request): string | null {
  const header = request.headers.get(HISTORY_KEY_HEADER)?.trim().toLowerCase() ?? "";
  return isHistoryKey(header) ? header : null;
}

export async function timingSafeEqualText(left: string, right: string): Promise<boolean> {
  const encoder = new TextEncoder();
  const leftHash = new Uint8Array(await crypto.subtle.digest("SHA-256", encoder.encode(left)));
  const rightHash = new Uint8Array(await crypto.subtle.digest("SHA-256", encoder.encode(right)));
  const subtle = crypto.subtle as SubtleCrypto & {
    timingSafeEqual?: (a: ArrayBufferView, b: ArrayBufferView) => boolean;
  };
  if (typeof subtle.timingSafeEqual === "function") {
    return subtle.timingSafeEqual(leftHash, rightHash);
  }

  let diff = 0;
  for (let i = 0; i < leftHash.length; i++) {
    diff |= leftHash[i] ^ rightHash[i];
  }
  return diff === 0;
}

export async function authorizeAdmin(request: Request, env: HistoryEnv): Promise<boolean> {
  const expected = env.ADMIN_TOKEN ?? "";
  if (!expected) {
    return false;
  }

  const header = request.headers.get("Authorization") ?? "";
  const token = header.toLowerCase().startsWith("bearer ") ? header.slice(7).trim() : "";
  if (!token) {
    return false;
  }

  return timingSafeEqualText(token, expected);
}

export function validateHistoryBody(raw: string): { ok: true; payload: HistoryPayload } | { ok: false; error: string } {
  if (raw.length > MAX_HISTORY_BYTES) {
    return { ok: false, error: "History payload is too large." };
  }

  let extra: { undoneFixes?: unknown } = {};
  try {
    extra = JSON.parse(raw) as { undoneFixes?: unknown };
  } catch {
    return { ok: false, error: "History JSON is invalid." };
  }

  const checked = validateAndSanitize(raw);
  if (!checked.ok) {
    return checked;
  }

  return {
    ok: true,
    payload: {
      ...checked.payload,
      undoneFixes: sanitizeList(extra.undoneFixes, 16)
    }
  };
}

export function createMemoryStore(): HistoryStore {
  const devices = new Map<string, HistoryDevice>();
  const scans = new Map<string, HistoryScan[]>();
  const rates = new Map<string, { windowStart: number; count: number }>();

  return {
    async hitRateLimit(bucket, limit, windowMs, now = Date.now()) {
      const current = rates.get(bucket);
      if (!current || now - current.windowStart >= windowMs) {
        rates.set(bucket, { windowStart: now, count: 1 });
        return true;
      }
      if (current.count >= limit) {
        return false;
      }
      current.count += 1;
      return true;
    },
    async saveScan(historyKey, payload) {
      const scan: HistoryScan = {
        id: crypto.randomUUID(),
        scannedAt: payload.scannedAtUtc || new Date().toISOString(),
        healthScore: payload.healthScore,
        healthGrade: payload.healthGrade,
        kind: payload.kind,
        payload
      };
      const list = scans.get(historyKey) ?? [];
      list.unshift(scan);
      scans.set(historyKey, list.slice(0, MAX_SCANS_PER_DEVICE));
      const previous = devices.get(historyKey);
      devices.set(historyKey, {
        historyKey,
        displayName: payload.displayName || previous?.displayName || "",
        latestScore: payload.healthScore,
        latestGrade: payload.healthGrade,
        scanCount: (previous?.scanCount ?? 0) + 1,
        lastSeen: scan.scannedAt
      });
      return scan;
    },
    async listScans(historyKey) {
      return { device: devices.get(historyKey) ?? null, scans: scans.get(historyKey) ?? [] };
    },
    async getScan(historyKey, id) {
      return (scans.get(historyKey) ?? []).find((scan) => scan.id === id) ?? null;
    },
    async deleteHistory(historyKey) {
      devices.delete(historyKey);
      scans.delete(historyKey);
    },
    async listDevices() {
      return [...devices.values()].sort((a, b) => b.lastSeen.localeCompare(a.lastSeen));
    },
    async getDevice(historyKey) {
      return { device: devices.get(historyKey) ?? null, scans: scans.get(historyKey) ?? [] };
    }
  };
}

export function createD1Store(db: D1DatabaseLike): HistoryStore {
  return {
    async hitRateLimit(bucket, limit, windowMs, now = Date.now()) {
      const row = await db.prepare("SELECT window_start, count FROM rate_limits WHERE bucket = ?").bind(bucket).first<{ window_start: number; count: number }>();
      if (!row || now - Number(row.window_start) >= windowMs) {
        await db.prepare("INSERT OR REPLACE INTO rate_limits (bucket, window_start, count) VALUES (?, ?, 1)").bind(bucket, now).run();
        return true;
      }
      if (Number(row.count) >= limit) {
        return false;
      }
      await db.prepare("UPDATE rate_limits SET count = count + 1 WHERE bucket = ?").bind(bucket).run();
      return true;
    },
    async saveScan(historyKey, payload) {
      const scan: HistoryScan = {
        id: crypto.randomUUID(),
        scannedAt: payload.scannedAtUtc || new Date().toISOString(),
        healthScore: payload.healthScore,
        healthGrade: payload.healthGrade,
        kind: payload.kind,
        payload
      };
      const existing = await db.prepare("SELECT display_name, scan_count, created_at FROM devices WHERE history_key = ?").bind(historyKey).first<{ display_name: string; scan_count: number; created_at: string }>();
      const createdAt = existing?.created_at || scan.scannedAt;
      const displayName = payload.displayName || existing?.display_name || "";
      await db.prepare(
        "INSERT OR REPLACE INTO devices (history_key, display_name, latest_score, latest_grade, scan_count, last_seen, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)"
      ).bind(historyKey, displayName, payload.healthScore, payload.healthGrade, (existing?.scan_count ?? 0) + 1, scan.scannedAt, createdAt).run();
      await db.prepare(
        "INSERT INTO scans (id, history_key, scanned_at, health_score, health_grade, kind, payload_json) VALUES (?, ?, ?, ?, ?, ?, ?)"
      ).bind(scan.id, historyKey, scan.scannedAt, scan.healthScore, scan.healthGrade, scan.kind, JSON.stringify(payload)).run();
      const extras = await db.prepare(
        "SELECT id FROM scans WHERE history_key = ? ORDER BY scanned_at DESC LIMIT -1 OFFSET ?"
      ).bind(historyKey, MAX_SCANS_PER_DEVICE).all<{ id: string }>();
      for (const extra of extras.results) {
        await db.prepare("DELETE FROM scans WHERE id = ?").bind(extra.id).run();
      }
      return scan;
    },
    async listScans(historyKey) {
      return readDevice(db, historyKey);
    },
    async getScan(historyKey, id) {
      const row = await db.prepare(
        "SELECT id, scanned_at, health_score, health_grade, kind, payload_json FROM scans WHERE history_key = ? AND id = ?"
      ).bind(historyKey, id).first<ScanRow>();
      return row ? rowToScan(row) : null;
    },
    async deleteHistory(historyKey) {
      await db.prepare("DELETE FROM scans WHERE history_key = ?").bind(historyKey).run();
      await db.prepare("DELETE FROM devices WHERE history_key = ?").bind(historyKey).run();
      // Exact bucket matches instead of LIKE: remote D1 rejects these LIKE patterns ("LIKE or GLOB pattern too complex").
      await db.prepare("DELETE FROM rate_limits WHERE bucket IN (?, ?)").bind(`read:${historyKey}`, `write:${historyKey}`).run();
    },
    async listDevices() {
      const rows = await db.prepare(
        "SELECT history_key, display_name, latest_score, latest_grade, scan_count, last_seen FROM devices ORDER BY last_seen DESC"
      ).all<DeviceRow>();
      return rows.results.map(rowToDevice);
    },
    async getDevice(historyKey) {
      return readDevice(db, historyKey);
    }
  };
}

type DeviceRow = {
  history_key: string;
  display_name: string;
  latest_score: number;
  latest_grade: string;
  scan_count: number;
  last_seen: string;
};

type ScanRow = {
  id: string;
  scanned_at: string;
  health_score: number;
  health_grade: string;
  kind: string;
  payload_json: string;
};

async function readDevice(db: D1DatabaseLike, historyKey: string): Promise<{ device: HistoryDevice | null; scans: HistoryScan[] }> {
  const deviceRow = await db.prepare(
    "SELECT history_key, display_name, latest_score, latest_grade, scan_count, last_seen FROM devices WHERE history_key = ?"
  ).bind(historyKey).first<DeviceRow>();
  const scanRows = await db.prepare(
    "SELECT id, scanned_at, health_score, health_grade, kind, payload_json FROM scans WHERE history_key = ? ORDER BY scanned_at DESC"
  ).bind(historyKey).all<ScanRow>();
  return {
    device: deviceRow ? rowToDevice(deviceRow) : null,
    scans: scanRows.results.map(rowToScan)
  };
}

function rowToDevice(row: DeviceRow): HistoryDevice {
  return {
    historyKey: row.history_key,
    displayName: sanitizeText(row.display_name, 40),
    latestScore: Number(row.latest_score),
    latestGrade: sanitizeText(row.latest_grade, 4),
    scanCount: Number(row.scan_count),
    lastSeen: sanitizeText(row.last_seen, 40)
  };
}

function rowToScan(row: ScanRow): HistoryScan {
  let payload: HistoryPayload;
  try {
    const parsed = JSON.parse(row.payload_json) as HistoryPayload;
    payload = {
      ...parsed,
      undoneFixes: Array.isArray(parsed.undoneFixes) ? parsed.undoneFixes : []
    };
  } catch {
    payload = {
      displayName: "",
      kind: row.kind,
      healthScore: Number(row.health_score),
      healthGrade: row.health_grade,
      cpu: "",
      gpu: "",
      ram: "",
      powerPlan: "",
      monitors: [],
      issues: [],
      appliedFixes: [],
      scannedAtUtc: row.scanned_at,
      beforeAfter: [],
      displayStability: "",
      undoneFixes: []
    };
  }

  return {
    id: row.id,
    scannedAt: row.scanned_at,
    healthScore: Number(row.health_score),
    healthGrade: row.health_grade,
    kind: row.kind,
    payload
  };
}

export function storeFromEnv(env: HistoryEnv, fallback?: HistoryStore): HistoryStore | null {
  if (env.DB) {
    return createD1Store(env.DB);
  }
  return fallback ?? null;
}

export async function handleHistoryRequest(request: Request, store: HistoryStore | null, scanId?: string): Promise<Response> {
  if (!store) {
    return json({ ok: false, error: "History storage is not configured." }, 503);
  }

  const historyKey = historyKeyFrom(request);
  if (!historyKey) {
    return json({ ok: false, error: "A valid history key is required." }, 401);
  }

  const write = request.method === "POST" || request.method === "DELETE";
  const allowed = await store.hitRateLimit(`${write ? "write" : "read"}:${historyKey}`, write ? WRITE_LIMIT : READ_LIMIT, RATE_WINDOW_MS);
  if (!allowed) {
    return json({ ok: false, error: "Too many history requests. Try again later." }, 429);
  }

  if (request.method === "POST") {
    const raw = await request.text();
    const checked = validateHistoryBody(raw);
    if (!checked.ok) {
      return json({ ok: false, error: checked.error }, 400);
    }
    const scan = await store.saveScan(historyKey, checked.payload);
    return json({ ok: true, scan });
  }

  if (request.method === "DELETE") {
    await store.deleteHistory(historyKey);
    return json({ ok: true, deleted: true });
  }

  if (request.method === "GET" && scanId) {
    const scan = await store.getScan(historyKey, scanId);
    if (!scan) {
      return json({ ok: false, error: "Scan not found." }, 404);
    }
    return json({ ok: true, scan });
  }

  if (request.method === "GET") {
    const listed = await store.listScans(historyKey);
    return json({ ok: true, device: listed.device, scans: listed.scans });
  }

  return json({ ok: false, error: "Method not allowed." }, 405);
}

export async function handleAdminRequest(request: Request, env: HistoryEnv, store: HistoryStore | null, deviceId?: string): Promise<Response> {
  if (!(await authorizeAdmin(request, env))) {
    return json({ ok: false, error: "Admin token required." }, 401);
  }

  if (!store) {
    return json({ ok: false, error: "History storage is not configured." }, 503);
  }

  if (request.method !== "GET") {
    return json({ ok: false, error: "GET required." }, 405);
  }

  if (deviceId) {
    if (!isHistoryKey(deviceId)) {
      return json({ ok: false, error: "Unknown device." }, 404);
    }
    const detail = await store.getDevice(deviceId);
    if (!detail.device) {
      return json({ ok: false, error: "Unknown device." }, 404);
    }
    return json({ ok: true, device: detail.device, scans: detail.scans });
  }

  const devices = await store.listDevices();
  return json({ ok: true, devices });
}

function json(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json" }
  });
}
