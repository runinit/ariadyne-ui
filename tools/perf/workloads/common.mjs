// Shared browser instrumentation, readiness helpers, CDP tracing, and menu
// interaction measurement for ARIADYNE UI Phase 9.1 performance workloads.
// Zero external dependencies beyond Node built-ins; Playwright objects are
// passed in by the runner.

export const PROFILES = {
  "desktop-1280": {
    id: "desktop-1280",
    viewport: { width: 1280, height: 900 },
    hasTouch: false,
    isMobile: false,
    cpuThrottleRate: 1,
    reducedMotion: "no-preference",
  },
  "desktop-cpu4x": {
    id: "desktop-cpu4x",
    viewport: { width: 1280, height: 900 },
    hasTouch: false,
    isMobile: false,
    cpuThrottleRate: 4,
    reducedMotion: "no-preference",
  },
  "mobile-390-touch": {
    id: "mobile-390-touch",
    viewport: { width: 390, height: 844 },
    hasTouch: true,
    isMobile: true,
    cpuThrottleRate: 1,
    reducedMotion: "no-preference",
  },
  "mobile-320-touch": {
    id: "mobile-320-touch",
    viewport: { width: 320, height: 844 },
    hasTouch: true,
    isMobile: true,
    cpuThrottleRate: 1,
    reducedMotion: "no-preference",
  },
};

const TRACE_CATEGORIES = [
  "devtools.timeline",
  "blink.user_timing",
  "v8.execute",
  "disabled-by-default-devtools.timeline",
  "disabled-by-default-devtools.timeline.frame",
  "disabled-by-default-devtools.timeline.stack",
  "disabled-by-default-devtools.timeline.invalidationTracking",
  "latencyInfo",
  "rail",
  "cc",
  "gpu",
  "viz",
];

