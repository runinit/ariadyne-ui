import assert from "node:assert/strict";
import test from "node:test";
import { runInNewContext } from "node:vm";
import { installCost, summarizeCost } from "../e3-cost.mjs";

const FIELDS = ["left", "top", "width", "height", "--assembly-rotation"];

function row(overrides = {}) {
  const parts = 9;
  return {
    startTime: 10,
    endTime: 12.5,
    elapsedMs: 2.5,
    phase: "assembling",
    size: [573, 454],
    parts,
    styles: parts,
    reads: parts * FIELDS.length,
    fields: Object.fromEntries(FIELDS.map(field => [field, parts])),
    verified: true,
    ...overrides,
  };
}

test("summarizeCost accepts a verified record", () => {
  const summary = summarizeCost([row(), row({ elapsedMs: 4.5, endTime: 14.5, phase: "usable" })]);
  assert.equal(summary.frames, 2);
  assert.equal(summary.parts, 18);
  assert.equal(summary.reads, 90);
  assert.deepEqual(summary.fields, Object.fromEntries(FIELDS.map(field => [field, 18])));
  assert.equal(summary.phases.assembling.frames, 1);
  assert.equal(summary.phases.usable.frames, 1);
  assert.equal(summary.elapsedMs.minMs, 2.5);
  assert.equal(summary.elapsedMs.maxMs, 4.5);
});

test("summarizeCost rejects missing rows, phase and timing", () => {
  assert.throws(() => summarizeCost([]), /rows must be a non-empty array/);
  assert.throws(() => summarizeCost(null), /rows must be a non-empty array/);
  assert.throws(() => summarizeCost([row({ phase: "" })]), /row\.phase/);
  assert.throws(() => summarizeCost([row({ phase: null })]), /row\.phase/);
  assert.throws(() => summarizeCost([row({ endTime: 10, elapsedMs: -1 })]), /must not be negative/);
  assert.throws(() => summarizeCost([row({ elapsedMs: NaN })]), /times must be finite/);
  assert.throws(() => summarizeCost([row({ endTime: 9 })]), /must not precede|must match/);
  assert.throws(() => summarizeCost([row({ elapsedMs: 3 })]), /must match endTime - startTime/);
  assert.throws(() => summarizeCost([row({ size: [0, 454] })]), /row\.size/);
  assert.throws(() => summarizeCost([row({ size: [573] })]), /row\.size/);
});

test("summarizeCost rejects unverified reads and part counts", () => {
  assert.throws(() => summarizeCost([row({ parts: 0, styles: 0, reads: 0 })]), /row\.parts/);
  assert.throws(() => summarizeCost([row({ styles: 8 })]), /row\.styles must equal row\.parts/);
  assert.throws(() => summarizeCost([row({ reads: 44 })]), /row\.reads must equal parts × 5/);
  assert.throws(() => summarizeCost([row({ verified: false })]), /row\.verified must be true/);
  assert.throws(
    () => summarizeCost([row({ fields: { ...row().fields, left: 8 } })]),
    /row\.fields\.left must equal row\.parts/,
  );
  assert.throws(
    () => summarizeCost([row({ fields: { ...row().fields, extra: 9 } })]),
    /exactly the five tracked fields/,
  );
  assert.throws(() => {
    const { "left": _, ...rest } = row().fields;
    return summarizeCost([row({ fields: rest })]);
  }, /exactly the five tracked fields/);
  assert.throws(() => summarizeCost([row({ fields: [] })]), /row\.fields/);
});

test("reads outside the drawing callback never complete an incomplete particle sample", () => {
  class Style { getPropertyValue() { return "4px"; } }
  const style = new Style();
  const host = {
    querySelectorAll: () => [{ style }],
    closest: () => ({ dataset: { phase: "assembling" } }),
  };
  class Context {
    canvas = { width: 10, height: 10, dataset: { slot: "assembly-particles" }, closest: () => host };
    clearRect() {}
  }
  const window = { requestAnimationFrame: callback => callback(0) };
  runInNewContext(`(${installCost})()`, {
    window, performance, CSSStyleDeclaration: Style, CanvasRenderingContext2D: Context,
  });
  const context = new Context();
  const read = () => FIELDS.forEach(field => style.getPropertyValue(field));
  window.requestAnimationFrame(() => {
    read();
    context.clearRect();
    read(); // Later lane work in this callback.
  });
  window.requestAnimationFrame(() => context.clearRect());
  window.requestAnimationFrame(() => {
    read();
    context.clearRect();
  });
  const rows = window.__e3Cost;
  assert.equal(rows.length, 3);
  assert.equal(summarizeCost([rows[0], rows[2]]).reads, 10);
  assert.equal(rows[1].verified, false);
  assert.throws(() => summarizeCost(rows), /invalid E3/);
});
