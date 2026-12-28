// Run directory layout, compressed trace artifacts, redaction, and run bundle output.
import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";

const SENSITIVE_KEY_PATTERN = /password|secret|token|authorization|cookie|credential/i;
const SAFE_NAME_PATTERN = /[^a-zA-Z0-9._-]+/g;

function sanitizeName(value, fallback) {
  let safe = String(value ?? "").replace(SAFE_NAME_PATTERN, "-");
  if (!safe || safe === "." || safe === ".." || /^\.+$/.test(safe)) {
    safe = fallback;
  }
  return safe;
}

function writeTextAtomic(filePath, text) {
  fs.mkdirSync(path.dirname(filePath), { recursive: true });
  const tmpPath = `${filePath}.tmp-${process.pid}`;
  fs.writeFileSync(tmpPath, text, "utf8");
  fs.renameSync(tmpPath, filePath);
}

export function createRunDirectory({ outRoot = "target/perf", runId } = {}) {
  const resolvedOutRoot = path.resolve(outRoot);
  const safeId = sanitizeName(runId, `run-${Date.now()}`);
  const runDir = path.join(resolvedOutRoot, safeId);
  const tracesDir = path.join(runDir, "traces");
  fs.mkdirSync(tracesDir, { recursive: true });
  return {
    runId: safeId,
    runDir,
    tracesDir,
    latestLink: path.join(resolvedOutRoot, "latest"),
    latestPointerPath: path.join(resolvedOutRoot, "latest.json"),
  };
}

export function writeTraceGzip({ tracesDir, name, traceEvents, metadata = {} } = {}) {
  const safeName = sanitizeName(name, `trace-${Date.now()}`);
  const json = JSON.stringify({ traceEvents, metadata });
  const rawBytes = Buffer.byteLength(json, "utf8");
  const gz = zlib.gzipSync(json, { level: 6 });
  const absPath = path.join(tracesDir, `${safeName}.trace.json.gz`);
  fs.mkdirSync(tracesDir, { recursive: true });
  const tmpPath = `${absPath}.tmp`;
  fs.writeFileSync(tmpPath, gz);
  fs.renameSync(tmpPath, absPath);
  return {
    relPath: `traces/${safeName}.trace.json.gz`,
    absPath,
    rawBytes,
    gzipBytes: gz.byteLength,
    eventCount: Array.isArray(traceEvents) ? traceEvents.length : 0,
  };
}

export function redactSensitive(value) {
  // Track only the active ancestor chain: repeated references are expanded so
  // shared snapshots survive a JSON round trip, while genuine cycles keep the
  // historical "[Circular]" marker.
  const ancestors = new WeakSet();
  const walk = (current) => {
    if (current === null || typeof current !== "object") return current;
    const isArray = Array.isArray(current);
    const isPlainObject = !isArray && Object.prototype.toString.call(current) === "[object Object]";
    if (!isArray && !isPlainObject) return current;
    if (ancestors.has(current)) return "[Circular]";
    ancestors.add(current);
    try {
      if (isArray) return current.map((item) => walk(item));
      const result = {};
      for (const [key, item] of Object.entries(current)) {
        result[key] = SENSITIVE_KEY_PATTERN.test(key) ? "[REDACTED]" : walk(item);
      }
      return result;
    } finally {
      ancestors.delete(current);
    }
  };
  return walk(value);
}

export function writeJsonArtifact(filePath, data) {
  const redacted = redactSensitive(data);
  writeTextAtomic(filePath, `${JSON.stringify(redacted, null, 2)}\n`);
  return filePath;
}

export function writeRunBundle({
  runDir,
  latestLink,
  latestPointerPath,
  manifest,
  rawResults,
  analysis,
  markdownReport,
} = {}) {
  fs.mkdirSync(runDir, { recursive: true });
  const manifestPath = path.join(runDir, "manifest.json");
  const rawResultsPath = path.join(runDir, "raw-results.json");
  const analysisPath = path.join(runDir, "analysis.json");
  const summaryPath = path.join(runDir, "summary.md");

  writeJsonArtifact(manifestPath, manifest);
  writeJsonArtifact(rawResultsPath, rawResults);
  writeJsonArtifact(analysisPath, analysis);
  writeTextAtomic(summaryPath, String(markdownReport ?? ""));

  const latestParent = path.dirname(latestLink);
  fs.mkdirSync(latestParent, { recursive: true });
  const relativeTarget = path.relative(latestParent, runDir) || ".";
  const tmpLink = path.join(latestParent, `.${path.basename(latestLink)}.tmp-${process.pid}`);
  fs.rmSync(tmpLink, { force: true });
  try {
    fs.symlinkSync(relativeTarget, tmpLink, "dir");
    fs.renameSync(tmpLink, latestLink);
  } catch (err) {
    fs.rmSync(tmpLink, { force: true });
    throw err;
  }

  const pointer = {
    runId: path.basename(runDir),
    runDir,
    summaryPath,
    manifestPath,
    analysisPath,
    rawResultsPath,
    updatedAt: new Date().toISOString(),
  };
  writeJsonArtifact(latestPointerPath, pointer);

  return {
    manifestPath,
    rawResultsPath,
    analysisPath,
    summaryPath,
    latestLink,
    latestPointerPath,
  };
}
