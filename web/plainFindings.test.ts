import test from "node:test";
import assert from "node:assert/strict";
import { groupForFinding, groupFindings, plainTitle, summaryHeadline, topThings } from "./src/plainFindings.ts";
import { demoReport } from "./src/demo.ts";

const f = (id: string, severity: string, fix = "None", biosOnly = false) => ({ id, title: id, detail: "detail", severity, fix, requiresAdmin: false, requiresReboot: false, category: "x", biosOnly }) as never;

test("groups findings into quick, bios, info and good", () => {
  assert.equal(groupForFinding(f("monitor", "ActionNeeded", "SetMonitorMaxHz")), "quick");
  assert.equal(groupForFinding(f("startup", "Warning", "DisableStartupApps")), "quick");
  assert.equal(groupForFinding(f("xmp", "ActionNeeded")), "bios");
  assert.equal(groupForFinding(f("rebar", "Warning")), "bios");
  assert.equal(groupForFinding(f("kernel-power", "Warning")), "info");
  assert.equal(groupForFinding(f("gpu-ok", "Good")), "good");
});

test("grouped findings keep every finding once", () => {
  const groups = groupFindings(demoReport.findings);
  const total = groups.quick.length + groups.bios.length + groups.info.length + groups.good.length;
  assert.equal(total, demoReport.findings.length);
});

test("top things puts RAM speed and refresh rate first", () => {
  const top = topThings(demoReport, 3);
  assert.equal(top.length, 3);
  assert.equal(top[0].id, "xmp");
  assert.equal(top[1].id, "monitor");
  assert.ok(top.every((item) => item.severity !== "Good"));
});

test("plain titles replace jargon", () => {
  assert.equal(plainTitle(f("xmp", "ActionNeeded")), "Your RAM is running slower than it should");
  assert.equal(plainTitle(f("unknown-id", "Warning")), "unknown-id");
});

test("summary headline counts issues", () => {
  assert.equal(summaryHeadline({ findings: [f("a", "Good")] }), "Nothing to fix. Your PC looks good for gaming.");
  assert.equal(summaryHeadline({ findings: [f("a", "Warning")] }), "1 thing to look at");
  assert.match(summaryHeadline(demoReport), /^Your top 3 things to fix first/);
});