function mulberry32(seed) {
  let state = seed >>> 0;
  return () => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = Math.imul(state ^ (state >>> 15), 1 | state);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/**
 * Return a deterministic alternating/shuffled copy of `conditions` so A/B
 * conditions alternate cleanly across visits.
 */
export function deterministicVisitOrder(conditions, visitIndex, seed = 20261227) {
  const list = Array.isArray(conditions) ? [...conditions] : [];
  if (list.length <= 1) return list;
  if (list.length === 2) {
    return (visitIndex + seed) % 2 === 1 ? [list[1], list[0]] : list;
  }
  const mixedSeed = (seed ^ Math.imul(visitIndex + 1, 0x9e3779b1)) >>> 0;
  const rng = mulberry32(mixedSeed);
  for (let i = list.length - 1; i > 0; i--) {
    const j = Math.floor(rng() * (i + 1));
    [list[i], list[j]] = [list[j], list[i]];
  }
  if (visitIndex % 2 === 1) {
    list.reverse();
  }
  return list;
}

/**
 * Collect pageerror and console error messages, ignoring benign `/_dioxus`
 * WebSocket errors emitted by static-served debug builds.
 */
export function attachErrorCollectors(page, label, errors) {
  if (!page || !Array.isArray(errors)) return;
  page.on("pageerror", (err) => {
    errors.push(`${label} pageerror: ${err?.message ?? String(err)}`);
  });
  page.on("console", (msg) => {
    if (msg.type() !== "error") return;
    const text = msg.text();
    if (text.includes("_dioxus")) return;
    errors.push(`${label} console.error: ${text}`);
  });
}

/**
 * Compute standard Web Vitals session-window CLS from layout-shift entries
 * (`{ startTime, value, hadRecentInput }`). Keeps accumulated sum separate.
 */
export function computeSessionWindowCls(entries) {
  if (!Array.isArray(entries) || entries.length === 0) return 0;
  const eligible = entries
    .filter(
      (e) =>
        e &&
        !e.hadRecentInput &&
        typeof e.value === "number" &&
        Number.isFinite(e.value) &&
        typeof e.startTime === "number" &&
        Number.isFinite(e.startTime),
    )
    .sort((a, b) => a.startTime - b.startTime);
  let maxSessionValue = 0;
  let sessionValue = 0;
  let sessionStart = 0;
  let prevTime = 0;
  for (const entry of eligible) {
    if (
      sessionValue > 0 &&
      entry.startTime - prevTime <= 1000 &&
      entry.startTime - sessionStart <= 5000
    ) {
      sessionValue += entry.value;
    } else {
      sessionValue = entry.value;
      sessionStart = entry.startTime;
    }
    prevTime = entry.startTime;
    if (sessionValue > maxSessionValue) maxSessionValue = sessionValue;
  }
  return maxSessionValue;
}

/**
 * Install buffered PerformanceObservers and WeakRef-backed WebAssembly memory
 * tracking in BOTH the main host document and all child iframes.
 */
export async function installPerfObservers(context) {
  await context.addInitScript(() => {
    if (window.__perfObserversInstalled) return;
    window.__perfObserversInstalled = true;

    const perfState = {
      events: [],
      lcp: [],
      cls: 0,
      accumulatedLayoutShift: 0,
      sessionWindowCls: 0,
      layoutShifts: [],
      paints: [],
      longTasks: [],
      timeOrigin: performance.timeOrigin,
    };
    window.__perfEvents = perfState;

    const recomputeSessionWindowCls = (entries) => {
      const eligible = entries
        .filter(
          (e) =>
            e &&
            !e.hadRecentInput &&
            typeof e.value === "number" &&
            Number.isFinite(e.value) &&
            typeof e.startTime === "number" &&
            Number.isFinite(e.startTime),
        )
        .sort((a, b) => a.startTime - b.startTime);
      let maxVal = 0;
      let curVal = 0;
      let start = 0;
      let prev = 0;
      for (const e of eligible) {
        if (curVal > 0 && e.startTime - prev <= 1000 && e.startTime - start <= 5000) {
          curVal += e.value;
        } else {
          curVal = e.value;
          start = e.startTime;
        }
        prev = e.startTime;
        if (curVal > maxVal) maxVal = curVal;
      }
      return maxVal;
    };

    const wasmState = {
      memories: [],
      instantiations: [],
    };
    window.__perfWasm = wasmState;

    const hasWeakRef = typeof WeakRef === "function";
    const recordMemory = (mem) => {
      if (!mem || !hasWeakRef) return;
      try {
        if (typeof WebAssembly !== "undefined" && mem instanceof WebAssembly.Memory) {
          wasmState.memories.push(new WeakRef(mem));
        }
      } catch {
        // Ignore cross-realm or unexpected objects.
      }
    };

    const recordExports = (target) => {
      if (!target) return;
      const instance = target.instance || target;
      const exportsObj = instance && instance.exports;
      if (!exportsObj || typeof exportsObj !== "object") return;
      for (const value of Object.values(exportsObj)) {
        if (
          typeof WebAssembly !== "undefined" &&
          value instanceof WebAssembly.Memory
        ) {
          recordMemory(value);
        }
      }
    };

    const observe = (options, handler) => {
      if (typeof PerformanceObserver !== "function") return;
      try {
        const observer = new PerformanceObserver((list) => {
          try {
            handler(list.getEntries());
          } catch {
            // Keep observer alive even if an individual entry is malformed.
          }
        });
        observer.observe(options);
      } catch {
        // Entry type unsupported in this browser configuration.
      }
    };

    const pushEventEntry = (entry) => {
      perfState.events.push({
        name: entry.name,
        entryType: entry.entryType,
        startTime: entry.startTime,
        processingStart: entry.processingStart,
        processingEnd: entry.processingEnd,
        duration: entry.duration,
        interactionId: entry.interactionId ?? 0,
        cancelable: Boolean(entry.cancelable),
      });
    };

    observe({ type: "event", buffered: true, durationThreshold: 0 }, (entries) => {
      for (const entry of entries) pushEventEntry(entry);
    });
    observe({ type: "first-input", buffered: true }, (entries) => {
      for (const entry of entries) pushEventEntry(entry);
    });
    observe({ type: "largest-contentful-paint", buffered: true }, (entries) => {
      for (const entry of entries) {
        perfState.lcp.push({
          startTime: entry.startTime,
          size: entry.size ?? 0,
          elementTag: entry.element?.tagName ?? null,
        });
      }
    });
    observe({ type: "layout-shift", buffered: true }, (entries) => {
      for (const entry of entries) {
        if (typeof entry.value !== "number") continue;
        perfState.layoutShifts.push({
          startTime: entry.startTime,
          value: entry.value,
          hadRecentInput: Boolean(entry.hadRecentInput),
        });
        if (!entry.hadRecentInput) {
          perfState.cls += entry.value;
          perfState.accumulatedLayoutShift += entry.value;
        }
      }
      perfState.sessionWindowCls = recomputeSessionWindowCls(perfState.layoutShifts);
    });
    observe({ type: "paint", buffered: true }, (entries) => {
      for (const entry of entries) {
        perfState.paints.push({
          name: entry.name,
          startTime: entry.startTime,
        });
      }
    });
    observe({ type: "longtask", buffered: true }, (entries) => {
      for (const entry of entries) {
        perfState.longTasks.push({
          name: entry.name,
          startTime: entry.startTime,
          duration: entry.duration,
        });
      }
    });

    if (typeof WebAssembly !== "undefined") {
      try {
        const OrigMemory = WebAssembly.Memory;
        if (typeof OrigMemory === "function") {
          function TrackedMemory(descriptor) {
            const mem = new OrigMemory(descriptor);
            recordMemory(mem);
            return mem;
          }
          TrackedMemory.prototype = OrigMemory.prototype;
          Object.setPrototypeOf(TrackedMemory, OrigMemory);
          WebAssembly.Memory = TrackedMemory;
        }
      } catch {
        // Leave WebAssembly.Memory untouched if non-configurable.
      }

      const measureBufferBytes = (source) => {
        try {
          if (!source) return null;
          if (source instanceof ArrayBuffer) return source.byteLength;
          if (ArrayBuffer.isView(source)) return source.byteLength;
          return null;
        } catch {
          return null;
        }
      };

      try {
        const origInstantiate = WebAssembly.instantiate;
        if (typeof origInstantiate === "function") {
          WebAssembly.instantiate = function patchedInstantiate(source, imports) {
            const t0 = performance.now();
            const bufferBytes = measureBufferBytes(source);
            const promise = origInstantiate.call(WebAssembly, source, imports);
            if (promise && typeof promise.then === "function") {
              return promise.then((result) => {
                wasmState.instantiations.push({
                  durationMs: performance.now() - t0,
                  isStreaming: false,
                  bufferBytes,
                });
                recordExports(result);
                return result;
              });
            }
            wasmState.instantiations.push({
              durationMs: performance.now() - t0,
              isStreaming: false,
              bufferBytes,
            });
            recordExports(promise);
            return promise;
          };
        }
      } catch {
        // Ignore if non-configurable.
      }

      try {
        const origInstantiateStreaming = WebAssembly.instantiateStreaming;
        if (typeof origInstantiateStreaming === "function") {
          WebAssembly.instantiateStreaming = function patchedInstantiateStreaming(
            source,
            imports,
          ) {
            const t0 = performance.now();
            const promise = origInstantiateStreaming.call(WebAssembly, source, imports);
            if (promise && typeof promise.then === "function") {
              return promise.then((result) => {
                wasmState.instantiations.push({
                  durationMs: performance.now() - t0,
                  isStreaming: true,
                  bufferBytes: null,
                });
                recordExports(result);
                return result;
              });
            }
            wasmState.instantiations.push({
              durationMs: performance.now() - t0,
              isStreaming: true,
              bufferBytes: null,
            });
            recordExports(promise);
            return promise;
          };
        }
      } catch {
        // Ignore if non-configurable.
      }
    }
  });
}

/**
 * Wait for docs host or isolated embed readiness, respecting intercepted empty
 * `compact=true` iframes under `main-only`.
 */
export async function waitForDocsReady(
  page,
  { expectedReadyEmbeds = null, expectMainEmbed = false, timeoutMs = 20000 } = {},
) {
  await page.waitForFunction(
    () =>
      Boolean(
        document.querySelector(".docs-preview-stage .docs-specimen, #embed-stage, main"),
      ),
    undefined,
    { timeout: timeoutMs },
  );
  await page.evaluate(() => document.fonts.ready);

  await page.waitForFunction(
    ({ expectedReady, needMain }) => {
      const isStageReady = (doc) => {
        if (!doc || doc.readyState !== "complete") return false;
        const stage = doc.getElementById("embed-stage");
        return Boolean(stage && stage.childElementCount > 0);
      };

      // Isolated embed document directly in main frame.
      if (document.getElementById("embed-stage")) {
        const selfReady = isStageReady(document);
        if (expectedReady !== null && expectedReady > 0) {
          return selfReady && expectedReady <= 1;
        }
        return selfReady;
      }

      const frames = [...document.querySelectorAll("iframe.docs-embed-frame")];
      if (needMain) {
        const mainIframe = document.querySelector(".docs-preview-stage iframe.docs-embed-frame");
        if (!mainIframe || !isStageReady(mainIframe.contentDocument)) {
          return false;
        }
      }

      if (expectedReady !== null) {
        const readyCount = frames.filter((f) => isStageReady(f.contentDocument)).length;
        return readyCount >= expectedReady;
      }

      // Default: require all non-intercepted, visible embed iframes to finish booting.
      return frames.every((f) => {
        const rect = f.getBoundingClientRect();
        const style = getComputedStyle(f);
        if (
          style.display === "none" ||
          style.visibility === "hidden" ||
          rect.width === 0 ||
          rect.height === 0
        ) {
          return true;
        }
        const doc = f.contentDocument;
        if (!doc) return false;
        const src = f.getAttribute("src") || "";
        const isCompact = /[?&]compact=true(?:&|$)/.test(src);
        // Under main-only, intercepted compact=true iframes stay completely empty.
        if (
          isCompact &&
          doc.readyState === "complete" &&
          !doc.getElementById("embed-stage") &&
          (doc.body?.childElementCount ?? 0) === 0
        ) {
          return true;
        }
        return isStageReady(doc);
      });
    },
    { expectedReady: expectedReadyEmbeds, needMain: expectMainEmbed },
    { timeout: timeoutMs },
  );
}

/**
 * Inspect `.docs-specimen-gallery` and `.docs-specimen-card` on the host
 * document without scrolling or triggering lazy loading.
 */
export async function inspectCompanionGallery(page) {
  return page.evaluate(() => {
    const cardsEls = [...document.querySelectorAll(".docs-specimen-card")];
    if (cardsEls.length === 0) {
      return {
        compactTotalCards: 0,
        compactMountedIframes: 0,
        compactReadyEmbeds: 0,
        compactDeferredPlaceholders: 0,
        compactInterceptedEmbeds: 0,
        galleryMode: "none",
        cards: [],
      };
    }

    let compactMountedIframes = 0;
    let compactReadyEmbeds = 0;
    let compactDeferredPlaceholders = 0;
    let compactInterceptedEmbeds = 0;

    const cards = cardsEls.map((card, index) => {
      const rect = card.getBoundingClientRect();
      const slot = card.querySelector("[data-embed-state]");
      const embedState =
        card.getAttribute("data-embed-state") || slot?.getAttribute("data-embed-state") || null;
      const placeholder = card.querySelector(".docs-embed-placeholder");
      const deferred = embedState === "deferred" || Boolean(placeholder);
      if (deferred) compactDeferredPlaceholders += 1;

      const iframe = card.querySelector("iframe.docs-embed-frame");
      const mounted = Boolean(iframe);
      let ready = false;
      let intercepted = false;
      if (mounted) {
        compactMountedIframes += 1;
        let doc = null;
        try {
          doc = iframe.contentDocument;
        } catch {
          doc = null;
        }
        if (doc && doc.readyState === "complete") {
          const stage = doc.getElementById("embed-stage");
          if (stage && stage.childElementCount > 0) {
            ready = true;
            compactReadyEmbeds += 1;
          } else if (!stage && (doc.body?.childElementCount ?? 0) === 0) {
            intercepted = true;
            compactInterceptedEmbeds += 1;
          }
        }
      }

      const variant =
        card.getAttribute("data-embed-variant") ||
        card.getAttribute("data-variant") ||
        card.querySelector("[data-embed-variant]")?.getAttribute("data-embed-variant") ||
        card.querySelector("[data-variant]")?.getAttribute("data-variant") ||
        null;

      return {
        index,
        variant,
        embedState,
        deferred,
        mounted,
        ready,
        intercepted,
        hasActivateButton: Boolean(card.querySelector(".docs-embed-activate")),
        top: rect.top,
        bottom: rect.bottom,
        height: rect.height,
      };
    });

    const compactTotalCards = cards.length;
    let galleryMode = "none";
    if (compactInterceptedEmbeds > 0 && compactReadyEmbeds === 0) {
      galleryMode = "main-only-intercepted";
    } else if (compactDeferredPlaceholders > 0) {
      galleryMode = "deferred";
    } else if (compactTotalCards > 0 && compactMountedIframes > 0) {
      galleryMode = "eager";
    }

    return {
      compactTotalCards,
      compactMountedIframes,
      compactReadyEmbeds,
      compactDeferredPlaceholders,
      compactInterceptedEmbeds,
      galleryMode,
      cards,
    };
  });
}

function isTimeoutError(err) {
  const msg = err?.message ?? String(err);
  return err?.name === "TimeoutError" || /timeout|timed out/i.test(msg);
}

async function diagnosePrimaryControl(scope, primaryRootSelector, primaryControlSelector) {
  if (!scope) {
    return {
      controlPresent: false,
      controlVisible: false,
      controlEnabled: false,
      controlActionable: false,
    };
  }
  try {
    return await scope.evaluate(
      ({ rootSel, ctrlSel }) => {
        const root = document.querySelector(rootSel);
        const el = document.querySelector(ctrlSel);
        if (!el) {
          return {
            controlPresent: false,
            controlVisible: false,
            controlEnabled: false,
            controlActionable: false,
          };
        }
        const style = getComputedStyle(el);
        const rect = el.getBoundingClientRect();
        const rootOk = Boolean(root) && (() => {
          const rr = root.getBoundingClientRect();
          const rs = getComputedStyle(root);
          return rr.width > 0 && rr.height > 0 && rs.display !== "none" && rs.visibility !== "hidden";
        })();
        const controlVisible =
          rootOk &&
          rect.width > 0 &&
          rect.height > 0 &&
          style.display !== "none" &&
          style.visibility !== "hidden";
        const controlEnabled =
          !el.disabled &&
          el.getAttribute("aria-disabled") !== "true" &&
          !el.closest("[inert]");
        const hasHiddenAncestor = Boolean(el.closest("[hidden], [inert]"));
        let controlActionable = style.pointerEvents !== "none" && !hasHiddenAncestor;
        if (controlActionable && controlVisible) {
          const cx = rect.left + rect.width / 2;
          const cy = rect.top + rect.height / 2;
          if (cx >= 0 && cy >= 0 && cx < window.innerWidth && cy < window.innerHeight) {
            const hit = document.elementFromPoint(cx, cy);
            controlActionable = Boolean(
              hit && (hit === el || el.contains(hit) || hit.contains(el)),
            );
          }
        }
        return {
          controlPresent: true,
          controlVisible,
          controlEnabled,
          controlActionable,
        };
      },
      { rootSel: primaryRootSelector, ctrlSel: primaryControlSelector },
    );
  } catch {
    return {
      controlPresent: false,
      controlVisible: false,
      controlEnabled: false,
      controlActionable: false,
    };
  }
}

/**
 * Wait for the primary interactive control (and optional host control / main
 * embed) WITHOUT waiting for companion gallery (`compact=true`) iframes.
 * Implements `readinessVersion: "2.0"`.
 */
export async function waitForPrimaryControlReady(
  page,
  {
    workload = null,
    condition = null,
    navStartMs = Date.now(),
    expectMainEmbed = false,
    primaryRootSelector,
    primaryControlSelector,
    hostControlSelector = null,
    probeResponse = null,
    timeoutMs = 20000,
    throwOnFailure = false,
  } = {},
) {
  const deadline = Date.now() + timeoutMs;
  const remainingMs = () => Math.max(250, deadline - Date.now());
  let scope = null;

  const failClosed = async (failureReason, timedOut) => {
    const diag = await diagnosePrimaryControl(scope, primaryRootSelector, primaryControlSelector);
    const failedResult = {
      version: "2.0",
      ready: false,
      timedOut: Boolean(timedOut),
      workload,
      condition,
      controlSelector: primaryControlSelector,
      hostControlSelector,
      controlPresent: diag.controlPresent,
      controlVisible: diag.controlVisible,
      controlEnabled: diag.controlEnabled,
      controlActionable: diag.controlActionable,
      controlResponded: typeof probeResponse === "function" ? false : null,
      primaryControlReadyMs: null,
      primaryControlResponseMs: null,
      responseDetail: null,
      failureReason,
      scope: null,
      preScrollMemory: null,
      preScrollSnapshot: null,
    };
    if (throwOnFailure) {
      const err = new Error(failureReason);
      err.readiness = failedResult;
      throw err;
    }
    return failedResult;
  };

  try {
    // 1. Wait for host shell and fonts.
    await page.waitForFunction(
      () =>
        Boolean(
          document.querySelector(".docs-preview-stage .docs-specimen, #embed-stage, main"),
        ),
      undefined,
      { timeout: remainingMs() },
    );
    await page.evaluate(() => document.fonts.ready);

    // 2. If hostControlSelector is provided, wait for it to be visible and enabled.
    if (hostControlSelector) {
      await page.waitForFunction(
        (sel) => {
          const el = document.querySelector(sel);
          if (!el) return false;
          const style = getComputedStyle(el);
          const rect = el.getBoundingClientRect();
          if (
            rect.width <= 0 ||
            rect.height <= 0 ||
            style.display === "none" ||
            style.visibility === "hidden"
          ) {
            return false;
          }
          if (el.disabled || el.getAttribute("aria-disabled") === "true" || el.closest("[inert]")) {
            return false;
          }
          return true;
        },
        hostControlSelector,
        { timeout: remainingMs() },
      );
    }

    // 3. Wait for main embed iframe (never companion iframes!) when expected.
    if (expectMainEmbed) {
      await page.waitForFunction(
        () => {
          const mainIframe = document.querySelector(".docs-preview-stage iframe.docs-embed-frame");
          if (!mainIframe) return false;
          let doc = null;
          try {
            doc = mainIframe.contentDocument;
          } catch {
            return false;
          }
          if (!doc || doc.readyState !== "complete") return false;
          const stage = doc.getElementById("embed-stage");
          return Boolean(stage && stage.childElementCount > 0);
        },
        undefined,
        { timeout: remainingMs() },
      );
      scope = await getMainEmbedFrame(page);
      if (!scope) {
        return await failClosed("Main embed frame could not be resolved", true);
      }
    } else {
      scope = page.mainFrame();
    }

    // 4. Inside scope, poll until primary root is mounted & visible and primary
    //    control is present, visible, enabled, and actionable (without scrolling).
    await scope.waitForFunction(
      ({ rootSel, ctrlSel }) => {
        const root = document.querySelector(rootSel);
        if (!root) return false;
        const rr = root.getBoundingClientRect();
        const rs = getComputedStyle(root);
        if (rr.width <= 0 || rr.height <= 0 || rs.display === "none" || rs.visibility === "hidden") {
          return false;
        }
        const el = document.querySelector(ctrlSel);
        if (!el) return false;
        const rect = el.getBoundingClientRect();
        const style = getComputedStyle(el);
        if (
          rect.width <= 0 ||
          rect.height <= 0 ||
          style.display === "none" ||
          style.visibility === "hidden"
        ) {
          return false;
        }
        if (el.disabled || el.getAttribute("aria-disabled") === "true" || el.closest("[inert]")) {
          return false;
        }
        if (style.pointerEvents === "none" || el.closest("[hidden]")) {
          return false;
        }
        const cx = rect.left + rect.width / 2;
        const cy = rect.top + rect.height / 2;
        if (cx >= 0 && cy >= 0 && cx < window.innerWidth && cy < window.innerHeight) {
          const hit = document.elementFromPoint(cx, cy);
          if (!hit || !(hit === el || el.contains(hit) || hit.contains(el))) {
            return false;
          }
        }
        return true;
      },
      { rootSel: primaryRootSelector, ctrlSel: primaryControlSelector },
      { timeout: remainingMs() },
    );

    // 5. Record readiness time immediately.
    const primaryControlReadyMs = Date.now() - navStartMs;

    // 6. Capture consistent PRE-SCROLL state before any scrolling or response clicks.
    const preScrollMemory = await collectMemorySnapshot(page);
    const preScrollCompanions = await inspectCompanionGallery(page);
    const preScrollSnapshot = {
      readyEmbedFrames: preScrollMemory.totals.readyEmbedFrames,
      mainEmbedReady: expectMainEmbed ? Boolean(scope) : true,
      ...preScrollCompanions,
      totalWasmBytes: preScrollMemory.totals.totalWasmBytes,
      hostWasmBytes: preScrollMemory.totals.hostWasmBytes,
      mainEmbedWasmBytes: preScrollMemory.totals.mainEmbedWasmBytes,
      compactEmbedWasmBytes: preScrollMemory.totals.compactEmbedWasmBytes,
      totalJsHeapBytes: preScrollMemory.totals.totalJsHeapBytes,
      totalDomNodes: preScrollMemory.totals.totalDomNodes,
    };

    // 7-8. Optional response probe.
    let controlResponded = null;
    let primaryControlResponseMs = null;
    let responseDetail = null;
    let ready = true;
    let failureReason = null;

    if (typeof probeResponse === "function") {
      const respStart = Date.now();
      const resp = await probeResponse(scope, page);
      primaryControlResponseMs = Date.now() - respStart;
      controlResponded = typeof resp === "boolean" ? resp : Boolean(resp?.responded);
      responseDetail = typeof resp === "object" && resp !== null ? (resp.detail ?? null) : null;
      if (!controlResponded) {
        ready = false;
        failureReason =
          (typeof resp === "object" && resp?.reason) ||
          "Primary control did not respond to probe";
      }
    }

    const result = {
      version: "2.0",
      ready,
      timedOut: false,
      workload,
      condition,
      controlSelector: primaryControlSelector,
      hostControlSelector,
      controlPresent: true,
      controlVisible: true,
      controlEnabled: true,
      controlActionable: true,
      controlResponded,
      primaryControlReadyMs,
      primaryControlResponseMs,
      responseDetail,
      failureReason,
      scope,
      preScrollMemory,
      preScrollSnapshot,
    };

    if (!ready && throwOnFailure) {
      const err = new Error(failureReason);
      err.readiness = result;
      throw err;
    }
    return result;
  } catch (err) {
    if (err?.readiness) throw err;
    const timedOut = isTimeoutError(err);
    return await failClosed(err?.message ?? String(err), timedOut);
  }
}

/**
 * Verify companion gallery cards AFTER primary measurements and scrolling.
 * Never masks broken IntersectionObserver auto-activation by clicking `.docs-embed-activate`
 * during the scroll loop.
 */
export async function verifyPostScrollCompanions(
  page,
  {
    workload = null,
    profile = null,
    condition = null,
    visit = 0,
    preScrollSnapshot = null,
    checkSettingsBeforeLoad = false,
    checkKeyboardActivate = false,
    checkReturnVisit = true,
    perCardTimeoutMs = 12000,
  } = {},
) {
  const currentCompanions = await inspectCompanionGallery(page);
  const initial = preScrollSnapshot ?? currentCompanions;
  const expectedCompanionCount = initial.compactTotalCards ?? currentCompanions.compactTotalCards;
  const preScrollReadyCompanions = initial.compactReadyEmbeds ?? 0;
  const preScrollDeferredPlaceholders = initial.compactDeferredPlaceholders ?? 0;

  if (currentCompanions.compactTotalCards === 0 && expectedCompanionCount === 0) {
    return {
      workload,
      profile,
      condition,
      visit,
      expectedCompanionCount: 0,
      preScrollReadyCompanions: 0,
      preScrollDeferredPlaceholders: 0,
      postScrollReadyCompanions: 0,
      brokenCompanions: [],
      settingsBeforeLoadVerified: null,
      keyboardActivateVerified: null,
      returnVisitRetained: null,
      clsAfterScroll: null,
      postScrollMemory: null,
      passed: true,
      skipped: true,
      failureReason: null,
    };
  }

  if (condition === "main-only") {
    const postScrollMemory = await collectMemorySnapshot(page);
    const passed = preScrollReadyCompanions === 0 && currentCompanions.compactReadyEmbeds === 0;
    return {
      workload,
      profile,
      condition,
      visit,
      expectedCompanionCount,
      preScrollReadyCompanions,
      preScrollDeferredPlaceholders,
      postScrollReadyCompanions: currentCompanions.compactReadyEmbeds,
      brokenCompanions: [],
      settingsBeforeLoadVerified: null,
      keyboardActivateVerified: null,
      returnVisitRetained: null,
      clsAfterScroll: null,
      postScrollMemory,
      passed,
      skipped: false,
      failureReason: passed ? null : "main-only had ready companion embeds before scroll",
    };
  }

  let settingsBeforeLoadVerified = null;
  let keyboardActivateVerified = null;
  let returnVisitRetained = null;
  const brokenCompanions = [];

  // Optional: toggle host theme BEFORE scrolling deferred cards into view.
  let targetMode = null;
  const themeBtn = page.locator('button[aria-label^="Preview theme:"]').first();
  if (checkSettingsBeforeLoad && preScrollDeferredPlaceholders > 0) {
    if ((await themeBtn.count().catch(() => 0)) > 0) {
      await themeBtn.click().catch(() => {});
      await page.waitForTimeout(80);
      const labelAfter = (await themeBtn.getAttribute("aria-label").catch(() => "")) || "";
      if (/dark/i.test(labelAfter)) targetMode = "dark";
      else if (/light/i.test(labelAfter)) targetMode = "light";
      else settingsBeforeLoadVerified = false;
    } else {
      settingsBeforeLoadVerified = false;
    }
  }

  // Optional: verify real Tab focus retention into the first deferred card
  // (including automatic IntersectionObserver mount that removes `.docs-embed-activate`).
  let keyboardActivatedIndex = -1;
  let keyboardActivateDetail = null;
  if (checkKeyboardActivate && preScrollDeferredPlaceholders > 0) {
    const firstActivate = page.locator(".docs-specimen-card .docs-embed-activate").first();
    if ((await firstActivate.count().catch(() => 0)) > 0) {
      const setup = await page
        .evaluate(() => {
          const btn = document.querySelector(".docs-specimen-card .docs-embed-activate");
          if (!btn) return { ok: false, reason: "activate button missing" };
          const card = btn.closest(".docs-specimen-card");
          const cardIdx = card
            ? [...document.querySelectorAll(".docs-specimen-card")].indexOf(card)
            : -1;
          const focusableSel =
            'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), iframe, [tabindex]:not([tabindex="-1"])';
          const isFocusableVisible = (el) => {
            if (!el || el.closest("[inert], [hidden]")) return false;
            const st = getComputedStyle(el);
            if (st.display === "none" || st.visibility === "hidden") return false;
            const r = el.getBoundingClientRect();
            return r.width > 0 && r.height > 0;
          };
          const focusables = [...document.querySelectorAll(focusableSel)].filter(isFocusableVisible);
          const btnIdx = focusables.indexOf(btn);
          const prevEl = btnIdx > 0 ? focusables[btnIdx - 1] : null;
          if (!prevEl) {
            return {
              ok: false,
              cardIdx,
              reason: "no preceding focusable element before deferred .docs-embed-activate button",
            };
          }
          prevEl.focus({ preventScroll: false });
          return {
            ok: document.activeElement === prevEl,
            cardIdx,
            prevTag: prevEl.tagName.toLowerCase(),
            prevId: prevEl.id || null,
            prevLabel: prevEl.getAttribute("aria-label") || prevEl.textContent?.trim().slice(0, 40) || null,
          };
        })
        .catch((err) => ({ ok: false, reason: err?.message ?? String(err) }));

      if (!setup.ok || setup.cardIdx < 0) {
        keyboardActivateVerified = false;
        keyboardActivateDetail = {
          method: "real-tab",
          cardIndex: setup.cardIdx ?? -1,
          tabSteps: 0,
          autoActivated: false,
          explicitEnterUsed: false,
          activateButtonRemoved: false,
          iframeMounted: false,
          iframeReady: false,
          focusInsideCard: false,
          focusNotBody: false,
          reason: setup.reason || "could not focus element preceding deferred card",
        };
      } else {
        // Step with real Tab presses (traversing intermediate controls/main iframe
        // just like a keyboard user) until focus enters the deferred card or
        // scrolling triggers automatic activation that removes `.docs-embed-activate`.
        const maxTabSteps = 40;
        let tabSteps = 0;
        let afterTab = null;
        let sawFocusInCard = false;
        for (let step = 0; step < maxTabSteps; step += 1) {
          await page.keyboard.press("Tab").catch(() => {});
          tabSteps += 1;
          await page.waitForTimeout(40);
          afterTab = await page
            .evaluate((idx) => {
              const card = document.querySelectorAll(".docs-specimen-card")[idx];
              const btn = card?.querySelector(".docs-embed-activate") ?? null;
              const active = document.activeElement;
              const iframe = card?.querySelector("iframe.docs-embed-frame") ?? null;
              return {
                activateButtonPresent: Boolean(btn),
                activeTag: active?.tagName?.toLowerCase() ?? null,
                activeId: active?.id || null,
                activeClass:
                  typeof active?.className === "string" ? active.className.slice(0, 80) : null,
                activeIsBtn: Boolean(btn && active === btn),
                activeInsideCard: Boolean(card && active && card.contains(active)),
                activeNotBody: Boolean(
                  active && active !== document.body && active !== document.documentElement,
                ),
                iframeMounted: Boolean(iframe),
                embedState:
                  card?.getAttribute("data-embed-state") ||
                  card?.querySelector("[data-embed-state]")?.getAttribute("data-embed-state") ||
                  null,
              };
            }, setup.cardIdx)
            .catch(() => null);
          if (!afterTab) break;
          if (afterTab.activeIsBtn || afterTab.activeInsideCard) {
            sawFocusInCard = true;
            break;
          }
          if (!afterTab.activeNotBody) break;
          if (
            (!afterTab.activateButtonPresent || afterTab.iframeMounted) &&
            sawFocusInCard
          ) {
            break;
          }
        }
        // Wait up to 600ms (without pressing Enter!) so smooth-scrolling Tab
        // has a chance to trigger automatic IntersectionObserver activation.
        // Only fall back to explicit Enter if the card stays deferred.
        const autoWaitDeadline = Date.now() + 600;
        let settledAfterTab = afterTab;
        while (
          settledAfterTab &&
          settledAfterTab.activateButtonPresent &&
          !settledAfterTab.iframeMounted &&
          Date.now() < autoWaitDeadline
        ) {
          await page.waitForTimeout(50);
          settledAfterTab = await page
            .evaluate((idx) => {
              const card = document.querySelectorAll(".docs-specimen-card")[idx];
              const btn = card?.querySelector(".docs-embed-activate") ?? null;
              const active = document.activeElement;
              const iframe = card?.querySelector("iframe.docs-embed-frame") ?? null;
              return {
                activateButtonPresent: Boolean(btn),
                activeTag: active?.tagName?.toLowerCase() ?? null,
                activeId: active?.id || null,
                activeClass:
                  typeof active?.className === "string" ? active.className.slice(0, 80) : null,
                activeIsBtn: Boolean(btn && active === btn),
                activeInsideCard: Boolean(card && active && card.contains(active)),
                activeNotBody: Boolean(
                  active && active !== document.body && active !== document.documentElement,
                ),
                iframeMounted: Boolean(iframe),
                embedState:
                  card?.getAttribute("data-embed-state") ||
                  card?.querySelector("[data-embed-state]")?.getAttribute("data-embed-state") ||
                  null,
              };
            }, setup.cardIdx)
            .catch(() => settledAfterTab);
        }
        afterTab = settledAfterTab ?? afterTab;

        let autoActivated = false;
        let explicitEnterUsed = false;

        if (afterTab?.activateButtonPresent && afterTab.activeIsBtn) {
          // Real Tab landed on the button without auto-mounting yet; press Enter to test explicit activation.
          explicitEnterUsed = true;
          await page.keyboard.press("Enter").catch(() => {});
        } else if (afterTab?.iframeMounted || !afterTab?.activateButtonPresent) {
          autoActivated = true;
        }

        // Wait for iframe mount & readiness if auto-activated or explicitly activated.
        const shouldWaitForBoot = autoActivated || explicitEnterUsed;
        const bootOk = shouldWaitForBoot
          ? await page
              .waitForFunction(
                (idx) => {
                  const card = document.querySelectorAll(".docs-specimen-card")[idx];
                  if (!card) return false;
                  const iframe = card.querySelector("iframe.docs-embed-frame");
                  if (!iframe) return false;
                  let doc = null;
                  try {
                    doc = iframe.contentDocument;
                  } catch {
                    return false;
                  }
                  if (!doc || doc.readyState !== "complete") return false;
                  const stage = doc.getElementById("embed-stage");
                  return Boolean(stage && stage.childElementCount > 0);
                },
                setup.cardIdx,
                { timeout: perCardTimeoutMs },
              )
              .then(() => true)
              .catch(() => false)
          : false;

        await page.waitForTimeout(80);

        const finalState = await page
          .evaluate((idx) => {
            const card = document.querySelectorAll(".docs-specimen-card")[idx];
            const active = document.activeElement;
            const btn = card?.querySelector(".docs-embed-activate") ?? null;
            const iframe = card?.querySelector("iframe.docs-embed-frame") ?? null;
            return {
              activateButtonRemoved: !btn,
              iframeMounted: Boolean(iframe),
              finalActiveTag: active?.tagName?.toLowerCase() ?? null,
              finalActiveId: active?.id || null,
              finalActiveClass:
                typeof active?.className === "string" ? active.className.slice(0, 80) : null,
              focusInsideCard: Boolean(card && active && card.contains(active)),
              focusNotBody: Boolean(
                active && active !== document.body && active !== document.documentElement,
              ),
              embedState:
                card?.getAttribute("data-embed-state") ||
                card?.querySelector("[data-embed-state]")?.getAttribute("data-embed-state") ||
                null,
            };
          }, setup.cardIdx)
          .catch(() => ({
            activateButtonRemoved: false,
            iframeMounted: false,
            finalActiveTag: null,
            finalActiveId: null,
            finalActiveClass: null,
            focusInsideCard: false,
            focusNotBody: false,
            embedState: null,
          }));

        let reason = null;
        if (!shouldWaitForBoot) {
          reason = `real Tab did not reach deferred activate button within ${tabSteps} steps (active=${afterTab?.activeTag ?? "unknown"})`;
        } else if (!bootOk) {
          reason = "deferred card iframe did not finish booting after keyboard Tab/Enter activation";
        } else if (!finalState.focusNotBody) {
          reason = autoActivated
            ? "focus dropped to document.body when Tab triggered automatic deferred-card activation"
            : "focus dropped to document.body after Enter activation";
        } else if (!finalState.focusInsideCard) {
          reason = `focus left activated card (finalActive=${finalState.finalActiveTag ?? "null"}#${finalState.finalActiveId ?? ""})`;
        }

        keyboardActivateDetail = {
          method: "real-tab",
          cardIndex: setup.cardIdx,
          precedingControl: { tag: setup.prevTag, id: setup.prevId, label: setup.prevLabel },
          tabSteps,
          autoActivated,
          explicitEnterUsed,
          activateButtonRemoved: finalState.activateButtonRemoved,
          iframeMounted: finalState.iframeMounted,
          iframeReady: bootOk,
          immediateActiveTag: afterTab?.activeTag ?? null,
          immediateActiveInsideCard: afterTab?.activeInsideCard ?? false,
          finalActiveTag: finalState.finalActiveTag,
          finalActiveId: finalState.finalActiveId,
          finalActiveClass: finalState.finalActiveClass,
          focusInsideCard: finalState.focusInsideCard,
          focusNotBody: finalState.focusNotBody,
          reason,
        };
        keyboardActivateVerified = Boolean(
          shouldWaitForBoot && bootOk && finalState.focusNotBody && finalState.focusInsideCard,
        );
        if (bootOk) keyboardActivatedIndex = setup.cardIdx;
      }
    } else {
      keyboardActivateVerified = false;
      keyboardActivateDetail = {
        method: "real-tab",
        cardIndex: -1,
        autoActivated: false,
        explicitEnterUsed: false,
        activateButtonRemoved: false,
        iframeMounted: false,
        iframeReady: false,
        focusInsideCard: false,
        focusNotBody: false,
        reason: "no .docs-embed-activate button found in deferred gallery",
      };
    }
  }

  // Scroll every companion card into view and verify boot (no activate clicks).
  for (let i = 0; i < expectedCompanionCount; i++) {
    const cardMeta = await page
      .evaluate((idx) => {
        const card = document.querySelectorAll(".docs-specimen-card")[idx];
        if (!card) return { exists: false, variant: null };
        card.scrollIntoView({ block: "center", behavior: "instant" });
        const variant =
          card.getAttribute("data-embed-variant") ||
          card.getAttribute("data-variant") ||
          card.querySelector("[data-embed-variant]")?.getAttribute("data-embed-variant") ||
          card.querySelector("[data-variant]")?.getAttribute("data-variant") ||
          null;
        return { exists: true, variant };
      }, i)
      .catch(() => ({ exists: false, variant: null }));

    if (!cardMeta.exists) {
      brokenCompanions.push({ index: i, variant: null, reason: "card missing" });
      continue;
    }

    const booted = await page
      .waitForFunction(
        (idx) => {
          const card = document.querySelectorAll(".docs-specimen-card")[idx];
          if (!card) return false;
          const iframe = card.querySelector("iframe.docs-embed-frame");
          if (!iframe) return false;
          const doc = iframe.contentDocument;
          if (!doc || doc.readyState !== "complete") return false;
          const stage = doc.getElementById("embed-stage");
          return Boolean(stage && stage.childElementCount > 0);
        },
        i,
        { timeout: Math.min(perCardTimeoutMs, 2000) },
      )
      .then(() => true)
      .catch(() => false);

    if (!booted) {
      const stillHasActivate = await page
        .evaluate((idx) => {
          const card = document.querySelectorAll(".docs-specimen-card")[idx];
          return Boolean(card && card.querySelector(".docs-embed-activate"));
        }, i)
        .catch(() => false);
      if (stillHasActivate) {
        brokenCompanions.push({
          index: i,
          variant: cardMeta.variant,
          reason: "deferred placeholder did not auto-activate via IntersectionObserver within 2000ms",
        });
        continue;
      }
      const bootedLate = await page
        .waitForFunction(
          (idx) => {
            const card = document.querySelectorAll(".docs-specimen-card")[idx];
            if (!card) return false;
            const iframe = card.querySelector("iframe.docs-embed-frame");
            if (!iframe) return false;
            const doc = iframe.contentDocument;
            if (!doc || doc.readyState !== "complete") return false;
            const stage = doc.getElementById("embed-stage");
            return Boolean(stage && stage.childElementCount > 0);
          },
          i,
          { timeout: Math.max(500, perCardTimeoutMs - 2000) },
        )
        .then(() => true)
        .catch(() => false);
      if (!bootedLate) {
        brokenCompanions.push({
          index: i,
          variant: cardMeta.variant,
          reason: `companion iframe did not finish booting within ${perCardTimeoutMs}ms`,
        });
      }
    }
  }

  // Verify pre-load theme change propagated into newly booted companion iframe(s).
  if (checkSettingsBeforeLoad && preScrollDeferredPlaceholders > 0 && targetMode) {
    const checkIndex =
      expectedCompanionCount >= 2 && keyboardActivatedIndex === 0
        ? expectedCompanionCount - 1
        : expectedCompanionCount - 1;
    const actualMode = await page
      .evaluate((idx) => {
        const card = document.querySelectorAll(".docs-specimen-card")[idx];
        const iframe = card?.querySelector("iframe.docs-embed-frame");
        return iframe?.contentDocument?.documentElement?.getAttribute("data-mode") ?? null;
      }, checkIndex)
      .catch(() => null);
    settingsBeforeLoadVerified = actualMode === targetMode;

    // Restore host theme back to "auto".
    for (let c = 0; c < 3; c++) {
      const label = (await themeBtn.getAttribute("aria-label").catch(() => "")) || "";
      if (/auto/i.test(label)) break;
      await themeBtn.click().catch(() => {});
      await page.waitForTimeout(60);
    }
  }

  // Return-visit retention check.
  if (checkReturnVisit) {
    await page.evaluate(() => window.scrollTo({ top: 0, behavior: "instant" })).catch(() => {});
    await page.waitForTimeout(120);
    await page
      .evaluate(() => {
        const cards = document.querySelectorAll(".docs-specimen-card");
        const last = cards[cards.length - 1];
        if (last) last.scrollIntoView({ block: "center", behavior: "instant" });
      })
      .catch(() => {});
    await page.waitForTimeout(120);
    await page.evaluate(() => window.scrollTo({ top: 0, behavior: "instant" })).catch(() => {});
    const afterReturn = await inspectCompanionGallery(page);
    returnVisitRetained = afterReturn.compactReadyEmbeds === expectedCompanionCount;
  }

  const finalGallery = await inspectCompanionGallery(page);
  const postScrollReadyCompanions = finalGallery.compactReadyEmbeds;
  const postScrollMemory = await collectMemorySnapshot(page);
  const layoutShiftAfter = await page
    .evaluate(() => {
      const pe = window.__perfEvents;
      const accum =
        typeof pe?.accumulatedLayoutShift === "number"
          ? pe.accumulatedLayoutShift
          : typeof pe?.cls === "number"
            ? pe.cls
            : null;
      const sessionCls =
        typeof pe?.sessionWindowCls === "number" ? pe.sessionWindowCls : null;
      return { accum, sessionCls };
    })
    .catch(() => ({ accum: null, sessionCls: null }));
  const clsAfterScroll = layoutShiftAfter.accum;
  const accumulatedLayoutShiftAfterScroll = layoutShiftAfter.accum;
  const sessionWindowClsAfterScroll = layoutShiftAfter.sessionCls;

  const passed =
    brokenCompanions.length === 0 &&
    postScrollReadyCompanions === expectedCompanionCount &&
    settingsBeforeLoadVerified !== false &&
    keyboardActivateVerified !== false &&
    returnVisitRetained !== false;

  const reasons = [];
  if (brokenCompanions.length > 0) {
    reasons.push(`${brokenCompanions.length} broken companion card(s)`);
  }
  if (postScrollReadyCompanions !== expectedCompanionCount) {
    reasons.push(
      `expected ${expectedCompanionCount} ready companion embeds, got ${postScrollReadyCompanions}`,
    );
  }
  if (settingsBeforeLoadVerified === false) {
    reasons.push("settings-before-load theme did not propagate to deferred companion embed");
  }
  if (keyboardActivateVerified === false) {
    reasons.push(
      keyboardActivateDetail?.reason || "keyboard Tab/Enter activation failed or lost focus",
    );
  }
  if (returnVisitRetained === false) {
    reasons.push("return-visit scroll did not retain all ready companion embeds");
  }

  return {
    workload,
    profile,
    condition,
    visit,
    expectedCompanionCount,
    preScrollReadyCompanions,
    preScrollDeferredPlaceholders,
    postScrollReadyCompanions,
    brokenCompanions,
    settingsBeforeLoadVerified,
    keyboardActivateVerified,
    keyboardActivateDetail,
    returnVisitRetained,
    clsAfterScroll,
    accumulatedLayoutShiftAfterScroll,
    sessionWindowClsAfterScroll,
    postScrollMemory,
    passed,
    skipped: false,
    failureReason: reasons.length > 0 ? reasons.join("; ") : null,
  };
}

/**
 * Find the Playwright Frame for the primary `.docs-preview-stage iframe.docs-embed-frame`.
 */
export async function getMainEmbedFrame(page) {
  const handle = await page
    .locator(".docs-preview-stage iframe.docs-embed-frame")
    .first()
    .elementHandle()
    .catch(() => null);
  if (!handle) return null;
  return handle.contentFrame().catch(() => null);
}

/**
 * Snapshot per-frame and aggregate Wasm memory, JS heap, DOM node counts,
 * canvases, WebGL canvas hints, and morph SVGs without creating new GL contexts.
 */
export async function collectMemorySnapshot(page) {
  const mainFrame = page.mainFrame();
  const mainUrl = mainFrame.url();
  let mainIsDocs = false;
  try {
    const parsedMain = new URL(mainUrl);
    mainIsDocs = !parsedMain.pathname.includes("/embed/") && !parsedMain.searchParams.has("only");
  } catch {
    mainIsDocs = false;
  }

  const frames = [];
  for (const frame of page.frames()) {
    try {
      const url = frame.url();
      const isMain = frame === mainFrame;
      let pathname = "";
      let searchParams = new URLSearchParams();
      try {
        const parsed = new URL(url);
        pathname = parsed.pathname;
        searchParams = parsed.searchParams;
      } catch {
        // about:blank or opaque frame.
      }
      const isEmbedUrl = pathname.includes("/embed/");
      const isCompact = searchParams.get("compact") === "true";
      const isGalleryIsolated = isMain && searchParams.has("only");

      const metrics = await frame.evaluate(() => {
        const body = document.body;
        const stage = document.getElementById("embed-stage");
        const hasEmbedStage = Boolean(stage);
        const embedStageChildren = stage ? stage.childElementCount : 0;
        const bodyChildren = body ? body.childElementCount : 0;
        const domNodes = document.querySelectorAll("*").length;
        const canvasEls = [...document.querySelectorAll("canvas")];
        const canvases = canvasEls.length;
        const webglCanvases = canvasEls.filter((canvas) => {
          if (canvas.dataset?.renderer === "webgl") return true;
          const slot = canvas.getAttribute("data-slot") || "";
          if (slot.includes("sculpture")) return true;
          return Boolean(canvas.closest('[data-renderer="webgl"]'));
        }).length;
        const morphSvgs = document.querySelectorAll("svg.v-morph").length;

        const jsHeapBytes =
          typeof performance.memory?.usedJSHeapSize === "number" &&
          Number.isFinite(performance.memory.usedJSHeapSize)
            ? performance.memory.usedJSHeapSize
            : null;

        let wasmBytes = 0;
        let liveWasmMemories = 0;
        const seenMems = new Set();
        const seenBuffers = new Set();
        const rawRefs = window.__perfWasm?.memories;
        if (Array.isArray(rawRefs)) {
          for (const ref of rawRefs) {
            let mem = null;
            try {
              mem = ref && typeof ref.deref === "function" ? ref.deref() : null;
            } catch {
              mem = null;
            }
            if (!mem || seenMems.has(mem)) continue;
            seenMems.add(mem);
            try {
              const buf = mem.buffer;
              if (buf && !seenBuffers.has(buf)) {
                seenBuffers.add(buf);
                wasmBytes += buf.byteLength;
              }
              liveWasmMemories += 1;
            } catch {
              // Detached memory buffer.
            }
          }
        }

        const instantiations = Array.isArray(window.__perfWasm?.instantiations)
          ? window.__perfWasm.instantiations.length
          : 0;

        return {
          hasEmbedStage,
          embedStageChildren,
          bodyChildren,
          domNodes,
          canvases,
          webglCanvases,
          morphSvgs,
          jsHeapBytes,
          wasmBytes,
          liveWasmMemories,
          instantiations,
        };
      });

      let role = "other";
      if (!isMain && metrics.bodyChildren === 0 && !metrics.hasEmbedStage) {
        role = "empty-intercepted";
      } else if (isMain && (isEmbedUrl || isGalleryIsolated)) {
        role = "isolated";
      } else if (isMain) {
        role = "host";
      } else if (isEmbedUrl && isCompact && mainIsDocs) {
        role = "compact-embed";
      } else if (isEmbedUrl) {
        role = "main-embed";
      }

      frames.push({
        url,
        role,
        isMain,
        ready: metrics.hasEmbedStage ? metrics.embedStageChildren > 0 : metrics.bodyChildren > 0,
        ...metrics,
      });
    } catch {
      // Skip detached or inaccessible frames safely.
    }
  }

  let readyEmbedFrames = 0;
  let hostWasmBytes = 0;
  let mainEmbedWasmBytes = 0;
  let compactEmbedWasmBytes = 0;
  let totalWasmBytes = 0;
  let totalJsHeapBytes = 0;
  let anyJsHeap = false;
  let totalDomNodes = 0;
  let totalCanvases = 0;
  let totalMorphSvgs = 0;

  for (const f of frames) {
    if ((f.role === "main-embed" || f.role === "compact-embed") && f.hasEmbedStage && f.embedStageChildren > 0) {
      readyEmbedFrames += 1;
    }
    totalWasmBytes += f.wasmBytes;
    if (f.role === "host" || f.role === "isolated") hostWasmBytes += f.wasmBytes;
    if (f.role === "main-embed") mainEmbedWasmBytes += f.wasmBytes;
    if (f.role === "compact-embed") compactEmbedWasmBytes += f.wasmBytes;
    if (typeof f.jsHeapBytes === "number" && Number.isFinite(f.jsHeapBytes)) {
      totalJsHeapBytes += f.jsHeapBytes;
      anyJsHeap = true;
    }
    totalDomNodes += f.domNodes;
    totalCanvases += f.canvases;
    totalMorphSvgs += f.morphSvgs;
  }

  return {
    timestampMs: Date.now(),
    frames,
    totals: {
      totalFrames: frames.length,
      readyEmbedFrames,
      hostWasmBytes,
      mainEmbedWasmBytes,
      compactEmbedWasmBytes,
      totalWasmBytes,
      totalJsHeapBytes: anyJsHeap ? totalJsHeapBytes : null,
      totalDomNodes,
      totalCanvases,
      totalMorphSvgs,
    },
  };
}

/**
 * Collect Navigation Timing, Resource Timing (host vs embed vs other), LCP,
 * CLS, FP/FCP, Wasm instantiation timings, and a memory snapshot.
 */
export async function collectColdLoadMetrics(
  page,
  {
    workload,
    condition,
    profile,
    visit,
    url,
    firstUsableControlMs,
    routeStats = null,
    primaryReadiness = null,
    preScrollSnapshot = null,
    preScrollMemory = null,
  },
) {
  const mainMetrics = await page.evaluate(() => {
    const nav = performance.getEntriesByType("navigation")[0] || null;
    const resources = performance.getEntriesByType("resource") || [];
    const perfEvents = window.__perfEvents || {};
    const paints = Array.isArray(perfEvents.paints) ? perfEvents.paints : [];
    const lcpEntries = Array.isArray(perfEvents.lcp) ? perfEvents.lcp : [];
    const fp = paints.find((p) => p.name === "first-paint")?.startTime ?? null;
    const fcp = paints.find((p) => p.name === "first-contentful-paint")?.startTime ?? null;
    const lcp = lcpEntries.length > 0 ? lcpEntries[lcpEntries.length - 1].startTime : null;
    const accumulatedLayoutShift =
      typeof perfEvents.accumulatedLayoutShift === "number"
        ? perfEvents.accumulatedLayoutShift
        : typeof perfEvents.cls === "number"
          ? perfEvents.cls
          : null;
    const sessionWindowCls =
      typeof perfEvents.sessionWindowCls === "number" ? perfEvents.sessionWindowCls : null;
    const cls = accumulatedLayoutShift;

    const classifyResource = (entry) => {
      if (entry.name.includes("/embed/")) return "embed";
      try {
        const resUrl = new URL(entry.name);
        if (resUrl.origin === location.origin) return "host";
      } catch {
        // Ignore unparseable resource URLs.
      }
      return "other";
    };

    const summary = {
      host: { count: 0, cacheHits: 0, transferBytes: 0, decodedBytes: 0 },
      embed: { count: 0, cacheHits: 0, transferBytes: 0, decodedBytes: 0 },
      other: { count: 0, cacheHits: 0, transferBytes: 0, decodedBytes: 0 },
    };

    const waterfall = [];
    for (const r of resources) {
      const role = classifyResource(r);
      const transferSize = typeof r.transferSize === "number" ? r.transferSize : 0;
      const decodedBodySize = typeof r.decodedBodySize === "number" ? r.decodedBodySize : 0;
      const fromCache = transferSize === 0 && decodedBodySize > 0;
      const bucket = summary[role];
      bucket.count += 1;
      if (fromCache) bucket.cacheHits += 1;
      bucket.transferBytes += transferSize;
      bucket.decodedBytes += decodedBodySize;
      waterfall.push({
        name: r.name,
        role,
        initiatorType: r.initiatorType || "",
        startTime: r.startTime,
        duration: r.duration,
        transferSize,
        decodedBodySize,
        fromCache,
      });
    }

    const hostWasmInstantiations = Array.isArray(window.__perfWasm?.instantiations)
      ? [...window.__perfWasm.instantiations]
      : [];

    return {
      timeOrigin: performance.timeOrigin,
      navigation: nav
        ? {
            domContentLoadedMs: nav.domContentLoadedEventEnd,
            loadEventMs: nav.loadEventEnd,
            responseEndMs: nav.responseEnd,
            ttfbMs: nav.responseStart - nav.requestStart,
            transferSize: nav.transferSize ?? 0,
            encodedBodySize: nav.encodedBodySize ?? 0,
            decodedBodySize: nav.decodedBodySize ?? 0,
          }
        : null,
      resources: {
        ...summary,
        waterfall,
      },
      lcpMs: lcp,
      cls,
      accumulatedLayoutShift,
      sessionWindowCls,
      fpMs: fp,
      fcpMs: fcp,
      hostWasmInstantiations,
      longTaskCount: Array.isArray(perfEvents.longTasks) ? perfEvents.longTasks.length : 0,
    };
  });

  const embedWasmInstantiations = [];
  for (const frame of page.frames()) {
    if (frame === page.mainFrame()) continue;
    try {
      const items = await frame.evaluate(() =>
        Array.isArray(window.__perfWasm?.instantiations)
          ? [...window.__perfWasm.instantiations]
          : [],
      );
      if (items.length > 0) {
        embedWasmInstantiations.push({
          frameUrl: frame.url(),
          instantiations: items,
        });
      }
    } catch {
      // Ignore detached frames.
    }
  }

  const memorySnapshot = preScrollMemory ?? (await collectMemorySnapshot(page));
  const serializableReadiness = primaryReadiness
    ? { ...primaryReadiness, scope: undefined }
    : null;
  if (serializableReadiness) delete serializableReadiness.scope;

  return {
    workload,
    condition,
    profile,
    visit,
    url,
    readinessVersion: "2.0",
    firstUsableControlMs: primaryReadiness?.primaryControlReadyMs ?? firstUsableControlMs ?? null,
    primaryReadiness: serializableReadiness,
    preScrollSnapshot: preScrollSnapshot ?? primaryReadiness?.preScrollSnapshot ?? null,
    routeStats,
    ...mainMetrics,
    embedWasmInstantiations,
    memorySnapshot,
  };
}

/**
 * Start a CDP trace returning chunks via stream.
 */
export async function startCdpTrace(cdp) {
  await cdp.send("Tracing.start", {
    transferMode: "ReturnAsStream",
    traceConfig: {
      recordMode: "recordUntilFull",
      includedCategories: TRACE_CATEGORIES,
    },
  });
}

/**
 * Stop a CDP trace and read all streamed chunks into parsed `{ traceEvents, metadata }`.
 * Attaches the `Tracing.tracingComplete` listener before calling `Tracing.end`.
 */
export async function stopCdpTrace(cdp, timeoutMs = 30000) {
  const completePromise = new Promise((resolve, reject) => {
    let settled = false;
    const onComplete = (event) => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      if (typeof cdp.off === "function") cdp.off("Tracing.tracingComplete", onComplete);
      else if (typeof cdp.removeListener === "function") {
        cdp.removeListener("Tracing.tracingComplete", onComplete);
      }
      resolve(event);
    };
    const timer = setTimeout(() => {
      if (settled) return;
      settled = true;
      if (typeof cdp.off === "function") cdp.off("Tracing.tracingComplete", onComplete);
      else if (typeof cdp.removeListener === "function") {
        cdp.removeListener("Tracing.tracingComplete", onComplete);
      }
      reject(new Error(`Timed out waiting for Tracing.tracingComplete after ${timeoutMs}ms`));
    }, timeoutMs);
    cdp.on("Tracing.tracingComplete", onComplete);
  });

  await cdp.send("Tracing.end");
  const completeEvent = await completePromise;
  const stream = completeEvent?.stream;
  if (!stream) {
    return { traceEvents: [], metadata: {} };
  }

  let raw = "";
  try {
    let eof = false;
    while (!eof) {
      const chunk = await cdp.send("IO.read", { handle: stream });
      if (chunk?.data) {
        raw += chunk.base64Encoded
          ? Buffer.from(chunk.data, "base64").toString("utf8")
          : chunk.data;
      }
      eof = Boolean(chunk?.eof);
    }
  } finally {
    await cdp.send("IO.close", { handle: stream }).catch(() => {});
  }

  let parsed;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return { traceEvents: [], metadata: { parseError: true, rawLength: raw.length } };
  }

  if (Array.isArray(parsed)) {
    return { traceEvents: parsed, metadata: {} };
  }
  return {
    traceEvents: Array.isArray(parsed?.traceEvents) ? parsed.traceEvents : [],
    metadata: parsed?.metadata ?? {},
  };
}

