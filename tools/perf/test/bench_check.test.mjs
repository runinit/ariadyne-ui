import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import { parseCheckSubStages } from "../../bench-pipeline.mjs";

const root = fileURLToPath(new URL("../../..", import.meta.url));

test("timing parser handles interleaved output and failures", () => {
  assert.deepEqual(parseCheckSubStages("cargo output\n[CHECK-TIMING] wasm-clippy 0 12.500\n[CHECK-TIMING] native-doc 7 1.250\n"), [
    { stage: "wasm-clippy", status: "passed", exitCode: 0, seconds: 12.5 },
    { stage: "native-doc", status: "failed", exitCode: 7, seconds: 1.25 },
  ]);
});

test("timing wrapper reports command results", () => {
  const result = spawnSync(process.execPath, [path.join(root, "tools/check-step.mjs"), "native-doc", process.execPath, "-e", "process.exit(7)"], {
    env: { ...process.env, ARIADYNE_CHECK_TIMING: "1" }, encoding: "utf8",
  });
  assert.equal(result.status, 7);
  const [stage] = parseCheckSubStages(result.stderr);
  assert.equal(stage.stage, "native-doc");
  assert.equal(stage.exitCode, 7);
  assert.ok(stage.seconds >= 0);
});

test("disabled timing is silent and preserves failures", () => {
  const result = spawnSync(process.execPath, [path.join(root, "tools/check-step.mjs"), "native-test", process.execPath, "-e", "process.exit(7)"], {
    env: { ...process.env, ARIADYNE_CHECK_TIMING: "0" }, encoding: "utf8",
  });
  assert.equal(result.status, 7);
  assert.doesNotMatch(result.stderr, /CHECK-TIMING/);
});
