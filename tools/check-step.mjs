#!/usr/bin/env node
import { spawnSync } from "node:child_process";
import { constants } from "node:os";

const [stage, command, ...args] = process.argv.slice(2);
const start = performance.now();
const result = spawnSync(command, args, { stdio: "inherit" });
const exitCode = result.status ?? (result.signal ? 128 + constants.signals[result.signal] : 1);
if (result.error) console.error(result.error.message);
if (process.env.ARIADYNE_CHECK_TIMING === "1") {
  const seconds = ((performance.now() - start) / 1000).toFixed(3);
  console.error(`[CHECK-TIMING] ${stage} ${exitCode} ${seconds}`);
}
process.exitCode = exitCode;
