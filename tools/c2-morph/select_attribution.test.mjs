import assert from "node:assert/strict";
import test from "node:test";
import { edgeResponded, resizedAndRestored } from "./select_attribution.mjs";

function outline(w) {
  return {
    w, h: 40, viewBox: `-8 -8 ${w + 16} 56`, d: `path-${w}`,
    svg: { w: w + 16, h: 56 },
    body: { x: 0, y: 0, w, h: 40 },
  };
}

test("resize needs a real width change, a fitting outline and full restoration", () => {
  const before = outline(400);
  const mid = outline(260);
  assert.equal(resizedAndRestored(before, mid, outline(400)), true);
  // The previous probe accepted the same 400 × 40 at every viewport.
  assert.equal(resizedAndRestored(before, before, before), false);
  for (const key of ["viewBox", "svg", "body", "d"]) {
    assert.equal(resizedAndRestored(before, { ...mid, [key]: before[key] }, before), false, key);
    assert.equal(resizedAndRestored(before, mid, { ...before, [key]: mid[key] }), false, key);
  }
  assert.equal(resizedAndRestored(before, mid, outline(390)), false);
  assert.equal(resizedAndRestored(before, mid, { ...before, body: { ...before.body, x: 5 } }), false);
});

test("only the new edge may pull the outline, before any entry or scroll", () => {
  const host = { x: 0, y: 120, w: 320, h: 40 };
  const peer = { ...host, y: 380 };
  const before = {
    host, peer, height: 900, scrollX: 0, scrollY: 0, scrolls: 0, resizes: 1,
    hover: false, cssHover: false, events: [], writes: 0, top: 0, moves: 1,
  };
  const moved = { ...before, host: peer, peer: host };
  const trial = (kind, response, changes = {}) => {
    const point = [160, (kind === "edgeOld" ? host : peer).y - 5];
    const after = { ...moved, moves: 2, lastMove: point, ...response, ...changes };
    return edgeResponded(kind, { settled: before, before, moved, point, after });
  };
  const pull = { writes: 5, top: -2 };
  assert.equal(trial("edgeNew", pull), true);
  assert.equal(trial("edgeOld", {}), true);
  assert.equal(trial("edgeNew", {}), false);
  assert.equal(trial("edgeOld", pull), false);
  assert.equal(trial("edgeOld", { writes: 2 }), false);
  for (const change of [{ events: ["pointerenter"] }, { height: 901 }, { scrolls: 1 }, { resizes: 2 }, { moves: 1 }]) {
    assert.equal(trial("edgeNew", pull, change), false);
  }
});
