// Playwright init script for the same-origin D3 fixture only. Each renderer still
// owns its resources and redraw decisions. No application input is queued here.
export function installFrames({ policy }) {
  if (window.__d3) return;
  const native = requestAnimationFrame.bind(window);
  const cancel = cancelAnimationFrame.bind(window);
  const offset = performance.timeOrigin - top.performance.timeOrigin;
  const label = window === top ? "shell" : window.name === "assembly" ? "host"
    : window.parent.name === "assembly" ? "assembly" : window.name;
  const rank = { shell: 0, host: 0, assembly: 1, composition: 1, chart: 2, shape: 3, shader: 3 };
  if (window === top) {
    let queue = [];
    function flush(timestamp) {
      // Take the entire batch before dispatch. New requests go to the next frame.
      const batch = queue;
      queue = [];
      if (policy === "priority") batch.sort((a, b) => a.priority - b.priority);
      for (const entry of batch) {
        try {
          entry.invoke(timestamp);
        } catch (error) {
          reportError(error);
        }
      }
    }
    window.__d3Clock = {
      order: [],
      enqueue(entry) {
        if (!queue.length) native(flush);
        queue.push(entry);
      },
    };
  }
  const clock = top.__d3Clock;
  if (!clock) throw new Error("D3 shell must install before its frames");
  const pending = new Map();
  let nextId = 0;
  let state;
  function reset() {
    if (window === top) clock.order.length = 0;
    state = {
      label, policy,
      requested: 0, cancelled: 0, executed: 0, callbackMs: 0, maxCallbackMs: 0,
      timestamps: [], rectReads: 0, inlineReads: 0,
      clear: 0, arcs: 0, fills: 0, draws: 0, compiles: 0, links: 0,
    };
  }
  reset();

  window.requestAnimationFrame = (callback) => {
    if (typeof callback !== "function") return native(callback);
    let id;
    function invoke(topTime) {
      if (!pending.delete(id)) return;
      const time = topTime - offset;
      if (state.timestamps.at(-1) !== time) state.timestamps.push(time);
      const order = clock.order;
      if (!order.length || Math.abs(topTime - order.at(-1).time) > 0.5) order.push({ time: topTime, labels: [] });
      order.at(-1).labels.push(label);
      state.executed++;
      const start = performance.now();
      try {
        callback.call(window, time);
      } finally {
        const ms = performance.now() - start;
        state.callbackMs += ms;
        state.maxCallbackMs = Math.max(state.maxCallbackMs, ms);
      }
    }
    if (policy === "native") {
      id = native(time => invoke(time + offset));
    } else {
      id = ++nextId;
      clock.enqueue({ priority: rank[label] ?? 4, invoke });
    }
    pending.set(id, true);
    state.requested++;
    return id;
  };
  window.cancelAnimationFrame = (id) => {
    if (pending.delete(id)) state.cancelled++;
    if (policy === "native") cancel(id);
  };
  window.addEventListener("pagehide", () => pending.clear());

  const contexts = new WeakSet();
  const created = {};
  const getContext = HTMLCanvasElement.prototype.getContext;
  HTMLCanvasElement.prototype.getContext = function (type, ...args) {
    const ctx = getContext.call(this, type, ...args);
    if (ctx && !contexts.has(ctx)) {
      contexts.add(ctx);
      created[type] = (created[type] || 0) + 1;
    }
    return ctx;
  };
  function count(proto, method, key) {
    const original = proto[method];
    proto[method] = function (...args) {
      state[key]++;
      return original.apply(this, args);
    };
  }
  count(Element.prototype, "getBoundingClientRect", "rectReads");
  const properties = new Set(["left", "top", "width", "height", "--assembly-rotation"]);
  const getProperty = CSSStyleDeclaration.prototype.getPropertyValue;
  CSSStyleDeclaration.prototype.getPropertyValue = function (name) {
    if (properties.has(name)) state.inlineReads++;
    return getProperty.call(this, name);
  };
  count(CanvasRenderingContext2D.prototype, "clearRect", "clear");
  count(CanvasRenderingContext2D.prototype, "arc", "arcs");
  count(CanvasRenderingContext2D.prototype, "fill", "fills");
  for (const proto of [WebGLRenderingContext.prototype, WebGL2RenderingContext.prototype]) {
    count(proto, "drawArrays", "draws");
    count(proto, "drawElements", "draws");
    count(proto, "compileShader", "compiles");
    count(proto, "linkProgram", "links");
  }
  window.__d3 = {
    reset,
    snapshot() {
      return {
        ...state, pending: pending.size, contexts: created, dpr: devicePixelRatio,
        canvases: [...document.querySelectorAll("canvas")].map(c => [c.width, c.height]),
        order: window === top ? clock.order : undefined,
      };
    },
  };
}
