import type { D1DatabaseLike } from "./historyShared.ts";

export const FEEDBACK_TYPES = ["idea", "bug", "other"] as const;
export const FEEDBACK_LIMIT = 5;
export const FEEDBACK_WINDOW_MS = 60 * 60 * 1000;
export const MAX_FEEDBACK_BYTES = 8_192;

export type FeedbackType = (typeof FEEDBACK_TYPES)[number];

export type FeedbackRecord = {
  id: string;
  created_at: string;
  type: FeedbackType;
  message: string;
  name: string;
  specs: string;
  app_version: string;
  status: string;
};

export type FeedbackEnv = {
  DB?: D1DatabaseLike;
  FEEDBACK_WEBHOOK_URL?: string;
  FEEDBACK_WEBHOOK_SECRET?: string;
};

export type FeedbackStore = {
  hitRateLimit(bucket: string, limit: number, windowMs: number, now?: number): Promise<boolean>;
  save(record: FeedbackRecord): Promise<void>;
};

export type FeedbackInput = {
  type: FeedbackType;
  message: string;
  name: string;
  specs: string;
  appVersion: string;
  honeypot: string;
};

function clip(value: unknown, max: number): string {
  return String(value ?? "").replace(/\s+/g, " ").trim().slice(0, max);
}

export function validateFeedback(raw: string): { ok: true; input: FeedbackInput } | { ok: false; error: string } {
  if (raw.length > MAX_FEEDBACK_BYTES) return { ok: false, error: "That note is too long." };
  let body: Record<string, unknown>;
  try {
    body = JSON.parse(raw) as Record<string, unknown>;
  } catch {
    return { ok: false, error: "Send the feedback as JSON." };
  }
  const type = clip(body.type, 16).toLowerCase();
  if (!FEEDBACK_TYPES.includes(type as FeedbackType)) return { ok: false, error: "Pick Idea, Bug, or Other." };
  const message = String(body.message ?? "").trim();
  if (message.length < 10) return { ok: false, error: "Write at least 10 characters." };
  if (message.length > 2000) return { ok: false, error: "Keep the message under 2000 characters." };
  return {
    ok: true,
    input: {
      type: type as FeedbackType,
      message,
      name: clip(body.name, 80),
      specs: clip(body.specs, 500),
      appVersion: clip(body.appVersion ?? body.app_version, 32),
      honeypot: clip(body.company ?? body.website, 120)
    }
  };
}

export function clientIp(request: Request): string {
  const forwarded = request.headers.get("CF-Connecting-IP") || request.headers.get("X-Forwarded-For") || "";
  const ip = forwarded.split(",")[0]?.trim();
  return ip || "unknown";
}

export function createMemoryFeedbackStore(): FeedbackStore & { rows: FeedbackRecord[] } {
  const rows: FeedbackRecord[] = [];
  const limits = new Map<string, { windowStart: number; count: number }>();
  return {
    rows,
    async hitRateLimit(bucket, limit, windowMs, now = Date.now()) {
      const row = limits.get(bucket);
      if (!row || now - row.windowStart >= windowMs) {
        limits.set(bucket, { windowStart: now, count: 1 });
        return true;
      }
      if (row.count >= limit) return false;
      row.count += 1;
      return true;
    },
    async save(record) {
      rows.push(record);
    }
  };
}

export function createD1FeedbackStore(db: D1DatabaseLike): FeedbackStore {
  return {
    async hitRateLimit(bucket, limit, windowMs, now = Date.now()) {
      const row = await db.prepare("SELECT window_start, count FROM rate_limits WHERE bucket = ?").bind(bucket).first<{ window_start: number; count: number }>();
      if (!row || now - Number(row.window_start) >= windowMs) {
        await db.prepare("INSERT OR REPLACE INTO rate_limits (bucket, window_start, count) VALUES (?, ?, 1)").bind(bucket, now).run();
        return true;
      }
      if (Number(row.count) >= limit) return false;
      await db.prepare("UPDATE rate_limits SET count = count + 1 WHERE bucket = ?").bind(bucket).run();
      return true;
    },
    async save(record) {
      await db.prepare(
        "INSERT INTO feedback (id, created_at, type, message, name, specs, app_version, status) VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
      ).bind(record.id, record.created_at, record.type, record.message, record.name, record.specs, record.app_version, record.status).run();
    }
  };
}

export function feedbackStoreFromEnv(env: FeedbackEnv): FeedbackStore | null {
  return env.DB ? createD1FeedbackStore(env.DB) : null;
}

function hex(bytes: ArrayBuffer): string {
  return [...new Uint8Array(bytes)].map((byte) => byte.toString(16).padStart(2, "0")).join("");
}

export async function signFeedbackPayload(secret: string, body: string, timestampSeconds: number): Promise<string> {
  const key = await crypto.subtle.importKey(
    "raw",
    new TextEncoder().encode(secret),
    { name: "HMAC", hash: "SHA-256" },
    false,
    ["sign"]
  );
  const signature = await crypto.subtle.sign("HMAC", key, new TextEncoder().encode(timestampSeconds + "." + body));
  return "t=" + timestampSeconds + ",v1=" + hex(signature);
}

async function forwardFeedback(record: FeedbackRecord, env: FeedbackEnv): Promise<void> {
  const url = env.FEEDBACK_WEBHOOK_URL?.trim();
  const secret = env.FEEDBACK_WEBHOOK_SECRET;
  if (!url || !secret) return;
  const body = JSON.stringify({
    id: record.id,
    created_at: record.created_at,
    type: record.type,
    message: record.message,
    name: record.name,
    specs: record.specs,
    app_version: record.app_version
  });
  const timestampSeconds = Math.floor(Date.now() / 1000);
  await fetch(url, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
      "X-FPSTune-Signature": await signFeedbackPayload(secret, body, timestampSeconds)
    },
    body
  });
}

export async function handleFeedbackRequest(
  request: Request,
  store: FeedbackStore | null,
  env: FeedbackEnv,
  waitUntil?: (task: Promise<unknown>) => void
): Promise<Response> {
  if (request.method !== "POST") {
    return Response.json({ ok: false, error: "POST required." }, { status: 405 });
  }
  if (!store) {
    return Response.json({ ok: false, error: "Feedback storage is not ready." }, { status: 503 });
  }
  const checked = validateFeedback(await request.text());
  if (!checked.ok) {
    return Response.json({ ok: false, error: checked.error }, { status: 400 });
  }
  if (checked.input.honeypot) {
    return Response.json({ ok: true });
  }
  const allowed = await store.hitRateLimit("feedback:" + clientIp(request), FEEDBACK_LIMIT, FEEDBACK_WINDOW_MS);
  if (!allowed) {
    return Response.json({ ok: false, error: "Too many notes from this network. Try again in a bit." }, { status: 429 });
  }
  const record: FeedbackRecord = {
    id: crypto.randomUUID(),
    created_at: new Date().toISOString(),
    type: checked.input.type,
    message: checked.input.message,
    name: checked.input.name,
    specs: checked.input.specs,
    app_version: checked.input.appVersion,
    status: "new"
  };
  await store.save(record);
  const task = forwardFeedback(record, env).catch(() => undefined);
  if (waitUntil) waitUntil(task);
  else await task;
  return Response.json({ ok: true, id: record.id });
}
