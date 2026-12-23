import { sendGuideDm, type GuideEnv } from "../guideShared";
import { corsHeaders, withCors } from "./cors";

export async function onRequestOptions(context: { request: Request }): Promise<Response> {
  return new Response(null, { status: 204, headers: corsHeaders(context.request.headers.get("Origin"), "POST, OPTIONS") });
}

export async function onRequestPost(context: { request: Request; env: GuideEnv }): Promise<Response> {
  const origin = context.request.headers.get("Origin");
  const historyKey = context.request.headers.get("X-RodTune-History-Key")?.trim().toLowerCase() ?? "";
  let body: { discordUserId?: string; topic?: string; brand?: string } = {};
  try {
    body = await context.request.json() as { discordUserId?: string; topic?: string; brand?: string };
  } catch {
    return withCors(new Response(JSON.stringify({ ok: false, error: "JSON required." }), { status: 400 }), origin, "POST, OPTIONS");
  }

  const result = await sendGuideDm(context.env, {
    historyKey,
    discordUserId: String(body.discordUserId ?? ""),
    topic: String(body.topic ?? ""),
    brand: String(body.brand ?? "")
  });
  return withCors(new Response(JSON.stringify(result), { status: result.ok ? 200 : 400, headers: { "Content-Type": "application/json" } }), origin, "POST, OPTIONS");
}
