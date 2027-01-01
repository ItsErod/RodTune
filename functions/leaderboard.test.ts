import assert from "node:assert/strict";
import test from "node:test";
import { handleLeaderboardRequest, memoryLeaderboard } from "./leaderboardShared.ts";

const KEY = "c".repeat(64);

test("leaderboard rejects a missing key", async () => {
  const { env } = memoryLeaderboard();
  const response = await handleLeaderboardRequest(
    new Request("https://fpstune.erod.dev/api/leaderboard", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ displayName: "Ethan", score: 80, avgFps: 240 })
    }),
    env
  );
  assert.equal(response.status, 401);
});

test("leaderboard reports offline when storage is missing", async () => {
  const response = await handleLeaderboardRequest(new Request("https://fpstune.erod.dev/api/leaderboard"), {});
  assert.equal(response.status, 503);
  const body = await response.json() as { error: string };
  assert.equal(body.error, "Leaderboard offline");
});

test("leaderboard stores and lists an opt-in score", async () => {
  const { env } = memoryLeaderboard();
  const posted = await handleLeaderboardRequest(
    new Request("https://fpstune.erod.dev/api/leaderboard", {
      method: "POST",
      headers: { "Content-Type": "application/json", "X-RodTune-History-Key": KEY },
      body: JSON.stringify({ displayName: "Ethan", score: 80, avgFps: 240 })
    }),
    env
  );
  assert.equal(posted.status, 200);
  const listed = await handleLeaderboardRequest(new Request("https://fpstune.erod.dev/api/leaderboard"), env);
  const body = await listed.json() as { rows: Array<{ displayName: string; avgFps: number }> };
  assert.equal(body.rows[0]?.displayName, "Ethan");
  assert.equal(body.rows[0]?.avgFps, 240);
});
