import assert from "node:assert/strict";
import test from "node:test";
import { sendGuideDm } from "./guideShared.ts";

const KEY = "c".repeat(64);

test("guide DM falls back when the bot token is missing", async () => {
  const result = await sendGuideDm({}, { historyKey: KEY, discordUserId: "1234567890", topic: "xmp", brand: "asus" });
  assert.equal(result.delivered, false);
  assert.equal(result.fallback, true);
  assert.match(result.link, /\/g\/xmp\?brand=asus/);
});

test("guide DM falls back when Discord rejects the DM", async () => {
  const fakeFetch: typeof fetch = async () => new Response("no", { status: 403 });
  const result = await sendGuideDm(
    { DISCORD_BOT_TOKEN: "token" },
    { historyKey: KEY, discordUserId: "1234567890", topic: "rebar", brand: "msi" },
    fakeFetch
  );
  assert.equal(result.delivered, false);
  assert.equal(result.fallback, true);
  assert.match(result.message, /QR code or link/);
});

test("guide DM sends only the guide link", async () => {
  const calls: string[] = [];
  const fakeFetch: typeof fetch = async (input, init) => {
    calls.push(String(input));
    if (String(input).endsWith("/users/@me/channels")) {
      return new Response(JSON.stringify({ id: "chan" }), { status: 200 });
    }
    const body = JSON.parse(String(init?.body ?? "{}")) as { content?: string };
    assert.equal(body.content, "RodTune BIOS steps for curve on gigabyte: https://rodtune.erod.dev/g/curve?brand=gigabyte");
    return new Response("{}", { status: 200 });
  };
  const result = await sendGuideDm(
    { DISCORD_BOT_TOKEN: "token" },
    { historyKey: "d".repeat(64), discordUserId: "1234567890", topic: "curve", brand: "gigabyte" },
    fakeFetch
  );
  assert.equal(result.delivered, true);
  assert.equal(calls.length, 2);
});
