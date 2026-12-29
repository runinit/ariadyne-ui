// Passed directly to frame.evaluate. All times except timeOrigin are frame-local ms.
export function installOverlay({ mode, kind, selector = "#studio-variant" }) {
  if (!["normal", "light"].includes(mode) || !["select", "menu"].includes(kind)) {
    throw new Error("Invalid E0 overlay mode or kind");
  }
  const slot = kind === "select" ? "select" : "dropdown-menu";
  const trigger = kind === "select" ? document.querySelector(selector)
    : [...document.querySelectorAll('[data-slot="dropdown-menu-trigger"]')]
        .find((el) => el.textContent.includes("Sort notes"));
  if (!trigger) throw new Error("Missing E0 trigger");
  window.__e0Overlay?.stop();
  const events = [], et = [], lifecycle = [];
  const controller = new AbortController();
  const normal = mode === "normal";
  const now = () => performance.now();
  const content = () => document.querySelector(`[data-slot="${slot}-content"]`);
  const ids = new WeakMap();
  let serial = 0, current = null, state = "removed", opening = null, frame = 0;
  const seen = new Set();
  function id(node) {
    if (!node) return null;
    if (!ids.has(node)) ids.set(node, ++serial);
    return ids.get(node);
  }
  function mark(name, details = {}) {
    lifecycle.push({ name, at: now(), instance: id(current), ...details });
  }
  function once(name, details) {
    if (seen.has(name)) return;
    seen.add(name);
    mark(name, details);
  }

  // Same-origin docs iframe. A frame-local hit alone misses a sticky host header.
  function hostHit(x, y) {
    if (window.parent === window) return true;
    const el = window.frameElement;
    if (!el) return false;
    const box = el.getBoundingClientRect();
    return window.parent.document.elementFromPoint(
      box.left + (el.clientLeft + x) * box.width / el.offsetWidth,
      box.top + (el.clientTop + y) * box.height / el.offsetHeight,
    ) === el;
  }
  function inspect() {
    const focused = !!current?.contains(document.activeElement);
    const highlighted = !!current?.querySelector('[data-highlighted="true"]');
    const expanded = trigger.getAttribute("aria-expanded");
    const open = state === "open" && expanded === "true" && !!current.id &&
      trigger.getAttribute("aria-controls") === current.id;
    const result = {
      at: now(), state, instance: id(current), open, removed: !current,
      closed: expanded === "false" && (state === "closed" || !current),
      triggerFocused: trigger.contains(document.activeElement), focused, highlighted,
      placed: false, visible: false, hit: false, usable: false, side: null, rect: null,
    };
    if (!open) return result;
    const r = current.getBoundingClientRect();
    result.rect = { left: r.left, top: r.top, right: r.right, bottom: r.bottom };
    result.side = current.dataset.side;
    const style = getComputedStyle(current);
    result.visible = r.width > 0 && r.height > 0 && style.visibility === "visible" &&
      style.display !== "none" && Number(style.opacity) > 0;
    result.placed = !!result.side && r.width > 0 && r.height > 0 &&
      r.left >= -2 && r.top >= -2 && r.right <= window.innerWidth + 2 &&
      r.bottom <= window.innerHeight + 2;
    for (const item of current.querySelectorAll(`[data-slot="${slot}-item"]`)) {
      const box = item.getBoundingClientRect();
      if (!box.width || !box.height) continue;
      const x = box.left + box.width / 2, y = box.top + box.height / 2;
      if (!item.contains(document.elementFromPoint(x, y)) || !hostHit(x, y)) continue;
      result.hit = true;
      const s = getComputedStyle(item);
      if (!result.visible || item.disabled || item.closest('[inert],[hidden],[aria-disabled="true"],[data-disabled="true"]') ||
          s.visibility !== "visible" || s.pointerEvents === "none" || Number(s.opacity) === 0) continue;
      result.usable = true;
      break;
    }
    return result;
  }

  function sample() {
    const result = inspect();
    if (result.triggerFocused && result.closed) once("triggerFocus");
    if (result.open) {
      for (const key of ["focused", "highlighted", "visible", "placed", "hit", "usable"]) {
        if (result[key]) once(key, key === "placed" ? { side: result.side, rect: result.rect } : {});
      }
    }
    return result;
  }

  // Closed is the mounted exit phase. Only count a reversal if the opening
  // dispatch saw that exact closed node and it survived through the open.
  function observeExit(source) {
    // FlowPresence writes zero at the end of exit. Never infer it from removal.
    if (state === "closed" && current.dataset.state === "closed" && current.style.opacity === "0") {
      if (opening?.instance === id(current)) opening.exiting = false;
      once("exitComplete", { source });
    }
  }
  function observe(source) {
    const node = content();
    if (current && current !== node) {
      observeExit(source);
      if (opening?.instance === id(current)) opening.exiting = false;
      mark("removed", { source });
      state = "removed";
    }
    current = node;
    const next = node ? node.dataset.state ?? "mounted" : "removed";
    if (next !== state) {
      state = next;
      seen.clear();
      if (state === "open") {
        const reopen = !opening ? "unknown" : !opening.instance
          ? (opening.previous ? "unmounted" : "first")
          : opening.exiting && opening.instance === id(node)
            ? "reversal" : opening.instance !== id(node) ? "remounted" : "unknown";
        mark("dom", { source, reopen, event: opening?.event ?? null });
        opening = null;
      } else if (state === "closed") {
        mark("closed", { source });
      }
    }
    observeExit(source);
    if (normal && state === "open") {
      if (current.contains(document.activeElement)) once("focused");
      if (current.querySelector('[data-highlighted="true"]')) once("highlighted");
    }
    if (!normal || !current) return;
    if (state === "open" && (source === "mutation" || source === "frame") &&
        !(seen.has("usable") && seen.has("placed"))) sample();
    if (!frame && !seen.has("exitComplete") && !(seen.has("usable") && seen.has("placed"))) {
      frame = requestAnimationFrame(() => {
        frame = 0;
        observe("frame");
      });
    }
  }

  function capture(e) {
    const dispatch = now();
    const onTrigger = trigger.contains(e.target);
    const action = onTrigger && (
      (e.type === "pointerdown" && e.pointerType === "mouse" && !e.ctrlKey && e.button === 0) ||
      (e.type === "click" && e.pointerType !== "mouse") ||
      (e.type === "keydown" && (["Enter", " ", "ArrowDown"].includes(e.key) || (kind === "select" && e.key === "ArrowUp")))
    );
    const previous = serial > 0;
    observe("input");
    const event = events.length;
    const row = { type: e.type, timeStamp: e.timeStamp, dispatch, key: e.key ?? null,
      pointerType: e.pointerType ?? null, onTrigger, instance: id(current), state,
      spacing: event ? e.timeStamp - events[event - 1].timeStamp : null };
    events.push(row);
    if (action && state !== "open") {
      opening = { event, instance: row.instance, previous,
        exiting: state === "closed" && !seen.has("exitComplete") };
      mark("opening", { event });
    } else if (state === "open" && (action || (e.type === "keydown" && e.key === "Escape") ||
        (e.type === "pointerdown" && !current.contains(e.target) && !onTrigger))) {
      mark("dismissal", { event });
    }
  }
  for (const type of ["pointerdown", "pointerup", "click", "keydown", "keyup"]) {
    window.addEventListener(type, capture, { capture: true, signal: controller.signal });
  }
  const observer = normal ? new MutationObserver(() => observe("mutation")) : null;
  observer?.observe(document, { subtree: true, childList: true, attributes: true,
    attributeFilter: ["data-state", "data-highlighted"] });
  if (normal) window.addEventListener("focusin", (e) => {
    observe("focusin");
    if (trigger.contains(e.target)) once("triggerFocus");
  }, { capture: true, signal: controller.signal });

  function collect(entries) {
    for (const { name, startTime, processingStart, processingEnd, duration, interactionId } of entries) {
      et.push({ name, startTime, processingStart, processingEnd, duration, interactionId });
    }
  }
  const timing = globalThis.PerformanceObserver?.supportedEntryTypes.includes("event")
    ? new PerformanceObserver((list) => collect(list.getEntries())) : null;
  timing?.observe({ type: "event", durationThreshold: 16 });
  window.__e0Overlay = {
    check() {
      observe("check");
      return sample();
    },
    read() {
      observe("read");
      if (timing) collect(timing.takeRecords());
      return { mode, kind, timeOrigin: performance.timeOrigin, events, et, lifecycle,
        eventTimingSupported: !!timing };
    },
    stop() {
      controller.abort();
      observer?.disconnect();
      timing?.disconnect();
      cancelAnimationFrame(frame);
    },
  };
}

