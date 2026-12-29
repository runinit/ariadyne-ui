import assert from "node:assert/strict";
import test from "node:test";
import { checkVisit, summarizeRequests } from "../route-switch.mjs";

const reuse = {
  kind: "switch", to: "organism-assembly", path: "/docs/organism-assembly",
  host: true, name: "organism-assembly", count: 1, starts: 1, sameNode: true,
  sameDoc: true, ack: true, recoveries: 0, before: "scattered", after: "assembling",
  shell: 17, ready: 118, scroll: 0,
};

test("require a real switch, the right initial state and a successful action", () => {
  checkVisit(reuse, "reuse");
  for (const change of [{ path: "/docs/button" }, { name: "organism-composition" },
    { before: "usable" }, { after: "scattered" }, { host: false }, { starts: 2 },
    { count: 2 }, { sameNode: false }, { sameDoc: false }, { ack: false },
    { recoveries: 1 }, { scroll: 6124 }, { shell: null }, { ready: null }]) {
    assert.throws(() => checkVisit({ ...reuse, ...change }, "reuse"));
  }
  assert.throws(() => checkVisit(reuse, "reload"));
  const reload = { ...reuse, sameNode: false, sameDoc: false };
  checkVisit(reload, "reload");
  assert.throws(() => checkVisit(reload, "reuse"));
});

test("the inline control releases the primary frame and starts with zero activations", () => {
  const inline = { ...reuse, kind: "inline", name: "button", to: "button", path: "/docs/button",
    count: 0, before: "0", after: "1" };
  checkVisit(inline, "reuse");
  assert.throws(() => checkVisit({ ...inline, count: 1 }, "reuse"));
  assert.throws(() => checkVisit({ ...inline, before: "1" }, "reuse"));
});

test("distinguish Wasm transfers and validation responses from app starts", () => {
  const requests = [200, 304, 304].map(status => ({ path: "/embed/assets/app.wasm", status }));
  requests.push({ path: "/assets/font.woff2", status: 304 });
  assert.deepEqual(summarizeRequests(requests), { wasm200: 1, wasm304: 2 });
});
