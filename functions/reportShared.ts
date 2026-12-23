export type ReportPayload = {
  displayName?: string;
  kind?: string;
  healthScore?: number;
  healthGrade?: string;
  cpu?: string;
  gpu?: string;
  ram?: string;
  powerPlan?: string;
  monitors?: string[];
  issues?: string[];
  appliedFixes?: string[];
  scannedAtUtc?: string;
  beforeAfter?: string[];
  displayStability?: string;
};

const MAX_BYTES = 32_768;
const PRIVATE_PATTERNS = [
  /[A-Za-z]:\\Users\\(?!<user>)[^\\/:*?"<>|\r\n]+/i,
  /\b(?:(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\.){3}(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\b/,
  /\b(?:[0-9A-Fa-f]{2}[:-]){5}[0-9A-Fa-f]{2}\b/,
  /\b(?:SN|S\/N|Serial(?: Number)?)\s*[:#]?\s*[A-Za-z0-9\-]{6,}\b/i
];

export function sanitizeText(value: unknown, max = 240): string {
  const text = String(value ?? "")
    .replace(/[A-Za-z]:\\Users\\[^\\/:*?"<>|\r\n]+/gi, "C:\\Users\\<user>")
    .replace(/\b(?:(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\.){3}(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\b/g, "<ip>")
    .replace(/\b(?:[0-9A-Fa-f]{2}[:-]){5}[0-9A-Fa-f]{2}\b/g, "<mac>")
    .trim();
  return text.slice(0, max);
}

export function sanitizeList(value: unknown, maxItems = 12): string[] {
  if (!Array.isArray(value)) {
    return [];
  }
  return value.slice(0, maxItems).map((item) => sanitizeText(item));
}

export function validateAndSanitize(raw: string): { ok: true; payload: Required<ReportPayload> } | { ok: false; error: string } {
  if (raw.length > MAX_BYTES) {
    return { ok: false, error: "Report is too large." };
  }

  let parsed: ReportPayload;
  try {
    parsed = JSON.parse(raw) as ReportPayload;
  } catch {
    return { ok: false, error: "Report JSON is invalid." };
  }

  if (typeof parsed.healthScore !== "number" || parsed.healthScore < 0 || parsed.healthScore > 100) {
    return { ok: false, error: "healthScore must be a number from 0 to 100." };
  }

  const payload: Required<ReportPayload> = {
    displayName: sanitizeText(parsed.displayName, 40),
    kind: parsed.kind === "updated" ? "updated" : "scan",
    healthScore: Math.round(parsed.healthScore),
    healthGrade: sanitizeText(parsed.healthGrade, 4) || "F",
    cpu: sanitizeText(parsed.cpu),
    gpu: sanitizeText(parsed.gpu),
    ram: sanitizeText(parsed.ram),
    powerPlan: sanitizeText(parsed.powerPlan, 80),
    monitors: sanitizeList(parsed.monitors, 8),
    issues: sanitizeList(parsed.issues, 8),
    appliedFixes: sanitizeList(parsed.appliedFixes, 16),
    scannedAtUtc: sanitizeText(parsed.scannedAtUtc, 40),
    beforeAfter: sanitizeList(parsed.beforeAfter, 12),
    displayStability: sanitizeText(parsed.displayStability, 240)
  };

  const blob = JSON.stringify(payload);
  if (PRIVATE_PATTERNS.some((pattern) => pattern.test(blob))) {
    return { ok: false, error: "Report still contained private data after sanitizing." };
  }

  if (!payload.cpu || !payload.gpu) {
    return { ok: false, error: "Report is missing CPU or GPU." };
  }

  return { ok: true, payload };
}

export function isDiscordWebhook(url: string): boolean {
  try {
    const parsed = new URL(url);
    return /(^|\.)discord(?:app)?\.com$/i.test(parsed.hostname) && parsed.pathname.includes("/api/webhooks/");
  } catch {
    return false;
  }
}

export function discordBody(payload: Required<ReportPayload>) {
  const who = payload.displayName || "a friend";
  const color = payload.healthScore >= 80 ? 0x12b76a : payload.healthScore >= 60 ? 0xf5a524 : 0xf04438;
  return {
    username: "RodTune",
    embeds: [
      {
        title: `RodTune ${payload.kind === "updated" ? "updated " : ""}report from ${who}`,
        color,
        fields: [
          { name: "Health", value: `${payload.healthScore}/100 (${payload.healthGrade})`, inline: true },
          { name: "CPU", value: payload.cpu || "Unknown", inline: false },
          { name: "GPU", value: payload.gpu || "Unknown", inline: false },
          { name: "RAM", value: payload.ram || "Unknown", inline: true },
          { name: "Power plan", value: payload.powerPlan || "Unknown", inline: true },
          { name: "Monitors", value: payload.monitors.join("\n") || "None detected", inline: false },
          { name: "Top issues", value: payload.issues.map((i) => `• ${i}`).join("\n") || "None", inline: false },
          { name: "Fixed this session", value: payload.appliedFixes.map((i) => `• ${i}`).join("\n") || "Nothing applied yet", inline: false },
          { name: "Before and after", value: payload.beforeAfter.map((i) => `• ${i}`).join("\n") || "No baseline yet", inline: false },
          { name: "Display and driver stability", value: payload.displayStability || "Not reported", inline: false }
        ]
      }
    ]
  };
}

export type ReportEnv = {
  REPORT_WEBHOOK_URL?: string;
  REPORT_WEBHOOK_SECRET?: string;
  DISCORD_WEBHOOK_URL?: string;
  CHAT_WEBHOOK_URL?: string;
  CHAT_WEBHOOK_SECRET?: string;
};

export async function signRodTuneBody(secret: string, rawBody: string, unixSeconds = Math.floor(Date.now() / 1000)): Promise<string> {
  const encoder = new TextEncoder();
  const key = await crypto.subtle.importKey("raw", encoder.encode(secret), { name: "HMAC", hash: "SHA-256" }, false, ["sign"]);
  const mac = await crypto.subtle.sign("HMAC", key, encoder.encode(`${unixSeconds}.${rawBody}`));
  const hex = Array.from(new Uint8Array(mac), (b) => b.toString(16).padStart(2, "0")).join("");
  return `t=${unixSeconds},v1=${hex}`;
}

async function postWebhook(
  url: string,
  payload: Required<ReportPayload>,
  secret?: string,
  signing: "bearer" | "hmac" = "bearer"
): Promise<boolean> {
  const discord = isDiscordWebhook(url);
  const headers: Record<string, string> = { "Content-Type": "application/json" };
  const rawBody = JSON.stringify(discord ? discordBody(payload) : { source: "RodTune", report: payload });
  if (!discord && secret) {
    if (signing === "hmac") {
      headers["X-RodTune-Signature"] = await signRodTuneBody(secret, rawBody);
    } else {
      headers.Authorization = `Bearer ${secret}`;
    }
  }

  const response = await fetch(url, {
    method: "POST",
    headers,
    body: rawBody
  });
  return response.ok;
}

export async function deliverReport(
  payload: Required<ReportPayload>,
  webhookUrlOrEnv: string | ReportEnv | undefined,
  webhookSecret?: string
): Promise<{ delivered: boolean; fallback: boolean; message: string }> {
  const env: ReportEnv = typeof webhookUrlOrEnv === "string" || webhookUrlOrEnv === undefined
    ? { REPORT_WEBHOOK_URL: webhookUrlOrEnv, REPORT_WEBHOOK_SECRET: webhookSecret }
    : webhookUrlOrEnv;

  const jobs: Promise<boolean>[] = [];
  if (env.DISCORD_WEBHOOK_URL) {
    jobs.push(postWebhook(env.DISCORD_WEBHOOK_URL, payload));
  }
  if (env.CHAT_WEBHOOK_URL) {
    jobs.push(postWebhook(env.CHAT_WEBHOOK_URL, payload, env.CHAT_WEBHOOK_SECRET, "hmac"));
  }
  if (jobs.length === 0 && env.REPORT_WEBHOOK_URL) {
    jobs.push(postWebhook(env.REPORT_WEBHOOK_URL, payload, env.REPORT_WEBHOOK_SECRET));
  }

  if (jobs.length === 0) {
    return {
      delivered: false,
      fallback: true,
      message: "No report webhook is configured. Copy the report instead."
    };
  }

  const results = await Promise.allSettled(jobs);
  const delivered = results.some((result) => result.status === "fulfilled" && result.value);
  if (!delivered) {
    return {
      delivered: false,
      fallback: true,
      message: "The report webhook did not accept the payload. Copy the report instead."
    };
  }

  return {
    delivered: true,
    fallback: false,
    message: "Report sent to Erod."
  };
}