/**
 * Capture an idle CDP trace without installing any JavaScript rAF loops.
 */
export async function captureIdleTrace(cdp, durationMs = 1000) {
  await startCdpTrace(cdp);
  await new Promise((resolve) => setTimeout(resolve, durationMs));
  return stopCdpTrace(cdp);
}

/**
 * Find a genuinely neutral stationary pointer location in the host viewport
 * (avoiding interactive controls, morph hosts, iframes, and scrollbars),
 * returning the hit target and active hover diagnostics.
 */
export async function findNeutralPointerPoint(page, candidates = null) {
  const probed = await page.evaluate((customCandidates) => {
    const vpW = window.innerWidth;
    const vpH = window.innerHeight;
    const describe = (el) => {
      if (!el) return null;
      return {
        tag: el.tagName ? el.tagName.toLowerCase() : null,
        id: el.id || null,
        className: typeof el.className === "string" ? el.className.slice(0, 120) : null,
        role: el.getAttribute?.("role") ?? null,
        dataSlot: el.getAttribute?.("data-slot") ?? null,
        descriptor:
          `${el.tagName ? el.tagName.toLowerCase() : "null"}` +
          (el.id ? `#${el.id}` : "") +
          (el.getAttribute?.("data-slot") ? `[data-slot="${el.getAttribute("data-slot")}"]` : "") +
          (typeof el.className === "string" && el.className.trim()
            ? `.${el.className.trim().split(/\s+/).slice(0, 2).join(".")}`
            : ""),
      };
    };
    const isInteractiveOrLive = (el) => {
      if (!el) return true;
      if (
        el.closest?.(
          'a, button, input, select, textarea, iframe, [role="button"], [role="link"], [role="menuitem"], [role="option"], [tabindex]:not([tabindex="-1"]), .v-morph-host, [data-morph], [data-slot="page-scrollbar"], [data-slot="scroll-area-scrollbar"]',
        )
      ) {
        return true;
      }
      return false;
    };
    const isMorphOrIframe = (el) => {
      if (!el) return false;
      return Boolean(el.closest?.("iframe, .v-morph-host, [data-morph]"));
    };
    const morphRects = [...document.querySelectorAll(".v-morph-host, [data-morph], iframe")]
      .map((el) => el.getBoundingClientRect())
      .filter((r) => r.width > 0 && r.height > 0 && r.bottom > 0 && r.top < vpH && r.right > 0 && r.left < vpW);
    const minDistToMorph = (x, y) => {
      if (morphRects.length === 0) return Infinity;
      let best = Infinity;
      for (const r of morphRects) {
        const dx = Math.max(r.left - x, 0, x - r.right);
        const dy = Math.max(r.top - y, 0, y - r.bottom);
        const d = Math.hypot(dx, dy);
        if (d < best) best = d;
      }
      return best;
    };

    const defaultPts = [
      [Math.max(1, vpW - 2), 2],
      [Math.max(1, vpW - 2), Math.max(1, vpH - 2)],
      [2, Math.max(1, vpH - 2)],
      [2, 2],
      [Math.round(vpW * 0.5), 2],
      [Math.round(vpW * 0.5), Math.max(1, vpH - 2)],
      [2, Math.round(vpH * 0.5)],
      [Math.max(1, vpW - 2), Math.round(vpH * 0.5)],
      [Math.round(vpW * 0.1), 4],
      [Math.round(vpW * 0.9), 4],
    ];
    const pts = Array.isArray(customCandidates) && customCandidates.length > 0
      ? customCandidates
      : defaultPts;

    let best = null;
    for (const [rawX, rawY] of pts) {
      const x = Math.min(Math.max(0, Math.round(rawX)), Math.max(0, vpW - 1));
      const y = Math.min(Math.max(0, Math.round(rawY)), Math.max(0, vpH - 1));
      const hit = document.elementFromPoint(x, y);
      const interactive = isInteractiveOrLive(hit);
      const morphOrIframe = isMorphOrIframe(hit);
      const dist = minDistToMorph(x, y);
      const candidate = {
        x,
        y,
        neutralVerified: Boolean(hit && !interactive && !morphOrIframe),
        isInteractive: interactive,
        isMorphHost: Boolean(hit?.closest?.(".v-morph-host, [data-morph]")),
        isIframe: Boolean(hit?.closest?.("iframe")),
        minMorphDistancePx: Number.isFinite(dist) ? Math.round(dist * 10) / 10 : null,
        hitTarget: describe(hit),
      };
      if (!best) {
        best = candidate;
        continue;
      }
      if (candidate.neutralVerified && !best.neutralVerified) {
        best = candidate;
      } else if (candidate.neutralVerified === best.neutralVerified) {
        const bestDist = best.minMorphDistancePx ?? Infinity;
        const candDist = candidate.minMorphDistancePx ?? Infinity;
        if (candDist > bestDist) best = candidate;
      }
    }
    return best ?? {
      x: 1,
      y: 1,
      neutralVerified: false,
      isInteractive: null,
      isMorphHost: null,
      isIframe: null,
      minMorphDistancePx: null,
      hitTarget: null,
    };
  }, candidates);

  await page.mouse.move(probed.x, probed.y);
  const afterMove = await page.evaluate(({ x, y }) => {
    const describe = (el) => {
      if (!el) return null;
      return {
        tag: el.tagName ? el.tagName.toLowerCase() : null,
        id: el.id || null,
        className: typeof el.className === "string" ? el.className.slice(0, 120) : null,
        role: el.getAttribute?.("role") ?? null,
        dataSlot: el.getAttribute?.("data-slot") ?? null,
        descriptor:
          `${el.tagName ? el.tagName.toLowerCase() : "null"}` +
          (el.id ? `#${el.id}` : "") +
          (el.getAttribute?.("data-slot") ? `[data-slot="${el.getAttribute("data-slot")}"]` : ""),
      };
    };
    const hit = document.elementFromPoint(x, y);
    const hovered = [...document.querySelectorAll(":hover")].map(describe).filter(Boolean);
    const iframeHovered = [];
    for (const iframe of document.querySelectorAll("iframe")) {
      try {
        const ih = [...(iframe.contentDocument?.querySelectorAll(":hover") ?? [])]
          .filter((e) => e.tagName !== "HTML" && e.tagName !== "BODY")
          .map(describe);
        if (ih.length > 0) iframeHovered.push({ src: iframe.getAttribute("src") || "", elements: ih });
      } catch {
        // Cross-origin or detached.
      }
    }
    return {
      hitTarget: describe(hit),
      activeHoverTargets: hovered.filter((h) => h.tag !== "html" && h.tag !== "body"),
      iframeHoverTargets: iframeHovered,
    };
  }, { x: probed.x, y: probed.y });

  return {
    ...probed,
    method: "mouse.move",
    hitTarget: afterMove.hitTarget ?? probed.hitTarget,
    activeHoverTargets: afterMove.activeHoverTargets,
    iframeHoverTargets: afterMove.iframeHoverTargets,
  };
}

