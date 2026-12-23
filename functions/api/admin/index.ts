import { handleAdminRequest, storeFromEnv, type HistoryEnv } from "../../historyShared";
import { corsHeaders, withCors } from "../cors";

export async function onRequestOptions(context: { request: Request }): Promise<Response> {
  return new Response(null, { status: 204, headers: corsHeaders(context.request.headers.get("Origin"), "GET, OPTIONS") });
}

export async function onRequest(context: { request: Request; env: HistoryEnv }): Promise<Response> {
  const origin = context.request.headers.get("Origin");
  if (context.request.method === "OPTIONS") {
    return new Response(null, { status: 204, headers: corsHeaders(origin, "GET, OPTIONS") });
  }
  const response = await handleAdminRequest(context.request, context.env, storeFromEnv(context.env));
  return withCors(response, origin, "GET, OPTIONS");
}
