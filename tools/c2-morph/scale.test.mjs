import assert from "node:assert/strict";
import test from "node:test";
import { evaluateScaleCase } from "./scale.mjs";

function valid(over = {}) {
  const expected = { count: 2500, visible: 100, active: 100, ...over.expected };
  const dom = {
    total: 2500, connected: 2500, viewportIntersecting: 100,
    visibleZone: 100, visibleZoneConnected: 100, visibleZoneIntersecting: 100,
    offscreenZone: 2400, offscreenZoneConnected: 2400, offscreenZoneIntersecting: 0,
    ...over.dom,
  };
  const morph = {
    ticks: 30, mounted_hosts: 2500, live_hosts: 2500,
    peak_active_hosts: 100, last_tick_active_hosts: 100,
    ...over.morph,
  };
  return { expected, dom, morph, errors: over.errors ?? [], error: over.error ?? null };
}

test("scale case passes only when every measured field matches", () => {
  assert.equal(evaluateScaleCase(valid()).verified, true);
  const zero = valid({ expected: { active: 0 }, morph: { ticks: 0, peak_active_hosts: 0, last_tick_active_hosts: 0 } });
  assert.equal(evaluateScaleCase(zero).verified, true);
});

test("older 1000-count clamp fails 2500 and 5000", () => {
  for (const count of [2500, 5000]) {
    const r = evaluateScaleCase(valid({
      expected: { count },
      dom: { total: 1000, connected: 1000, visibleZone: 100, visibleZoneConnected: 100, visibleZoneIntersecting: 100, offscreenZone: 900, offscreenZoneConnected: 900, offscreenZoneIntersecting: 0 },
      morph: { mounted_hosts: 1000, live_hosts: 1000, peak_active_hosts: 100 },
    }));
    assert.equal(r.verified, false);
    for (const field of ["dom.total", "dom.connected", "dom.offscreenZone", "morph.mounted_hosts", "morph.live_hosts"]) {
      assert.ok(r.mismatches.some((m) => m.name === field), `${count} needs ${field}`);
    }
  }
});

test("DOM connectivity and measured viewport intersections fail closed", () => {
  for (const change of [
    { connected: 2499 },
    { viewportIntersecting: 99 },
    { visibleZoneIntersecting: 101 },
    { offscreenZoneIntersecting: 1 },
    { offscreenZoneConnected: 2399 },
  ]) {
    const r = evaluateScaleCase(valid({ dom: change }));
    assert.equal(r.verified, false, JSON.stringify(change));
  }
  const none = evaluateScaleCase({ expected: { count: 500, visible: 100, active: 1 } });
  assert.equal(none.verified, false);
  assert.equal(none.mismatches.every((m) => m.actual === null), true);
});

test("missing or wrong peak_active_hosts is rejected", () => {
  const missing = evaluateScaleCase(valid({ morph: { peak_active_hosts: undefined } }));
  assert.equal(missing.verified, false);
  assert.ok(missing.mismatches.some((m) => m.name === "morph.peak_active_hosts" && m.actual === null));
  for (const peak of [0, 99]) {
    const r = evaluateScaleCase(valid({ morph: { peak_active_hosts: peak } }));
    assert.equal(r.verified, false, String(peak));
  }
  const idlePeak = evaluateScaleCase(valid({ expected: { active: 0 }, morph: { ticks: 0, peak_active_hosts: 1, last_tick_active_hosts: 0 } }));
  assert.equal(idlePeak.verified, false);
});

test("active counters, page errors and incomplete failures are preserved as mismatches", () => {
  assert.equal(evaluateScaleCase(valid({ morph: { last_tick_active_hosts: 1 } })).verified, false);
  assert.equal(evaluateScaleCase(valid({ morph: { ticks: 0 } })).verified, false);
  assert.equal(evaluateScaleCase(valid({ expected: { active: 0 }, morph: { ticks: 2, peak_active_hosts: 0, last_tick_active_hosts: 0 } })).verified, false);
  assert.equal(evaluateScaleCase(valid({ errors: ["pageerror: boom"] })).verified, false);
  const incomplete = evaluateScaleCase(valid({ morph: undefined, error: "waitForFunction timed out" }));
  assert.equal(incomplete.verified, false);
  assert.ok(incomplete.mismatches.some((m) => m.name === "error" && m.actual === "waitForFunction timed out"));
});