/**
 * Capture a strictly paired idle trace set for one exact `(workload, condition, profile, visit)`:
 *  1. `idle-neutral` (`pointer-neutral`): real pointer moved to a verified neutral location.
 *  2. `idle-outside` (`pointer-outside-synthetic`): diagnostic synthetic `pointerleave`.
 * Capture errors are recorded as failed verdicts and rejected runs (never silently skipped).
 */
export async function capturePairedIdleTraces({
  page,
  cdp,
  writeTraceGzip,
  result,
  traceNameBase,
  workload,
  condition,
  profile,
  visit = 0,
  extraMeta = {},
  neutralWaitMs = 1500,
  outsideWaitMs = 700,
  durationMs = 1000,
}) {
  const pairKey = `${workload}|${condition}|${profile}|v${visit}`;
  const neutralTraceName = `${traceNameBase}-idle-neutral`;
  const outsideTraceName = `${traceNameBase}-idle-outside`;

  // 1. Neutral stationary pointer trace.
  let neutralLocation = null;
  try {
    neutralLocation = await findNeutralPointerPoint(page);
    await page.waitForTimeout(neutralWaitMs);
    const neutralTrace = await captureIdleTrace(cdp, durationMs);
    const neutralMeta = {
      workload,
      kind: "idle-neutral",
      idleMode: "pointer-neutral",
      syntheticPointerLeave: false,
      label: `${traceNameBase} (neutral pointer @${neutralLocation.x},${neutralLocation.y})`,
      profile,
      condition,
      visit,
      pairKey,
      captureStatus: "ok",
      pointerLocation: {
        x: neutralLocation.x,
        y: neutralLocation.y,
        method: neutralLocation.method,
        neutralVerified: neutralLocation.neutralVerified,
        minMorphDistancePx: neutralLocation.minMorphDistancePx,
      },
      hitTarget: neutralLocation.hitTarget,
      activeHoverTargets: neutralLocation.activeHoverTargets,
      iframeHoverTargets: neutralLocation.iframeHoverTargets,
      ...extraMeta,
    };
    const saved = await writeTraceGzip(neutralTraceName, neutralTrace, neutralMeta);
    const pathVal = saved?.path ?? saved ?? null;
    result.idleChecks.push({
      workload,
      profile,
      condition,
      visit,
      pairKey,
      kind: "idle-neutral",
      idleMode: "pointer-neutral",
      captureStatus: "ok",
      durationMs,
      eventCount: neutralTrace.traceEvents.length,
      pointerLocation: neutralMeta.pointerLocation,
      hitTarget: neutralMeta.hitTarget,
      tracePath: pathVal,
    });
    result.traces.push({
      name: neutralTraceName,
      ...neutralMeta,
      path: pathVal,
      sizeBytes: saved?.gzipBytes ?? saved?.sizeBytes ?? null,
    });
  } catch (err) {
    const message = err?.message ?? String(err);
    result.idleChecks.push({
      workload,
      profile,
      condition,
      visit,
      pairKey,
      kind: "idle-neutral",
      idleMode: "pointer-neutral",
      captureStatus: "failed",
      error: message,
      durationMs,
      eventCount: 0,
      tracePath: null,
    });
    result.rejectedRuns.push({
      workload,
      profile,
      condition,
      visit,
      stage: "idle-neutral",
      reason: `idle-neutral trace failed for ${neutralTraceName}: ${message}`,
    });
  }

  // 2. Diagnostic synthetic pointerleave trace (distinct from neutral pointer).
  try {
    await page.evaluate(() => {
      try {
        document.dispatchEvent(new PointerEvent("pointerleave", { bubbles: false }));
      } catch {
        // Ignore if PointerEvent constructor unavailable.
      }
      for (const iframe of document.querySelectorAll("iframe")) {
        try {
          iframe.contentDocument?.dispatchEvent(
            new PointerEvent("pointerleave", { bubbles: false }),
          );
        } catch {
          // Ignore cross-origin or detached iframe.
        }
      }
    });
    await page.waitForTimeout(outsideWaitMs);
    const outsideTrace = await captureIdleTrace(cdp, durationMs);
    const outsideMeta = {
      workload,
      kind: "idle-outside",
      idleMode: "pointer-outside-synthetic",
      syntheticPointerLeave: true,
      label: `${traceNameBase} (diagnostic synthetic pointerleave)`,
      profile,
      condition,
      visit,
      pairKey,
      captureStatus: "ok",
      pointerLocation: neutralLocation
        ? {
            x: neutralLocation.x,
            y: neutralLocation.y,
            method: "synthetic-pointerleave",
            neutralVerified: false,
          }
        : { x: null, y: null, method: "synthetic-pointerleave", neutralVerified: false },
      hitTarget: neutralLocation?.hitTarget ?? null,
      ...extraMeta,
    };
    const outsideSaved = await writeTraceGzip(outsideTraceName, outsideTrace, outsideMeta);
    const outsidePath = outsideSaved?.path ?? outsideSaved ?? null;
    result.idleChecks.push({
      workload,
      profile,
      condition,
      visit,
      pairKey,
      kind: "idle-outside",
      idleMode: "pointer-outside-synthetic",
      syntheticPointerLeave: true,
      captureStatus: "ok",
      durationMs,
      eventCount: outsideTrace.traceEvents.length,
      tracePath: outsidePath,
    });
    result.traces.push({
      name: outsideTraceName,
      ...outsideMeta,
      path: outsidePath,
      sizeBytes: outsideSaved?.gzipBytes ?? outsideSaved?.sizeBytes ?? null,
    });
  } catch (err) {
    const message = err?.message ?? String(err);
    result.idleChecks.push({
      workload,
      profile,
      condition,
      visit,
      pairKey,
      kind: "idle-outside",
      idleMode: "pointer-outside-synthetic",
      syntheticPointerLeave: true,
      captureStatus: "failed",
      error: message,
      durationMs,
      eventCount: 0,
      tracePath: null,
    });
    result.rejectedRuns.push({
      workload,
      profile,
      condition,
      visit,
      stage: "idle-outside",
      reason: `idle-outside trace failed for ${outsideTraceName}: ${message}`,
    });
  }

  return { pairKey, neutralLocation };
}

