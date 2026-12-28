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
      paints: [],
      longTasks: [],
      timeOrigin: performance.timeOrigin,
    };
    window.__perfEvents = perfState;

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
        if (!entry.hadRecentInput && typeof entry.value === "number") {
          perfState.cls += entry.value;
        }
      }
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

  // Optional: keyboard-activate the first deferred card.
  let keyboardActivatedIndex = -1;
  if (checkKeyboardActivate && preScrollDeferredPlaceholders > 0) {
    const firstActivate = page.locator(".docs-specimen-card .docs-embed-activate").first();
    if ((await firstActivate.count().catch(() => 0)) > 0) {
      const cardIdx = await page
        .evaluate(() => {
          const btn = document.querySelector(".docs-specimen-card .docs-embed-activate");
          if (!btn) return -1;
          btn.focus({ preventScroll: true });
          const card = btn.closest(".docs-specimen-card");
          if (!card) return -1;
          return [...document.querySelectorAll(".docs-specimen-card")].indexOf(card);
        })
        .catch(() => -1);
      if (cardIdx >= 0) {
        await page.keyboard.press("Enter").catch(() => {});
      }

      const bootOk =
        cardIdx >= 0
          ? await page
              .waitForFunction(
                (idx) => {
                  const card = document.querySelectorAll(".docs-specimen-card")[idx];
                  if (!card) return false;
                  const slot = card.matches("[data-embed-state]")
                    ? card
                    : card.querySelector("[data-embed-state]");
                  if (!slot || slot.getAttribute("data-embed-state") !== "active") return false;
                  const iframe = card.querySelector("iframe.docs-embed-frame");
                  if (!iframe) return false;
                  const doc = iframe.contentDocument;
                  if (!doc || doc.readyState !== "complete") return false;
                  const stage = doc.getElementById("embed-stage");
                  return Boolean(stage && stage.childElementCount > 0);
                },
                cardIdx,
                { timeout: perCardTimeoutMs },
              )
              .then(() => true)
              .catch(() => false)
          : false;

      const focusKept = await page
        .evaluate(() => document.activeElement !== document.body)
        .catch(() => false);
      keyboardActivateVerified = Boolean(bootOk && focusKept);
      if (bootOk) keyboardActivatedIndex = cardIdx;
    } else {
      keyboardActivateVerified = false;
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
  const clsAfterScroll = await page
    .evaluate(() =>
      typeof window.__perfEvents?.cls === "number" ? window.__perfEvents.cls : null,
    )
    .catch(() => null);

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
    reasons.push("keyboard Enter activation failed or lost focus");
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
    returnVisitRetained,
    clsAfterScroll,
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
    const cls = typeof perfEvents.cls === "number" ? perfEvents.cls : null;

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
      ({ trigSel, contSel, itemSel, evType, mName, timeoutMs }) => {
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
        if (trig && typeof trig.scrollIntoView === "function") {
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

        let usableItemReady = false;
        let highlightedOrFocused = false;
        if (opened && content) {
          if (itemSel) {
            const items = [...content.querySelectorAll(itemSel)].filter((item) => {
              const r = item.getBoundingClientRect();
              const s = getComputedStyle(item);
              return r.width > 0 && r.height > 0 && s.visibility !== "hidden" && s.display !== "none";
            });
            usableItemReady = items.length > 0;
          } else {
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
          usableItemReady,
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

    record.assertions.opened = postOpen.opened;
    record.assertions.usableItemReady = postOpen.usableItemReady;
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
      if (itemSelector && !postOpen.usableItemReady) {
        failReasons.push(`No usable item matching ${itemSelector}`);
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
        const itemLoc = frame
          .locator(`${contentSelector} ${itemSelector ?? "*"}`)
          .filter({ hasText: selectItemText })
          .first();
        const itemExists = (await itemLoc.count().catch(() => 0)) > 0;
        if (!itemExists) {
          record.assertions.selectionVerified = false;
          record.assertions.dismissed = false;
          failReasons.push(`Menu item not found: ${selectItemText}`);
        } else {
          record.selectedText = (await itemLoc.innerText().catch(() => selectItemText)).trim();
          await itemLoc.click({ timeout: closeTimeoutMs });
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
          } else {
            record.assertions.selectionVerified = true;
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
