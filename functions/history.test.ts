import assert from "node:assert/strict";
import test from "node:test";
import {
  authorizeAdmin,
  createMemoryStore,
  handleAdminRequest,
  handleHistoryRequest,
  validateHistoryBody,
  WRITE_LIMIT
} from "./historyShared.ts";

const KEY = "a".repeat(64);
const OTHER = "b".repeat(64);

const sample = {
  displayName: "Ethan",
  kind: "scan",
  healthScore: 72,
  healthGrade: "C",
  cpu: "AMD Ryzen 7 7800X3D (8c/16t)",
  gpu: "NVIDIA GeForce RTX 4070 (12 GB, driver 560.94)",
  ram: "32.0 GB DDR5 @ 4800 MHz",
  powerPlan: "Balanced",
  monitors: ["LG 60 Hz, max 240 Hz"],
  issues: ["RAM is running at a JEDEC speed"],
  appliedFixes: ["Power plan set to High Performance."],
  scannedAtUtc: "2026-12-23T12:00:00Z",
  beforeAfter: ["Health 44 to 72"],
  displayStability: "TDR 0",
  undoneFixes: ["Restored mouse acceleration."]
};

function historyRequest(method: string, key?: string, body?: unknown, path = "https://rodtune.erod.dev/api/history") {
  const headers = new Headers({ "Content-Type": "application/json" });
  if (key) headers.set("X-RodTune-History-Key", key);
  return new Request(path, {
    method,
    headers,
    body: body === undefined ? undefined : JSON.stringify(body)
  });
}

test("history save requires a valid key", async () => {
  const store = createMemoryStore();
  const missing = await handleHistoryRequest(historyRequest("POST", undefined, sample), store);
  assert.equal(missing.status, 401);

  const bad = await handleHistoryRequest(historyRequest("POST", "short", sample), store);
  assert.equal(bad.status, 401);
});

test("history save validates and sanitizes the report", async () => {
  const store = createMemoryStore();
  const invalid = await handleHistoryRequest(historyRequest("POST", KEY, { healthScore: 200, cpu: "x", gpu: "y" }), store);
  assert.equal(invalid.status, 400);

  const huge = validateHistoryBody("x".repeat(40_000));
  assert.equal(huge.ok, false);

  const saved = await handleHistoryRequest(historyRequest("POST", KEY, sample), store);
  assert.equal(saved.status, 200);
  const body = await saved.json() as { scan: { payload: { displayName: string; undoneFixes: string[] } } };
  assert.equal(body.scan.payload.displayName, "Ethan");
  assert.deepEqual(body.scan.payload.undoneFixes, ["Restored mouse acceleration."]);
});

test("history list and get stay scoped to the key", async () => {
  const store = createMemoryStore();
  const saved = await handleHistoryRequest(historyRequest("POST", KEY, sample), store);
  const created = await saved.json() as { scan: { id: string } };

  const listed = await handleHistoryRequest(historyRequest("GET", KEY), store);
  const listBody = await listed.json() as { scans: { id: string }[] };
  assert.equal(listBody.scans.length, 1);

  const other = await handleHistoryRequest(historyRequest("GET", OTHER), store);
  const otherBody = await other.json() as { scans: unknown[] };
  assert.equal(otherBody.scans.length, 0);

  const got = await handleHistoryRequest(historyRequest("GET", KEY, undefined, `https://rodtune.erod.dev/api/history/${created.scan.id}`), store, created.scan.id);
  assert.equal(got.status, 200);

  const stolen = await handleHistoryRequest(historyRequest("GET", OTHER, undefined, `https://rodtune.erod.dev/api/history/${created.scan.id}`), store, created.scan.id);
  assert.equal(stolen.status, 404);
});

test("delete wipes only that key", async () => {
  const store = createMemoryStore();
  await handleHistoryRequest(historyRequest("POST", KEY, sample), store);
  await handleHistoryRequest(historyRequest("POST", OTHER, { ...sample, displayName: "Friend" }), store);

  const deleted = await handleHistoryRequest(historyRequest("DELETE", KEY), store);
  assert.equal(deleted.status, 200);

  const gone = await handleHistoryRequest(historyRequest("GET", KEY), store);
  const goneBody = await gone.json() as { scans: unknown[]; device: unknown };
  assert.equal(goneBody.scans.length, 0);
  assert.equal(goneBody.device, null);

  const kept = await handleHistoryRequest(historyRequest("GET", OTHER), store);
  const keptBody = await kept.json() as { scans: unknown[] };
  assert.equal(keptBody.scans.length, 1);
});

test("history writes are rate limited", async () => {
  const store = createMemoryStore();
  for (let i = 0; i < WRITE_LIMIT; i++) {
    const response = await handleHistoryRequest(historyRequest("POST", KEY, sample), store);
    assert.equal(response.status, 200);
  }
  const blocked = await handleHistoryRequest(historyRequest("POST", KEY, sample), store);
  assert.equal(blocked.status, 429);
});

test("admin rejects missing or wrong tokens and accepts the secret", async () => {
  const store = createMemoryStore();
  await handleHistoryRequest(historyRequest("POST", KEY, sample), store);
  const env = { ADMIN_TOKEN: "super-secret-admin-token" };

  const missing = await handleAdminRequest(new Request("https://rodtune.erod.dev/api/admin"), env, store);
  assert.equal(missing.status, 401);

  const wrong = await handleAdminRequest(new Request("https://rodtune.erod.dev/api/admin", {
    headers: { Authorization: "Bearer nope" }
  }), env, store);
  assert.equal(wrong.status, 401);

  const ok = await handleAdminRequest(new Request("https://rodtune.erod.dev/api/admin", {
    headers: { Authorization: "Bearer super-secret-admin-token" }
  }), env, store);
  assert.equal(ok.status, 200);
  const body = await ok.json() as { devices: { displayName: string; scanCount: number }[] };
  assert.equal(body.devices[0]?.displayName, "Ethan");
  assert.equal(body.devices[0]?.scanCount, 1);

  assert.equal(await authorizeAdmin(new Request("https://rodtune.erod.dev/api/admin", {
    headers: { Authorization: "Bearer super-secret-admin-token" }
  }), env), true);
});

test("admin stays closed when ADMIN_TOKEN is unset", async () => {
  const store = createMemoryStore();
  const response = await handleAdminRequest(new Request("https://rodtune.erod.dev/api/admin", {
    headers: { Authorization: "Bearer anything" }
  }), {}, store);
  assert.equal(response.status, 401);
});