/**
 * Compute host/iframe visible intersection and perform dual-document
 * `elementFromPoint` hit-testing for a target element inside `frame`.
 * Never scrolls, forces, or retries.
 */
export async function inspectCheckedTarget(
  page,
  frame,
  { selector = null, containerSelector = null, textIncludes = null } = {},
) {
  const frameInfo = await frame
    .evaluate(
      ({ sel, containerSel, text }) => {
        const describe = (el) => {
          if (!el) return null;
          return (
            `${el.tagName ? el.tagName.toLowerCase() : "null"}` +
            (el.id ? `#${el.id}` : "") +
            (el.getAttribute?.("data-slot") ? `[data-slot="${el.getAttribute("data-slot")}"]` : "")
          );
        };
        const toRect = (r) =>
          r
            ? {
                left: r.left,
                top: r.top,
                right: r.right,
                bottom: r.bottom,
                width: r.width,
                height: r.height,
              }
            : null;
        let el = null;
        if (containerSel && sel && text !== null) {
          const container = document.querySelector(containerSel);
          if (container) {
            const list = [...container.querySelectorAll(sel)];
            el = list.find((item) => (item.textContent ?? "").includes(text)) ?? null;
          }
        } else if (sel && text !== null) {
          el =
            [...document.querySelectorAll(sel)].find((item) =>
              (item.textContent ?? "").includes(text),
            ) ?? null;
        } else if (sel) {
          el = document.querySelector(sel);
        }
        if (!el) {
          return { present: false, frameViewport: { width: window.innerWidth, height: window.innerHeight } };
        }
        const style = getComputedStyle(el);
        const r = el.getBoundingClientRect();
        const rect = toRect(r);
        const disabled =
          Boolean(el.disabled) ||
          el.getAttribute("aria-disabled") === "true" ||
          el.getAttribute("data-disabled") === "true" ||
          Boolean(el.closest("[inert], [hidden]"));
        const visible =
          rect.width > 0 &&
          rect.height > 0 &&
          style.display !== "none" &&
          style.visibility !== "hidden";
        const pointerEventsOk = style.pointerEvents !== "none";
        // Compute clip intersection within the frame, stopping at top-layer/fixed boundaries
        // and checking X/Y overflow axes independently.
        let clipLeft = 0;
        let clipTop = 0;
        let clipRight = window.innerWidth;
        let clipBottom = window.innerHeight;
        let cur = el;
        while (cur) {
          if (
            cur.hasAttribute?.("popover") ||
            Boolean(cur.matches?.(":popover-open, :modal")) ||
            getComputedStyle(cur).position === "fixed"
          ) {
            break;
          }
          const anc = cur.parentElement;
          if (!anc || anc === document.body || anc === document.documentElement) break;
          const as = getComputedStyle(anc);
          const clipX = ["hidden", "clip", "scroll", "auto"].includes(as.overflowX);
          const clipY = ["hidden", "clip", "scroll", "auto"].includes(as.overflowY);
          if (clipX || clipY) {
            const ar = anc.getBoundingClientRect();
            if (clipX) {
              clipLeft = Math.max(clipLeft, ar.left);
              clipRight = Math.min(clipRight, ar.right);
            }
            if (clipY) {
              clipTop = Math.max(clipTop, ar.top);
              clipBottom = Math.min(clipBottom, ar.bottom);
            }
          }
          cur = anc;
        }
        const cx = rect.left + rect.width / 2;
        const cy = rect.top + rect.height / 2;
        const inFrameViewport =
          rect.width > 0 &&
          rect.height > 0 &&
          cx >= clipLeft &&
          cx < clipRight &&
          cy >= clipTop &&
          cy < clipBottom &&
          rect.left >= -1 &&
          rect.top >= -1 &&
          rect.right <= window.innerWidth + 1 &&
          rect.bottom <= window.innerHeight + 1;
        const hit =
          cx >= 0 && cy >= 0 && cx < window.innerWidth && cy < window.innerHeight
            ? document.elementFromPoint(cx, cy)
            : null;
        const frameHitMatches = Boolean(hit && (hit === el || el.contains(hit)));
        return {
          present: true,
          enabled: !disabled,
          visible,
          pointerEventsOk,
          text: (el.innerText ?? el.textContent ?? "").trim(),
          rectInFrame: rect,
          frameClip: { left: clipLeft, top: clipTop, right: clipRight, bottom: clipBottom },
          centerInFrame: { x: cx, y: cy },
          frameViewport: { width: window.innerWidth, height: window.innerHeight },
          inFrameViewport,
          frameHitMatches,
          frameHitDescriptor: describe(hit),
        };
      },
      { sel: selector, containerSel: containerSelector, text: textIncludes },
    )
    .catch(() => ({ present: false }));

  if (!frameInfo.present) {
    return {
      present: false,
      enabled: false,
      visible: false,
      pointerEventsOk: false,
      inFrameViewport: false,
      inIframeRect: false,
      inHostViewport: false,
      inVisibleIntersection: false,
      frameHitMatches: false,
      hostHitMatches: false,
      actionable: false,
      text: null,
      rectInFrame: null,
      rectInHost: null,
      visibleIntersectionInHost: null,
      centerInFrame: null,
      centerInHost: null,
      frameHitDescriptor: null,
      hostHitDescriptor: null,
      failureReason: textIncludes !== null
        ? `Target item not found: ${textIncludes}`
        : `Target element not found: ${selector}`,
    };
  }

  const hostVp = page.viewportSize() ??
    (await page.evaluate(() => ({ width: window.innerWidth, height: window.innerHeight })).catch(() => ({
      width: 1280,
      height: 900,
    })));
  const isIframe = frame !== page.mainFrame();

  let offsetX = 0;
  let offsetY = 0;
  let iframeRect = null;
  let hostClip = { left: 0, top: 0, right: hostVp.width, bottom: hostVp.height };
  let hostHitMatches = true;
  let hostHitDescriptor = null;

  if (isIframe) {
    const frameEl = await frame.frameElement().catch(() => null);
    if (!frameEl) {
      return {
        ...frameInfo,
        inIframeRect: false,
        inHostViewport: false,
        inVisibleIntersection: false,
        hostHitMatches: false,
        rectInHost: null,
        visibleIntersectionInHost: null,
        centerInHost: null,
        hostHitDescriptor: null,
        actionable: false,
        failureReason: "Iframe element detached before coordinate check",
      };
    }
    const hostMeta = await frameEl.evaluate(
      (el, { fcx, fcy, vpW, vpH }) => {
        const describe = (node) => {
          if (!node) return null;
          return (
            `${node.tagName ? node.tagName.toLowerCase() : "null"}` +
            (node.id ? `#${node.id}` : "") +
            (node.getAttribute?.("data-slot") ? `[data-slot="${node.getAttribute("data-slot")}"]` : "")
          );
        };
        const ir = el.getBoundingClientRect();
        let left = Math.max(0, ir.left);
        let top = Math.max(0, ir.top);
        let right = Math.min(vpW, window.innerWidth, ir.right);
        let bottom = Math.min(vpH, window.innerHeight, ir.bottom);
        let anc = el.parentElement;
        while (anc && anc !== document.body && anc !== document.documentElement) {
          const as = getComputedStyle(anc);
          const clipX = ["hidden", "clip", "scroll", "auto"].includes(as.overflowX);
          const clipY = ["hidden", "clip", "scroll", "auto"].includes(as.overflowY);
          if (clipX || clipY) {
            const ar = anc.getBoundingClientRect();
            if (clipX) {
              left = Math.max(left, ar.left);
              right = Math.min(right, ar.right);
            }
            if (clipY) {
              top = Math.max(top, ar.top);
              bottom = Math.min(bottom, ar.bottom);
            }
          }
          anc = anc.parentElement;
        }
        const hx = ir.left + fcx;
        const hy = ir.top + fcy;
        const inHostVp = hx >= 0 && hy >= 0 && hx < vpW && hy < vpH;
        const hostHit =
          inHostVp && hx < window.innerWidth && hy < window.innerHeight
            ? document.elementFromPoint(hx, hy)
            : null;
        return {
          iframeRect: {
            left: ir.left,
            top: ir.top,
            right: ir.right,
            bottom: ir.bottom,
            width: ir.width,
            height: ir.height,
          },
          hostClip: { left, top, right, bottom },
          hostHitMatches: Boolean(inHostVp && hostHit && hostHit === el),
          hostHitDescriptor: describe(hostHit),
        };
      },
      {
        fcx: frameInfo.centerInFrame.x,
        fcy: frameInfo.centerInFrame.y,
        vpW: hostVp.width,
        vpH: hostVp.height,
      },
    );
    iframeRect = hostMeta.iframeRect;
    offsetX = iframeRect.left;
    offsetY = iframeRect.top;
    hostClip = hostMeta.hostClip;
    hostHitMatches = hostMeta.hostHitMatches;
    hostHitDescriptor = hostMeta.hostHitDescriptor;
  }

  const rectInHost = {
    left: offsetX + frameInfo.rectInFrame.left,
    top: offsetY + frameInfo.rectInFrame.top,
    right: offsetX + frameInfo.rectInFrame.right,
    bottom: offsetY + frameInfo.rectInFrame.bottom,
    width: frameInfo.rectInFrame.width,
    height: frameInfo.rectInFrame.height,
  };
  const centerInHost = {
    x: offsetX + frameInfo.centerInFrame.x,
    y: offsetY + frameInfo.centerInFrame.y,
  };
  const visibleIntersectionInHost = {
    left: Math.max(hostClip.left, offsetX + frameInfo.frameClip.left),
    top: Math.max(hostClip.top, offsetY + frameInfo.frameClip.top),
    right: Math.min(hostClip.right, offsetX + frameInfo.frameClip.right),
    bottom: Math.min(hostClip.bottom, offsetY + frameInfo.frameClip.bottom),
  };

  const inIframeRect = !isIframe || Boolean(
    iframeRect &&
      centerInHost.x >= iframeRect.left &&
      centerInHost.x < iframeRect.right &&
      centerInHost.y >= iframeRect.top &&
      centerInHost.y < iframeRect.bottom,
  );
  const inHostViewport =
    centerInHost.x >= 0 &&
    centerInHost.x < hostVp.width &&
    centerInHost.y >= 0 &&
    centerInHost.y < hostVp.height;
  const inVisibleIntersection =
    visibleIntersectionInHost.right > visibleIntersectionInHost.left &&
    visibleIntersectionInHost.bottom > visibleIntersectionInHost.top &&
    centerInHost.x >= visibleIntersectionInHost.left &&
    centerInHost.x < visibleIntersectionInHost.right &&
    centerInHost.y >= visibleIntersectionInHost.top &&
    centerInHost.y < visibleIntersectionInHost.bottom;

  if (!isIframe) {
    hostHitMatches = frameInfo.frameHitMatches;
    hostHitDescriptor = frameInfo.frameHitDescriptor;
  }

  const actionable = Boolean(
    frameInfo.present &&
      frameInfo.visible &&
      frameInfo.enabled &&
      frameInfo.pointerEventsOk &&
      frameInfo.inFrameViewport &&
      inIframeRect &&
      inHostViewport &&
      inVisibleIntersection &&
      frameInfo.frameHitMatches &&
      hostHitMatches,
  );

  let failureReason = null;
  if (!actionable) {
    if (!frameInfo.visible) failureReason = "Target is not visible (zero box or hidden CSS)";
    else if (!frameInfo.enabled) failureReason = "Target is disabled or inert";
    else if (!frameInfo.pointerEventsOk) failureReason = "Target has pointer-events: none";
    else if (!frameInfo.inFrameViewport) {
      failureReason = `Target outside frame viewport (rectInFrame top=${frameInfo.rectInFrame.top.toFixed(1)}, bottom=${frameInfo.rectInFrame.bottom.toFixed(1)}, frameH=${frameInfo.frameViewport.height})`;
    } else if (!inIframeRect) {
      failureReason = `Target outside iframe bounds (centerInHost y=${centerInHost.y.toFixed(1)}, iframe top=${iframeRect.top.toFixed(1)}, bottom=${iframeRect.bottom.toFixed(1)})`;
    } else if (!inHostViewport || !inVisibleIntersection) {
      failureReason = `Target outside visible host/iframe intersection (centerInHost=${centerInHost.x.toFixed(1)},${centerInHost.y.toFixed(1)}; intersection top=${visibleIntersectionInHost.top.toFixed(1)}, bottom=${visibleIntersectionInHost.bottom.toFixed(1)}; hostVp=${hostVp.width}x${hostVp.height})`;
    } else if (!frameInfo.frameHitMatches) {
      failureReason = `Target occluded in frame document by ${frameInfo.frameHitDescriptor ?? "null"}`;
    } else if (!hostHitMatches) {
      failureReason = `Iframe occluded in host document by ${hostHitDescriptor ?? "null"}`;
    }
  }

  return {
    present: true,
    enabled: frameInfo.enabled,
    visible: frameInfo.visible,
    pointerEventsOk: frameInfo.pointerEventsOk,
    text: frameInfo.text,
    inFrameViewport: frameInfo.inFrameViewport,
    inIframeRect,
    inHostViewport,
    inVisibleIntersection,
    frameHitMatches: frameInfo.frameHitMatches,
    hostHitMatches,
    frameHitDescriptor: frameInfo.frameHitDescriptor,
    hostHitDescriptor,
    rectInFrame: frameInfo.rectInFrame,
    rectInHost,
    visibleIntersectionInHost,
    centerInFrame: frameInfo.centerInFrame,
    centerInHost,
    actionable,
    failureReason,
  };
}

