import assert from "node:assert/strict";
import test from "node:test";
import { runInNewContext } from "node:vm";
import { installOverlay, splitOpenings } from "../workloads/e0-overlay.mjs";

// Run the serialized callback as in frame.evaluate, without a browser or module bindings.
function fixture(mode = "normal", kind = "select", PerformanceObserver) {
  const listeners = {};
  let node = null, mutation, tick = 0, reads = 0;
  const box = () => {
    reads++;
    return { left: 0, top: 0, right: 80, bottom: 24, width: 80, height: 24 };
  };
  const trigger = {
    textContent: "Sort notes",
    contains: (el) => el === trigger,
    getAttribute: (name) => name === "aria-controls" ? "overlay" : String(node?.dataset.state === "open"),
  };
  const item = { contains: (el) => el === item, closest: () => null, getBoundingClientRect: box };
  const document = {
    querySelector: (sel) => sel === "#studio-variant" ? trigger : node,
    querySelectorAll: () => [trigger],
    elementFromPoint: () => item,
    activeElement: trigger,
  };
  const window = {
    innerWidth: 320, innerHeight: 480,
    addEventListener: (name, fn) => { listeners[name] = fn; },
  };
  window.parent = window;
  const context = {
    window, document, AbortController, PerformanceObserver, performance: { timeOrigin: 1000, now: () => ++tick },
    getComputedStyle: () => ({ visibility: "visible", opacity: "1" }),
    MutationObserver: class {
      constructor(fn) { mutation = fn; }
      observe() {}
    },
    requestAnimationFrame: () => 1,
  };
  runInNewContext(`(${installOverlay})(${JSON.stringify({ mode, kind })})`, context);
  function emit(type, pointerType = "touch", key) {
    listeners[type]({ type, pointerType, key, button: 0, timeStamp: tick, target: document.activeElement });
  }
  function set(state, replace = false) {
    if (state === "removed") node = null;
    else {
      if (replace || !node) node = {
        dataset: { side: "bottom" }, id: "overlay", style: {},
        contains: (el) => el === item, querySelector: () => null, querySelectorAll: () => [item],
        getBoundingClientRect: box,
      };
      node.dataset.state = state;
    }
    document.activeElement = state === "open" ? item : trigger;
    mutation?.();
    return node;
  }
  return { ...window.__e0Overlay, emit, set, item, document, window,
    reads: () => reads, observed: !!mutation };
}

test("light records touch cadence without geometry, observer or fabricated ET", () => {
  const f = fixture("light");
  f.emit("pointerdown");
  f.emit("pointerup");
  f.emit("click");
  f.set("open");
  const data = JSON.parse(JSON.stringify(f.read()));
  assert.equal(data.timeOrigin, 1000);
  assert.equal(f.observed, false);
  assert.equal(f.reads(), 0);
  assert.deepEqual(data.et, []);
  assert.deepEqual(data.events.map((e) => [e.type, e.spacing]), [
    ["pointerdown", null], ["pointerup", 1], ["click", 1],
  ]);
  assert.equal(data.lifecycle.find((e) => e.name === "dom").event, 2);
  assert.equal(f.check().usable, true);
});

