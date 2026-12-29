import http from "node:http";
import { demoReport } from "../web/src/demo.ts";

const port = 47821;
const token = "demo-token";
let report = structuredClone(demoReport);
let job = { running: false, kind: "", id: "", percent: 0, message: "", result: null };

function send(res, status, body, origin) {
  const json = JSON.stringify(body);
  res.writeHead(status, {
    "Content-Type": "application/json; charset=utf-8",
    "Access-Control-Allow-Origin": origin || "http://localhost:5173",
    "Access-Control-Allow-Headers": "Content-Type, X-RodTune-Token, Authorization",
    "Access-Control-Allow-Methods": "GET, POST, OPTIONS",
    "Access-Control-Allow-Private-Network": "true"
  });
  res.end(json);
}

const server = http.createServer(async (req, res) => {
  const origin = req.headers.origin;
  if (req.method === "OPTIONS") {
    send(res, 204, {}, origin);
    return;
  }
  const url = new URL(req.url || "/", "http://127.0.0.1");
  if (url.pathname === "/api/ping") {
    send(res, 200, { ok: true, port, name: "RodTune", version: "2.0.0", updateState: "current", updateMessage: "RodTune is up to date." }, origin);
    return;
  }
  if (url.pathname === "/api/pair" && req.method === "POST") {
    send(res, 200, { token, port, historyKey: "a".repeat(64) }, origin);
    return;
  }
  const header = req.headers["x-rodtune-token"];
  if (header !== token && url.searchParams.get("token") !== token) {
    send(res, 401, { error: "RodTune needs the pairing code or a fresh open from the tray icon." }, origin);
    return;
  }
  if (url.pathname === "/api/scan") {
    send(res, 200, report, origin);
    return;
  }
  if (url.pathname === "/api/identity") {
    send(res, 200, { historyKey: "a".repeat(64), detectedName: "Demo Friend", nameSource: "Discord", savedName: null, discordUserId: null }, origin);
    return;
  }
  if (url.pathname === "/api/commands") {
    send(res, 200, [
      { id: "clear-shader-cache", title: "Clear saved game graphics", plain: "Deletes leftover graphics files games rebuild later.", jargonHint: "Shader cache, saved game graphics data", needsAdmin: true, section: "fps", confirm: "Clear saved game graphics files?" },
      { id: "flush-dns", title: "Refresh internet name lookup", plain: "Clears a stale list Windows uses to find game servers.", jargonHint: "DNS, internet name lookup", needsAdmin: false, section: "fps", confirm: "Refresh the internet name lookup list?" },
      { id: "sfc-scannow", title: "Check Windows system files", plain: "Asks Windows to find and repair broken system files.", jargonHint: "SFC, Windows file checker", needsAdmin: true, section: "audit", confirm: "Check Windows system files now?" }
    ], origin);
    return;
  }
  if (url.pathname === "/api/job") {
    send(res, 200, job, origin);
    return;
  }
  if (url.pathname === "/api/fix" || url.pathname === "/api/fix-all" || url.pathname === "/api/command") {
    job = { running: true, kind: "fix", id: "demo", percent: 40, message: "Working on that change...", result: null };
    report = structuredClone(report);
    report.healthScore = Math.min(100, report.healthScore + 8);
    report.appliedFixes = [...(report.appliedFixes || []), "Demo change applied."];
    job = { running: false, kind: "fix", id: "demo", percent: 100, message: "Done. You can undo this later.", result: { success: true, message: "Done. You can undo this later." } };
    send(res, 200, { success: true, message: "Done. You can undo this later." }, origin);
    return;
  }
  if (url.pathname === "/api/undo") {
    report = structuredClone(demoReport);
    send(res, 200, { success: true, message: "The last change was put back." }, origin);
    return;
  }
  if (url.pathname === "/api/backups") {
    send(res, 200, [{ id: "demo-backup", fixId: "demo", description: "Demo change", timestampUtc: new Date().toISOString(), irreversible: false, requiresAdmin: false }], origin);
    return;
  }
  if (url.pathname === "/api/update") {
    send(res, 200, { currentVersion: "2.0.0", latestVersion: "2.0.0", state: "current", message: "RodTune is up to date." }, origin);
    return;
  }
  send(res, 404, { error: "Not found." }, origin);
});

server.listen(port, "127.0.0.1", () => {
  console.log(`Mock helper on ${port}`);
});
