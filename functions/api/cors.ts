const ALLOWED_ORIGINS = [/^https:\/\/fpstune\.erod\.dev$/i, /^https:\/\/rodtune\.erod\.dev$/i, /^http:\/\/localhost(:\d+)?$/i, /^http:\/\/127\.0\.0\.1(:\d+)?$/i];

export function corsHeaders(origin: string | null, methods = "GET, POST, DELETE, OPTIONS"): HeadersInit {
  const allowed = origin && ALLOWED_ORIGINS.some((pattern) => pattern.test(origin)) ? origin : "https://fpstune.erod.dev";
  return {
    "Access-Control-Allow-Origin": allowed,
    "Access-Control-Allow-Methods": methods,
    "Access-Control-Allow-Headers": "Content-Type, Authorization, X-RodTune-History-Key",
    Vary: "Origin"
  };
}

export function withCors(response: Response, origin: string | null, methods?: string): Response {
  const headers = new Headers(response.headers);
  const cors = corsHeaders(origin, methods);
  for (const [key, value] of Object.entries(cors)) {
    headers.set(key, value);
  }
  return new Response(response.body, { status: response.status, headers });
}
