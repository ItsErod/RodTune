import type { IncomingMessage, ServerResponse } from "node:http";
import type { Plugin } from "vite";
import { createMemoryFeedbackStore, handleFeedbackRequest } from "../functions/feedbackShared.ts";
import { createMemoryStore, handleAdminRequest, handleHistoryRequest, type HistoryEnv } from "../functions/historyShared.ts";
import { sendGuideDm } from "../functions/guideShared.ts";
import { deliverReport, validateAndSanitize } from "../functions/reportShared.ts";

const memory = createMemoryStore();
const feedbackMemory = createMemoryFeedbackStore();

async function readBody(req: IncomingMessage): Promise<string> {
  const chunks: Buffer[] = [];
  for await (const chunk of req) {
    chunks.push(Buffer.isBuffer(chunk) ? chunk : Buffer.from(chunk));
  }
  return Buffer.concat(chunks).toString("utf8");
}

function toRequest(req: IncomingMessage, body: string): Request {
  const headers = new Headers();
  for (const [key, value] of Object.entries(req.headers)) {
    if (typeof value === "string") headers.set(key, value);
    else if (Array.isArray(value)) headers.set(key, value.join(","));
  }
  const host = req.headers.host || "localhost:5173";
  return new Request(`http://${host}${req.url || "/"}`, {
    method: req.method,
    headers,
    body: req.method === "GET" || req.method === "HEAD" || req.method === "OPTIONS" ? undefined : body
  });
}

async function writeFetchResponse(res: ServerResponse, response: Response) {
  res.statusCode = response.status;
  response.headers.forEach((value, key) => res.setHeader(key, value));
  res.end(await response.text());
}

export function reportDevPlugin(): Plugin {
  return {
    name: "rodtune-report-dev",
    configureServer(server) {
      server.middlewares.use(async (req, res, next) => {
        const url = req.url || "";
        if (!url.startsWith("/api/report") && !url.startsWith("/api/history") && !url.startsWith("/api/admin") && !url.startsWith("/api/guide-dm") && !url.startsWith("/api/feedback")) {
          next();
          return;
        }

        if (req.method === "OPTIONS") {
          res.statusCode = 204;
          res.end();
          return;
        }

        if (url.startsWith("/api/report")) {
          if (req.method !== "POST") {
            res.statusCode = 405;
            res.end(JSON.stringify({ ok: false, error: "POST required." }));
            return;
          }

          const checked = validateAndSanitize(await readBody(req));
          res.setHeader("Content-Type", "application/json");
          if (!checked.ok) {
            res.statusCode = 400;
            res.end(JSON.stringify({ ok: false, error: checked.error }));
            return;
          }

          const result = await deliverReport(checked.payload, {
            REPORT_WEBHOOK_URL: process.env.REPORT_WEBHOOK_URL,
            REPORT_WEBHOOK_SECRET: process.env.REPORT_WEBHOOK_SECRET,
            DISCORD_WEBHOOK_URL: process.env.DISCORD_WEBHOOK_URL,
            CHAT_WEBHOOK_URL: process.env.CHAT_WEBHOOK_URL,
            CHAT_WEBHOOK_SECRET: process.env.CHAT_WEBHOOK_SECRET
          });
          res.statusCode = 200;
          res.end(JSON.stringify({ ok: true, ...result }));
          return;
        }

        const body = req.method === "GET" || req.method === "HEAD" ? "" : await readBody(req);
        const request = toRequest(req, body);
        const env: HistoryEnv = { ADMIN_TOKEN: process.env.ADMIN_TOKEN || "dev-admin-token" };

        if (url.startsWith("/api/guide-dm")) {
          const body = JSON.parse(await readBody(req) || "{}") as { discordUserId?: string; topic?: string; brand?: string };
          const historyKey = String(req.headers["x-rodtune-history-key"] || "");
          const result = await sendGuideDm({ DISCORD_BOT_TOKEN: process.env.DISCORD_BOT_TOKEN }, {
            historyKey,
            discordUserId: String(body.discordUserId || ""),
            topic: String(body.topic || ""),
            brand: String(body.brand || "")
          });
          res.statusCode = result.ok ? 200 : 400;
          res.setHeader("Content-Type", "application/json");
          res.end(JSON.stringify(result));
          return;
        }

        if (url.startsWith("/api/feedback")) {
          await writeFetchResponse(res, await handleFeedbackRequest(request, feedbackMemory, {
            FEEDBACK_WEBHOOK_URL: process.env.FEEDBACK_WEBHOOK_URL,
            FEEDBACK_WEBHOOK_SECRET: process.env.FEEDBACK_WEBHOOK_SECRET
          }));
          return;
        }

        if (url.startsWith("/api/admin")) {
          const id = url.split("?")[0].replace(/^\/api\/admin\/?/, "");
          await writeFetchResponse(res, await handleAdminRequest(request, env, memory, id || undefined));
          return;
        }

        const id = url.split("?")[0].replace(/^\/api\/history\/?/, "");
        await writeFetchResponse(res, await handleHistoryRequest(request, memory, id || undefined));
      });
    }
  };
}
