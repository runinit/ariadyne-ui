import assert from "node:assert/strict";
import { test } from "node:test";
import { summarize } from "../menu-readiness.mjs";

test("readiness summary separates first and warm misses, actions and visit spread", () => {
  const visits = [
    { samples: [
      { hitMs: 40, ariaMs: 30, nodeMs: 20, firstFrameMs: 25, secondFrameMs: 45, framesToHit: 1 },
      { hitMs: 18, ariaMs: 16, nodeMs: 14, firstFrameMs: 15, secondFrameMs: 31, framesToHit: 1 },
      { hitMs: 20, ariaMs: 18, nodeMs: 15, firstFrameMs: 16, secondFrameMs: 33, framesToHit: 1 },
    ], action: true },
    { samples: [
      { hitMs: 50, ariaMs: 32, nodeMs: 22, firstFrameMs: 30, secondFrameMs: 51, framesToHit: 2 },
      { hitMs: null, ariaMs: 17 },
    ], action: null },
  ];
  const summary = summarize(visits, 3);
  assert.deepEqual([summary.planned, summary.attempted, summary.notAttempted, summary.hit, summary.missed], [6, 5, 1, 4, 1]);
  assert.deepEqual([summary.actionsPlanned, summary.actionsSucceeded, summary.actionsNotAttempted], [2, 1, 1]);
  assert.equal(summary.first.hitMs.median, 45);
  assert.equal(summary.first.hitMs.worst, 50);
  assert.equal(summary.first.hitMs.perVisitSpread.range, 10);
  assert.equal(summary.warm.hitMs.median, 19);
  assert.equal(summary.warm.missed, 1);
  assert.equal(summary.warm.hitMs.missingCount, 1);
  assert.equal(summary.warm.ariaMs.validCount, 3);
  assert.equal(summary.ariaMissed, 0);
  assert.equal(summary.warm.framesToHit.validCount, 2);
});

test("action failure is distinct from a missed hit test", () => {
  const summary = summarize([{ samples: [{ hitMs: 10 }, { hitMs: 12 }], action: false }], 2);
  assert.equal(summary.missed, 0);
  assert.equal(summary.actionsMissed, 1);
  assert.equal(summary.actionsSucceeded, 0);
});