for (const mode of ["normal", "light"]) {
  test(`${mode} rejects disabled, occluded and misplaced targets`, () => {
    const f = fixture(mode, "menu");
    const node = f.set("open");
    f.item.disabled = true;
    assert.equal(f.check().hit, true);
    assert.equal(f.check().usable, false);
    f.item.disabled = false;
    f.window.frameElement = { getBoundingClientRect: f.item.getBoundingClientRect,
      clientLeft: 0, clientTop: 0, offsetWidth: 80, offsetHeight: 24 };
    f.window.parent = { document: { elementFromPoint: () => null } };
    assert.equal(f.check().hit, false);
    f.window.parent.document.elementFromPoint = () => f.window.frameElement;
    assert.equal(f.check().usable, true);
    f.window.innerWidth = 77;
    assert.equal(f.check().placed, false);
    node.id = "unrelated";
    assert.equal(f.check().open, false);
  });

  test(`${mode} requires a mounted exit at click and the same node on reopen`, () => {
    const f = fixture(mode);
    for (const scenario of ["first", "reversal", "remounted", "unmounted", "unknown"]) {
      if (scenario !== "first") {
        f.emit("keydown", "", "Escape");
        const node = f.set("closed");
        if (scenario === "unknown") node.style.opacity = "0";
        assert.equal(f.check().removed, false);
        assert.equal(f.check().triggerFocused, true);
      }
      f.emit("pointerdown");
      if (scenario === "unmounted") f.set("removed");
      f.emit("pointerup");
      f.emit("click");
      f.set("open", scenario === "remounted");
      const data = f.read();
      assert.equal(data.lifecycle.filter((e) => e.name === "dom").at(-1).reopen, scenario);
    }
    const { lifecycle } = f.read();
    assert.equal(lifecycle.filter((e) => e.name === "dismissal").length, 4);
    assert.equal(lifecycle.filter((e) => e.name === "removed").length, 2);
    assert.equal(lifecycle.filter((e) => e.name === "exitComplete").length, 1);
  });
}

test("normal separates DOM, disabled hit and usable, and keeps raw ET without its target", () => {
  const entries = [{ name: "pointerdown", startTime: 0, processingStart: 1,
    processingEnd: 3, duration: 16, interactionId: 7, target: () => {} }];
  const f = fixture("normal", "select", class {
    static supportedEntryTypes = ["event"];
    observe() {}
    takeRecords() { return entries.splice(0); }
  });
  f.emit("pointerdown", "mouse");
  f.item.disabled = true;
  f.set("open");
  const { lifecycle, et } = f.read();
  assert.equal(lifecycle.find((e) => e.name === "dom").event, 0);
  assert.ok(lifecycle.some((e) => e.name === "hit"));
  assert.ok(!lifecycle.some((e) => e.name === "usable"));
  assert.equal(et[0].processingEnd, 3);
  assert.ok(!("target" in et[0]));
  f.item.disabled = false;
  f.check();
  assert.equal(f.read().et.length, 1);
  assert.ok(f.read().lifecycle.some((e) => e.name === "usable"));
});

test("keyboard open records keydown, and selected alone does not prove focus", () => {
  const f = fixture();
  f.emit("keydown", "", "Enter");
  const node = f.set("open");
  node.contains = () => false;
  node.querySelector = (selector) => selector.includes("aria-selected") ? f.item : null;
  assert.equal(f.check().focused, false);
  assert.equal(f.check().highlighted, false);
  assert.equal(f.read().lifecycle.find((e) => e.name === "dom").event, 0);
});

test("touch splits at click, preserving missing, duplicated or incomplete sequences", () => {
  const events = ["pointerdown", "pointerup", "click"].map((type, i) => ({ type, timeStamp: 10 + i, onTrigger: true }));
  const lifecycle = [{ name: "opening", event: 2 }];
  const et = [
    { name: "pointerdown", startTime: 10, processingStart: 24, processingEnd: 25, duration: 40 },
    { name: "click", startTime: 12, processingStart: 30, processingEnd: 36, duration: 40 },
  ];
  const data = { events, lifecycle, et };
  assert.deepEqual(splitOpenings(data)[0], { event: 2, matched: true, reopen: null, spacing: null,
    duration: 40, queue: 14, before: 20, processing: 6, residual: 14 });
  assert.equal(splitOpenings({ ...data, et: [et[0]] })[0].matched, false);
  assert.equal(splitOpenings({ ...data, et: [...et, et[0]] })[0].matched, false);
  events[1].type = "keydown";
  assert.equal(splitOpenings(data)[0].matched, false);
});
