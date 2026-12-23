import { deliverReport, validateAndSanitize } from "../reportShared";

type Env = {
  REPORT_WEBHOOK_URL?: string;
  REPORT_WEBHOOK_SECRET?: string;
};

const ALLOWED_ORIGINS = [/^https:\/\/rodtune\.erod\.dev$/i, /^http:\/\/localhost(:\d+)?$/i, /^http:\/\/127\.0\.0\.1(:\d+)?$/i];

function corsHeaders(origin: string | null): HeadersInit {
  const allowed = origin && ALLOWED_ORIGINS.some((pattern) => pattern.test(origin)) ? origin : "https://rodtune.erod.dev";
  return {
    "Access-Control-Allow-Origin": allowed,
    "Access-Control-Allow-Methods": "POST, OPTIONS",
    "Access-Control-Allow-Headers": "Content-Type",
    Vary: "Origin"
  };
}

export async function onRequestOptions(context: { request: Request }): Promise<Response> {
  return new Response(null, { status: 204, headers: corsHeaders(context.request.headers.get("Origin")) });
}

export async function onRequestPost(context: { request: Request; env: Env }): Promise<Response> {
  const origin = context.request.headers.get("Origin");
  const headers = { ...corsHeaders(origin), "Content-Type": "application/json" };
  const raw = await context.request.text();
  const checked = validateAndSanitize(raw);
  if (!checked.ok) {
    return new Response(JSON.stringify({ ok: false, error: checked.error }), { status: 400, headers });
  }

  try {
    const result = await deliverReport(checked.payload, context.env.REPORT_WEBHOOK_URL, context.env.REPORT_WEBHOOK_SECRET);
    return new Response(JSON.stringify({ ok: true, ...result }), { status: 200, headers });
  } catch {
    return new Response(
      JSON.stringify({
        ok: true,
        delivered: false,
        fallback: true,
        message: "The report could not be delivered. Copy the report instead."
      }),
      { status: 200, headers }
    );
  }
}
