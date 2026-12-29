// Development-only measurements for Phase 9.2E3. Keep installCost and sampleGetters
// self-contained so they can be passed directly to Playwright.

// Brackets the first `left` inline-style read through the matching
// assembly-particles `clearRect` for each gathering frame. One timer pair per frame,
// no per-field clocks. Includes Wasm calls, parsing, map construction and wrappers.
export function installCost() {
  if (window.__e3Cost) return;
  const rows = window.__e3Cost = [];
  const fields = ["left", "top", "width", "height", "--assembly-rotation"];
  const proto = CSSStyleDeclaration.prototype;
  const get = proto.getPropertyValue;
  window.__e3NativeGetPropertyValue = get;

  // Lane updates read the same fields after particle paint. Never charge those
  // reads (or the gap between callbacks) to the next particle draw.
  let active = null;
  let collecting = false;
  const request = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = callback => {
    if (typeof callback !== "function") return request(callback);
    return request(function (timestamp) {
      active = null;
      collecting = true;
      try {
        return callback.call(this, timestamp);
      } finally {
        collecting = false;
        active = null;
      }
    });
  };
  proto.getPropertyValue = function (field) {
    if (collecting && !active && field === "left") {
      active = { startTime: performance.now(), reads: new Map(), counts: [0, 0, 0, 0, 0], total: 0 };
    }
    const value = get.call(this, field);
    if (active) {
      const index = fields.indexOf(field);
      if (index >= 0) {
        let counts = active.reads.get(this);
        if (!counts) {
          counts = [0, 0, 0, 0, 0];
          active.reads.set(this, counts);
        }
        counts[index]++;
        active.counts[index]++;
        active.total++;
      }
    }
    return value;
  };

  const canvasProto = CanvasRenderingContext2D.prototype;
  const clear = canvasProto.clearRect;
  canvasProto.clearRect = function (...args) {
    if (collecting && this.canvas?.dataset.slot === "assembly-particles") {
      if (!active) {
        rows.push({ verified: false, reason: "No matching part reads before particle clear" });
        return clear.apply(this, args);
      }
      const endTime = performance.now();
      const canvas = this.canvas;
      const host = canvas.closest('[data-slot="organism-composition"]');
      const parts = Array.from(host?.querySelectorAll(":scope > [data-assembly-part]") ?? []);
      const fieldsRead = {};
      fields.forEach((field, index) => {
        fieldsRead[field] = active.counts[index];
      });
      let verified = parts.length > 0
        && active.reads.size === parts.length
        && active.total === parts.length * fields.length
        && active.counts.every(count => count === parts.length);
      for (const part of parts) {
        const reads = active.reads.get(part.style);
        if (!reads || reads.some(count => count !== 1)) verified = false;
      }
      const row = {
        startTime: active.startTime,
        endTime,
        elapsedMs: endTime - active.startTime,
        phase: host?.closest("[data-phase]")?.dataset.phase ?? null,
        size: [canvas.width, canvas.height],
        parts: parts.length,
        styles: active.reads.size,
        reads: active.total,
        fields: fieldsRead,
        verified,
      };
      active = null;
      rows.push(row);
    }
    return clear.apply(this, args);
  };
}

// Time 9 parts × 5 raw native getPropertyValue calls per batched iteration against an
// empty nested loop with the same bounds. Run with page.evaluate(sampleGetters) in a
// separate batch after settling. No per-item clock.
export function sampleGetters({ parts = 9, iterations = 100, trials = 5 } = {}) {
  const fields = ["left", "top", "width", "height", "--assembly-rotation"];
  const elements = Array.from(document.querySelectorAll("[data-assembly-part]")).slice(0, parts);
  if (elements.length < parts) {
    throw new Error(`Expected ${parts} assembly parts, found ${elements.length}`);
  }
  const styles = elements.map(element => element.style);
  const get = window.__e3NativeGetPropertyValue ?? CSSStyleDeclaration.prototype.getPropertyValue;
  const now = () => performance.now();
  let sink = 0;

  function timed(read) {
    const start = now();
    if (read) {
      for (let i = 0; i < iterations; i++) {
        for (let p = 0; p < styles.length; p++) {
          for (let f = 0; f < fields.length; f++) {
            sink += get.call(styles[p], fields[f]).length;
          }
        }
      }
    } else {
      for (let i = 0; i < iterations; i++) {
        for (let p = 0; p < styles.length; p++) {
          for (let f = 0; f < fields.length; f++) {}
        }
      }
    }
    return now() - start;
  }
  function median(values) {
    const sorted = [...values].sort((a, b) => a - b);
    const mid = Math.floor(sorted.length / 2);
    return sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
  }

  timed(true);
  timed(false);
  const getterMs = [];
  const controlMs = [];
  for (let trial = 0; trial < trials; trial++) {
    getterMs.push(timed(true));
    controlMs.push(timed(false));
  }
  const medianGetterMs = median(getterMs);
  const medianControlMs = median(controlMs);
  const netMs = medianGetterMs - medianControlMs;
  return {
    parts: styles.length,
    fieldNames: fields,
    iterations,
    trials,
    getterMs,
    controlMs,
    medianGetterMs,
    medianControlMs,
    netMs,
    perIterationGetterMs: medianGetterMs / iterations,
    perIterationNetMs: netMs / iterations,
    sink,
  };
}

