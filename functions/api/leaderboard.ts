import { handleLeaderboardRequest, type LeaderboardEnv } from "../leaderboardShared";
import { corsHeaders, withCors } from "./cors";

export async function onRequestOptions(context: { request: Request }): Promise<Response> {
  return new Response(null, { status: 204, headers: corsHeaders(context.request.headers.get("Origin")) });
}

export async function onRequest(context: { request: Request; env: LeaderboardEnv }): Promise<Response> {
  const origin = context.request.headers.get("Origin");
  if (context.request.method === "OPTIONS") {
    return new Response(null, { status: 204, headers: corsHeaders(origin) });
  }
  const response = await handleLeaderboardRequest(context.request, context.env);
  return withCors(response, origin);
}
