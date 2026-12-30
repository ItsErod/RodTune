import { feedbackStoreFromEnv, handleFeedbackRequest, type FeedbackEnv } from "../feedbackShared";
import { corsHeaders, withCors } from "./cors";

export async function onRequestOptions(context: { request: Request }): Promise<Response> {
  return new Response(null, { status: 204, headers: corsHeaders(context.request.headers.get("Origin"), "POST, OPTIONS") });
}

export async function onRequest(context: {
  request: Request;
  env: FeedbackEnv;
  waitUntil: (task: Promise<unknown>) => void;
}): Promise<Response> {
  const origin = context.request.headers.get("Origin");
  if (context.request.method === "OPTIONS") {
    return new Response(null, { status: 204, headers: corsHeaders(origin, "POST, OPTIONS") });
  }
  const response = await handleFeedbackRequest(context.request, feedbackStoreFromEnv(context.env), context.env, context.waitUntil.bind(context));
  return withCors(response, origin, "POST, OPTIONS");
}
