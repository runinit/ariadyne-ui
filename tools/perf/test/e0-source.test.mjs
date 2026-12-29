import assert from "node:assert/strict";
import crypto from "node:crypto";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { observeAssets, openSource } from "../e0-source.mjs";

function sha256(value) {
  return crypto.createHash("sha256").update(value).digest("hex");
}

function tempDir(t, prefix = "ariadyne-e0-source-") {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), prefix));
  t.after(() => fs.rmSync(dir, { recursive: true, force: true }));
  return dir;
}

function writeSnapshot(dir, { hostWasm, embedWasm } = {}) {
  fs.mkdirSync(path.join(dir, "assets"), { recursive: true });
  fs.mkdirSync(path.join(dir, "embed", "assets"), { recursive: true });
  const contents = new Map([
    ["index.html", Buffer.from("<!doctype html><title>snapshot</title>")],
    ["embed/index.html", Buffer.from("<!doctype html><title>embed</title>")],
    ["assets/docs-host.wasm", Buffer.from(hostWasm ?? "host-wasm-bytes")],
    ["embed/assets/docs-embed.wasm", Buffer.from(embedWasm ?? "embed-wasm-bytes")],
    ["assets/docs-host.js", Buffer.from("console.log('host')")],
    ["embed/assets/docs-embed.js", Buffer.from("console.log('embed')")],
  ]);
  const files = [];
  for (const [relPath, buf] of contents) {
    fs.writeFileSync(path.join(dir, ...relPath.split("/")), buf);
    files.push({ relPath, bytes: buf.byteLength, sha256: sha256(buf) });
  }
  const meta = {
    publishedUrl: "https://runinit.github.io/ariadyne-ui/",
    basePath: "/ariadyne-ui",
    fetchedAt: new Date().toISOString(),
    headers: {},
    files,
  };
  fs.writeFileSync(path.join(dir, "snapshot-meta.json"), `${JSON.stringify(meta, null, 2)}\n`);
  return meta;
}

test("live source returns the published URL without starting a server", async () => {
  const source = await openSource({ source: "live" });
  assert.equal(source.baseURL, "https://runinit.github.io/ariadyne-ui/");
  assert.equal(source.basePath, "/ariadyne-ui");
  assert.equal(typeof source.close, "function");
  await source.close();
});

test("local source serves an explicit release directory over loopback", async (t) => {
  const dir = tempDir(t);
  fs.writeFileSync(path.join(dir, "index.html"), "<!doctype html><title>local</title>");
  const source = await openSource({ source: "local", dir });
  assert.match(source.baseURL, /^http:\/\/127\.0\.0\.1:\d+\/$/);
  assert.equal(source.basePath, "");
  const response = await fetch(source.baseURL);
  assert.equal(response.status, 200);
  assert.match(await response.text(), /local/);
  await source.close();
  await assert.rejects(fetch(source.baseURL));

  await assert.rejects(() => openSource({ source: "local" }), /explicit dir/);
  await assert.rejects(() => openSource({ source: "local", dir: path.join(dir, "missing") }));
});

test("snapshot source reuses a verified directory without overwriting it", async (t) => {
  const dir = tempDir(t);
  const meta = writeSnapshot(dir);
  const before = fs.readFileSync(path.join(dir, "snapshot-meta.json"));
  const source = await openSource({ source: "snapshot", dir });
  assert.match(source.baseURL, /^http:\/\/127\.0\.0\.1:\d+\/ariadyne-ui\/$/);
  assert.equal(source.basePath, "/ariadyne-ui");
  assert.equal(source.reusedSnapshot, true);
  assert.equal(source.hostWasmSha256, sha256("host-wasm-bytes"));
  assert.equal(source.embedWasmSha256, sha256("embed-wasm-bytes"));
  assert.deepEqual(source.snapshotMeta, meta);

  const page = await fetch(source.baseURL);
  assert.equal(page.status, 200);
  assert.match(await page.text(), /snapshot/);
  const asset = await fetch(new URL("assets/docs-host.wasm", source.baseURL));
  assert.equal(asset.status, 200);
  assert.deepEqual(Buffer.from(await asset.arrayBuffer()), Buffer.from("host-wasm-bytes"));
  await source.close();
  assert.deepEqual(fs.readFileSync(path.join(dir, "snapshot-meta.json")), before);
});

test("snapshot source refuses a tampered existing directory without touching evidence", async (t) => {
  const dir = tempDir(t);
  writeSnapshot(dir);
  fs.writeFileSync(path.join(dir, "assets/docs-host.wasm"), "tampered-wasm");
  const metaBefore = fs.readFileSync(path.join(dir, "snapshot-meta.json"));
  const wasmBefore = fs.readFileSync(path.join(dir, "assets/docs-host.wasm"));
  const entriesBefore = fs.readdirSync(dir).sort();
  await assert.rejects(() => openSource({ source: "snapshot", dir }), /sha256 mismatch/);
  assert.deepEqual(fs.readFileSync(path.join(dir, "snapshot-meta.json")), metaBefore);
  assert.deepEqual(fs.readFileSync(path.join(dir, "assets/docs-host.wasm")), wasmBefore);
  assert.deepEqual(fs.readdirSync(dir).sort(), entriesBefore);

  await assert.rejects(() => openSource({ source: "snapshot" }), /explicit dir/);
  await assert.rejects(() => openSource({ source: "other" }), /must be/);
});