/**
 * Dispatch a single real pointer/touch click at an element verified through
 * `inspectCheckedTarget` (dual-document clipping and hit-testing).
 * When `scrollIfNeeded` is true, performs at most one `behavior: "instant"`
 * scroll of the iframe / target before hit-testing so host smooth-scrolling
 * cannot move the target out from under pointer dispatch. Never retries or forces.
 */
export async function dispatchCheckedClick(
  page,
  frame,
  {
    selector,
    containerSelector = null,
    textIncludes = null,
    inputKind = "pointer",
    scrollIfNeeded = true,
  } = {},
) {
  if (scrollIfNeeded) {
    if (frame !== page.mainFrame()) {
      const frameEl = await frame.frameElement().catch(() => null);
      if (frameEl) {
        await frameEl
          .evaluate((el) => {
            const r = el.getBoundingClientRect();
            if (r.top < 0 || r.bottom > window.innerHeight || r.left < 0 || r.right > window.innerWidth) {
              el.scrollIntoView({ block: "center", inline: "nearest", behavior: "instant" });
            }
          })
          .catch(() => {});
      }
    }
    await frame
      .evaluate(
        ({ sel, containerSel, text }) => {
          let el = null;
          if (containerSel && sel && text !== null) {
            const container = document.querySelector(containerSel);
            if (container) {
              el = [...container.querySelectorAll(sel)].find((i) => (i.textContent ?? "").includes(text)) ?? null;
            }
          } else if (sel && text !== null) {
            el = [...document.querySelectorAll(sel)].find((i) => (i.textContent ?? "").includes(text)) ?? null;
          } else if (sel) {
            el = document.querySelector(sel);
          }
          if (!el || typeof el.scrollIntoView !== "function") return;
          const r = el.getBoundingClientRect();
          if (r.top < 0 || r.bottom > window.innerHeight || r.left < 0 || r.right > window.innerWidth) {
            el.scrollIntoView({ block: "center", inline: "nearest", behavior: "instant" });
          }
        },
        { sel: selector, containerSel: containerSelector, text: textIncludes },
      )
      .catch(() => {});
  }

  let target = await inspectCheckedTarget(page, frame, { selector, containerSelector, textIncludes });
  if (scrollIfNeeded && target.present && !target.inVisibleIntersection && frame !== page.mainFrame()) {
    const frameEl = await frame.frameElement().catch(() => null);
    if (frameEl && target.centerInFrame) {
      await frameEl
        .evaluate(
          (el, fcy) => {
            const ir = el.getBoundingClientRect();
            const hy = ir.top + fcy;
            const targetTop = Math.max(0, window.scrollY + hy - window.innerHeight / 2);
            window.scrollTo({ top: targetTop, behavior: "instant" });
          },
          target.centerInFrame.y,
        )
        .catch(() => {});
      target = await inspectCheckedTarget(page, frame, { selector, containerSelector, textIncludes });
    }
  }

  if (!target.actionable) {
    return {
      clicked: false,
      target,
      reason: target.failureReason ?? `Target not actionable for ${inputKind} click: ${selector}`,
    };
  }

  const { x: cx, y: cy } = target.centerInHost;
  if (inputKind === "touch") {
    await page.touchscreen.tap(cx, cy);
  } else {
    await page.mouse.click(cx, cy);
  }
  return { clicked: true, target, reason: null };
}

/**
 * Measure a single menu/popover/select interaction using real browser clocks.
 * Never throws on missing controls, failed opens, failed dismissals, or failed
 * focus returns — returns a structured pass/fail record instead.
 *
 * Explicitly separates:
 * - `rafCallbackProxyMs`: pointerdown/keydown -> 2nd rAF callback after DOM observation
 *   (NOT presented pixels!)
 * - `presentationDelayMs`: derived strictly from real `PerformanceEventTiming`
 *   entries, or `null` when unmatched (`eventTimingMatched: false`).
 */
