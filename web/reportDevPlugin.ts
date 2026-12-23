import type { Plugin } from "vite";
import { deliverReport, validateAndSanitize } from "../functions/reportShared.ts";

export function reportDevPlugin(): Plugin {
  return {
    name: "rodtune-report-dev",
    configureServer(server) {
      server.middlewares.use("/api/report", async (req, res) => {
        if (req.method === "OPTIONS") {
          res.statusCode = 204;
          res.end();
          return;
        }

        if (req.method !== "POST") {
          res.statusCode = 405;
          res.end(JSON.stringify({ ok: false, error: "POST required." }));
          return;
        }

        const chunks: Buffer[] = [];
        for await (const chunk of req) {
          chunks.push(Buffer.isBuffer(chunk) ? chunk : Buffer.from(chunk));
        }

        const checked = validateAndSanitize(Buffer.concat(chunks).toString("utf8"));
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
      });
    }
  };
}
