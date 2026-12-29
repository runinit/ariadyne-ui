import assert from "node:assert/strict";
import test from "node:test";
import { checkMenu, checkVisit } from "../preview-lifecycle.mjs";

const name = "organism-composition";
const fresh = {
  title: "Ariadyne organism-composition example", variant: "Profile", phase: null,
  pressed: "false", previous: true, sameDocument: false, sameNode: false, oldConnected: false,
};

test("reload and reuse cannot substitute for one another", () => {
  const retained = { ...fresh, sameDocument: true, sameNode: true };
  checkVisit(name, fresh, "reload", false);
  checkVisit(name, retained, "reuse", false);
  assert.throws(() => checkVisit(name, fresh, "reuse", false));
  assert.throws(() => checkVisit(name, retained, "reload", false));
  for (const change of [{ sameNode: false }, { oldConnected: true }, { pressed: "true" },
    { title: "Assembly" }, { variant: "Dock" }, { phase: "usable" }]) {
    assert.throws(() => checkVisit(name, { ...retained, ...change }, "reuse", false));
  }
});

test("quiet Assembly requires a usable example and disabled transport", () => {
  const quiet = { ...fresh, title: "Ariadyne organism-assembly example", phase: "usable", disabled: true };
  checkVisit("organism-assembly", quiet, "reload", true);
  assert.throws(() => checkVisit("organism-assembly", quiet, "reload", false));
  assert.throws(() => checkVisit("organism-assembly", { ...quiet, disabled: false }, "reload", true));
});

test("reject blocked, late, missed and scrolling opens and failed Escape", () => {
  const open = { y: 100, childY: 0, phase: "assembling", expanded: "true", hit: true, active: true };
  checkMenu(open, open, true, false);
  for (const change of [{ hit: false }, { active: false }, { phase: "usable" },
    { expanded: "false" }, { y: 104 }, { childY: 5 }]) {
    assert.throws(() => checkMenu(open, { ...open, ...change }, true, false));
  }
  const closed = { ...open, expanded: "false", returned: true };
  checkMenu(open, closed, false, false);
  assert.throws(() => checkMenu(open, { ...closed, returned: false }, false, false));
  assert.throws(() => checkMenu(open, open, false, false));
});