export async function measureMenuInteraction({
  page,
  targetFrame = null,
  triggerSelector,
  contentSelector,
  itemSelector = null,
  inputKind = "pointer",
  markName = "menu-interaction",
  dismissMode = "escape",
  selectItemText = null,
  verifyOutputSelector = null,
  verifyOutputIncludes = null,
  verifySelection = null,
  preserveInitialPosition = null,
  expectFocusReturn = true,
  checkScrollStability = true,
  openTimeoutMs = 4000,
  closeTimeoutMs = 3000,
  phase = "warm",
  controlScope = "host",
  controlName = "menu",
  workload = null,
  condition = null,
  profile = null,
  visit = 0,
  rep = 0,
  traced = false,
  motionState = "settled",
}) {
  const shouldPreservePosition =
    preserveInitialPosition === null ? selectItemText !== null : Boolean(preserveInitialPosition);
  const frame = targetFrame ?? page.mainFrame();
  let frameUrl = "";
  try {
    frameUrl = frame.url();
  } catch {
    frameUrl = "";
  }

  const record = {
    workload,
    condition,
    profile,
    visit,
    rep,
    phase,
    motionState,
    controlScope,
    controlName,
    inputKind,
    dismissMode,
    traced,
    markName,
    frameUrl,
    frameTimeOrigin: null,
    passed: false,
    failureReason: null,
    assertions: {
      controlPresent: false,
      opened: false,
      itemBoxPresent: null,
      usableItemReady: false,
      highlightedOrFocused: false,
      withinViewport: null,
      scrollStable: null,
      selectionVerified: null,
      dismissed: null,
      focusReturned: null,
    },
    timings: {
      inputDelayMs: null,
      processingDurationMs: null,
      eventTimingDurationMs: null,
      presentationDelayMs: null,
      eventTimingMatched: false,
      eventTimingEntryName: null,
      domObservationMs: null,
      rafCallbackProxyMs: null,
      usableMenuMs: null,
      dismissMs: null,
      settleMs: null,
    },
    geometry: {
      contentRect: null,
      triggerRect: null,
      selectedItemRect: null,
      selectedItemRectInHost: null,
      visibleIntersectionInHost: null,
      selectedItemHitTest: null,
      viewportWidth: null,
      viewportHeight: null,
      scrollYBefore: null,
      scrollYAfter: null,
      hostScrollYBefore: null,
      hostScrollYAfter: null,
      iframeRectInHost: null,
      clientWidthBefore: null,
      clientWidthAfter: null,
    },
    selectedText: null,
    outputText: null,
  };

  const failReasons = [];

  try {
    const triggerLoc = frame.locator(triggerSelector).first();
    const count = await triggerLoc.count().catch(() => 0);
    const visible = count > 0 ? await triggerLoc.isVisible().catch(() => false) : false;
    if (count === 0 || !visible) {
      record.assertions.controlPresent = false;
      record.failureReason = `Trigger not found or not visible: ${triggerSelector}`;
      return record;
    }
    record.assertions.controlPresent = true;

    const eventType = inputKind === "keyboard" ? "keydown" : "pointerdown";

    // Snapshot pre-input state and install one-shot DOM + 2-rAF probe.
    const setup = await frame.evaluate(
      ({ trigSel, contSel, itemSel, evType, mName, timeoutMs, preservePos }) => {
        const toRect = (r) =>
          r
            ? {
                x: r.x,
                y: r.y,
                width: r.width,
                height: r.height,
                top: r.top,
                right: r.right,
                bottom: r.bottom,
                left: r.left,
              }
            : null;
        const trig = document.querySelector(trigSel);
        if (!preservePos && trig && typeof trig.scrollIntoView === "function") {
          const tr = trig.getBoundingClientRect();
          if (tr.top < 0 || tr.bottom > window.innerHeight || tr.left < 0 || tr.right > window.innerWidth) {
            trig.scrollIntoView({ block: "nearest", inline: "nearest", behavior: "instant" });
          }
        }
        const probe = {
          eventStart: null,
          domObservationMs: null,
          rafCallbackProxyMs: null,
          usableMenuMs: null,
          highlightedOrFocused: false,
          opened: false,
          done: false,
          observer: null,
          timer: null,
        };
        window.__menuProbe = probe;

        const isVisibleContent = (el) => {
          if (!el) return false;
          const state = el.getAttribute("data-state");
          if (state !== null && state !== "open") return false;
          const rect = el.getBoundingClientRect();
          if (rect.width <= 0 || rect.height <= 0) return false;
          const style = getComputedStyle(el);
          return style.visibility !== "hidden" && style.display !== "none";
        };

        const checkUsable = (content) => {
          if (!itemSel) {
            const focused = content.contains(document.activeElement);
            probe.highlightedOrFocused = focused;
            if (probe.usableMenuMs === null && probe.eventStart !== null) {
              probe.usableMenuMs = performance.now() - probe.eventStart;
            }
            return true;
          }
          const items = [...content.querySelectorAll(itemSel)].filter((item) => {
            const r = item.getBoundingClientRect();
            const s = getComputedStyle(item);
            return r.width > 0 && r.height > 0 && s.visibility !== "hidden" && s.display !== "none";
          });
          if (items.length === 0) return false;
          const activeInContent = content.contains(document.activeElement);
          const highlighted = Boolean(
            content.querySelector("[data-highlighted], [aria-selected='true'], :focus"),
          );
          probe.highlightedOrFocused = activeInContent || highlighted;
          if (probe.usableMenuMs === null && probe.eventStart !== null) {
            probe.usableMenuMs = performance.now() - probe.eventStart;
          }
          return true;
        };

        const cleanup = () => {
          if (probe.observer) {
            probe.observer.disconnect();
            probe.observer = null;
          }
          if (probe.timer !== null) {
            clearTimeout(probe.timer);
            probe.timer = null;
          }
        };

        const onInput = () => {
          document.removeEventListener(evType, onInput, true);
          probe.eventStart = performance.now();
          try {
            performance.mark(mName);
          } catch {
            // Ignore mark failures.
          }

          const checkNow = () => {
            const content = document.querySelector(contSel);
            if (!isVisibleContent(content)) return false;
            if (!probe.opened) {
              probe.opened = true;
              probe.domObservationMs = performance.now() - probe.eventStart;
              requestAnimationFrame(() => {
                requestAnimationFrame(() => {
                  if (probe.eventStart !== null) {
                    probe.rafCallbackProxyMs = performance.now() - probe.eventStart;
                  }
                  const cur = document.querySelector(contSel);
                  if (isVisibleContent(cur)) checkUsable(cur);
                  probe.done = true;
                });
              });
            }
            checkUsable(content);
            cleanup();
            return true;
          };

          if (!checkNow()) {
            const observer = new MutationObserver(() => {
              checkNow();
            });
            probe.observer = observer;
            observer.observe(document.documentElement, {
              childList: true,
              subtree: true,
              attributes: true,
              attributeFilter: ["data-state", "style", "class", "hidden"],
            });
            probe.timer = setTimeout(() => {
              cleanup();
              probe.done = true;
            }, timeoutMs + 250);
          }
        };

        document.addEventListener(evType, onInput, { capture: true, once: true });

        return {
          timeOrigin: performance.timeOrigin,
          preNow: performance.now(),
          triggerRect: toRect(trig?.getBoundingClientRect()),
          viewportWidth: window.innerWidth,
          viewportHeight: window.innerHeight,
          scrollYBefore: window.scrollY,
          clientWidthBefore: document.documentElement.clientWidth,
        };
      },
      {
        trigSel: triggerSelector,
        contSel: contentSelector,
        itemSel: itemSelector,
        evType: eventType,
        mName: markName,
        timeoutMs: openTimeoutMs,
        preservePos: shouldPreservePosition,
      },
    );

    record.frameTimeOrigin = setup.timeOrigin;
    record.geometry.triggerRect = setup.triggerRect;
    record.geometry.viewportWidth = setup.viewportWidth;
    record.geometry.viewportHeight = setup.viewportHeight;
    record.geometry.scrollYBefore = setup.scrollYBefore;
    record.geometry.clientWidthBefore = setup.clientWidthBefore;
    record.geometry.hostScrollYBefore = await page
      .evaluate(() => window.scrollY)
      .catch(() => null);
    if (frame !== page.mainFrame()) {
      const frameEl = await frame.frameElement().catch(() => null);
      if (frameEl) {
        record.geometry.iframeRectInHost = await frameEl
          .evaluate((el) => {
            const r = el.getBoundingClientRect();
            return {
              x: r.x,
              y: r.y,
              width: r.width,
              height: r.height,
              top: r.top,
              right: r.right,
              bottom: r.bottom,
              left: r.left,
            };
          })
          .catch(() => null);
      }
    }

    // Dispatch real input without Playwright's scroll-retrying pointer action.
    if (inputKind === "keyboard") {
      await triggerLoc.focus({ timeout: openTimeoutMs });
      await page.keyboard.press("Enter");
    } else {
      const target = await frame.evaluate((sel) => {
        const el = document.querySelector(sel);
        if (!el) return { present: false };
        const disabled =
          Boolean(el.disabled) ||
          el.getAttribute("aria-disabled") === "true" ||
          Boolean(el.closest("[inert]"));
        const r = el.getBoundingClientRect();
        const cx = r.left + r.width / 2;
        const cy = r.top + r.height / 2;
        const inFrameViewport =
          r.width > 0 &&
          r.height > 0 &&
          r.left >= -1 &&
          r.top >= -1 &&
          r.right <= window.innerWidth + 1 &&
          r.bottom <= window.innerHeight + 1 &&
          cx >= 0 &&
          cx < window.innerWidth &&
          cy >= 0 &&
          cy < window.innerHeight;
        return {
          present: true,
          enabled: !disabled,
          inFrameViewport,
          center: { x: cx, y: cy },
          rect: {
            left: r.left,
            top: r.top,
            right: r.right,
            bottom: r.bottom,
            width: r.width,
            height: r.height,
          },
        };
      }, triggerSelector);

      if (!target.present) {
        record.assertions.controlPresent = false;
        record.assertions.opened = false;
        record.failureReason = `Trigger not found before ${inputKind} dispatch: ${triggerSelector}`;
        return record;
      }
      if (!target.enabled) {
        record.assertions.opened = false;
        record.failureReason = `Trigger disabled or inert: ${triggerSelector}`;
        return record;
      }

      let offsetX = 0;
      let offsetY = 0;
      let iframeAttached = true;
      if (frame !== page.mainFrame()) {
        const frameEl = await frame.frameElement().catch(() => null);
        const iframeRect = frameEl
          ? await frameEl
              .evaluate((el) => {
                const r = el.getBoundingClientRect();
                return { left: r.left, top: r.top };
              })
              .catch(() => null)
          : null;
        if (!iframeRect) {
          iframeAttached = false;
        } else {
          offsetX = iframeRect.left;
          offsetY = iframeRect.top;
        }
      }

      const hostVp = page.viewportSize() ?? {
        width: setup.viewportWidth ?? 1280,
        height: setup.viewportHeight ?? 900,
      };
      const cx = offsetX + target.center.x;
      const cy = offsetY + target.center.y;
      const hostLeft = offsetX + target.rect.left;
      const hostTop = offsetY + target.rect.top;
      const hostRight = offsetX + target.rect.right;
      const hostBottom = offsetY + target.rect.bottom;
      const inHostViewport =
        iframeAttached &&
        cx >= 0 &&
        cx < hostVp.width &&
        cy >= 0 &&
        cy < hostVp.height &&
        hostLeft >= -1 &&
        hostTop >= -1 &&
        hostRight <= hostVp.width + 1 &&
        hostBottom <= hostVp.height + 1;

      if (!target.inFrameViewport || !inHostViewport) {
        record.assertions.opened = false;
        record.failureReason = "Trigger outside visible viewport for real pointer/touch input";
        return record;
      }

      if (inputKind === "touch") {
        await page.touchscreen.tap(cx, cy);
      } else {
        await page.mouse.click(cx, cy);
      }
    }

    // Wait for content visibility and probe completion.
    const openResult = await frame
      .waitForFunction(
        ({ contSel }) => {
          const content = document.querySelector(contSel);
          const state = content?.getAttribute("data-state");
          const visible =
            Boolean(content) &&
            (state === null || state === "open") &&
            content.getBoundingClientRect().width > 0 &&
            content.getBoundingClientRect().height > 0 &&
            getComputedStyle(content).visibility !== "hidden" &&
            getComputedStyle(content).display !== "none";
          const probe = window.__menuProbe;
          return visible && (!probe || probe.done);
        },
        { contSel: contentSelector },
        { timeout: openTimeoutMs },
      )
      .then(() => true)
      .catch(() => false);

    // Give buffered Event Timing entries a brief chance to flush.
    const checkEventMatched = () =>
      frame
        .evaluate((preNow) => {
          const events = window.__perfEvents?.events;
          if (!Array.isArray(events)) return false;
          return events.some(
            (e) =>
              e.startTime >= preNow - 2 &&
              ["pointerdown", "click", "keydown", "pointerup"].includes(e.name),
          );
        }, setup.preNow)
        .catch(() => false);

    if (openResult && !(await checkEventMatched())) {
      await page.waitForTimeout(80);
    }

    // Read probe results, geometry, and Event Timing entry.
    const postOpen = await frame.evaluate(
      ({ contSel, itemSel, evKind, preNow }) => {
        const toRect = (r) =>
          r
            ? {
                x: r.x,
                y: r.y,
                width: r.width,
                height: r.height,
                top: r.top,
                right: r.right,
                bottom: r.bottom,
                left: r.left,
              }
            : null;
        const content = document.querySelector(contSel);
        const state = content?.getAttribute("data-state");
        const contentRect = toRect(content?.getBoundingClientRect());
        const opened =
          Boolean(content) &&
          (state === null || state === "open") &&
          Boolean(contentRect && contentRect.width > 0 && contentRect.height > 0) &&
          getComputedStyle(content).visibility !== "hidden" &&
          getComputedStyle(content).display !== "none";

        let itemBoxPresent = false;
        let usableItemReady = false;
        let candidateItems = [];
        let highlightedOrFocused = false;
        if (opened && content) {
          if (itemSel) {
            const itemsWithBox = [...content.querySelectorAll(itemSel)].filter((item) => {
              const r = item.getBoundingClientRect();
              const s = getComputedStyle(item);
              return r.width > 0 && r.height > 0 && s.visibility !== "hidden" && s.display !== "none";
            });
            itemBoxPresent = itemsWithBox.length > 0;
            // Distinguish merely having a box from being actually usable (enabled,
            // non-inert, pointer-events active, unclipped in frame, inside frame viewport,
            // and passing frame hit test). Host/iframe intersection and host hit testing
            // are verified immediately below for iframe scopes.
            for (const item of itemsWithBox) {
              const disabled =
                Boolean(item.disabled) ||
                item.getAttribute("aria-disabled") === "true" ||
                item.getAttribute("data-disabled") === "true" ||
                Boolean(item.closest("[inert], [hidden]"));
              if (disabled) continue;
              if (getComputedStyle(item).pointerEvents === "none") continue;
              const r = item.getBoundingClientRect();
              let clipLeft = 0;
              let clipTop = 0;
              let clipRight = window.innerWidth;
              let clipBottom = window.innerHeight;
              let cur = item;
              while (cur) {
                if (
                  cur.hasAttribute?.("popover") ||
                  Boolean(cur.matches?.(":popover-open, :modal")) ||
                  getComputedStyle(cur).position === "fixed"
                ) {
                  break;
                }
                const anc = cur.parentElement;
                if (!anc || anc === document.body || anc === document.documentElement) break;
                const as = getComputedStyle(anc);
                const clipX = ["hidden", "clip", "scroll", "auto"].includes(as.overflowX);
                const clipY = ["hidden", "clip", "scroll", "auto"].includes(as.overflowY);
                if (clipX || clipY) {
                  const ar = anc.getBoundingClientRect();
                  if (clipX) {
                    clipLeft = Math.max(clipLeft, ar.left);
                    clipRight = Math.min(clipRight, ar.right);
                  }
                  if (clipY) {
                    clipTop = Math.max(clipTop, ar.top);
                    clipBottom = Math.min(clipBottom, ar.bottom);
                  }
                }
                cur = anc;
              }
              const cx = r.left + r.width / 2;
              const cy = r.top + r.height / 2;
              if (
                cx < clipLeft ||
                cx >= clipRight ||
                cy < clipTop ||
                cy >= clipBottom ||
                cx < 0 ||
                cy < 0 ||
                cx >= window.innerWidth ||
                cy >= window.innerHeight
              ) {
                continue;
              }
              const hit = document.elementFromPoint(cx, cy);
              if (!hit || (hit !== item && !item.contains(hit))) continue;
              candidateItems.push({ cx, cy, frameClip: { left: clipLeft, top: clipTop, right: clipRight, bottom: clipBottom } });
            }
            usableItemReady = candidateItems.length > 0;
          } else {
            itemBoxPresent = true;
            usableItemReady = true;
          }
          highlightedOrFocused =
            content.contains(document.activeElement) ||
            Boolean(content.querySelector("[data-highlighted], [aria-selected='true'], :focus"));
        }

        const withinViewport =
          opened && contentRect
            ? contentRect.left >= -2 &&
              contentRect.top >= -2 &&
              contentRect.right <= window.innerWidth + 2 &&
              contentRect.bottom <= window.innerHeight + 2
            : null;

        const probe = window.__menuProbe || null;
        if (probe?.observer) {
          probe.observer.disconnect();
          probe.observer = null;
        }
        if (probe?.timer !== null && probe?.timer !== undefined) {
          clearTimeout(probe.timer);
          probe.timer = null;
        }

        // Match real PerformanceEventTiming entry. Missing => all nulls!
        const allEvents = Array.isArray(window.__perfEvents?.events)
          ? window.__perfEvents.events
          : [];
        const candidates = allEvents.filter(
          (e) =>
            e.startTime >= preNow - 2 &&
            ["pointerdown", "click", "keydown", "pointerup"].includes(e.name),
        );
        const preferredName = evKind === "keyboard" ? "keydown" : "pointerdown";
        const matched =
          candidates.find((e) => e.name === preferredName) ||
          candidates.find((e) => e.name === "click") ||
          candidates.find((e) => e.name === "pointerup") ||
          candidates[0] ||
          null;

        const timings = {
          inputDelayMs: null,
          processingDurationMs: null,
          eventTimingDurationMs: null,
          presentationDelayMs: null,
          eventTimingMatched: false,
          eventTimingEntryName: null,
        };
        if (matched) {
          timings.eventTimingMatched = true;
          timings.eventTimingEntryName = matched.name;
          if (Number.isFinite(matched.processingStart) && Number.isFinite(matched.startTime)) {
            timings.inputDelayMs = matched.processingStart - matched.startTime;
          }
          if (
            Number.isFinite(matched.processingEnd) &&
            Number.isFinite(matched.processingStart)
          ) {
            timings.processingDurationMs = matched.processingEnd - matched.processingStart;
          }
          if (Number.isFinite(matched.duration)) {
            timings.eventTimingDurationMs = matched.duration;
          }
          if (
            matched.duration > 0 &&
            Number.isFinite(matched.processingEnd) &&
            Number.isFinite(matched.startTime)
          ) {
            timings.presentationDelayMs = Math.max(
              0,
              matched.startTime + matched.duration - matched.processingEnd,
            );
          }
        }

        return {
          opened,
          itemBoxPresent,
          usableItemReady,
          candidateItems,
          highlightedOrFocused: highlightedOrFocused || Boolean(probe?.highlightedOrFocused),
          withinViewport,
          contentRect,
          scrollYAfter: window.scrollY,
          clientWidthAfter: document.documentElement.clientWidth,
          domObservationMs: probe?.domObservationMs ?? null,
          rafCallbackProxyMs: probe?.rafCallbackProxyMs ?? null,
          usableMenuMs: probe?.usableMenuMs ?? null,
          eventTiming: timings,
        };
      },
      {
        contSel: contentSelector,
        itemSel: itemSelector,
        evKind: inputKind,
        preNow: setup.preNow,
      },
    );

    // For iframe scopes, enforce host/iframe visible intersection and host-document
    // `elementFromPoint` hit-testing on `usableItemReady` so clipped or host-occluded
    // items never produce a false green.
    let finalUsableItemReady = postOpen.usableItemReady;
    let usableItemFailureReason = null;
    if (postOpen.opened && itemSelector && postOpen.usableItemReady && frame !== page.mainFrame()) {
      const frameEl = await frame.frameElement().catch(() => null);
      if (!frameEl) {
        finalUsableItemReady = false;
        usableItemFailureReason = "Iframe detached before host hit-test for usableItemReady";
      } else {
        const hostCheck = await frameEl
          .evaluate((el, candidates) => {
            const describe = (node) => {
              if (!node) return null;
              return (
                `${node.tagName ? node.tagName.toLowerCase() : "null"}` +
                (node.id ? `#${node.id}` : "") +
                (node.getAttribute?.("data-slot") ? `[data-slot="${node.getAttribute("data-slot")}"]` : "")
              );
            };
            const ir = el.getBoundingClientRect();
            let hLeft = Math.max(0, ir.left);
            let hTop = Math.max(0, ir.top);
            let hRight = Math.min(window.innerWidth, ir.right);
            let hBottom = Math.min(window.innerHeight, ir.bottom);
            let anc = el.parentElement;
            while (anc && anc !== document.body && anc !== document.documentElement) {
              const as = getComputedStyle(anc);
              const clipX = ["hidden", "clip", "scroll", "auto"].includes(as.overflowX);
              const clipY = ["hidden", "clip", "scroll", "auto"].includes(as.overflowY);
              if (clipX || clipY) {
                const ar = anc.getBoundingClientRect();
                if (clipX) {
                  hLeft = Math.max(hLeft, ar.left);
                  hRight = Math.min(hRight, ar.right);
                }
                if (clipY) {
                  hTop = Math.max(hTop, ar.top);
                  hBottom = Math.min(hBottom, ar.bottom);
                }
              }
              anc = anc.parentElement;
            }
            let lastReason = "No candidate item passed host/iframe intersection and hit test";
            for (const c of candidates) {
              const hx = ir.left + c.cx;
              const hy = ir.top + c.cy;
              const iLeft = Math.max(hLeft, ir.left + c.frameClip.left);
              const iTop = Math.max(hTop, ir.top + c.frameClip.top);
              const iRight = Math.min(hRight, ir.left + c.frameClip.right);
              const iBottom = Math.min(hBottom, ir.top + c.frameClip.bottom);
              if (
                iRight <= iLeft ||
                iBottom <= iTop ||
                hx < iLeft ||
                hx >= iRight ||
                hy < iTop ||
                hy >= iBottom
              ) {
                lastReason = `Menu items outside visible host/iframe intersection (centerInHost=${hx.toFixed(1)},${hy.toFixed(1)}; intersection=${iLeft.toFixed(1)},${iTop.toFixed(1)}..${iRight.toFixed(1)},${iBottom.toFixed(1)})`;
                continue;
              }
              const hit = document.elementFromPoint(hx, hy);
              if (hit === el) return { usable: true, reason: null };
              lastReason = `Iframe occluded in host document by ${describe(hit)}`;
            }
            return { usable: false, reason: lastReason };
          }, postOpen.candidateItems)
          .catch((e) => ({ usable: false, reason: e?.message ?? String(e) }));
        finalUsableItemReady = Boolean(hostCheck?.usable);
        usableItemFailureReason = hostCheck?.reason ?? null;
      }
    }

    record.assertions.opened = postOpen.opened;
    record.assertions.itemBoxPresent = postOpen.itemBoxPresent;
    record.assertions.usableItemReady = finalUsableItemReady;
    record.assertions.highlightedOrFocused = postOpen.highlightedOrFocused;
    record.assertions.withinViewport = postOpen.withinViewport;

    record.geometry.contentRect = postOpen.contentRect;
    record.geometry.scrollYAfter = postOpen.scrollYAfter;
    record.geometry.clientWidthAfter = postOpen.clientWidthAfter;
    record.geometry.hostScrollYAfter = await page
      .evaluate(() => window.scrollY)
      .catch(() => null);

    if (checkScrollStability) {
      record.assertions.scrollStable =
        Math.abs(postOpen.clientWidthAfter - setup.clientWidthBefore) <= 1 &&
        Math.abs(postOpen.scrollYAfter - setup.scrollYBefore) <= 2;
    }

    record.timings.inputDelayMs = postOpen.eventTiming.inputDelayMs;
    record.timings.processingDurationMs = postOpen.eventTiming.processingDurationMs;
    record.timings.eventTimingDurationMs = postOpen.eventTiming.eventTimingDurationMs;
    record.timings.presentationDelayMs = postOpen.eventTiming.presentationDelayMs;
    record.timings.eventTimingMatched = postOpen.eventTiming.eventTimingMatched;
    record.timings.eventTimingEntryName = postOpen.eventTiming.eventTimingEntryName;
    record.timings.domObservationMs = postOpen.domObservationMs;
    record.timings.rafCallbackProxyMs = postOpen.rafCallbackProxyMs;
    record.timings.usableMenuMs = postOpen.usableMenuMs;

    if (!postOpen.opened) {
      failReasons.push(`Content did not open: ${contentSelector}`);
    } else {
      if (itemSelector && !finalUsableItemReady) {
        failReasons.push(
          usableItemFailureReason
            ? `No usable item matching ${itemSelector}: ${usableItemFailureReason}`
            : `No usable item matching ${itemSelector}`,
        );
      }
      if (postOpen.withinViewport === false) {
        failReasons.push("Content rect overflowed viewport");
      }
      if (checkScrollStability && record.assertions.scrollStable === false) {
        failReasons.push("Viewport scroll or clientWidth shifted during open");
      }
    }

    // Selection or dismissal phase.
    if (postOpen.opened) {
      const waitDismissed = async (dismissStartPerf) => {
        const closed = await frame
          .waitForFunction(
            (contSel) => {
              const content = document.querySelector(contSel);
              if (!content) return true;
              const state = content.getAttribute("data-state");
              if (state !== null && state !== "open") return true;
              const rect = content.getBoundingClientRect();
              const style = getComputedStyle(content);
              return (
                rect.width <= 0 ||
                rect.height <= 0 ||
                style.visibility === "hidden" ||
                style.display === "none"
              );
            },
            contentSelector,
            { timeout: closeTimeoutMs },
          )
          .then(() => true)
          .catch(() => false);
        const endPerf = await frame.evaluate(() => performance.now()).catch(() => null);
        if (dismissStartPerf !== null && endPerf !== null) {
          record.timings.dismissMs = Math.max(0, endPerf - dismissStartPerf);
        }
        return closed;
      };

      if (selectItemText !== null) {
        const dismissStart = await frame.evaluate(() => performance.now()).catch(() => null);
        // Inspect the exact target item with real host/iframe intersection & dual-document
        // hit-testing. No forced clicks, no offscreen clicks, no scroll-to-center, no retries.
        const itemTarget = await inspectCheckedTarget(page, frame, {
          containerSelector: contentSelector,
          selector: itemSelector ?? "*",
          textIncludes: selectItemText,
        });
        record.geometry.selectedItemRect = itemTarget.rectInFrame ?? null;
        record.geometry.selectedItemRectInHost = itemTarget.rectInHost ?? null;
        record.geometry.visibleIntersectionInHost = itemTarget.visibleIntersectionInHost ?? null;
        record.geometry.selectedItemHitTest = {
          present: itemTarget.present,
          enabled: itemTarget.enabled,
          visible: itemTarget.visible,
          pointerEventsOk: itemTarget.pointerEventsOk,
          inFrameViewport: itemTarget.inFrameViewport,
          inIframeRect: itemTarget.inIframeRect,
          inHostViewport: itemTarget.inHostViewport,
          inVisibleIntersection: itemTarget.inVisibleIntersection,
          frameHitMatches: itemTarget.frameHitMatches,
          hostHitMatches: itemTarget.hostHitMatches,
          frameHitDescriptor: itemTarget.frameHitDescriptor,
          hostHitDescriptor: itemTarget.hostHitDescriptor,
          centerInHost: itemTarget.centerInHost,
          actionable: itemTarget.actionable,
          failureReason: itemTarget.failureReason,
        };

        if (!itemTarget.present) {
          record.assertions.selectionVerified = false;
          record.assertions.dismissed = false;
          failReasons.push(`Menu item not found: ${selectItemText}`);
        } else if (!itemTarget.actionable) {
          record.selectedText = itemTarget.text || selectItemText;
          record.assertions.selectionVerified = false;
          record.assertions.dismissed = false;
          failReasons.push(
            `Menu item "${selectItemText}" not actionable for real ${inputKind} input: ${itemTarget.failureReason}`,
          );
          // Close the open menu only after recording failure so later checks don't cascade.
          await page.keyboard.press("Escape").catch(() => {});
          await waitDismissed(null).catch(() => {});
        } else {
          record.selectedText = itemTarget.text || selectItemText;
          const cx = itemTarget.centerInHost.x;
          const cy = itemTarget.centerInHost.y;
          if (inputKind === "touch") {
            await page.touchscreen.tap(cx, cy);
          } else {
            await page.mouse.click(cx, cy);
          }
          const closed = await waitDismissed(dismissStart);
          record.assertions.dismissed = closed;
          if (!closed) failReasons.push("Menu did not dismiss after item selection");

          if (verifyOutputSelector && verifyOutputIncludes !== null) {
            const outText = await frame
              .locator(verifyOutputSelector)
              .first()
              .innerText({ timeout: closeTimeoutMs })
              .catch(() => null);
            record.outputText = outText ? outText.trim() : null;
            const ok = Boolean(outText && outText.includes(verifyOutputIncludes));
            record.assertions.selectionVerified = ok;
            if (!ok) {
              failReasons.push(
                `Output "${record.outputText ?? ""}" missing "${verifyOutputIncludes}"`,
              );
            }
          } else if (typeof verifySelection === "function") {
            const ok = Boolean(await verifySelection(frame, page, record));
            record.assertions.selectionVerified = ok;
            if (!ok) {
              failReasons.push(`Selection verification callback failed for "${selectItemText}"`);
            }
          } else {
            record.assertions.selectionVerified = false;
            failReasons.push(
              `Selection output verification required for "${selectItemText}" (provide verifyOutputSelector/verifyOutputIncludes or verifySelection)`,
            );
          }
        }
      } else if (dismissMode === "escape" || dismissMode === "outside") {
        const dismissStart = await frame.evaluate(() => performance.now()).catch(() => null);
        if (dismissMode === "escape") {
          await page.keyboard.press("Escape");
        } else {
          // Pick a safe outside point inside the same document as `frame` (avoiding the content rect).
          const cr = record.geometry.contentRect;
          let ox = 8;
          let oy = 8;
          if (cr && ox >= cr.left && ox <= cr.right && oy >= cr.top && oy <= cr.bottom) {
            ox = Math.max(4, (record.geometry.viewportWidth ?? 400) - 8);
            oy = 8;
          }
          if (frame !== page.mainFrame()) {
            const frameEl = await frame.frameElement().catch(() => null);
            if (frameEl) {
              await frameEl.evaluate((el) => {
                const r = el.getBoundingClientRect();
                if (r.top < 72 || r.bottom > window.innerHeight) {
                  el.scrollIntoView({ block: "center", behavior: "instant" });
                }
              }).catch(() => {});
            }
            const box = frameEl ? await frameEl.boundingBox().catch(() => null) : null;
            if (box) {
              const vpH = page.viewportSize()?.height ?? 900;
              const visTop = Math.max(box.y, 72);
              const visBottom = Math.min(box.y + box.height, vpH - 8);
              const targetX = box.x + Math.min(Math.max(4, ox), Math.max(4, box.width - 4));
              const targetY =
                visBottom > visTop + 8
                  ? Math.min(Math.max(box.y + oy, visTop + 4), visBottom - 4)
                  : box.y + Math.min(Math.max(4, oy), Math.max(4, box.height - 4));
              ox = targetX;
              oy = targetY;
            }
          }
          await page.mouse.click(ox, oy);
        }
        const closed = await waitDismissed(dismissStart);
        record.assertions.dismissed = closed;
        if (!closed) {
          failReasons.push(`Menu did not dismiss via ${dismissMode}`);
          // Defensive cleanup after recording failure so subsequent steps don't cascade-timeout.
          if (dismissMode === "outside") {
            await page.keyboard.press("Escape").catch(() => {});
            await waitDismissed(null).catch(() => {});
          }
        }

        if (closed && expectFocusReturn) {
          const focused = await frame
            .evaluate((trigSel) => {
              const trig = document.querySelector(trigSel);
              const active = document.activeElement;
              return Boolean(trig && active && (active === trig || trig.contains(active)));
            }, triggerSelector)
            .catch(() => false);
          record.assertions.focusReturned = focused;
          if (!focused) failReasons.push(`Focus did not return to trigger: ${triggerSelector}`);
        } else if (expectFocusReturn) {
          record.assertions.focusReturned = false;
        }
      } else {
        // dismissMode === "none"
        record.assertions.dismissed = null;
        record.assertions.focusReturned = null;
      }
    }

    // Settle time from start to final observation when both exist.
    if (record.timings.rafCallbackProxyMs !== null && record.timings.dismissMs !== null) {
      record.timings.settleMs = record.timings.rafCallbackProxyMs + record.timings.dismissMs;
    } else if (record.timings.rafCallbackProxyMs !== null) {
      record.timings.settleMs = record.timings.rafCallbackProxyMs;
    }

    const assertionValues = Object.values(record.assertions).filter((v) => v !== null);
    record.passed = assertionValues.every((v) => v === true);
    record.failureReason = failReasons.length > 0 ? failReasons.join("; ") : null;
    return record;
  } catch (err) {
    record.passed = false;
    record.failureReason = err?.message ?? String(err);
    return record;
  }
}