class FakePage {
  constructor() {
    this.listeners = new Map();
  }
  on(event, handler) {
    if (!this.listeners.has(event)) this.listeners.set(event, []);
    this.listeners.get(event).push(handler);
  }
  emit(event, value) {
    for (const handler of this.listeners.get(event) ?? []) handler(value);
  }
}

function fakeResponse(url, body, { status = 200, contentType = "application/wasm", headers } = {}) {
  return {
    url: () => url,
    status: () => status,
    headers: () => headers ?? { "content-type": contentType },
    body: async () => Buffer.from(body),
  };
}

test("observeAssets attaches synchronously and reports active host/child assets and errors", async () => {
  const page = new FakePage();
  assert.deepEqual(page.listeners.size, 0);
  const collect = observeAssets(page);
  assert.ok(page.listeners.get("response")?.length > 0, "response listener must attach synchronously");
  assert.ok(page.listeners.get("requestfailed")?.length > 0);
  assert.ok(page.listeners.get("pageerror")?.length > 0);

  const base = "http://127.0.0.1:9999/ariadyne-ui/";
  page.emit("response", fakeResponse(base, "text/html", { contentType: "text/html" }));
  page.emit("response", fakeResponse(`${base}assets/docs-host.wasm`, "host-wasm-bytes"));
  page.emit("response", fakeResponse(`${base}assets/docs-host.js`, "host-js", { contentType: "text/javascript" }));
  page.emit("response", fakeResponse(`${base}embed/assets/docs-embed.wasm`, "embed-wasm-bytes"));
  page.emit("response", fakeResponse(`${base}embed/assets/docs-embed.js`, "embed-js", { contentType: "text/javascript" }));
  page.emit("response", fakeResponse(`${base}assets/docs-host.wasm`, "host-wasm-bytes"));
  page.emit("response", fakeResponse(`${base}assets/missing.wasm`, "nope", { status: 404 }));
  page.emit("response", {
    url: () => `${base}assets/broken-body.wasm`,
    status: () => 200,
    headers: () => ({ "content-type": "application/wasm" }),
    body: async () => {
      throw new Error("body read failed");
    },
  });
  page.emit("requestfailed", {
    url: () => `${base}assets/failed.wasm`,
    failure: () => ({ errorText: "net::ERR_FAILED" }),
  });
  page.emit("pageerror", new Error("page exploded"));

  const first = await collect();
  assert.equal(first.host.length, 2);
  assert.equal(first.child.length, 2);
  assert.deepEqual(first.host.map((entry) => entry.url), [
    `${base}assets/docs-host.js`,
    `${base}assets/docs-host.wasm`,
  ]);
  assert.deepEqual(first.child.map((entry) => entry.url), [
    `${base}embed/assets/docs-embed.js`,
    `${base}embed/assets/docs-embed.wasm`,
  ]);
  assert.equal(first.wasm.host.sha256, sha256("host-wasm-bytes"));
  assert.equal(first.wasm.host.bytes, Buffer.byteLength("host-wasm-bytes"));
  assert.equal(first.wasm.host.contentType, "application/wasm");
  assert.equal(first.wasm.child.sha256, sha256("embed-wasm-bytes"));
  assert.equal(first.wasm.child.role, "child");

  const kinds = first.errors.map((entry) => entry.kind).sort();
  assert.deepEqual(kinds, ["body", "pageerror", "requestfailed", "response"]);
  assert.ok(first.errors.some((entry) => entry.status === 404 && entry.url.endsWith("missing.wasm")));
  assert.ok(first.errors.some((entry) => entry.message.includes("body read failed")));
  assert.ok(first.errors.some((entry) => entry.message.includes("net::ERR_FAILED")));
  assert.ok(first.errors.some((entry) => entry.message.includes("page exploded")));

  // Repeated collection keeps prior evidence and includes later responses.
  page.emit("response", fakeResponse(`${base}assets/later.css`, "css", { contentType: "text/css" }));
  const second = await collect();
  assert.equal(second.host.length, 3);
  assert.equal(first.host.length, 2, "prior result must not be overwritten");
  assert.ok(second.errors.length >= first.errors.length);
});

test("304 requires a previous successful response and a unique digest for the exact URL", async () => {
  const page = new FakePage();
  const collect = observeAssets(page);
  const url = "https://example.test/assets/style.css";
  const revalidate = (target) => page.emit("response", fakeResponse(target, "", { status: 304 }));
  page.emit("response", fakeResponse(url, "body"));
  revalidate(url);
  const known = await collect();
  assert.deepEqual(known.errors, []);
  assert.deepEqual(known.revalidations, [{ url, status: 304, sha256: sha256("body") }]);
  revalidate(url + "?v=2");
  assert.equal((await collect()).errors[0].status, 304);
  page.emit("response", fakeResponse(url, "different body"));
  assert.ok((await collect()).errors.some((error) => error.message.includes("unique body")));
});
