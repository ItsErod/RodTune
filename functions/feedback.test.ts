import assert from "node:assert/strict";
import test from "node:test";
import { createMemoryFeedbackStore, handleFeedbackRequest, signFeedbackPayload, validateFeedback } from "./feedbackShared.ts";

function feedbackRequest(body: unknown, ip = "203.0.113.8") {
  return new Request("https://fpstune.erod.dev/api/feedback", {
    method: "POST",
    headers: { "Content-Type": "application/json", "CF-Connecting-IP": ip },
    body: JSON.stringify(body)
  });
}

const sample = {
  type: "idea",
  message: "Please add a quieter scan mode.",
  name: "Ethan",
  specs: "RTX 4070, 32 GB",
  appVersion: "2.1.0",
  company: ""
};

test("feedback validation trims and rejects short notes", () => {
  const short = validateFeedback(JSON.stringify({ type: "bug", message: "too short" }));
  assert.equal(short.ok, false);
  const good = validateFeedback(JSON.stringify({ ...sample, message: "  Please add a quieter scan mode.  " }));
  assert.equal(good.ok, true);
  if (good.ok) assert.equal(good.input.message, "Please add a quieter scan mode.");
});

test("feedback stores a new row and hides the webhook secret", async () => {
  const store = createMemoryFeedbackStore();
  const calls: { url: string; signature: string; contentType: string; body: string }[] = [];
  const original = globalThis.fetch;
  globalThis.fetch = (async (url: string | URL, init?: RequestInit) => {
    const headers = init?.headers as Record<string, string>;
    calls.push({
      url: String(url),
      signature: String(headers["X-FPSTune-Signature"] || ""),
      contentType: String(headers["Content-Type"] || ""),
      body: String(init?.body || "")
    });
    return new Response("ok");
  }) as typeof fetch;
  const pending: Promise<unknown>[] = [];
  try {
    const response = await handleFeedbackRequest(feedbackRequest(sample), store, {
      FEEDBACK_WEBHOOK_URL: "https://example.test/feedback",
      FEEDBACK_WEBHOOK_SECRET: "secret-value"
    }, (task) => pending.push(task));
    assert.equal(response.status, 200);
    const payload = await response.json() as { ok: boolean; id: string };
    assert.equal(payload.ok, true);
    assert.equal(store.rows.length, 1);
    assert.equal(store.rows[0].status, "new");
    assert.equal(JSON.stringify(payload).includes("secret-value"), false);
    await Promise.all(pending);
    assert.equal(calls.length, 1);
    assert.equal(calls[0].contentType, "application/json");
    assert.match(calls[0].signature, /^t=\d+,v1=[0-9a-f]{64}$/);
    assert.equal(calls[0].signature.includes("secret-value"), false);
    assert.equal(calls[0].body.includes("secret-value"), false);
  } finally {
    globalThis.fetch = original;
  }
});

test("feedback signature matches a known key and timestamp", async () => {
  const key = "test-feedback-secret";
  const body = '{"id":"note-1","created_at":"2026-12-30T00:00:00.000Z","type":"idea","message":"Please add a quieter scan mode.","name":"Ethan","specs":"","app_version":"2.1.0"}';
  const header = await signFeedbackPayload(key, body, 1767052800);
  assert.equal(header, "t=1767052800,v1=0f8fbceda1729bfe6c9c8ab8ee579fc0c45f0949f76acd70cd6e2d77cc835ed4");
});

test("feedback skips forwarding when secrets are unset", async () => {
  const store = createMemoryFeedbackStore();
  let called = false;
  const original = globalThis.fetch;
  globalThis.fetch = (async () => {
    called = true;
    return new Response("ok");
  }) as typeof fetch;
  try {
    const response = await handleFeedbackRequest(feedbackRequest(sample), store, {});
    assert.equal(response.status, 200);
    assert.equal(called, false);
    assert.equal(store.rows.length, 1);
  } finally {
    globalThis.fetch = original;
  }
});

test("feedback honeypot looks successful and stores nothing", async () => {
  const store = createMemoryFeedbackStore();
  const response = await handleFeedbackRequest(feedbackRequest({ ...sample, company: "Acme" }), store, {});
  assert.equal(response.status, 200);
  assert.equal(store.rows.length, 0);
});

test("feedback rate limit stops the sixth note in an hour", async () => {
  const store = createMemoryFeedbackStore();
  for (let i = 0; i < 5; i++) {
    const response = await handleFeedbackRequest(feedbackRequest({ ...sample, message: "Please add idea number " + i + " now." }), store, {});
    assert.equal(response.status, 200);
  }
  const blocked = await handleFeedbackRequest(feedbackRequest(sample), store, {});
  assert.equal(blocked.status, 429);
  assert.equal(store.rows.length, 5);
});