/**
 * Create a fresh browser context configured for `profile`, install observers
 * and condition routing, attach error collectors, and configure CDP throttling.
 */
export async function createPageContext(
  browser,
  profile,
  { condition, basePath, installConditionRoute, errors, label },
) {
  const context = await browser.newContext({
    viewport: profile.viewport,
    hasTouch: profile.hasTouch,
    isMobile: profile.isMobile,
    reducedMotion: profile.reducedMotion,
  });
  await installPerfObservers(context);
  const routeController = await installConditionRoute(context, { condition, basePath });
  const page = await context.newPage();
  attachErrorCollectors(page, label, errors);
  const cdp = await context.newCDPSession(page);
  if (profile.cpuThrottleRate > 1) {
    await cdp.send("Emulation.setCPUThrottlingRate", { rate: profile.cpuThrottleRate });
  }
  return { context, page, cdp, routeController };
}

/**
 * Create an empty structured result bucket for one workload.
 */
export function createResultBucket(workloadId) {
  return {
    workload: workloadId,
    coldLoads: [],
    interactions: [],
    frameSamples: [],
    memorySnapshots: [],
    idleChecks: [],
    traces: [],
    assertions: [],
    rejectedRuns: [],
    companionChecks: [],
    errors: [],
    notes: [],
  };
}
