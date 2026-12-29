// Development-only init script. Observe the driver's callback, never presented pixels.
// Vectors are left, top, width, height (CSS px), then rotation (degrees).
export function installPose() {
  if (window.__e3Pose) return;
  const rows = window.__e3Pose = [];
  const fields = ["left", "top", "width", "height", "--assembly-rotation"];
  const ids = new WeakMap();
  let nextId = 0;
  function identity(element) {
    if (!ids.has(element)) ids.set(element, ++nextId);
    return ids.get(element);
  }
  function numeric(value) {
    // Match the numeric prefix consumed by ParticleRuntimeInner::read_frames.
    const prefix = value.trim().match(/^[-+.0-9]+/)?.[0];
    const number = Number(prefix);
    return Number.isFinite(number) ? number : null;
  }

  let active;
  const style = CSSStyleDeclaration.prototype;
  const get = style.getPropertyValue;
  const pose = el => fields.map(field => numeric(get.call(el.style, field)));
  style.getPropertyValue = function (field) {
    const value = get.call(this, field);
    if (active) {
      const index = fields.indexOf(field);
      // Resize may have read the same part before draw. Start a fresh tuple.
      if (index === 0) active.reads.set(this, Array(5).fill(null));
      if (index >= 0 && active.reads.has(this)) active.reads.get(this)[index] = numeric(value);
    }
    return value;
  };

  const phase = host => host?.closest("[data-phase]")?.dataset.phase ?? null;
  const size = canvas => [canvas.width, canvas.height];
  const elements = host => Array.from(host?.querySelectorAll(":scope > [data-assembly-part]") ?? []);
  const context = CanvasRenderingContext2D.prototype;
  const clear = context.clearRect;
  const arc = context.arc;
  context.clearRect = function (...args) {
    if (active && this.canvas.dataset.slot === "assembly-particles") {
      // read_frames immediately precedes clear_rect. Consume those reads once.
      active.seen.delete(this);
      active.pending.set(this, active.reads);
      active.reads = new WeakMap();
    }
    return clear.apply(this, args);
  };
  context.arc = function (...args) {
    if (active && this.canvas.dataset.slot === "assembly-particles" && !active.seen.has(this)) {
      active.seen.add(this);
      const canvas = this.canvas;
      const host = canvas.closest('[data-slot="organism-composition"]');
      const reads = active.pending.get(this);
      const row = {
        timestamp: active.timestamp, drawTime: performance.now(), phase: phase(host), size: size(canvas),
        parts: elements(host).map(el => ({
          name: el.dataset.assemblyPart, id: identity(el),
          read: reads?.get(el.style) ?? Array(5).fill(null), draw: pose(el),
        })),
      };
      active.finish.push(() => {
        row.endTime = performance.now();
        row.endPhase = phase(host);
        row.endSize = size(canvas);
        const current = new Map(elements(host).map(el => [el.dataset.assemblyPart, el]));
        for (const part of row.parts) {
          const el = current.get(part.name);
          part.endId = el?.isConnected ? identity(el) : null;
          part.end = part.endId === null ? null : pose(el);
        }
        rows.push(row);
      });
    }
    return arc.apply(this, args);
  };
  const request = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = callback => {
    if (typeof callback !== "function") return request(callback);
    return request(function (timestamp) {
      active = { timestamp, reads: new WeakMap(), pending: new WeakMap(), seen: new WeakSet(), finish: [] };
      try {
        return callback.call(this, timestamp);
      } finally {
        const { finish } = active;
        active = undefined;
        for (const sample of finish) sample();
      }
    });
  };
}

export function summarizePose(rows) {
  function requirePose(condition) {
    if (!condition) throw new Error("Missing or invalid E3 pose observation");
  }
  const vector = (values, length, valid) =>
    Array.isArray(values) && values.length === length && [...values].every(valid);
  const positive = value => Number.isSafeInteger(value) && value > 0;
  const previous = new Map();
  const result = {
    frames: 0, parts: 0, missingReads: 0, staleReads: 0, drawMismatches: 0, replacements: 0,
    maxDelta: Array(5).fill(0), maxDrawDelta: Array(5).fill(0),
  };
  function compare(read, sample, maxima) {
    let changed = false;
    for (let i = 0; i < read.length; i++) {
      const delta = Math.abs(read[i] - sample[i]);
      requirePose(Number.isFinite(delta));
      maxima[i] = Math.max(maxima[i], delta);
      if (delta > 0) changed = true;
    }
    return changed;
  }

  requirePose(Array.isArray(rows) && rows.length);
  for (const row of rows) {
    requirePose(row && Array.isArray(row.parts) && row.parts.length);
    requirePose([row.timestamp, row.drawTime, row.endTime].every(Number.isFinite)
      && row.endTime >= row.drawTime && vector(row.size, 2, positive) && vector(row.endSize, 2, positive)
      && typeof row.phase === "string" && row.phase && typeof row.endPhase === "string" && row.endPhase);
    result.frames++;
    const names = new Set();
    for (const part of row.parts) {
      requirePose(part && typeof part.name === "string" && part.name && !names.has(part.name));
      names.add(part.name);
      requirePose(positive(part.id) && vector(part.draw, 5, Number.isFinite)
        && vector(part.read, 5, value => value === null || Number.isFinite(value))
        && (part.endId === null ? part.end === null : positive(part.endId) && vector(part.end, 5, Number.isFinite)));
      result.parts++;
      if (previous.has(part.name) && previous.get(part.name) !== part.id) result.replacements++;
      if (part.id !== part.endId) result.replacements++;
      if (part.endId === null) previous.delete(part.name);
      else previous.set(part.name, part.endId);
      if (part.read.includes(null)) {
        result.missingReads++;
        continue;
      }
      if (compare(part.read, part.draw, result.maxDrawDelta)) result.drawMismatches++;
      if (part.id === part.endId && compare(part.read, part.end, result.maxDelta)) result.staleReads++;
    }
  }
  return result;
}
