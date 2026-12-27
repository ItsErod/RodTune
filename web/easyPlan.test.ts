import test from "node:test";
import assert from "node:assert/strict";
import { bulkFixes, easyFixes, nextSteps, scoreWord } from "./src/easyPlan.ts";
import { demoReport } from "./src/demo.ts";

const f = (id: string, severity: string, fix = "None", requiresAdmin = false) => ({ id, title: id, detail: "detail", severity, fix, requiresAdmin, requiresReboot: false, category: "x" }) as never;

test("the one-button plan never includes admin, permanent or security changes", () => {
  const findings = ["EnableHags", "CleanCaches", "AddDefenderExclusions", "DisableNicFlowControl", "DisableMouseAcceleration", "RaiseTdrDelay"].map((fix) => f(fix, "ActionNeeded", fix, true));
  assert.deepEqual(easyFixes({ findings }), []);
});

test("two slow monitors are one fix", () => {
  const findings = [f("monitor-A", "ActionNeeded", "SetMonitorMaxHz"), f("monitor-B", "ActionNeeded", "SetMonitorMaxHz")];
  assert.equal(easyFixes({ findings }).length, 1);
  assert.deepEqual(bulkFixes({ findings }), ["SetMonitorMaxHz"]);
});

test("fix all skips passed checks, permanent deletes and Defender exclusions", () => {
  const findings = [f("caches-ok", "Good", "CleanCaches"), f("caches", "Warning", "CleanCaches"), f("defender", "Warning", "AddDefenderExclusions"), f("game-mode", "Warning", "EnableGameMode"), f("game-dvr-ok", "Good", "DisableGameDvr")];
  assert.deepEqual(bulkFixes({ findings }), ["EnableGameMode"]);
});

test("next steps never repeat something the button already fixes", () => {
  const fixes = easyFixes(demoReport).map((item) => item.fix);
  assert.deepEqual(fixes, ["SetMonitorMaxHz", "DisableGameDvr", "EnableHighPerformancePowerPlan"]);
  const { shown, hidden } = nextSteps(demoReport);
  assert.equal(shown[0].id, "xmp");
  assert.ok(!shown.some((step) => ["monitor", "game-dvr", "power-plan"].includes(step.id)));
  assert.equal(shown.length + hidden, 6);
});

test("unknown problems are counted, not dropped", () => {
  assert.deepEqual(nextSteps({ findings: [f("something-new", "Warning")] }), { shown: [], hidden: 1 });
});

test("a warm PC gets one plain card, not a hidden technical item", () => {
  const { shown, hidden } = nextSteps({ findings: [f("gpu-temp", "Warning"), f("cpu-temp", "Warning")] });
  assert.equal(shown.length, 1);
  assert.equal(hidden, 0);
});

test("score words", () => {
  assert.equal(scoreWord(44), "Needs some help");
  assert.equal(scoreWord(95), "Running great");
});