// Pair only uniquely matched events from this document. A touch opens on click,
// while its clock starts on pointerdown. The residual includes ET rounding.
export function splitOpenings({ events, lifecycle, et }) {
  const match = event => {
    const candidates = et.filter(e => e.name === event?.type && Math.abs(e.startTime - event.timeStamp) < 0.5);
    return candidates.length === 1 ? candidates[0] : null;
  };
  let previous = null;
  return lifecycle.filter(e => e.name === "opening").map(({ event }) => {
    const action = events[event];
    const down = action.type === "click" ? events[event - 2] : action;
    const start = action.type !== "click" || (events[event - 1]?.type === "pointerup" &&
      down?.type === "pointerdown" && down.onTrigger) ? down : null;
    const spacing = previous != null && start ? start.timeStamp - previous : null;
    previous = start?.timeStamp;
    const a = match(start);
    const b = match(action);
    const dom = lifecycle.find(e => e.name === "dom" && e.event === event);
    const result = { event, spacing, reopen: dom?.reopen ?? null, matched: !!(a && b) };
    if (!result.matched) return result;
    return { ...result, duration: a.duration, queue: a.processingStart - a.startTime,
      before: b.processingStart - a.startTime, processing: b.processingEnd - b.processingStart,
      residual: a.duration - (b.processingEnd - a.startTime) };
  });
}
