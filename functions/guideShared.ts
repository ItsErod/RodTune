export const GUIDE_TOPICS = ["xmp", "rebar", "curve", "pbo", "svm", "fans", "bios-update", "ftpm"] as const;
export const GUIDE_BRANDS = ["asus", "msi", "gigabyte", "asrock", "dell", "hp", "lenovo", "acer", "oem", "generic"] as const;

export type GuideEnv = {
  DISCORD_BOT_TOKEN?: string;
  DB?: { prepare(query: string): { bind(...values: unknown[]): { first<T = Record<string, unknown>>(): Promise<T | null>; run(): Promise<unknown> } } };
};

const hits = new Map<string, { start: number; count: number }>();

export function isGuideTopic(value: string): boolean {
  return (GUIDE_TOPICS as readonly string[]).includes(value);
}

export function isGuideBrand(value: string): boolean {
  return (GUIDE_BRANDS as readonly string[]).includes(value);
}

export function guideLink(topic: string, brand: string): string {
  return `https://rodtune.erod.dev/g/${topic}?brand=${brand}`;
}

export function guideMessage(topic: string, brand: string): string {
  return `RodTune BIOS steps for ${topic} on ${brand}: ${guideLink(topic, brand)}`;
}

export function rateLimitGuideDm(historyKey: string, now = Date.now()): boolean {
  const current = hits.get(historyKey);
  if (!current || now - current.start > 10 * 60 * 1000) {
    hits.set(historyKey, { start: now, count: 1 });
    return true;
  }
  if (current.count >= 5) return false;
  current.count += 1;
  return true;
}

export async function sendGuideDm(
  env: GuideEnv,
  input: { historyKey: string; discordUserId: string; topic: string; brand: string },
  fetchImpl: typeof fetch = fetch
): Promise<{ ok: boolean; delivered: boolean; fallback: boolean; message: string; link: string }> {
  const link = guideLink(input.topic, input.brand);
  if (!isGuideTopic(input.topic) || !isGuideBrand(input.brand) || !/^[0-9]{5,25}$/.test(input.discordUserId) || !/^[0-9a-f]{64}$/.test(input.historyKey)) {
    return { ok: false, delivered: false, fallback: true, message: "Guide request is invalid.", link };
  }
  if (!rateLimitGuideDm(input.historyKey)) {
    return { ok: false, delivered: false, fallback: true, message: "Too many guide messages. Use the QR code or link instead.", link };
  }
  if (!env.DISCORD_BOT_TOKEN) {
    return { ok: true, delivered: false, fallback: true, message: "Discord DM is not configured. Use the QR code or link on your phone.", link };
  }

  try {
    const channelResponse = await fetchImpl("https://discord.com/api/v10/users/@me/channels", {
      method: "POST",
      headers: { Authorization: `Bot ${env.DISCORD_BOT_TOKEN}`, "Content-Type": "application/json" },
      body: JSON.stringify({ recipient_id: input.discordUserId })
    });
    if (!channelResponse.ok) {
      return { ok: true, delivered: false, fallback: true, message: "Discord could not open a DM. Use the QR code or link instead.", link };
    }
    const channel = await channelResponse.json() as { id?: string };
    if (!channel.id) {
      return { ok: true, delivered: false, fallback: true, message: "Discord could not open a DM. Use the QR code or link instead.", link };
    }
    const dm = await fetchImpl(`https://discord.com/api/v10/channels/${channel.id}/messages`, {
      method: "POST",
      headers: { Authorization: `Bot ${env.DISCORD_BOT_TOKEN}`, "Content-Type": "application/json" },
      body: JSON.stringify({ content: guideMessage(input.topic, input.brand) })
    });
    if (!dm.ok) {
      return { ok: true, delivered: false, fallback: true, message: "Discord did not accept the DM. Use the QR code or link instead.", link };
    }
    return { ok: true, delivered: true, fallback: false, message: "Sent the guide link to your Discord DM.", link };
  } catch {
    return { ok: true, delivered: false, fallback: true, message: "Discord DM failed. Use the QR code or link instead.", link };
  }
}