const COST_FIELDS = ["left", "top", "width", "height", "--assembly-rotation"];

function quantiles(values) {
  const sorted = [...values].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  const median = sorted.length % 2
    ? sorted[mid]
    : (sorted[mid - 1] + sorted[mid]) / 2;
  const p95 = sorted[Math.min(sorted.length - 1, Math.ceil(sorted.length * 0.95) - 1)];
  return { minMs: sorted[0], medianMs: median, p95Ms: p95, maxMs: sorted[sorted.length - 1] };
}

export function summarizeCost(rows) {
  function requireCost(condition, message) {
    if (!condition) throw new Error(`Missing or invalid E3 cost observation: ${message}`);
  }
  requireCost(Array.isArray(rows) && rows.length > 0, "rows must be a non-empty array");
  const totals = {
    frames: rows.length,
    parts: 0,
    styles: 0,
    reads: 0,
    fields: Object.fromEntries(COST_FIELDS.map(field => [field, 0])),
  };
  const phases = new Map();
  const elapsed = [];
  for (const row of rows) {
    requireCost(row && typeof row === "object" && !Array.isArray(row), "row must be an object");
    requireCost(typeof row.phase === "string" && row.phase.length > 0, "row.phase");
    requireCost(
      [row.startTime, row.endTime, row.elapsedMs].every(Number.isFinite),
      "row times must be finite",
    );
    requireCost(row.endTime >= row.startTime, "row.endTime must not precede startTime");
    requireCost(row.elapsedMs >= 0, "row.elapsedMs must not be negative");
    requireCost(
      Math.abs(row.endTime - row.startTime - row.elapsedMs) <= 1e-6,
      "row.elapsedMs must match endTime - startTime",
    );
    requireCost(
      Array.isArray(row.size) && row.size.length === 2
        && row.size.every(value => Number.isSafeInteger(value) && value > 0),
      "row.size",
    );
    requireCost(Number.isSafeInteger(row.parts) && row.parts > 0, "row.parts");
    requireCost(row.styles === row.parts, "row.styles must equal row.parts");
    requireCost(
      row.reads === row.parts * COST_FIELDS.length,
      "row.reads must equal parts × 5",
    );
    requireCost(row.verified === true, "row.verified must be true");
    requireCost(
      row.fields && typeof row.fields === "object" && !Array.isArray(row.fields),
      "row.fields",
    );
    requireCost(
      Object.keys(row.fields).length === COST_FIELDS.length
        && COST_FIELDS.every(field => Object.hasOwn(row.fields, field)),
      "row.fields must contain exactly the five tracked fields",
    );
    for (const field of COST_FIELDS) {
      requireCost(row.fields[field] === row.parts, `row.fields.${field} must equal row.parts`);
      totals.fields[field] += row.fields[field];
    }
    totals.parts += row.parts;
    totals.styles += row.styles;
    totals.reads += row.reads;
    elapsed.push(row.elapsedMs);
    let bucket = phases.get(row.phase);
    if (!bucket) {
      bucket = { frames: 0, parts: 0, reads: 0, elapsed: [] };
      phases.set(row.phase, bucket);
    }
    bucket.frames++;
    bucket.parts += row.parts;
    bucket.reads += row.reads;
    bucket.elapsed.push(row.elapsedMs);
  }
  const byPhase = {};
  for (const [phase, bucket] of phases) {
    byPhase[phase] = {
      frames: bucket.frames,
      parts: bucket.parts,
      reads: bucket.reads,
      ...quantiles(bucket.elapsed),
    };
  }
  return {
    frames: totals.frames,
    parts: totals.parts,
    styles: totals.styles,
    reads: totals.reads,
    fields: totals.fields,
    elapsedMs: quantiles(elapsed),
    phases: byPhase,
  };
}
