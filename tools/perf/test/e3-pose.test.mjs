import assert from "node:assert/strict";
import test from "node:test";
import { summarizePose } from "../e3-pose.mjs";

const pose = [10, -5, 40, 20, -30];
function frame(overrides = {}) {
  return {
    timestamp: 12, drawTime: 14, endTime: 15, phase: "assembling", endPhase: "assembling",
    size: [800, 600], endSize: [800, 600],
    parts: [{ name: "button", id: 1, endId: 1, read: pose, draw: pose, end: pose, ...overrides }],
  };
}

test("draw agreement can conceal later position, size and rotation changes", () => {
  const summary = summarizePose([frame(), frame({ end: [9, -3, 44, 19.5, 10] })]);
  assert.deepEqual(summary, {
    frames: 2, parts: 2, missingReads: 0, staleReads: 1, drawMismatches: 0, replacements: 0,
    maxDelta: [1, 2, 4, 0.5, 40], maxDrawDelta: [0, 0, 0, 0, 0],
  });
});

test("missing reads cannot borrow values from another frame", () => {
  const summary = summarizePose([frame({ draw: [11, -5, 40, 20, -30] }),
    frame({ read: [10, -5, 40, 20, null] })]);
  assert.equal(summary.missingReads, 1);
  assert.equal(summary.drawMismatches, 1);
  assert.equal(summary.maxDrawDelta[0], 1);
  assert.equal(summary.staleReads, 0);
});

test("identity changes within and between callbacks do not measure drift across elements", () => {
  const summary = summarizePose([frame({ endId: 2, end: [99, 0, 1, 1, 0] }),
    frame({ id: 2, endId: 2 }), frame({ id: 3, endId: 3 })]);
  assert.equal(summary.replacements, 2);
  assert.equal(summary.staleReads, 0);
  assert.deepEqual(summary.maxDelta, [0, 0, 0, 0, 0]);
});

test("absent, empty and malformed evidence fails closed", () => {
  for (const rows of [undefined, [], [{}], [{ ...frame(), parts: [] }], [frame({ read: [] })],
    [frame({ end: null })], [frame({ draw: [1, 2, 3, 4, NaN] })], [{ ...frame(), endTime: 13 }]]) {
    assert.throws(() => summarizePose(rows), /pose observation/);
  }
});
