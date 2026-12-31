import type { D1DatabaseLike, HistoryEnv } from "./historyShared.ts";

const KEY_PATTERN = /^[0-9a-f]{64}$/;

export type LeaderboardEnv = HistoryEnv;

export async function handleLeaderboardRequest(request: Request, env: LeaderboardEnv): Promise<Response> {
  if (!env.DB) {
    return json({ error: "Leaderboard storage is not configured." }, 503);
  }
  if (request.method === "GET") {
    const rows = await env.DB.prepare(
      "SELECT display_name, score, avg_fps FROM leaderboard ORDER BY avg_fps DESC, score DESC LIMIT 20"
    ).all<{ display_name: string; score: number; avg_fps: number }>();
    return json({
      rows: (rows.results || []).map((row) => ({
        displayName: row.display_name,
        score: row.score,
        avgFps: row.avg_fps
      }))
    });
  }
  if (request.method !== "POST") {
    return json({ error: "Use GET or POST." }, 405);
  }
  const key = request.headers.get("X-RodTune-History-Key") || "";
  if (!KEY_PATTERN.test(key)) {
    return json({ error: "A history key is required." }, 401);
  }
  let body: { displayName?: string; score?: number; avgFps?: number };
  try {
    body = await request.json();
  } catch {
    return json({ error: "Send JSON." }, 400);
  }
  const displayName = String(body.displayName || "Player").slice(0, 40);
  const score = Math.max(0, Math.min(100, Number(body.score) || 0));
  const avgFps = Math.max(0, Math.min(1000, Number(body.avgFps) || 0));
  const updatedAt = new Date().toISOString();
  await env.DB.prepare(
    "INSERT INTO leaderboard (history_key, display_name, score, avg_fps, updated_at) VALUES (?, ?, ?, ?, ?) ON CONFLICT(history_key) DO UPDATE SET display_name = excluded.display_name, score = excluded.score, avg_fps = excluded.avg_fps, updated_at = excluded.updated_at"
  ).bind(key, displayName, score, avgFps, updatedAt).run();
  return json({ ok: true });
}

function json(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { "Content-Type": "application/json" }
  });
}

export function memoryLeaderboard(): { env: LeaderboardEnv; rows: Map<string, { displayName: string; score: number; avgFps: number }> } {
  const rows = new Map<string, { displayName: string; score: number; avgFps: number }>();
  const db: D1DatabaseLike = {
    prepare(query: string) {
      const statement = {
        bind(...values: unknown[]) {
          return {
            bind() {
              return statement;
            },
            async run() {
              if (query.startsWith("INSERT INTO leaderboard")) {
                rows.set(String(values[0]), {
                  displayName: String(values[1]),
                  score: Number(values[2]),
                  avgFps: Number(values[3])
                });
              }
              return { success: true };
            },
            async first() {
              return null;
            },
            async all() {
              return { results: [] };
            }
          };
        },
        async run() {
          return { success: true };
        },
        async first() {
          return null;
        },
        async all() {
          return {
            results: [...rows.values()]
              .sort((a, b) => b.avgFps - a.avgFps || b.score - a.score)
              .map((row) => ({ display_name: row.displayName, score: row.score, avg_fps: row.avgFps }))
          };
        }
      };
      return statement;
    }
  };
  return { env: { DB: db }, rows };
}
