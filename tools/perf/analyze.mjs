// Pure-Node timing and Chromium trace analyzer for ARIADYNE UI Phase 9.1
// performance benchmarking. Uses only Node built-ins (zero npm dependencies).
//
// Critical measurement invariants (docs/PERFORMANCE.md):
// - Traced actions contribute to functional checks, never ordinary latency samples.
// - Missing Event Timing values stay null and increment missingCount; never coerce to 0.
// - rAF callback timing (rafCallbackProxyMs) is kept strictly separate from real
//   Event Timing presentation delay (presentationDelayMs).
// - Every outlier (>= 200 ms, or > 2 * p95 when p95 >= 50 ms) is preserved with metadata.
// - Provisional hardware-dependent budgets are marked "unverified" (never "pass")
//   under software rendering, CPU throttling, missing Event Timing, or Chromium-only runs.

import zlib from "node:zlib";

const MIB = 1024 * 1024;
const DELIVERY_INVESTIGATE_BYTES = 1.5 * MIB; // 1,572,864
const DELIVERY_REDUCE_BYTES = 2.0 * MIB; // 2,097,152

const MARK_PHASES = new Set(["I", "i", "R", "b", "B", "X"]);
const STYLE_EVENT_NAMES = new Set(["UpdateLayoutTree", "RecalculateStyles"]);
const STYLE_INVALIDATION_NAMES = new Set([
  "StyleRecalcInvalidationTracking",
  "ScheduleStyleRecalculation",
]);
const LAYOUT_INVALIDATION_NAMES = new Set([
  "LayoutInvalidationTracking",
  "InvalidateLayout",
]);
const ENCLOSING_INITIATOR_NAMES = new Set([
  "FunctionCall",
  "FireAnimationFrame",
  "EventDispatch",
  "MutationObserver",
  "ResizeObserver",
]);

function isFiniteNumber(v) {
  return typeof v === "number" && Number.isFinite(v);
}

function round(n, digits = 3) {
  if (!isFiniteNumber(n)) return null;
  const f = 10 ** digits;
  return Math.round(n * f) / f;
}

/** R-7 linear-interpolated quantile over a pre-sorted ascending numeric array. */
function quantile(sorted, q) {
  const n = sorted.length;
  if (n === 0) return null;
  if (n === 1) return sorted[0];
  const pos = (n - 1) * q;
  const lo = Math.floor(pos);
  const hi = Math.ceil(pos);
  const frac = pos - lo;
  return sorted[lo] + (sorted[hi] - sorted[lo]) * frac;
}

function compareVisitKeys(a, b) {
  const na = Number(a);
  const nb = Number(b);
  if (Number.isFinite(na) && Number.isFinite(nb) && String(a) !== "" && String(b) !== "") {
    return na - nb;
  }
  return String(a).localeCompare(String(b));
}

function extractSample(entry) {
  if (entry !== null && typeof entry === "object" && !Array.isArray(entry)) {
    const { value, ...meta } = entry;
    return { rawValue: value, meta };
  }
  return { rawValue: entry, meta: {} };
}

/**
 * Compute distribution statistics over raw numeric samples or `{ value, ...meta }` objects.
 * Missing values (`null`, `undefined`, non-finite numbers) increment `missingCount` and
 * are never coerced to `0`.
 */
export function computeDistribution(
  values,
  { budgetMs = null, outlierThresholdMs = 200, perVisitValues = null } = {},
) {
  const input = Array.isArray(values) ? values : [];
  const validEntries = [];
  let missingCount = 0;

  for (let i = 0; i < input.length; i += 1) {
    const { rawValue, meta } = extractSample(input[i]);
    if (isFiniteNumber(rawValue)) {
      validEntries.push({ value: rawValue, index: i, ...meta });
    } else {
      missingCount += 1;
    }
  }

  const count = input.length;
  const validCount = validEntries.length;

  let min = null;
  let median = null;
  let p75 = null;
  let p95 = null;
  let max = null;
  let iqr = null;
  let missRate = null;
  let outliers = [];

  if (validCount > 0) {
    const sorted = validEntries.map((e) => e.value).sort((a, b) => a - b);
    min = sorted[0];
    max = sorted[sorted.length - 1];
    const p25 = quantile(sorted, 0.25);
    median = quantile(sorted, 0.5);
    p75 = quantile(sorted, 0.75);
    p95 = quantile(sorted, 0.95);
    iqr = p75 - p25;
    if (budgetMs !== null && isFiniteNumber(budgetMs)) {
      const misses = validEntries.reduce((acc, e) => acc + (e.value > budgetMs ? 1 : 0), 0);
      missRate = misses / validCount;
    }
    const dynamicThreshold = p95 !== null && p95 >= 50 ? 2 * p95 : Infinity;
    outliers = validEntries
      .filter((e) => e.value >= outlierThresholdMs || e.value > dynamicThreshold)
      .sort((a, b) => b.value - a.value);
  }

  const perVisitMedians = [];
  if (perVisitValues instanceof Map) {
    for (const [visit, arr] of perVisitValues.entries()) {
      const nums = [];
      for (const item of Array.isArray(arr) ? arr : []) {
        const { rawValue } = extractSample(item);
        if (isFiniteNumber(rawValue)) nums.push(rawValue);
      }
      if (nums.length > 0) {
        nums.sort((a, b) => a - b);
        perVisitMedians.push({ visit, median: quantile(nums, 0.5), count: nums.length });
      }
    }
  } else if (perVisitValues !== null && typeof perVisitValues === "object") {
    for (const [visit, arr] of Object.entries(perVisitValues)) {
      const nums = [];
      for (const item of Array.isArray(arr) ? arr : []) {
        const { rawValue } = extractSample(item);
        if (isFiniteNumber(rawValue)) nums.push(rawValue);
      }
      if (nums.length > 0) {
        nums.sort((a, b) => a - b);
        perVisitMedians.push({ visit, median: quantile(nums, 0.5), count: nums.length });
      }
    }
  } else if (validEntries.some((e) => e.visit !== undefined && e.visit !== null)) {
    const grouped = new Map();
    for (const entry of validEntries) {
      if (entry.visit === undefined || entry.visit === null) continue;
      if (!grouped.has(entry.visit)) grouped.set(entry.visit, []);
      grouped.get(entry.visit).push(entry.value);
    }
    for (const [visit, nums] of grouped.entries()) {
      nums.sort((a, b) => a - b);
      perVisitMedians.push({ visit, median: quantile(nums, 0.5), count: nums.length });
    }
  }

  perVisitMedians.sort((a, b) => compareVisitKeys(a.visit, b.visit));

  let perVisitSpread = null;
  let worstVisit = null;
  if (perVisitMedians.length > 0) {
    const meds = perVisitMedians.map((v) => v.median);
    const minMedian = Math.min(...meds);
    const maxMedian = Math.max(...meds);
    perVisitSpread = { minMedian, maxMedian, range: maxMedian - minMedian };
    // The worst visit median and the slowest individual action can differ.
    worstVisit = { ...perVisitMedians.find((v) => v.median === maxMedian) };
  }
  const peak = validEntries.find((e) => e.value === max);

  return {
    count,
    validCount,
    missingCount,
    min,
    median,
    p75,
    p95,
    max,
    maxVisit: peak?.visit ?? null,
    maxRep: peak?.rep ?? null,
    worstVisit,
    iqr,
    missRate,
    perVisitMedians,
    perVisitSpread,
    outliers,
  };
}

const NON_DOCUMENT_URL_EVENTS = new Set([
  "FunctionCall",
  "EvaluateScript",
  "v8.compile",
  "ParseAuthorStyleSheet",
  "ResourceSendRequest",
  "ResourceReceiveResponse",
  "ResourceReceivedData",
  "ResourceFinish",
]);

function recordFrame(frames, frameId, { url = "", pid = null, name = "", overwriteUrl = true } = {}) {
  if (!frameId) return;
  const key = String(frameId);
  const existing = frames.get(key) ?? { url: "", pid: null, name: "", isEmbed: false };
  const nextUrl = overwriteUrl ? (url || existing.url || "") : (existing.url || url || "");
  const nextPid = pid !== null && pid !== undefined ? pid : existing.pid;
  const nextName = name || existing.name || "";
  frames.set(key, {
    url: nextUrl,
    pid: nextPid,
    name: nextName,
    isEmbed: /\/embed\//i.test(nextUrl),
  });
}

/**
 * Parse and index a Chromium trace from a raw object, event array, JSON string,
 * or Buffer/Uint8Array (auto-decompressing gzip magic bytes `0x1f 0x8b`).
 */
export function parseTrace(input) {
  let raw = input;
  if (input instanceof Uint8Array || Buffer.isBuffer(input)) {
    const buf = Buffer.isBuffer(input) ? input : Buffer.from(input.buffer, input.byteOffset, input.byteLength);
    const text =
      buf.length >= 2 && buf[0] === 0x1f && buf[1] === 0x8b
        ? zlib.gunzipSync(buf).toString("utf8")
        : buf.toString("utf8");
    raw = JSON.parse(text);
  } else if (typeof input === "string") {
    raw = JSON.parse(input);
  }

  let traceEvents = [];
  let metadata = {};
  if (Array.isArray(raw)) {
    traceEvents = raw;
  } else if (raw && typeof raw === "object") {
    traceEvents = Array.isArray(raw.traceEvents) ? raw.traceEvents : [];
    metadata = raw.metadata && typeof raw.metadata === "object" ? raw.metadata : {};
  }

  const threads = new Map();
  const processes = new Map();
  const frames = new Map();
  const marksByName = new Map();

  for (const ev of traceEvents) {
    if (!ev || typeof ev !== "object") continue;
    const args = ev.args && typeof ev.args === "object" ? ev.args : {};
    const data = args.data && typeof args.data === "object" ? args.data : {};
    const beginData = args.beginData && typeof args.beginData === "object" ? args.beginData : {};

    if (ev.ph === "M") {
      if (ev.name === "thread_name" && ev.pid !== undefined && ev.tid !== undefined) {
        threads.set(`${ev.pid}:${ev.tid}`, {
          pid: ev.pid,
          tid: ev.tid,
          name: String(args.name ?? ""),
        });
      } else if (ev.name === "process_name" && ev.pid !== undefined) {
        processes.set(ev.pid, String(args.name ?? ""));
      }
    }

    if (ev.name === "TracingStartedInBrowser" && Array.isArray(data.frames)) {
      for (const f of data.frames) {
        if (!f || typeof f !== "object") continue;
        recordFrame(frames, f.frame, {
          url: f.url ?? "",
          pid: f.processId ?? ev.pid ?? null,
          name: f.name ?? "",
        });
      }
    } else if (ev.name === "CommitLoad") {
      recordFrame(frames, data.frame ?? args.frame, {
        url: data.url ?? args.url ?? "",
        pid: ev.pid ?? null,
        name: data.name ?? "",
      });
    } else if (ev.name === "FrameCommittedInBrowser") {
      recordFrame(frames, data.frame ?? args.frame, {
        url: data.url ?? args.url ?? "",
        pid: data.processId ?? ev.pid ?? null,
        name: data.name ?? "",
      });
    } else if (ev.name === "SetLayerTreeId") {
      recordFrame(frames, data.frame ?? args.frame, {
        url: data.url ?? args.url ?? "",
        pid: ev.pid ?? null,
        name: data.name ?? "",
      });
    } else if (!NON_DOCUMENT_URL_EVENTS.has(ev.name)) {
      const candidateFrame = data.frame ?? beginData.frame ?? args.frame;
      const candidateUrl = data.url ?? args.url;
      if (candidateFrame && candidateUrl) {
        recordFrame(frames, candidateFrame, {
          url: candidateUrl,
          pid: ev.pid ?? null,
          overwriteUrl: false,
        });
      }
    }

    const cat = typeof ev.cat === "string" ? ev.cat : "";
    if (
      (cat.includes("blink.user_timing") || cat.includes("user_timing")) &&
      MARK_PHASES.has(ev.ph) &&
      typeof ev.name === "string" &&
      ev.name.length > 0 &&
      isFiniteNumber(ev.ts)
    ) {
      const entry = {
        name: ev.name,
        ts: ev.ts,
        pid: ev.pid ?? null,
        tid: ev.tid ?? null,
        ph: ev.ph,
        args,
      };
      if (!marksByName.has(ev.name)) marksByName.set(ev.name, []);
      marksByName.get(ev.name).push(entry);
    }
  }

  for (const list of marksByName.values()) {
    list.sort((a, b) => a.ts - b.ts);
  }

  return {
    traceEvents,
    metadata,
    threads,
    processes,
    frames,
    marksByName,
  };
}

/**
 * Normalize trace events by pairing `"B"`/`"E"` duration pairs on each `pid:tid`
 * thread into synthetic `"X"` events while preserving original events and durations.
 */
function normalizeDurationEvents(traceEvents) {
  const stacks = new Map();
  const out = [];
  const sorted = traceEvents
    .filter((ev) => ev && typeof ev === "object" && isFiniteNumber(ev.ts))
    .map((ev, idx) => ({ ev, idx }))
    .sort((a, b) => a.ev.ts - b.ev.ts || a.idx - b.idx);

  for (const { ev } of sorted) {
    if (ev.ph === "M") continue;
    const key = `${ev.pid ?? ""}:${ev.tid ?? ""}`;
    if (ev.ph === "B") {
      if (!stacks.has(key)) stacks.set(key, []);
      const synth = { ...ev, ph: "X", dur: 0, _paired: false, _rawBegin: true };
      stacks.get(key).push(synth);
      out.push(synth);
    } else if (ev.ph === "E") {
      const stack = stacks.get(key);
      if (stack && stack.length > 0) {
        let matchIdx = stack.length - 1;
        while (matchIdx >= 0 && stack[matchIdx].name !== ev.name) {
          matchIdx -= 1;
        }
        const begin = matchIdx >= 0 ? stack.splice(matchIdx, 1)[0] : stack.pop();
        begin.dur = Math.max(0, ev.ts - begin.ts);
        begin._paired = true;
        if (ev.args && typeof ev.args === "object") {
          begin.args = { ...(begin.args ?? {}), ...ev.args };
        }
      }
    } else {
      out.push(ev);
    }
  }

  return out;
}

function getEventDurMs(ev) {
  return isFiniteNumber(ev.dur) && ev.dur >= 0 ? ev.dur / 1000 : 0;
}

function getEventFrameId(ev) {
  const args = ev.args && typeof ev.args === "object" ? ev.args : {};
  return args.beginData?.frame ?? args.data?.frame ?? args.frame ?? null;
}

function extractStackTop(stackTrace) {
  if (!Array.isArray(stackTrace) || stackTrace.length === 0) return null;
  const pick = (frame) => {
    if (!frame || typeof frame !== "object") return null;
    return {
      functionName: String(frame.functionName ?? frame.function_name ?? "") || "(anonymous)",
      url: String(frame.url ?? ""),
      lineNumber: isFiniteNumber(frame.lineNumber ?? frame.line_number) ? (frame.lineNumber ?? frame.line_number) : null,
      columnNumber: isFiniteNumber(frame.columnNumber ?? frame.column_number) ? (frame.columnNumber ?? frame.column_number) : null,
    };
  };
  for (const frame of stackTrace) {
    const info = pick(frame);
    if (!info) continue;
    const name = info.functionName.trim();
    if (name && name !== "(anonymous)" && name.length > 2) {
      return info;
    }
  }
  return pick(stackTrace[0]);
}

function extractEnclosingInfo(ev) {
  const data = ev.args?.data && typeof ev.args.data === "object" ? ev.args.data : {};
  const fnName = String(data.functionName ?? "").trim();
  const type = String(data.type ?? "").trim();
  const url = String(data.url ?? "");
  const lineNumber = isFiniteNumber(data.lineNumber) ? data.lineNumber : null;
  const columnNumber = isFiniteNumber(data.columnNumber) ? data.columnNumber : null;
  if (fnName) {
    return { functionName: fnName, url, lineNumber, columnNumber };
  }
  if (ev.name === "EventDispatch" && type) {
    return { functionName: `EventDispatch:${type}`, url, lineNumber, columnNumber };
  }
  if (ev.name === "FireAnimationFrame") {
    return { functionName: "FireAnimationFrame", url, lineNumber, columnNumber };
  }
  return {
    functionName: ev.name || "(anonymous)",
    url,
    lineNumber,
    columnNumber,
  };
}

function emptyWindowResult({ markName = null, markMatched = false, markMatchType = "none", reason = null } = {}) {
  return {
    found: false,
    markName,
    markMatched,
    markMatchType,
    matchedMarkName: null,
    startUs: null,
    endUs: null,
    windowMs: null,
    anchorPid: null,
    anchorTid: null,
    reason,
    updateLayoutTree: { count: 0, totalMs: 0, maxMs: 0, totalElementsAffected: 0, events: [] },
    layout: { count: 0, totalMs: 0, maxMs: 0, events: [] },
    functionCall: { count: 0, totalMs: 0, maxMs: 0, outliersOver200ms: [] },
    fireAnimationFrame: { count: 0, totalMs: 0, maxMs: 0 },
    paintAndComposite: { paintCount: 0, paintTotalMs: 0, compositeLayersCount: 0, compositeTotalMs: 0 },
    eventTimingFromTrace: {
      matched: false,
      inputDelayMs: null,
      processingMs: null,
      presentationDelayMs: null,
      totalDurationMs: null,
    },
    framePacing: {
      mainThreadFrameCount: 0,
      mainThreadWorkP50Ms: null,
      mainThreadWorkP95Ms: null,
      mainThreadWorkMaxMs: null,
      missedRefreshes: 0,
      missedRefreshRate: null,
      stallsOver50ms: 0,
      repeatedStallsOver50ms: false,
      pipelineFramesCount: 0,
    },
    initiators: [],
    documentSplit: {
      host: { styleCount: 0, styleMs: 0, layoutCount: 0, layoutMs: 0, functionCallMs: 0 },
      childEmbeds: { styleCount: 0, styleMs: 0, layoutCount: 0, layoutMs: 0, functionCallMs: 0, frameUrls: [] },
      sharedThreadUnattributed: { styleCount: 0, styleMs: 0, layoutCount: 0, layoutMs: 0, functionCallMs: 0 },
      note: "No window resolved.",
    },
  };
}

function getRendererThreadKeys(parsedTrace) {
  const keys = new Set();
  for (const [key, info] of parsedTrace.threads.entries()) {
    if (/CrRendererMain/i.test(info.name)) {
      keys.add(key);
    }
  }
  if (keys.size === 0) {
    for (const [pid, name] of parsedTrace.processes.entries()) {
      if (/renderer/i.test(name)) {
        for (const [key, info] of parsedTrace.threads.entries()) {
          if (info.pid === pid) keys.add(key);
        }
      }
    }
  }
  return keys;
}

function summarizeEventTiming(events, startUs, endUs) {
  const asyncBegins = new Map();
  const candidates = [];

  for (const ev of events) {
    if (ev.name !== "EventTiming") continue;
    const args = ev.args && typeof ev.args === "object" ? ev.args : {};
    const d = args.data && typeof args.data === "object" ? args.data : {};

    if (ev.ph === "b" && ev.id !== undefined) {
      asyncBegins.set(`${ev.pid}:${ev.id}`, ev);
      continue;
    }
    if (ev.ph === "e" && ev.id !== undefined) {
      const begin = asyncBegins.get(`${ev.pid}:${ev.id}`);
      if (begin) {
        const bd = begin.args?.data && typeof begin.args.data === "object" ? begin.args.data : {};
        const merged = { ...bd, ...d };
        const bStart = begin.ts;
        const bEnd = ev.ts;
        if (bEnd >= startUs && bStart <= endUs) {
          candidates.push({
            ev: begin,
            durUs: Math.max(0, bEnd - bStart),
            d: merged,
          });
        }
        asyncBegins.delete(`${ev.pid}:${ev.id}`);
        continue;
      }
    }

    const evStart = ev.ts;
    const evEnd = ev.ts + (isFiniteNumber(ev.dur) && ev.dur > 0 ? ev.dur : 0);
    if (evEnd >= startUs && evStart <= endUs) {
      candidates.push({
        ev,
        durUs: isFiniteNumber(ev.dur) && ev.dur >= 0 ? ev.dur : null,
        d,
      });
    }
  }

  // Handle unclosed async begins that overlap the window.
  for (const begin of asyncBegins.values()) {
    const bd = begin.args?.data && typeof begin.args.data === "object" ? begin.args.data : {};
    if (begin.ts >= startUs && begin.ts <= endUs) {
      candidates.push({ ev: begin, durUs: null, d: bd });
    }
  }

  if (candidates.length === 0) {
    return {
      matched: false,
      inputDelayMs: null,
      processingMs: null,
      presentationDelayMs: null,
      totalDurationMs: null,
    };
  }

  const parsed = candidates.map(({ durUs, d }) => {
    const originMs = isFiniteNumber(d.startTime)
      ? d.startTime
      : isFiniteNumber(d.timeStamp)
        ? d.timeStamp
        : null;
    const totalDurationMs = isFiniteNumber(d.duration)
      ? d.duration
      : durUs !== null && durUs > 0
        ? durUs / 1000
        : null;
    const inputDelayMs = isFiniteNumber(d.inputDelay)
      ? d.inputDelay
      : isFiniteNumber(d.processingStart) && originMs !== null
        ? Math.max(0, d.processingStart - originMs)
        : null;
    const processingMs = isFiniteNumber(d.processingDuration)
      ? d.processingDuration
      : isFiniteNumber(d.processingEnd) && isFiniteNumber(d.processingStart)
        ? Math.max(0, d.processingEnd - d.processingStart)
        : null;
    const presentationDelayMs = isFiniteNumber(d.presentationDelay)
      ? d.presentationDelay
      : totalDurationMs !== null && isFiniteNumber(d.processingEnd) && originMs !== null
        ? Math.max(0, originMs + totalDurationMs - d.processingEnd)
        : null;
    const hasDetail =
      totalDurationMs !== null ||
      inputDelayMs !== null ||
      processingMs !== null ||
      presentationDelayMs !== null;
    return {
      hasDetail,
      inputDelayMs,
      processingMs,
      presentationDelayMs,
      totalDurationMs,
      interactionId: isFiniteNumber(d.interactionId) ? d.interactionId : 0,
    };
  });

  // Prefer entries with an interactionId or longest duration and real timing fields.
  const detailed = parsed.filter((p) => p.hasDetail);
  if (detailed.length === 0) {
    return {
      matched: false,
      inputDelayMs: null,
      processingMs: null,
      presentationDelayMs: null,
      totalDurationMs: null,
    };
  }

  detailed.sort(
    (a, b) =>
      (b.interactionId > 0 ? 1 : 0) - (a.interactionId > 0 ? 1 : 0) ||
      (b.totalDurationMs ?? -1) - (a.totalDurationMs ?? -1),
  );
  const best = detailed[0];
  return {
    matched: true,
    inputDelayMs: best.inputDelayMs,
    processingMs: best.processingMs,
    presentationDelayMs: best.presentationDelayMs,
    totalDurationMs: best.totalDurationMs,
  };
}

function summarizeFramePacing(windowEvents, nominalRefreshMs = 1000 / 60) {
  const bmtfEvents = [];
  const commitEvents = [];
  const pipelineEvents = [];
  const seenPipelineSeq = new Set();
  let droppedPipelineCount = 0;

  for (const ev of windowEvents) {
    if (ev.name === "BeginMainThreadFrame") {
      bmtfEvents.push(ev);
    } else if (ev.name === "Commit") {
      commitEvents.push(ev);
    } else if (ev.name === "PipelineReporter") {
      const reporter = ev.args?.chrome_frame_reporter ?? ev.args?.data ?? ev.args ?? {};
      const seq = reporter.frame_sequence;
      if (seq !== undefined) {
        if (!seenPipelineSeq.has(seq)) {
          seenPipelineSeq.add(seq);
          pipelineEvents.push(ev);
          if (reporter.state === "STATE_DROPPED") droppedPipelineCount += 1;
        }
      } else {
        pipelineEvents.push(ev);
        if (reporter.state === "STATE_DROPPED") droppedPipelineCount += 1;
      }
    }
  }

  const workDurationsMs = [];
  for (let i = 0; i < bmtfEvents.length; i += 1) {
    const ev = bmtfEvents[i];
    if (isFiniteNumber(ev.dur) && ev.dur > 0) {
      workDurationsMs.push(ev.dur / 1000);
    } else {
      const nextTs = i + 1 < bmtfEvents.length ? bmtfEvents[i + 1].ts : ev.ts + 200_000;
      const commit = commitEvents.find(
        (c) => c.pid === ev.pid && c.tid === ev.tid && c.ts >= ev.ts && c.ts <= nextTs,
      );
      if (commit) {
        workDurationsMs.push(Math.max(0, (commit.ts - ev.ts) / 1000));
      }
    }
  }

  const dist = computeDistribution(workDurationsMs);
  const stallsOver50ms = workDurationsMs.filter((d) => d > 50).length;
  const repeatedStallsOver50ms = stallsOver50ms >= 2;
  const pipelineFramesCount = pipelineEvents.length;

  let missedRefreshes = 0;
  let missedRefreshRate = null;
  if (pipelineFramesCount > 0) {
    missedRefreshes = droppedPipelineCount;
    missedRefreshRate = droppedPipelineCount / pipelineFramesCount;
  } else if (workDurationsMs.length > 0) {
    missedRefreshes = workDurationsMs.filter((d) => d > nominalRefreshMs).length;
    missedRefreshRate = missedRefreshes / workDurationsMs.length;
  }

  return {
    mainThreadFrameCount: bmtfEvents.length,
    mainThreadWorkP50Ms: dist.median,
    mainThreadWorkP95Ms: dist.p95,
    mainThreadWorkMaxMs: dist.max,
    missedRefreshes,
    missedRefreshRate,
    stallsOver50ms,
    repeatedStallsOver50ms,
    pipelineFramesCount,
  };
}

function attributeInitiators(targetEvents, allThreadEvents, isStyleFn) {
  const invalidationByThread = new Map();
  const enclosingByThread = new Map();

  for (const ev of allThreadEvents) {
    const tKey = `${ev.pid ?? ""}:${ev.tid ?? ""}`;
    if (STYLE_INVALIDATION_NAMES.has(ev.name) || LAYOUT_INVALIDATION_NAMES.has(ev.name)) {
      if (!invalidationByThread.has(tKey)) invalidationByThread.set(tKey, []);
      invalidationByThread.get(tKey).push(ev);
    }
    if (ENCLOSING_INITIATOR_NAMES.has(ev.name) && isFiniteNumber(ev.dur) && ev.dur > 0) {
      if (!enclosingByThread.has(tKey)) enclosingByThread.set(tKey, []);
      enclosingByThread.get(tKey).push(ev);
    }
  }

  const groups = new Map();
  const usedInvalidations = new Set();
  const lastSeenByThreadKind = new Map();

  for (const ev of targetEvents) {
    const isStyle = isStyleFn(ev);
    const durMs = getEventDurMs(ev);
    const tKey = `${ev.pid ?? ""}:${ev.tid ?? ""}`;
    const evFrame = getEventFrameId(ev);
    const args = ev.args && typeof ev.args === "object" ? ev.args : {};

    let functionName = "";
    let url = "";
    let lineNumber = null;
    let columnNumber = null;
    let reason = "";
    let nodeName = "";
    let sampleSource = "none";

    // 1. Invalidation tracking events on same thread after the previous style/layout event
    //    and shortly before ev.ts (so consumed invalidations never bleed into later events).
    const invCandidates = invalidationByThread.get(tKey) ?? [];
    const expectedSet = isStyle ? STYLE_INVALIDATION_NAMES : LAYOUT_INVALIDATION_NAMES;
    const prevKey = `${tKey}:${isStyle ? "style" : "layout"}`;
    const prevSameTypeTs = lastSeenByThreadKind.get(prevKey) ?? -Infinity;
    lastSeenByThreadKind.set(prevKey, ev.ts);
    let matchedInv = null;
    for (let i = invCandidates.length - 1; i >= 0; i -= 1) {
      const inv = invCandidates[i];
      if (inv.ts > ev.ts) continue;
      if (inv.ts <= prevSameTypeTs || ev.ts - inv.ts > 50_000) break;
      if (usedInvalidations.has(inv)) continue;
      if (!expectedSet.has(inv.name)) continue;
      const invFrame = getEventFrameId(inv);
      if (evFrame && invFrame && evFrame !== invFrame) continue;
      if (!evFrame && invFrame) continue;
      matchedInv = inv;
      usedInvalidations.add(inv);
      break;
    }

    if (matchedInv) {
      const idata = matchedInv.args?.data && typeof matchedInv.args.data === "object" ? matchedInv.args.data : {};
      reason = String(idata.reason ?? idata.extraData ?? "");
      nodeName = String(idata.nodeName ?? "");
      const top = extractStackTop(idata.stackTrace);
      if (top) {
        functionName = top.functionName;
        url = top.url;
        lineNumber = top.lineNumber;
        columnNumber = top.columnNumber;
      }
      sampleSource = "invalidation-tracking";
    }

    // 2. Event's own beginData.stackTrace or data.stackTrace
    const uninformativeName =
      !functionName || functionName === "(anonymous)" || functionName.length <= 2;
    if (uninformativeName) {
      const ownTop =
        extractStackTop(args.beginData?.stackTrace) ?? extractStackTop(args.data?.stackTrace);
      if (ownTop && ownTop.functionName && ownTop.functionName !== "(anonymous)" && ownTop.functionName.length > 2) {
        functionName = ownTop.functionName;
        url = ownTop.url;
        lineNumber = ownTop.lineNumber;
        columnNumber = ownTop.columnNumber;
        if (sampleSource === "none") sampleSource = "event-stack-trace";
      } else if (!functionName && ownTop) {
        functionName = ownTop.functionName;
        url = ownTop.url;
        lineNumber = ownTop.lineNumber;
        columnNumber = ownTop.columnNumber;
        if (sampleSource === "none") sampleSource = "event-stack-trace";
      }
    }

    // 3. Enclosing FunctionCall / FireAnimationFrame / EventDispatch / Observer
    if (!functionName) {
      const encCandidates = enclosingByThread.get(tKey) ?? [];
      const enclosing = [];
      for (const parent of encCandidates) {
        if (parent.ts <= ev.ts && parent.ts + parent.dur >= ev.ts) {
          enclosing.push(parent);
        }
      }
      if (enclosing.length > 0) {
        // Prefer innermost FunctionCall with a real functionName, else innermost enclosing event.
        enclosing.sort((a, b) => a.dur - b.dur);
        const namedFn = enclosing.find(
          (p) => p.name === "FunctionCall" && String(p.args?.data?.functionName ?? "").trim().length > 0,
        );
        const chosen = namedFn ?? enclosing[0];
        const info = extractEnclosingInfo(chosen);
        functionName = info.functionName;
        url = info.url;
        lineNumber = info.lineNumber;
        columnNumber = info.columnNumber;
        if (sampleSource === "none") sampleSource = "enclosing-function";
      }
    }

    if (!functionName) {
      functionName = "(unattributed)";
    }

    const groupKey = `${functionName}|${url}|${lineNumber ?? ""}|${reason}`;
    if (!groups.has(groupKey)) {
      groups.set(groupKey, {
        functionName,
        url,
        lineNumber,
        columnNumber,
        reason,
        nodeName,
        count: 0,
        totalStyleMs: 0,
        totalLayoutMs: 0,
        sampleSource,
      });
    }
    const g = groups.get(groupKey);
    g.count += 1;
    if (isStyle) {
      g.totalStyleMs += durMs;
    } else {
      g.totalLayoutMs += durMs;
    }
    if (!g.nodeName && nodeName) g.nodeName = nodeName;
  }

  return [...groups.values()].sort(
    (a, b) => b.totalStyleMs + b.totalLayoutMs - (a.totalStyleMs + a.totalLayoutMs) || b.count - a.count,
  );
}

/**
 * Analyze a window of a parsed Chromium trace anchored to a `blink.user_timing` mark
 * or explicit timestamp range.
 */
export function analyzeTraceWindow(
  parsedTrace,
  { markName = null, startUs = null, windowMs = 400, endUs = null, targetFrameUrlHint = null } = {},
) {
  let resolvedStartUs = null;
  let markMatched = false;
  let markMatchType = "none";
  let matchedMark = null;

  if (markName !== null && markName !== undefined && markName !== "") {
    const exact = parsedTrace.marksByName.get(markName);
    if (exact && exact.length > 0) {
      matchedMark = exact[0];
      markMatched = true;
      markMatchType = "exact";
      resolvedStartUs = matchedMark.ts;
    } else {
      let best = null;
      for (const [name, list] of parsedTrace.marksByName.entries()) {
        if (name.includes(markName) && list.length > 0) {
          if (!best || list[0].ts < best.ts) best = list[0];
        }
      }
      if (best) {
        matchedMark = best;
        markMatched = true;
        markMatchType = "substring";
        resolvedStartUs = best.ts;
      }
    }
  } else if (isFiniteNumber(startUs)) {
    resolvedStartUs = startUs;
  }

  if (resolvedStartUs === null) {
    return emptyWindowResult({
      markName,
      markMatched,
      markMatchType,
      reason: markName ? "mark not found" : "no mark or startUs provided",
    });
  }

  const resolvedEndUs = isFiniteNumber(endUs) ? endUs : resolvedStartUs + windowMs * 1000;
  const effectiveWindowMs = (resolvedEndUs - resolvedStartUs) / 1000;
  const anchorPid = matchedMark?.pid ?? null;
  const anchorTid = matchedMark?.tid ?? null;

  const allNormalized = normalizeDurationEvents(parsedTrace.traceEvents ?? []);
  const rendererKeys = getRendererThreadKeys(parsedTrace);

  let scopedEvents;
  if (anchorPid !== null && anchorTid !== null) {
    const anchorKey = `${anchorPid}:${anchorTid}`;
    scopedEvents = allNormalized.filter((ev) => `${ev.pid ?? ""}:${ev.tid ?? ""}` === anchorKey);
  } else if (rendererKeys.size > 0) {
    scopedEvents = allNormalized.filter((ev) => rendererKeys.has(`${ev.pid ?? ""}:${ev.tid ?? ""}`));
  } else {
    scopedEvents = allNormalized;
  }

  const windowEvents = scopedEvents.filter((ev) => ev.ts >= resolvedStartUs && ev.ts <= resolvedEndUs);

  // UpdateLayoutTree / RecalculateStyles
  const styleEvents = [];
  let styleTotalMs = 0;
  let styleMaxMs = 0;
  let totalElementsAffected = 0;

  // Layout
  const layoutEvents = [];
  let layoutTotalMs = 0;
  let layoutMaxMs = 0;

  // FunctionCall
  let fnCount = 0;
  let fnTotalMs = 0;
  let fnMaxMs = 0;
  const fnOutliers = [];

  // FireAnimationFrame
  let rafCount = 0;
  let rafTotalMs = 0;
  let rafMaxMs = 0;

  // Paint & CompositeLayers
  let paintCount = 0;
  let paintTotalMs = 0;
  let compositeLayersCount = 0;
  let compositeTotalMs = 0;

  // Document split
  const docSplit = {
    host: { styleCount: 0, styleMs: 0, layoutCount: 0, layoutMs: 0, functionCallMs: 0 },
    childEmbeds: { styleCount: 0, styleMs: 0, layoutCount: 0, layoutMs: 0, functionCallMs: 0, frameUrls: [] },
    sharedThreadUnattributed: { styleCount: 0, styleMs: 0, layoutCount: 0, layoutMs: 0, functionCallMs: 0 },
    note: "",
  };
  const childFrameUrlSet = new Set();

  function resolveDocBucket(ev) {
    const frameId = getEventFrameId(ev);
    if (!frameId) return docSplit.sharedThreadUnattributed;
    const info = parsedTrace.frames.get(String(frameId));
    if (!info || !info.url) return docSplit.sharedThreadUnattributed;
    if (info.isEmbed) {
      childFrameUrlSet.add(info.url);
      return docSplit.childEmbeds;
    }
    if (targetFrameUrlHint && info.url.includes(targetFrameUrlHint) && /\/embed\//i.test(info.url)) {
      childFrameUrlSet.add(info.url);
      return docSplit.childEmbeds;
    }
    return docSplit.host;
  }

  for (const ev of windowEvents) {
    const durMs = getEventDurMs(ev);
    const args = ev.args && typeof ev.args === "object" ? ev.args : {};

    if (STYLE_EVENT_NAMES.has(ev.name)) {
      const elementsAffected =
        args.elementCount ?? args.endData?.elementsAffected ?? args.data?.elementsAffected ?? 0;
      const safeElems = isFiniteNumber(elementsAffected) ? elementsAffected : 0;
      styleTotalMs += durMs;
      if (durMs > styleMaxMs) styleMaxMs = durMs;
      totalElementsAffected += safeElems;
      styleEvents.push({
        ts: ev.ts,
        durMs,
        elementsAffected: safeElems,
        frame: getEventFrameId(ev),
        pid: ev.pid ?? null,
        tid: ev.tid ?? null,
      });
      const bucket = resolveDocBucket(ev);
      bucket.styleCount += 1;
      bucket.styleMs += durMs;
    } else if (ev.name === "Layout") {
      layoutTotalMs += durMs;
      if (durMs > layoutMaxMs) layoutMaxMs = durMs;
      layoutEvents.push({
        ts: ev.ts,
        durMs,
        dirtyObjects: args.beginData?.dirtyObjects ?? null,
        totalObjects: args.beginData?.totalObjects ?? null,
        frame: getEventFrameId(ev),
        pid: ev.pid ?? null,
        tid: ev.tid ?? null,
      });
      const bucket = resolveDocBucket(ev);
      bucket.layoutCount += 1;
      bucket.layoutMs += durMs;
    } else if (ev.name === "FunctionCall") {
      fnCount += 1;
      fnTotalMs += durMs;
      if (durMs > fnMaxMs) fnMaxMs = durMs;
      if (durMs >= 200) {
        const d = args.data && typeof args.data === "object" ? args.data : {};
        fnOutliers.push({
          functionName: String(d.functionName ?? "") || "(anonymous)",
          url: String(d.url ?? ""),
          lineNumber: isFiniteNumber(d.lineNumber) ? d.lineNumber : null,
          columnNumber: isFiniteNumber(d.columnNumber) ? d.columnNumber : null,
          durMs,
          ts: ev.ts,
        });
      }
      const bucket = resolveDocBucket(ev);
      bucket.functionCallMs += durMs;
    } else if (ev.name === "FireAnimationFrame") {
      rafCount += 1;
      rafTotalMs += durMs;
      if (durMs > rafMaxMs) rafMaxMs = durMs;
    } else if (ev.name === "Paint") {
      paintCount += 1;
      paintTotalMs += durMs;
    } else if (ev.name === "CompositeLayers") {
      compositeLayersCount += 1;
      compositeTotalMs += durMs;
    }
  }

  fnOutliers.sort((a, b) => b.durMs - a.durMs);
  docSplit.childEmbeds.frameUrls = [...childFrameUrlSet].sort();

  const unattrib = docSplit.sharedThreadUnattributed;
  const hasUnattrib =
    unattrib.styleCount > 0 || unattrib.layoutCount > 0 || unattrib.functionCallMs > 0;
  docSplit.note = hasUnattrib
    ? "Some renderer-thread events lacked per-frame IDs and are grouped under sharedThreadUnattributed; same-origin host and embed documents may share one renderer main thread."
    : "All attributed style, layout, and FunctionCall events carried frame IDs. Note that same-origin host and embed documents can still contend on a shared renderer main thread.";

  // EventTiming may live on the anchor thread or another thread in the same process.
  const eventTimingScope =
    anchorPid !== null
      ? allNormalized.filter((ev) => ev.pid === anchorPid)
      : scopedEvents;
  const eventTimingFromTrace = summarizeEventTiming(eventTimingScope, resolvedStartUs, resolvedEndUs);

  const framePacing = summarizeFramePacing(windowEvents);

  const styleAndLayoutEvents = windowEvents.filter(
    (ev) => STYLE_EVENT_NAMES.has(ev.name) || ev.name === "Layout",
  );
  const initiators = attributeInitiators(
    styleAndLayoutEvents,
    scopedEvents,
    (ev) => STYLE_EVENT_NAMES.has(ev.name),
  );

  return {
    found: true,
    markName,
    markMatched,
    markMatchType,
    matchedMarkName: matchedMark?.name ?? null,
    startUs: resolvedStartUs,
    endUs: resolvedEndUs,
    windowMs: effectiveWindowMs,
    anchorPid,
    anchorTid,
    reason: null,
    updateLayoutTree: {
      count: styleEvents.length,
      totalMs: styleTotalMs,
      maxMs: styleMaxMs,
      totalElementsAffected,
      events: styleEvents,
    },
    layout: {
      count: layoutEvents.length,
      totalMs: layoutTotalMs,
      maxMs: layoutMaxMs,
      events: layoutEvents,
    },
    functionCall: {
      count: fnCount,
      totalMs: fnTotalMs,
      maxMs: fnMaxMs,
      outliersOver200ms: fnOutliers,
    },
    fireAnimationFrame: {
      count: rafCount,
      totalMs: rafTotalMs,
      maxMs: rafMaxMs,
    },
    paintAndComposite: {
      paintCount,
      paintTotalMs,
      compositeLayersCount,
      compositeTotalMs,
    },
    eventTimingFromTrace,
    framePacing,
    initiators,
    documentSplit: docSplit,
  };
}

const VALID_POSITIVE_ATTRIBUTION_KINDS = new Set(["clock", "hover", "active-animation"]);

function isValidPositiveAttribution(attr) {
  if (!attr || typeof attr !== "object") return false;
  if (attr.verified !== true) return false;
  const kind = typeof attr.kind === "string" ? attr.kind.trim().toLowerCase() : "";
  if (!VALID_POSITIVE_ATTRIBUTION_KINDS.has(kind)) return false;
  const evidence = typeof attr.evidence === "string" ? attr.evidence.trim() : "";
  const selector = typeof attr.selector === "string" ? attr.selector.trim() : "";
  return evidence.length > 0 && selector.length > 0;
}

/**
 * Inspect an idle trace capture to verify whether decorative rAF callbacks,
 * style recalcs, layout, paint, or script calls continue after settling.
 * Separates finite settling tails from persistent callback loops while keeping
 * `hasRecurringRaf` strictly true whenever `fireAnimationFrameCount > 0`.
 */
export function analyzeIdleTrace(parsedTrace, { intentionalAttribution = null } = {}) {
  const normalized = normalizeDurationEvents(parsedTrace?.traceEvents ?? []);
  let minTs = Infinity;
  let maxTs = -Infinity;

  let fireAnimationFrameCount = 0;
  let fireAnimationFrameTotalMs = 0;
  const rafTimestampsUs = [];
  let updateLayoutTreeCount = 0;
  let layoutCount = 0;
  let paintCount = 0;
  let functionCallCount = 0;
  let functionCallTotalMs = 0;

  for (const ev of normalized) {
    if (!isFiniteNumber(ev.ts) || ev.ts <= 0) continue;
    // Ignore historical page-load markers emitted before the idle trace window.
    if (
      ev.name === "InteractiveTime" ||
      (typeof ev.cat === "string" && ev.cat.includes("loading,rail"))
    ) {
      continue;
    }
    const evEnd = ev.ts + (isFiniteNumber(ev.dur) && ev.dur > 0 ? ev.dur : 0);
    if (ev.ts < minTs) minTs = ev.ts;
    if (evEnd > maxTs) maxTs = evEnd;

    const durMs = getEventDurMs(ev);
    if (ev.name === "FireAnimationFrame") {
      fireAnimationFrameCount += 1;
      fireAnimationFrameTotalMs += durMs;
      rafTimestampsUs.push(ev.ts);
    } else if (STYLE_EVENT_NAMES.has(ev.name)) {
      updateLayoutTreeCount += 1;
    } else if (ev.name === "Layout") {
      layoutCount += 1;
    } else if (ev.name === "Paint") {
      paintCount += 1;
    } else if (ev.name === "FunctionCall") {
      functionCallCount += 1;
      functionCallTotalMs += durMs;
    }
  }

  const durationMs = maxTs > minTs && Number.isFinite(minTs) && Number.isFinite(maxTs) ? (maxTs - minTs) / 1000 : 0;
  const hasRecurringRaf = fireAnimationFrameCount > 0;
  const perSecondRafRate = durationMs > 0 ? fireAnimationFrameCount / (durationMs / 1000) : 0;

  let firstRafOffsetMs = null;
  let lastRafOffsetMs = null;
  let tailQuietMs = null;
  let firstHalfRafCount = 0;
  let secondHalfRafCount = 0;
  let callbackPattern = "none";

  if (rafTimestampsUs.length > 0 && Number.isFinite(minTs)) {
    rafTimestampsUs.sort((a, b) => a - b);
    firstRafOffsetMs = round((rafTimestampsUs[0] - minTs) / 1000, 1);
    lastRafOffsetMs = round((rafTimestampsUs[rafTimestampsUs.length - 1] - minTs) / 1000, 1);
    tailQuietMs = durationMs > 0 ? round(Math.max(0, durationMs - lastRafOffsetMs), 1) : 0;
    const midpointUs = minTs + ((maxTs - minTs) / 2);
    for (const ts of rafTimestampsUs) {
      if (ts <= midpointUs) firstHalfRafCount += 1;
      else secondHalfRafCount += 1;
    }
    const quietThresholdMs = Math.max(300, durationMs * 0.4);
    if (durationMs >= 500 && secondHalfRafCount === 0 && tailQuietMs >= quietThresholdMs) {
      callbackPattern = "settling-tail";
    } else {
      callbackPattern = "persistent";
    }
  }

  const validAttribution = isValidPositiveAttribution(intentionalAttribution);
  const attributedIntentional = hasRecurringRaf && validAttribution;

  return {
    durationMs,
    fireAnimationFrameCount,
    fireAnimationFrameTotalMs,
    updateLayoutTreeCount,
    layoutCount,
    paintCount,
    functionCallCount,
    functionCallTotalMs,
    hasRecurringRaf,
    perSecondRafRate,
    firstRafOffsetMs,
    lastRafOffsetMs,
    tailQuietMs,
    firstHalfRafCount,
    secondHalfRafCount,
    callbackPattern,
    attributedIntentional,
    intentionalAttribution: validAttribution ? intentionalAttribution : null,
  };
}

// Older artifacts wrote "[Circular]" for repeated references. Only use
// copies known to be identical in the workload, never a later observation.
function recoverColdLoad(sample) {
  const row = { ...sample };
  if (row.preScrollSnapshot === "[Circular]") {
    row.preScrollSnapshot = sample.primaryReadiness?.preScrollSnapshot ?? null;
  }
  if (row.memorySnapshot === "[Circular]") {
    row.memorySnapshot = sample.primaryReadiness?.preScrollMemory ?? null;
  }
  return row;
}

function collectWorkloadRecords(rawResults) {
  const coldLoads = [];
  const interactions = [];
  const memorySnapshots = [];
  const assertions = [];
  const companionChecks = [];
  const idleChecks = [];
  const rejectedRuns = [];
  const errors = [];

  if (Array.isArray(rawResults?.errors)) {
    for (const e of rawResults.errors) {
      errors.push(typeof e === "string" ? { source: "run", message: e } : { source: "run", ...e });
    }
  }

  if (Array.isArray(rawResults?.rejectedRuns)) {
    for (const r of rawResults.rejectedRuns) {
      rejectedRuns.push(typeof r === "string" ? { source: "run", message: r } : { source: "run", ...r });
    }
  }

  const workloads = rawResults?.workloads && typeof rawResults.workloads === "object"
    ? rawResults.workloads
    : {};

  for (const [workloadId, data] of Object.entries(workloads)) {
    if (!data || typeof data !== "object") continue;

    const wlCold = Array.isArray(data.coldLoads)
      ? data.coldLoads
      : Array.isArray(data.coldLoading)
        ? data.coldLoading
        : data.coldLoad
          ? [data.coldLoad]
          : [];
    for (const c of wlCold) {
      coldLoads.push({ workload: workloadId, ...recoverColdLoad(c) });
    }

    const wlInt = Array.isArray(data.interactions)
      ? data.interactions
      : Array.isArray(data.samples)
        ? data.samples
        : [];
    for (const s of wlInt) {
      interactions.push({ workload: s.workload ?? workloadId, ...s });
    }

    const wlMem = Array.isArray(data.memorySnapshots)
      ? data.memorySnapshots
      : Array.isArray(data.memory)
        ? data.memory
        : [];
    for (const m of wlMem) {
      memorySnapshots.push({ workload: m.workload ?? workloadId, ...m });
    }

    if (Array.isArray(data.assertions)) {
      for (const a of data.assertions) {
        assertions.push({ workload: a.workload ?? workloadId, ...a });
      }
    }

    if (Array.isArray(data.companionChecks)) {
      // P1 and P2 append the same companion record and assertion detail together.
      const details = (data.assertions ?? []).filter((a) => a.name === "post-scroll-companions-ready");
      for (const [index, entry] of data.companionChecks.entries()) {
        const cc = entry === "[Circular]" && details.length === data.companionChecks.length
          ? details[index].detail : entry;
        if (cc && typeof cc === "object") companionChecks.push({ workload: workloadId, ...cc });
      }
    }

    if (Array.isArray(data.idleChecks)) {
      for (const ic of data.idleChecks) {
        idleChecks.push({ workload: ic.workload ?? workloadId, ...ic });
      }
    }

    if (Array.isArray(data.rejectedRuns)) {
      for (const r of data.rejectedRuns) {
        rejectedRuns.push(
          typeof r === "string"
            ? { workload: workloadId, message: r }
            : { workload: r.workload ?? workloadId, ...r },
        );
      }
    }

    if (Array.isArray(data.errors)) {
      for (const e of data.errors) {
        errors.push(
          typeof e === "string"
            ? { source: workloadId, message: e }
            : { source: workloadId, ...e },
        );
      }
    }
  }

  return { coldLoads, interactions, memorySnapshots, assertions, companionChecks, idleChecks, rejectedRuns, errors };
}

function extractColdMetric(sample, field) {
  if (field === "accumulatedLayoutShift") {
    if (isFiniteNumber(sample.accumulatedLayoutShift)) return sample.accumulatedLayoutShift;
    if (isFiniteNumber(sample.cls)) return sample.cls;
    return null;
  }
  if (field === "sessionWindowCls") {
    return isFiniteNumber(sample.sessionWindowCls) ? sample.sessionWindowCls : null;
  }
  if (field === "primaryControlReadyMs") {
    return (
      sample.primaryControlReadyMs ??
      sample.primaryReadiness?.primaryControlReadyMs ??
      sample.firstUsableControlMs ??
      null
    );
  }
  if (field === "primaryControlResponseMs") {
    return (
      sample.primaryControlResponseMs ??
      sample.primaryReadiness?.primaryControlResponseMs ??
      null
    );
  }
  if (field === "preScrollReadyEmbedFrames") {
    return (
      sample.preScrollReadyEmbedFrames ??
      sample.preScrollSnapshot?.readyEmbedFrames ??
      extractColdMetric(sample, "readyEmbedFrames")
    );
  }
  if (field === "preScrollDeferredPlaceholders") {
    return (
      sample.preScrollDeferredPlaceholders ??
      sample.preScrollSnapshot?.compactDeferredPlaceholders ??
      null
    );
  }
  if (field === "preScrollTotalWasmBytes") {
    return (
      sample.preScrollTotalWasmBytes ??
      sample.preScrollSnapshot?.totalWasmBytes ??
      extractColdMetric(sample, "totalWasmBytes")
    );
  }
  if (sample[field] !== undefined) return sample[field];
  if (field === "domContentLoadedMs" || field === "loadEventMs") {
    return sample.navigation?.[field] ?? null;
  }
  if (
    field === "hostWasmBytes" ||
    field === "mainEmbedWasmBytes" ||
    field === "compactEmbedWasmBytes" ||
    field === "totalWasmBytes" ||
    field === "readyEmbedFrames"
  ) {
    return sample.memorySnapshot?.totals?.[field] ?? null;
  }
  if (field === "cacheHits") {
    const r = sample.resources;
    if (!r || r === "[Circular]" || [r.host, r.embed, r.other].includes("[Circular]")) return null;
    return (
      (r.host?.cacheHits ?? 0) +
      (r.embed?.cacheHits ?? 0) +
      (r.other?.cacheHits ?? 0)
    );
  }
  return sample.timings?.[field] ?? null;
}

function withMeta(samples, field) {
  return samples.map((s) => ({
    value: extractColdMetric(s, field),
    visit: s.visit ?? null,
    rep: s.rep ?? null,
    phase: s.phase ?? null,
    controlName: s.controlName ?? null,
    condition: s.condition ?? null,
    field,
  }));
}

function groupByKey(items, keyFn) {
  const map = new Map();
  for (const item of items) {
    const key = keyFn(item);
    if (!map.has(key)) map.set(key, []);
    map.get(key).push(item);
  }
  return map;
}

function buildColdLoading(coldLoads) {
  const groups = groupByKey(
    coldLoads,
    (c) => `${c.workload ?? ""}|${c.profile ?? "default"}|${c.condition ?? "default"}`,
  );
  const metrics = [
    "lcpMs",
    "cls",
    "accumulatedLayoutShift",
    "sessionWindowCls",
    "domContentLoadedMs",
    "loadEventMs",
    "firstUsableControlMs",
    "primaryControlReadyMs",
    "primaryControlResponseMs",
    "preScrollReadyEmbedFrames",
    "preScrollDeferredPlaceholders",
    "preScrollTotalWasmBytes",
    "hostWasmBytes",
    "mainEmbedWasmBytes",
    "compactEmbedWasmBytes",
    "totalWasmBytes",
    "readyEmbedFrames",
    "cacheHits",
  ];

  const out = [];
  for (const [key, samples] of groups.entries()) {
    const first = samples[0];
    const row = {
      key,
      workload: first.workload ?? "",
      profile: first.profile ?? "default",
      condition: first.condition ?? "default",
      readinessVersion: first.readinessVersion ?? first.primaryReadiness?.version ?? "1.0",
      galleryMode: first.preScrollSnapshot?.galleryMode ?? first.galleryMode ?? null,
      sampleCount: samples.length,
    };
    for (const m of metrics) {
      row[m] = computeDistribution(withMeta(samples, m));
    }
    out.push(row);
  }
  return out;
}

function aggregateTriState(values) {
  let hasTrue = false;
  for (const v of values) {
    if (v === false) return false;
    if (v === true) hasTrue = true;
  }
  return hasTrue ? true : null;
}

function buildCompanionChecks(companionChecks) {
  const groups = groupByKey(
    companionChecks,
    (cc) => `${cc.workload ?? ""}|${cc.profile ?? "default"}|${cc.condition ?? "default"}`,
  );

  const out = [];
  for (const [key, samples] of groups.entries()) {
    const first = samples[0];
    const expectedNums = samples.map((s) => s.expectedCompanionCount).filter(isFiniteNumber);
    const preReadyNums = samples.map((s) => s.preScrollReadyCompanions).filter(isFiniteNumber);
    const preDefNums = samples.map((s) => s.preScrollDeferredPlaceholders).filter(isFiniteNumber);
    const nonSkipped = samples.filter((s) => s.skipped !== true);
    const postReadyNums = nonSkipped.map((s) => s.postScrollReadyCompanions).filter(isFiniteNumber);
    const clsNums = samples.map((s) => s.clsAfterScroll).filter(isFiniteNumber);
    const accumShiftNums = samples
      .map((s) =>
        isFiniteNumber(s.accumulatedLayoutShiftAfterScroll)
          ? s.accumulatedLayoutShiftAfterScroll
          : s.clsAfterScroll,
      )
      .filter(isFiniteNumber);
    const sessionClsNums = samples
      .map((s) => s.sessionWindowClsAfterScroll)
      .filter(isFiniteNumber);

    const brokenCompanions = [];
    for (const s of samples) {
      if (Array.isArray(s.brokenCompanions)) {
        for (const b of s.brokenCompanions) brokenCompanions.push(b);
      }
    }

    let passCount = 0;
    let failCount = 0;
    let skippedCount = 0;
    for (const s of samples) {
      if (s.skipped === true) skippedCount += 1;
      else if (s.passed === false) failCount += 1;
      else if (s.passed === true) passCount += 1;
    }

    out.push({
      key,
      workload: first.workload ?? "",
      profile: first.profile ?? "default",
      condition: first.condition ?? "default",
      sampleCount: samples.length,
      expectedCompanionCount: expectedNums.length > 0 ? Math.max(...expectedNums) : 0,
      preScrollReadyCompanions: preReadyNums.length > 0 ? Math.max(...preReadyNums) : 0,
      preScrollDeferredPlaceholders: preDefNums.length > 0 ? Math.max(...preDefNums) : 0,
      postScrollReadyCompanions: postReadyNums.length > 0 ? Math.min(...postReadyNums) : null,
      brokenCompanionCount: brokenCompanions.length,
      brokenCompanions,
      settingsBeforeLoadVerified: aggregateTriState(samples.map((s) => s.settingsBeforeLoadVerified)),
      keyboardActivateVerified: aggregateTriState(samples.map((s) => s.keyboardActivateVerified)),
      returnVisitRetained: aggregateTriState(samples.map((s) => s.returnVisitRetained)),
      clsAfterScrollMax: clsNums.length > 0 ? Math.max(...clsNums) : null,
      accumulatedLayoutShiftAfterScrollMax:
        accumShiftNums.length > 0 ? Math.max(...accumShiftNums) : null,
      sessionWindowClsAfterScrollMax:
        sessionClsNums.length > 0 ? Math.max(...sessionClsNums) : null,
      passCount,
      failCount,
      skippedCount,
    });
  }
  return out;
}

// Classify attempts by the workload script, never by which records survived
// or had Event Timing. Several independent actions reuse rep 0.
function openingKind({ workload, controlName, phase, rep, markName, opening }) {
  if (opening === "first-open" || opening === "repeat-open") return opening;
  if (workload === "p3" && controlName === "embed-rhythm-select" && phase === "warm") {
    // Both Escape on the first opening and choosing Weekly are labelled warm.
    if (typeof markName === "string" && markName.endsWith("-select-open")) return "first-open";
    if (typeof markName === "string" && markName.endsWith("-select-weekly")) return "repeat-open";
    if (rep === 0) return "first-open";
    if (rep === 1) return "repeat-open";
    return "unknown";
  }
  if (workload === "p1" && controlName === "host-variant-select") {
    // Replay precedes the first settled input.
    if (phase === "mid-motion") return "first-open";
    if (phase === "first-input") return "repeat-open";
  }
  if (workload === "p2" && controlName === "host-variant-select" && phase === "first-input") {
    return "repeat-open"; // switchVariant already opened it during setup.
  }
  if (phase === "first-input") return "first-open";
  if (workload === "p3" && controlName === "sort-notes-dropdown-menu") {
    // Warm reps, outside dismissal and collision all follow the first open.
    if (phase === "warm" || phase === "collision") return "repeat-open";
  }
  if (phase === "warm") {
    if (controlName === "host-variant-select" || controlName === "host-background-picker") {
      return "repeat-open";
    }
    // File → Edit precedes the timed Save action.
    if (workload === "p3" && controlName === "embed-menubar") return "repeat-open";
  }
  return "unknown";
}

function summarizeOpenings(samples) {
  const rows = [];
  for (const [kind, actions] of groupByKey(samples, openingKind)) {
    const row = { kind, sampleCount: actions.length };
    for (const field of [
      "eventTimingDurationMs", "inputDelayMs", "processingDurationMs",
      "presentationDelayMs", "usableMenuMs",
    ]) {
      row[field] = computeDistribution(withMeta(actions, field));
    }
    rows.push(row);
  }
  return rows;
}

function buildInteractions(interactions) {
  const groups = groupByKey(
    interactions,
    (s) =>
      [
        s.workload ?? "",
        s.profile ?? "default",
        s.condition ?? "default",
        s.controlScope ?? "unknown",
        s.controlName ?? "unknown",
        s.phase ?? "warm",
        s.motionState ?? "normal",
        s.inputKind ?? "pointer",
      ].join("|"),
  );

  const latencyFields = [
    "inputDelayMs",
    "processingDurationMs",
    "eventTimingDurationMs",
    "presentationDelayMs",
    "domObservationMs",
    "rafCallbackProxyMs",
    "usableMenuMs",
    "dismissMs",
    "settleMs",
  ];

  const out = [];
  for (const [key, samples] of groups.entries()) {
    const first = samples[0];
    const row = {
      key,
      workload: first.workload ?? "",
      profile: first.profile ?? "default",
      condition: first.condition ?? "default",
      controlScope: first.controlScope ?? "unknown",
      controlName: first.controlName ?? "unknown",
      phase: first.phase ?? "warm",
      motionState: first.motionState ?? "normal",
      inputKind: first.inputKind ?? "pointer",
      sampleCount: samples.length,
      traced: first.traced === true,
    };
    if (!row.traced) row.openings = summarizeOpenings(samples);

    for (const field of latencyFields) {
      row[field] = computeDistribution(withMeta(samples, field));
    }

    let eventTimingMatchedCount = 0;
    let passedCount = 0;
    let failedCount = 0;
    let skippedCount = 0;

    for (const s of samples) {
      const etDuration = s.eventTimingDurationMs ?? s.timings?.eventTimingDurationMs;
      const matched = isFiniteNumber(etDuration);
      if (matched) eventTimingMatchedCount += 1;

      if (s.passed === true) passedCount += 1;
      else if (s.passed === false) failedCount += 1;
      else skippedCount += 1;
    }

    row.eventTimingMatchedCount = eventTimingMatchedCount;
    row.eventTimingMissingCount = samples.length - eventTimingMatchedCount;
    row.passedCount = passedCount;
    row.failedCount = failedCount;
    row.skippedCount = skippedCount;
    row.passRate =
      passedCount + failedCount > 0 ? passedCount / (passedCount + failedCount) : null;

    // Collect every preserved outlier across key latency metrics.
    const outlierFields = [
      "eventTimingDurationMs",
      "presentationDelayMs",
      "domObservationMs",
      "rafCallbackProxyMs",
      "usableMenuMs",
    ];
    const outliers = [];
    for (const field of outlierFields) {
      for (const o of row[field].outliers) {
        outliers.push({ metric: field, ...o });
      }
    }
    outliers.sort((a, b) => b.value - a.value);
    row.outliers = outliers;

    out.push(row);
  }
  return out;
}

function deltaOrNull(a, b) {
  return isFiniteNumber(a) && isFiniteNumber(b) ? b - a : null;
}

function buildComparisons(coldLoading, interactions) {
  const conditionPairs = [
    ["full-gallery", "main-only"],
    ["full-gallery", "isolated"],
    ["main-only", "isolated"],
    ["full-page", "isolated"],
  ];

  const comparisons = [];

  const intByBase = groupByKey(
    interactions,
    (g) =>
      [
        g.workload,
        g.profile,
        g.controlScope,
        g.controlName,
        g.phase,
        g.motionState,
        g.inputKind,
      ].join("|"),
  );

  for (const groups of intByBase.values()) {
    const byCondition = new Map(groups.map((g) => [g.condition, g]));
    for (const [baseCond, candCond] of conditionPairs) {
      const base = byCondition.get(baseCond);
      const cand = byCondition.get(candCond);
      if (!base || !cand) continue;

      const metric =
        base.eventTimingDurationMs.validCount > 0 && cand.eventTimingDurationMs.validCount > 0
          ? "eventTimingDurationMs"
          : base.domObservationMs.validCount > 0 && cand.domObservationMs.validCount > 0
            ? "domObservationMs"
            : "rafCallbackProxyMs";

      const baseCold = coldLoading.find(
        (c) => c.workload === base.workload && c.profile === base.profile && c.condition === baseCond,
      );
      const candCold = coldLoading.find(
        (c) => c.workload === cand.workload && c.profile === cand.profile && c.condition === candCond,
      );

      comparisons.push({
        workload: base.workload,
        profile: base.profile,
        controlScope: base.controlScope,
        controlName: base.controlName,
        phase: base.phase,
        motionState: base.motionState,
        inputKind: base.inputKind,
        baselineCondition: baseCond,
        candidateCondition: candCond,
        metric,
        baselineMedianMs: base[metric].median,
        candidateMedianMs: cand[metric].median,
        medianDeltaMs: deltaOrNull(base[metric].median, cand[metric].median),
        baselineP95Ms: base[metric].p95,
        candidateP95Ms: cand[metric].p95,
        p95DeltaMs: deltaOrNull(base[metric].p95, cand[metric].p95),
        wasmMemoryDeltaBytes: deltaOrNull(
          baseCold?.totalWasmBytes?.median ?? null,
          candCold?.totalWasmBytes?.median ?? null,
        ),
        readyEmbedDelta: deltaOrNull(
          baseCold?.readyEmbedFrames?.median ?? null,
          candCold?.readyEmbedFrames?.median ?? null,
        ),
      });
    }
  }

  return comparisons;
}

function buildIdleIdentity(meta, fallback = {}) {
  const workload = meta.workload ?? fallback.workload ?? null;
  const condition = meta.condition ?? fallback.condition ?? null;
  const profile = meta.profile ?? fallback.profile ?? null;
  const rawVisit = meta.visit ?? fallback.visit ?? null;
  const visit = rawVisit !== null && rawVisit !== undefined && rawVisit !== "" ? Number(rawVisit) : null;
  const normVisit = visit !== null && Number.isFinite(visit) ? visit : null;
  const hasAll =
    typeof workload === "string" && workload.trim().length > 0 &&
    typeof condition === "string" && condition.trim().length > 0 &&
    typeof profile === "string" && profile.trim().length > 0 &&
    normVisit !== null;
  return {
    workload: typeof workload === "string" && workload.trim().length > 0 ? workload.trim() : null,
    condition: typeof condition === "string" && condition.trim().length > 0 ? condition.trim() : null,
    profile: typeof profile === "string" && profile.trim().length > 0 ? profile.trim() : null,
    visit: normVisit,
    pairingIdentityComplete: hasAll,
    pairKey: hasAll ? `${workload.trim()}|${condition.trim()}|${profile.trim()}|v${normVisit}` : null,
  };
}

function summarizeIdleBucket(verdicts) {
  let clean = 0;
  let settling = 0;
  let persistent = 0;
  let attributed = 0;
  let failed = 0;
  for (const v of verdicts) {
    if (v.captureFailed) failed += 1;
    else if (v.fireAnimationFrameCount === 0) clean += 1;
    else if (v.attributedIntentional) attributed += 1;
    else if (v.callbackPattern === "settling-tail") settling += 1;
    else persistent += 1;
  }
  return { total: verdicts.length, clean, settling, persistent, attributed, failed };
}

function evaluateIdlePairing(idleVerdicts) {
  const neutralVerdicts = idleVerdicts.filter((v) => v.idleMode === "pointer-neutral");
  const outsideVerdicts = idleVerdicts.filter((v) => v.idleMode === "pointer-outside");
  const nearVerdicts = idleVerdicts.filter((v) => v.idleMode === "pointer-near");
  const captureFailures = idleVerdicts.filter((v) => v.captureFailed);

  const isLegacySingle =
    neutralVerdicts.length === 0 &&
    outsideVerdicts.length === 0 &&
    captureFailures.length === 0 &&
    nearVerdicts.length > 0;

  const summary = {
    mode: isLegacySingle ? "legacy-single" : "paired",
    neutral: summarizeIdleBucket(neutralVerdicts),
    outsideSynthetic: summarizeIdleBucket(outsideVerdicts),
    pointerNear: summarizeIdleBucket(nearVerdicts),
    captureFailures: captureFailures.length,
    pairs: {
      total: 0,
      complete: 0,
      missingNeutral: 0,
      missingOutside: 0,
      incompleteIdentity: 0,
      passing: 0,
      failing: 0,
    },
  };

  if (isLegacySingle) {
    return { idlePairs: [], idleSummary: summary };
  }

  const pairMap = new Map();
  const unpaired = [];

  for (const v of idleVerdicts) {
    if (!v.pairingIdentityComplete || !v.pairKey) {
      unpaired.push(v);
      continue;
    }
    if (!pairMap.has(v.pairKey)) {
      pairMap.set(v.pairKey, {
        pairKey: v.pairKey,
        workload: v.workload,
        condition: v.condition,
        profile: v.profile,
        visit: v.visit,
        pairingIdentityComplete: true,
        neutral: null,
        outside: null,
        extras: [],
      });
    }
    const slot = pairMap.get(v.pairKey);
    if (v.idleMode === "pointer-neutral" || v.idleMode === "pointer-near") {
      if (!slot.neutral) slot.neutral = v;
      else if (v.idleMode === "pointer-neutral" && slot.neutral.idleMode === "pointer-near") {
        slot.extras.push(slot.neutral);
        slot.neutral = v;
      } else {
        slot.extras.push(v);
      }
    } else if (v.idleMode === "pointer-outside") {
      if (!slot.outside) slot.outside = v;
      else slot.extras.push(v);
    }
  }

  const idlePairs = [];
  const checkSide = (sideName, v, reasons) => {
    if (!v) return;
    if (v.captureFailed) {
      reasons.push(`${sideName} capture failed: ${v.error ?? "unknown error"}`);
    } else if (v.fireAnimationFrameCount > 0 && !v.attributedIntentional) {
      reasons.push(
        `${sideName} had ${v.fireAnimationFrameCount} unattributed ${v.callbackPattern} callback(s)`,
      );
    }
  };

  for (const slot of pairMap.values()) {
    const reasons = [];
    let missingSide = null;
    if (!slot.neutral && !slot.outside) {
      missingSide = "both";
      reasons.push("missing both neutral and synthetic-outside traces");
    } else if (!slot.neutral) {
      missingSide = "neutral";
      summary.pairs.missingNeutral += 1;
      reasons.push(`missing neutral/stationary pair for ${slot.pairKey}`);
    } else if (!slot.outside) {
      missingSide = "outside";
      summary.pairs.missingOutside += 1;
      reasons.push(`missing synthetic-outside pair for ${slot.pairKey}`);
    } else {
      summary.pairs.complete += 1;
    }

    checkSide(slot.neutral?.idleMode === "pointer-near" ? "pointer-near" : "neutral", slot.neutral, reasons);
    checkSide("outside-synthetic", slot.outside, reasons);
    for (const ex of slot.extras) {
      checkSide(`extra:${ex.idleMode}`, ex, reasons);
    }

    const captureFailed = Boolean(slot.neutral?.captureFailed || slot.outside?.captureFailed);
    const status = reasons.length === 0 ? "pass" : "fail";
    if (status === "pass") summary.pairs.passing += 1;
    else summary.pairs.failing += 1;

    idlePairs.push({
      pairKey: slot.pairKey,
      workload: slot.workload,
      condition: slot.condition,
      profile: slot.profile,
      visit: slot.visit,
      pairingIdentityComplete: true,
      neutral: slot.neutral,
      outside: slot.outside,
      missingSide,
      captureFailed,
      status,
      reasons,
    });
  }

  for (const v of unpaired) {
    summary.pairs.incompleteIdentity += 1;
    summary.pairs.failing += 1;
    const isOut = v.idleMode === "pointer-outside";
    const reasons = [
      `incomplete pairing identity (workload=${v.workload ?? "null"}, condition=${v.condition ?? "null"}, profile=${v.profile ?? "null"}, visit=${v.visit ?? "null"})`,
    ];
    checkSide(isOut ? "outside-synthetic" : v.idleMode, v, reasons);
    idlePairs.push({
      pairKey: `unpaired:${v.relPath}`,
      workload: v.workload,
      condition: v.condition,
      profile: v.profile,
      visit: v.visit,
      pairingIdentityComplete: false,
      neutral: isOut ? null : v,
      outside: isOut ? v : null,
      missingSide: isOut ? "neutral" : "outside",
      captureFailed: Boolean(v.captureFailed),
      status: "fail",
      reasons,
    });
  }

  summary.pairs.total = idlePairs.length;
  return { idlePairs, idleSummary: summary };
}

function buildTraceAttributions(manifest, traceLoader, rawIdleChecks = []) {
  const savedTraces = Array.isArray(manifest?.savedTraces) ? manifest.savedTraces : [];
  const entries = [];
  const idleVerdicts = [];
  const initiatorAgg = new Map();
  const seenFailedIdleKeys = new Set();

  const recordFailedIdleCheck = (ic) => {
    const id = buildIdleIdentity(ic);
    const kind = ic.kind ?? (ic.idleMode === "pointer-outside-synthetic" ? "idle-outside" : "idle-neutral");
    const idleMode =
      kind === "idle-neutral" || ic.idleMode === "pointer-neutral"
        ? "pointer-neutral"
        : kind === "idle-outside" || kind === "idle-outside-synthetic" || /outside/i.test(String(ic.idleMode ?? ""))
          ? "pointer-outside"
          : "pointer-near";
    const dedupeKey = `${id.pairKey ?? ic.tracePath ?? ""}|${idleMode}|${ic.error ?? ""}`;
    if (seenFailedIdleKeys.has(dedupeKey)) return;
    seenFailedIdleKeys.add(dedupeKey);
    idleVerdicts.push({
      relPath: ic.tracePath ?? `${id.pairKey ?? "unknown"}:${idleMode}`,
      label: ic.label ?? `${id.pairKey ?? "unknown"} (${idleMode}, failed capture)`,
      idleMode,
      syntheticPointerLeave: Boolean(ic.syntheticPointerLeave ?? idleMode === "pointer-outside"),
      captureStatus: "failed",
      captureFailed: true,
      error: ic.error ?? "idle capture failed",
      ...id,
      durationMs: 0,
      fireAnimationFrameCount: null,
      fireAnimationFrameTotalMs: null,
      updateLayoutTreeCount: null,
      layoutCount: null,
      paintCount: null,
      functionCallCount: null,
      functionCallTotalMs: null,
      hasRecurringRaf: null,
      perSecondRafRate: null,
      callbackPattern: "capture-failed",
      attributedIntentional: false,
      intentionalAttribution: null,
      pointerLocation: ic.pointerLocation ?? null,
      hitTarget: ic.hitTarget ?? null,
    });
  };

  if (typeof traceLoader === "function" && savedTraces.length > 0) {
    for (const traceMeta of savedTraces) {
      const relPath = traceMeta.relPath ?? traceMeta.path;
      const meta = traceMeta.metadata && typeof traceMeta.metadata === "object" ? traceMeta.metadata : {};
      const kind = meta.kind ?? traceMeta.kind ?? "interaction";
      const basename = String(relPath ?? "").split(/[\\/]/).pop() ?? String(relPath ?? "");
      const isIdleNeutral =
        kind === "idle-neutral" || /-idle-neutral/i.test(basename);
      const isIdleOutside =
        kind === "idle-outside" ||
        kind === "idle-outside-synthetic" ||
        /-idle-outside/i.test(basename);
      const isIdleAny = isIdleNeutral || isIdleOutside || kind === "idle";
      const idleMode = isIdleNeutral
        ? "pointer-neutral"
        : isIdleOutside
          ? "pointer-outside"
          : "pointer-near";
      const entryKind = isIdleNeutral
        ? "idle-neutral"
        : isIdleOutside
          ? "idle-outside"
          : kind;

      if (!relPath) {
        if (isIdleAny) {
          recordFailedIdleCheck({ ...meta, kind: entryKind, idleMode, error: "missing trace path" });
        }
        continue;
      }

      if (meta.captureStatus === "failed") {
        if (isIdleAny) {
          recordFailedIdleCheck({
            ...meta,
            kind: entryKind,
            idleMode,
            tracePath: relPath,
            error: meta.error ?? "trace capture marked failed",
          });
        }
        continue;
      }

      let raw;
      try {
        raw = traceLoader(relPath);
      } catch (err) {
        const message = String(err?.message ?? err);
        entries.push({
          relPath,
          kind: entryKind,
          error: message,
          windows: [],
          idle: null,
        });
        if (isIdleAny) {
          recordFailedIdleCheck({
            ...meta,
            kind: entryKind,
            idleMode,
            tracePath: relPath,
            error: message,
          });
        }
        continue;
      }
      if (!raw) {
        if (isIdleAny) {
          recordFailedIdleCheck({
            ...meta,
            kind: entryKind,
            idleMode,
            tracePath: relPath,
            error: "trace loader returned empty result",
          });
        }
        continue;
      }

      const parsed = parseTrace(raw);

      if (isIdleAny) {
        const id = buildIdleIdentity(meta, traceMeta);
        const idle = analyzeIdleTrace(parsed, {
          intentionalAttribution: meta.intentionalAttribution ?? null,
        });
        idleVerdicts.push({
          relPath,
          label: meta.label ?? traceMeta.label ?? relPath,
          idleMode,
          syntheticPointerLeave: Boolean(
            meta.syntheticPointerLeave ?? (idleMode === "pointer-outside"),
          ),
          captureStatus: "ok",
          captureFailed: false,
          error: null,
          ...id,
          pointerLocation: meta.pointerLocation ?? null,
          hitTarget: meta.hitTarget ?? null,
          activeHoverTargets: meta.activeHoverTargets ?? null,
          ...idle,
        });
        entries.push({ relPath, kind: entryKind, idleMode, metadata: meta, idle, windows: [] });
        continue;
      }

      const markNames = Array.isArray(meta.marks) && meta.marks.length > 0
        ? meta.marks
        : meta.markName
          ? [meta.markName]
          : parsed.marksByName.size > 0
            ? [...parsed.marksByName.keys()]
            : [null];

      const windows = [];
      for (const markName of markNames) {
        const win = analyzeTraceWindow(parsed, {
          markName,
          startUs: markName === null ? (meta.startUs ?? null) : null,
          windowMs: meta.windowMs ?? 400,
          targetFrameUrlHint: meta.targetFrameUrlHint ?? null,
        });
        windows.push(win);
        if (win.found) {
          for (const init of win.initiators) {
            const key = `${init.functionName}|${init.url}|${init.lineNumber ?? ""}|${init.reason}`;
            if (!initiatorAgg.has(key)) {
              initiatorAgg.set(key, { ...init });
            } else {
              const agg = initiatorAgg.get(key);
              agg.count += init.count;
              agg.totalStyleMs += init.totalStyleMs;
              agg.totalLayoutMs += init.totalLayoutMs;
            }
          }
        }
      }

      const foundWindows = windows.filter((w) => w.found);
      const sortedByCost = [...foundWindows].sort(
        (a, b) =>
          b.updateLayoutTree.totalMs + b.layout.totalMs + b.functionCall.totalMs -
          (a.updateLayoutTree.totalMs + a.layout.totalMs + a.functionCall.totalMs),
      );

      entries.push({
        relPath,
        kind,
        metadata: meta,
        windows,
        worstWindow: sortedByCost[0] ?? null,
        normalWindow: sortedByCost[Math.floor(sortedByCost.length / 2)] ?? null,
        idle: null,
      });
    }
  }

  for (const ic of Array.isArray(rawIdleChecks) ? rawIdleChecks : []) {
    if (ic && (ic.captureStatus === "failed" || ic.error)) {
      recordFailedIdleCheck(ic);
    }
  }

  const topInitiators = [...initiatorAgg.values()]
    .sort(
      (a, b) => b.totalStyleMs + b.totalLayoutMs - (a.totalStyleMs + a.totalLayoutMs) || b.count - a.count,
    )
    .slice(0, 20);

  const { idlePairs, idleSummary } = evaluateIdlePairing(idleVerdicts);

  return { entries, idleVerdicts, idlePairs, idleSummary, topInitiators };
}

function buildMemoryLifetime(memorySnapshots, idleVerdicts) {
  const wasmTotals = memorySnapshots
    .map((m) => m.totalWasmBytes ?? m.wasmLinearBytes ?? m.totals?.totalWasmBytes)
    .filter(isFiniteNumber);
  const jsHeaps = memorySnapshots
    .map((m) => m.jsHeapUsedBytes ?? m.usedJSHeapSize ?? m.totals?.totalJsHeapBytes)
    .filter(isFiniteNumber);
  const domCounts = memorySnapshots
    .map((m) => m.domNodeCount ?? m.domNodes ?? m.totals?.totalDomNodes)
    .filter(isFiniteNumber);
  const canvasCounts = memorySnapshots
    .map((m) => m.canvasCount ?? m.totals?.totalCanvases)
    .filter(isFiniteNumber);
  const morphCounts = memorySnapshots
    .map((m) => m.morphHostCount ?? m.morphCount ?? m.totals?.totalMorphSvgs)
    .filter(isFiniteNumber);

  const wasmGrowthBytes =
    wasmTotals.length >= 2 ? wasmTotals[wasmTotals.length - 1] - wasmTotals[0] : null;
  const jsHeapDeltaBytes =
    jsHeaps.length >= 2 ? jsHeaps[jsHeaps.length - 1] - jsHeaps[0] : null;
  const domDelta =
    domCounts.length >= 2 ? domCounts[domCounts.length - 1] - domCounts[0] : null;

  const afterWarmupWasm = wasmTotals.slice(Math.min(1, wasmTotals.length));
  const monotonicWasmLeak =
    afterWarmupWasm.length >= 4 &&
    afterWarmupWasm[afterWarmupWasm.length - 1] > afterWarmupWasm[0] * 1.25 &&
    afterWarmupWasm.every((v, i) => i === 0 || v >= afterWarmupWasm[i - 1]);

  const allIdleClean =
    idleVerdicts.length > 0
      ? idleVerdicts.every(
          (v) => !v.captureFailed && (v.fireAnimationFrameCount === 0 || v.attributedIntentional),
        )
      : null;

  return {
    snapshotCount: memorySnapshots.length,
    wasmLinearBytes: computeDistribution(wasmTotals),
    wasmGrowthBytes,
    jsHeapUsedBytes: computeDistribution(jsHeaps),
    jsHeapDeltaBytes,
    domNodeCount: computeDistribution(domCounts),
    domDelta,
    canvasCount: computeDistribution(canvasCounts),
    morphHostCount: computeDistribution(morphCounts),
    leakDetected: monotonicWasmLeak,
    idleTraces: idleVerdicts,
    allIdleClean,
  };
}

function getAssetGzipBytes(manifest, coldLoading) {
  const assets = manifest?.assets ?? {};
  const list = Array.isArray(assets) ? assets : Object.entries(assets).map(([name, info]) => ({ name, ...info }));
  let hostGzip = null;
  let embedGzip = null;

  for (const a of list) {
    const label = String(a.name ?? a.role ?? a.path ?? "").toLowerCase();
    const gz = a.gzipBytes ?? a.gzip9Bytes ?? a.gzip ?? null;
    if (!isFiniteNumber(gz)) continue;
    if (label.includes("host")) hostGzip = gz;
    else if (label.includes("embed")) embedGzip = gz;
  }

  if (hostGzip === null && embedGzip === null) {
    const firstCold = coldLoading[0];
    if (firstCold?.hostWasmBytes?.median && firstCold.hostWasmBytes.median > 0) {
      // Uncompressed fallback is intentionally NOT treated as gzip-9.
    }
  }

  return { hostGzip, embedGzip };
}

function classifyProfileEnvironment(profileId, manifest = {}) {
  const env = manifest?.environment ?? {};
  const browser = env.browser ?? {};
  const hardwareAccelerated =
    browser.hardwareAccelerated ?? env.hardwareAccelerated ?? null;
  const isPhysicalLowerEnd = Boolean(env.device?.isPhysicalLowerEnd ?? env.isPhysicalLowerEnd ?? false);
  const id = String(profileId ?? "").toLowerCase();
  const profileMeta = env.profiles && typeof env.profiles === "object" ? env.profiles[profileId] : null;
  const isTouchOrMobile =
    /(^|[-_])(mobile|phone|touch|tablet)([-_]|$)/.test(id) ||
    Boolean(profileMeta?.hasTouch || profileMeta?.isMobile);
  const matchCpu = /cpu(\d+(?:\.\d+)?)x/.exec(id);
  const profileCpu = matchCpu ? Number(matchCpu[1]) : null;
  const globalCpu =
    env.cpuThrottleRate ?? env.throttling?.cpuThrottleRate ?? browser.cpuThrottleRate ?? 1;
  const cpuThrottleRate =
    typeof profileCpu === "number" && Number.isFinite(profileCpu) && profileCpu > 1
      ? profileCpu
      : globalCpu;

  let envClass;
  if (isPhysicalLowerEnd) {
    envClass = "physical-lower-end";
  } else if (cpuThrottleRate > 1) {
    envClass = "cpu-stress";
  } else if (isTouchOrMobile) {
    envClass = "emulated-touch";
  } else if (hardwareAccelerated === true) {
    envClass = "desktop-hw";
  } else {
    envClass = "desktop-non-hw";
  }
  return { envClass, cpuThrottleRate, isTouchOrMobile, hardwareAccelerated };
}

function summarizeWarmGroupBucket(groups) {
  const etMatched = groups.reduce((s, g) => s + g.eventTimingMatchedCount, 0);
  const etCandidates = groups
    .map((g) => g.eventTimingDurationMs?.p95)
    .filter(isFiniteNumber);
  const usableCandidates = groups
    .map((g) => g.usableMenuMs?.p95)
    .filter(isFiniteNumber);
  return {
    groupCount: groups.length,
    eventTimingMatchedCount: etMatched,
    worstWarmEventTimingP95Ms: etCandidates.length > 0 ? Math.max(...etCandidates) : null,
    worstWarmUsableP95Ms: usableCandidates.length > 0 ? Math.max(...usableCandidates) : null,
  };
}

function detectIncompleteInteractions(interactions) {
  const incomplete = [];
  for (const s of interactions) {
    if (!s || typeof s !== "object") continue;
    const a = s.assertions;
    if (!a || typeof a !== "object") continue;
    const reasons = [];
    if (a.controlPresent === true && a.opened === null) {
      reasons.push("open outcome missing");
    } else if (a.opened === false) {
      reasons.push("interaction did not open");
    }
    if (a.opened === true && s.dismissMode && s.dismissMode !== "none") {
      if (a.dismissed === null) reasons.push(`dismiss outcome missing (${s.dismissMode})`);
      else if (a.dismissed === false) reasons.push(`interaction did not dismiss (${s.dismissMode})`);
    }
    if (a.opened === true && a.dismissed === true && a.selectionVerified === false) {
      reasons.push("selection verification failed");
    }
    if (reasons.length > 0) {
      incomplete.push({
        workload: s.workload ?? null,
        profile: s.profile ?? null,
        condition: s.condition ?? null,
        visit: s.visit ?? null,
        rep: s.rep ?? null,
        controlScope: s.controlScope ?? null,
        controlName: s.controlName ?? null,
        phase: s.phase ?? null,
        traced: s.traced === true,
        claimedPassed: s.passed === true,
        reasons,
      });
    }
  }
  return incomplete;
}

function evaluateBudgets({
  manifest,
  coldLoading,
  interactions,
  companionChecks = [],
  traceAttributions,
  memoryLifetime,
  assertionsSummary,
  rejectedRuns = [],
  incompleteInteractions = [],
  failures,
}) {
  const env = manifest?.environment ?? {};
  const browser = env.browser ?? {};
  const hardwareAccelerated =
    browser.hardwareAccelerated ?? env.hardwareAccelerated ?? null;
  const cpuThrottleRate =
    env.cpuThrottleRate ?? env.throttling?.cpuThrottleRate ?? browser.cpuThrottleRate ?? 1;
  const measuredRefreshHz =
    env.display?.refreshHz ?? browser.refreshHz ?? env.refreshHz ?? 60;
  const isPhysicalLowerEnd = Boolean(env.device?.isPhysicalLowerEnd ?? env.isPhysicalLowerEnd ?? false);
  const browsersTested = Array.isArray(env.browsersTested)
    ? env.browsersTested.map((b) => String(b).toLowerCase())
    : [String(browser.name ?? browser.product ?? "chromium").toLowerCase()];
  const hasSecondEngine = browsersTested.some(
    (b) => b.includes("firefox") || b.includes("gecko") || b.includes("webkit") || b.includes("safari"),
  );

  const softwareOrThrottled = hardwareAccelerated !== true || cpuThrottleRate > 1;
  const hwReason = hardwareAccelerated === false
    ? "Software rendering (hardwareAccelerated=false, e.g. SwiftShader)."
    : hardwareAccelerated !== true
      ? "GPU hardware acceleration status unknown."
      : cpuThrottleRate > 1
        ? `CPU throttling active (${cpuThrottleRate}x).`
        : null;

  // P3 Select labels both attempts warm. Keep the phase distribution for
  // historical comparisons, but never count a known first attempt as a repeat.
  const warmGroups = interactions.filter((g) => g.phase === "warm").flatMap((g) => {
    if (!g.openings.some((o) => o.kind === "first-open")) return [g];
    const repeat = g.openings.find((o) => o.kind === "repeat-open");
    return repeat ? [{ ...g, ...repeat, eventTimingMatchedCount: repeat.eventTimingDurationMs.validCount }] : [];
  });
  const byClass = {
    "desktop-hw": [],
    "desktop-non-hw": [],
    "emulated-touch": [],
    "cpu-stress": [],
    "physical-lower-end": [],
  };
  for (const g of warmGroups) {
    const { envClass } = classifyProfileEnvironment(g.profile, manifest);
    g.envClass = envClass;
    byClass[envClass].push(g);
  }
  const desktopHwSummary = summarizeWarmGroupBucket(byClass["desktop-hw"]);
  const emulatedTouchSummary = summarizeWarmGroupBucket(byClass["emulated-touch"]);
  const cpuStressSummary = summarizeWarmGroupBucket(byClass["cpu-stress"]);
  const physicalLowerEndSummary = summarizeWarmGroupBucket(byClass["physical-lower-end"]);

  const budgets = [];

  // 1. firstVisibleResponseDesktop (strictly unthrottled, non-touch hardware-accelerated desktop!)
  if (softwareOrThrottled) {
    const nonDesktopP95 =
      cpuStressSummary.worstWarmEventTimingP95Ms ??
      summarizeWarmGroupBucket(warmGroups).worstWarmEventTimingP95Ms;
    budgets.push({
      id: "firstVisibleResponseDesktop",
      label: "First visible response (desktop)",
      threshold: "warm p95 <= 50 ms (Event Timing)",
      measured: nonDesktopP95 !== null ? `${round(nonDesktopP95, 1)} ms` : "no Event Timing",
      status: "unverified",
      reason: `${hwReason} Desktop hardware-accelerated verification required.`,
    });
  } else if (desktopHwSummary.groupCount === 0) {
    const onlyTouch = emulatedTouchSummary.groupCount > 0;
    budgets.push({
      id: "firstVisibleResponseDesktop",
      label: "First visible response (desktop)",
      threshold: "warm p95 <= 50 ms (Event Timing)",
      measured: "no desktop-1280 samples",
      status: "unverified",
      reason: onlyTouch
        ? "Run contains emulated touch viewport profile(s) only; emulated touch is reported separately and never evaluated as desktop."
        : "No unthrottled hardware-accelerated desktop interaction samples recorded.",
    });
  } else if (
    desktopHwSummary.eventTimingMatchedCount === 0 ||
    desktopHwSummary.worstWarmEventTimingP95Ms === null
  ) {
    budgets.push({
      id: "firstVisibleResponseDesktop",
      label: "First visible response (desktop)",
      threshold: "warm p95 <= 50 ms (Event Timing)",
      measured: "missing Event Timing (rAF proxy excluded)",
      status: "unverified",
      reason: "No matched Event Timing entries; rafCallbackProxyMs cannot substitute for presented pixels.",
    });
  } else {
    const pass = desktopHwSummary.worstWarmEventTimingP95Ms <= 50;
    budgets.push({
      id: "firstVisibleResponseDesktop",
      label: "First visible response (desktop)",
      threshold: "warm p95 <= 50 ms (Event Timing)",
      measured: `${round(desktopHwSummary.worstWarmEventTimingP95Ms, 1)} ms`,
      status: pass ? "pass" : "fail",
      reason: pass
        ? "Warm desktop Event Timing p95 is within 50 ms budget."
        : "Warm desktop Event Timing p95 exceeds 50 ms budget.",
    });
  }

  // 2. firstVisibleResponseLowerEnd (strictly physical lower-end hardware!)
  if (!isPhysicalLowerEnd) {
    budgets.push({
      id: "firstVisibleResponseLowerEnd",
      label: "First visible response (lower-end device)",
      threshold: "warm p95 <= 100 ms",
      measured: "not run on physical lower-end hardware",
      status: "unverified",
      reason: "Desktop runs, emulated touch viewports, and CPU throttling cannot emulate lower-end mobile GPU, memory, or thermals.",
    });
  } else if (
    physicalLowerEndSummary.eventTimingMatchedCount === 0 ||
    physicalLowerEndSummary.worstWarmEventTimingP95Ms === null
  ) {
    budgets.push({
      id: "firstVisibleResponseLowerEnd",
      label: "First visible response (lower-end device)",
      threshold: "warm p95 <= 100 ms",
      measured: "missing Event Timing",
      status: "unverified",
      reason: "No matched Event Timing entries on lower-end device run.",
    });
  } else {
    const pass = physicalLowerEndSummary.worstWarmEventTimingP95Ms <= 100;
    budgets.push({
      id: "firstVisibleResponseLowerEnd",
      label: "First visible response (lower-end device)",
      threshold: "warm p95 <= 100 ms",
      measured: `${round(physicalLowerEndSummary.worstWarmEventTimingP95Ms, 1)} ms`,
      status: pass ? "pass" : "fail",
      reason: pass ? "Within 100 ms lower-end budget." : "Exceeds 100 ms lower-end budget.",
    });
  }

  // 3. menuUsableDesktop (strictly unthrottled, non-touch hardware-accelerated desktop!)
  if (softwareOrThrottled || desktopHwSummary.worstWarmUsableP95Ms === null) {
    const fallbackUsable = softwareOrThrottled
      ? cpuStressSummary.worstWarmUsableP95Ms ??
        summarizeWarmGroupBucket(warmGroups).worstWarmUsableP95Ms
      : null;
    budgets.push({
      id: "menuUsableDesktop",
      label: "Menu usable (desktop)",
      threshold: "warm p95 <= 100 ms",
      measured:
        fallbackUsable !== null
          ? `${round(fallbackUsable, 1)} ms`
          : desktopHwSummary.groupCount === 0 && emulatedTouchSummary.groupCount > 0
            ? "no desktop-1280 samples"
            : "not measured",
      status: "unverified",
      reason:
        hwReason ??
        (desktopHwSummary.groupCount === 0 && emulatedTouchSummary.groupCount > 0
          ? "Run contains emulated touch viewport profile(s) only; reported separately from desktop."
          : "No warm desktop usableMenuMs samples recorded."),
    });
  } else {
    const pass = desktopHwSummary.worstWarmUsableP95Ms <= 100;
    budgets.push({
      id: "menuUsableDesktop",
      label: "Menu usable (desktop)",
      threshold: "warm p95 <= 100 ms",
      measured: `${round(desktopHwSummary.worstWarmUsableP95Ms, 1)} ms`,
      status: pass ? "pass" : "fail",
      reason: pass ? "Warm desktop usableMenuMs p95 is within 100 ms." : "Warm desktop usableMenuMs p95 exceeds 100 ms.",
    });
  }

  // 4. menuUsableLowerEnd (strictly physical lower-end hardware!)
  if (!isPhysicalLowerEnd || physicalLowerEndSummary.worstWarmUsableP95Ms === null) {
    budgets.push({
      id: "menuUsableLowerEnd",
      label: "Menu usable (lower-end device)",
      threshold: "warm p95 <= 150 ms",
      measured: isPhysicalLowerEnd ? "not measured" : "not run on physical lower-end hardware",
      status: "unverified",
      reason: "Requires physical lower-end hardware run.",
    });
  } else {
    const pass = physicalLowerEndSummary.worstWarmUsableP95Ms <= 150;
    budgets.push({
      id: "menuUsableLowerEnd",
      label: "Menu usable (lower-end device)",
      threshold: "warm p95 <= 150 ms",
      measured: `${round(physicalLowerEndSummary.worstWarmUsableP95Ms, 1)} ms`,
      status: pass ? "pass" : "fail",
      reason: pass ? "Within 150 ms lower-end budget." : "Exceeds 150 ms lower-end budget.",
    });
  }

  // Diagnostic-only split rows (never count as desktop or physical phone acceptance).
  if (emulatedTouchSummary.groupCount > 0) {
    const etLabel =
      emulatedTouchSummary.worstWarmEventTimingP95Ms !== null
        ? `${round(emulatedTouchSummary.worstWarmEventTimingP95Ms, 1)} ms ET`
        : "no Event Timing";
    const usableLabel =
      emulatedTouchSummary.worstWarmUsableP95Ms !== null
        ? `${round(emulatedTouchSummary.worstWarmUsableP95Ms, 1)} ms usable`
        : "no usableMenuMs";
    budgets.push({
      id: "emulatedTouchDiagnostic",
      label: "Emulated touch viewport (diagnostic)",
      threshold: "informational only (NOT desktop or physical phone acceptance)",
      measured: `${etLabel} / ${usableLabel}`,
      status: "unverified",
      reason: "Emulated narrow touch viewport on desktop host; physical lower-end phone run still required.",
    });
  }
  if (cpuStressSummary.groupCount > 0) {
    const etLabel =
      cpuStressSummary.worstWarmEventTimingP95Ms !== null
        ? `${round(cpuStressSummary.worstWarmEventTimingP95Ms, 1)} ms ET`
        : "no Event Timing";
    const usableLabel =
      cpuStressSummary.worstWarmUsableP95Ms !== null
        ? `${round(cpuStressSummary.worstWarmUsableP95Ms, 1)} ms usable`
        : "no usableMenuMs";
    budgets.push({
      id: "cpuStressDiagnostic",
      label: "CPU throttle stress (diagnostic)",
      threshold: "informational only (NOT desktop or physical phone acceptance)",
      measured: `${etLabel} / ${usableLabel}`,
      status: "unverified",
      reason: `Calibrated CPU stress (${cpuThrottleRate}x); does not emulate physical mobile GPU, memory, or thermals.`,
    });
  }

  // 5. activeMotionFrameWork
  const workBudgetMs =
    measuredRefreshHz > 60 ? round(0.6 * (1000 / measuredRefreshHz), 2) : 10;
  const pacingWindows = traceAttributions.entries
    .flatMap((e) => e.windows ?? [])
    .filter((w) => w.found && w.framePacing?.pipelineFramesCount > 0 && isFiniteNumber(w.framePacing?.mainThreadWorkP95Ms));

  if (softwareOrThrottled || pacingWindows.length === 0) {
    budgets.push({
      id: "activeMotionFrameWork",
      label: "Active motion frame work",
      threshold: `p95 <= ${workBudgetMs} ms @ ${measuredRefreshHz} Hz, <= 5% missed refreshes`,
      measured: pacingWindows.length > 0
        ? `p95 ${round(Math.max(...pacingWindows.map((w) => w.framePacing.mainThreadWorkP95Ms)), 1)} ms`
        : "no presentation pipeline tracks",
      status: "unverified",
      reason: hwReason ?? "No PipelineReporter presentation tracks captured.",
    });
  } else {
    const maxP95 = Math.max(...pacingWindows.map((w) => w.framePacing.mainThreadWorkP95Ms));
    const maxMissRate = Math.max(...pacingWindows.map((w) => w.framePacing.missedRefreshRate ?? 0));
    const pass = maxP95 <= workBudgetMs && maxMissRate <= 0.05;
    budgets.push({
      id: "activeMotionFrameWork",
      label: "Active motion frame work",
      threshold: `p95 <= ${workBudgetMs} ms @ ${measuredRefreshHz} Hz, <= 5% missed refreshes`,
      measured: `p95 ${round(maxP95, 1)} ms, ${round(maxMissRate * 100, 1)}% missed`,
      status: pass ? "pass" : "fail",
      reason: pass
        ? "Frame work and missed refresh rate are within budget."
        : "Frame work or missed refresh rate exceeded budget.",
    });
  }

  // 6. restAndLifetime
  const idleSummary = traceAttributions.idleSummary ?? null;
  const idlePairs = traceAttributions.idlePairs ?? [];
  if (traceAttributions.idleVerdicts.length === 0) {
    budgets.push({
      id: "restAndLifetime",
      label: "Rest and lifetime",
      threshold: "0 idle FireAnimationFrame callbacks, no unbounded leak",
      measured: "no idle traces",
      status: "unverified",
      reason: "Capture paired post-settle idle traces to verify zero recurring animation callbacks.",
    });
  } else if (idleSummary?.mode === "legacy-single") {
    const leakyIdle = traceAttributions.idleVerdicts.filter(
      (v) => v.fireAnimationFrameCount > 0 && !v.attributedIntentional,
    );
    const pass = leakyIdle.length === 0 && !memoryLifetime.leakDetected;
    budgets.push({
      id: "restAndLifetime",
      label: "Rest and lifetime",
      threshold: "0 idle FireAnimationFrame callbacks, no unbounded leak",
      measured: `${traceAttributions.idleVerdicts.length - leakyIdle.length}/${traceAttributions.idleVerdicts.length} idle traces clean${memoryLifetime.leakDetected ? ", monotonic Wasm growth" : ""}`,
      status: pass ? "pass" : "fail",
      reason: pass
        ? "All idle traces recorded zero FireAnimationFrame callbacks and no unbounded growth."
        : `Detected ${leakyIdle.length} idle trace(s) with recurring rAF${memoryLifetime.leakDetected ? " and monotonic Wasm memory growth" : ""}.`,
    });
  } else {
    const neutralAll = traceAttributions.idleVerdicts.filter(
      (v) => v.idleMode === "pointer-neutral" || v.idleMode === "pointer-near",
    );
    const outsideAll = traceAttributions.idleVerdicts.filter(
      (v) => v.idleMode === "pointer-outside",
    );
    const nStat = summarizeIdleBucket(neutralAll);
    const oStat = summarizeIdleBucket(outsideAll);
    const pStat = idleSummary?.pairs ?? {
      total: idlePairs.length,
      complete: 0,
      missingNeutral: 0,
      missingOutside: 0,
      incompleteIdentity: 0,
      passing: 0,
      failing: idlePairs.length,
    };

    const failReasons = [];
    if (pStat.missingNeutral > 0) failReasons.push(`${pStat.missingNeutral} missing neutral pair(s)`);
    if (pStat.missingOutside > 0) failReasons.push(`${pStat.missingOutside} missing outside-synthetic pair(s)`);
    if (pStat.incompleteIdentity > 0) {
      failReasons.push(`${pStat.incompleteIdentity} trace(s) with incomplete pairing identity`);
    }
    if (nStat.failed > 0 || oStat.failed > 0) {
      failReasons.push(`${nStat.failed + oStat.failed} failed idle capture(s)`);
    }
    if (nStat.persistent > 0) failReasons.push(`${nStat.persistent} persistent neutral/near trace(s)`);
    if (nStat.settling > 0) failReasons.push(`${nStat.settling} settling-tail neutral/near trace(s)`);
    if (oStat.persistent > 0) failReasons.push(`${oStat.persistent} persistent outside-synthetic trace(s)`);
    if (oStat.settling > 0) failReasons.push(`${oStat.settling} settling-tail outside-synthetic trace(s)`);
    if (memoryLifetime.leakDetected) failReasons.push("monotonic Wasm memory growth");

    const pass = pStat.complete > 0 && pStat.failing === 0 && failReasons.length === 0;
    const formatBucket = (label, b) => {
      const parts = [`${b.clean}/${b.total} clean`];
      if (b.settling > 0) parts.push(`${b.settling} settling`);
      if (b.persistent > 0) parts.push(`${b.persistent} persistent`);
      if (b.attributed > 0) parts.push(`${b.attributed} attributed`);
      if (b.failed > 0) parts.push(`${b.failed} failed`);
      return `${label}: ${parts.join(", ")}`;
    };
    const measuredParts = [
      `pairs ${pStat.passing}/${pStat.total} pass`,
      formatBucket("neutral/near", nStat),
      formatBucket("outside-synthetic", oStat),
    ];
    if (memoryLifetime.leakDetected) measuredParts.push("monotonic Wasm growth");

    budgets.push({
      id: "restAndLifetime",
      label: "Rest and lifetime",
      threshold: "0 unattributed idle callbacks in BOTH neutral and outside-synthetic paired traces, no missing pairs/failures, no unbounded leak",
      measured: measuredParts.join("; "),
      status: pass ? "pass" : "fail",
      reason: pass
        ? `All ${pStat.complete} exact paired idle checks passed with zero unattributed callbacks and no unbounded growth.`
        : `Failed paired rest/lifetime check: ${failReasons.join("; ")}.`,
    });
  }

  // 7. resourceScope
  const fullGalleryRows = coldLoading.filter((c) => c.condition === "full-gallery");
  const mainOnlyRows = coldLoading.filter((c) => c.condition === "main-only");
  if (fullGalleryRows.length === 0) {
    budgets.push({
      id: "resourceScope",
      label: "Resource scope",
      threshold: "only primary embed initializes before viewport approach",
      measured: "missing full-gallery cold-load data",
      status: "unverified",
      reason: "Requires full-gallery cold-load runs.",
    });
  } else {
    const peakEmbeds = (rows) => {
      const peaks = rows.map((row) => row.preScrollReadyEmbedFrames.max).filter(isFiniteNumber);
      return peaks.length ? Math.max(...peaks) : null;
    };
    const fullEmbeds = peakEmbeds(fullGalleryRows);
    const mainEmbeds = peakEmbeds(mainOnlyRows);
    const missingEmbeds = [...fullGalleryRows, ...mainOnlyRows].some(
      (row) => row.preScrollReadyEmbedFrames.missingCount || row.preScrollReadyEmbedFrames.min === 0,
    );
    const fullCompanions = companionChecks.filter(
      (cc) => cc.condition === "full-gallery" && cc.sampleCount > cc.skippedCount,
    );
    const failedCompanions = fullCompanions.filter(
      (cc) => cc.failCount > 0 || cc.brokenCompanionCount > 0,
    );
    const measuredParts = [`full-gallery=${fullEmbeds ?? "unknown"} peak pre-scroll embed(s)`];
    if (mainEmbeds !== null) measuredParts.push(`main-only=${mainEmbeds}`);
    if (fullCompanions.length > 0) {
      const passTot = fullCompanions.reduce((s, cc) => s + cc.passCount, 0);
      const failTot = fullCompanions.reduce((s, cc) => s + cc.failCount, 0);
      const brokenTot = fullCompanions.reduce((s, cc) => s + cc.brokenCompanionCount, 0);
      measuredParts.push(`companions=${passTot} pass/${failTot} fail/${brokenTot} broken`);
    }

    let status;
    let reason;
    if (fullEmbeds > 1) {
      status = "fail";
      reason = "Full gallery eagerly initializes companion embeds before viewport approach";
    } else if (failedCompanions.length > 0) {
      status = "fail";
      reason = "Deferred companion embeds failed post-scroll readiness verification";
    } else if (missingEmbeds) {
      status = "unverified";
      reason = "Missing pre-scroll counts or primary embed.";
    } else if (mainEmbeds !== null || fullCompanions.some((cc) => cc.passCount > 0)) {
      status = "pass";
      reason = "Only primary embed initialized before scroll and post-scroll companion checks passed";
    } else {
      status = "unverified";
      reason = "Requires paired main-only baseline or post-scroll companion verification.";
    }

    budgets.push({
      id: "resourceScope",
      label: "Resource scope",
      threshold: "only primary embed initializes before viewport approach",
      measured: measuredParts.join(", "),
      status,
      reason,
    });
  }

  // 8. deliverySize
  const { hostGzip, embedGzip } = getAssetGzipBytes(manifest, coldLoading);
  if (hostGzip === null && embedGzip === null) {
    budgets.push({
      id: "deliverySize",
      label: "Delivery size (gzip -9)",
      threshold: "<= 1.5 MiB investigate / <= 2.0 MiB reduction plan",
      measured: "missing gzip-9 asset sizes",
      status: "unverified",
      reason: "Asset manifest did not include gzip-9 byte counts.",
    });
  } else {
    const maxBytes = Math.max(hostGzip ?? 0, embedGzip ?? 0);
    const parts = [];
    if (hostGzip !== null) parts.push(`host ${(hostGzip / MIB).toFixed(2)} MiB`);
    if (embedGzip !== null) parts.push(`embed ${(embedGzip / MIB).toFixed(2)} MiB`);
    const status =
      maxBytes > DELIVERY_REDUCE_BYTES
        ? "fail"
        : maxBytes > DELIVERY_INVESTIGATE_BYTES
          ? "warning"
          : "pass";
    const reason =
      status === "fail"
        ? "Exceeds 2.0 MiB gzip-9 reduction-plan threshold."
        : status === "warning"
          ? "Exceeds 1.5 MiB gzip-9 investigation threshold."
          : "Within 1.5 MiB gzip-9 threshold.";
    budgets.push({
      id: "deliverySize",
      label: "Delivery size (gzip -9)",
      threshold: "<= 1.5 MiB investigate / <= 2.0 MiB reduction plan",
      measured: parts.join(", "),
      status,
      reason,
    });
  }

  // 9. secondBrowserEngine
  budgets.push({
    id: "secondBrowserEngine",
    label: "Second browser engine",
    threshold: "primary workflows verified outside Chromium/Blink",
    measured: browsersTested.join(", "),
    status: hasSecondEngine ? "pass" : "unverified",
    reason: hasSecondEngine
      ? "Verified on a non-Chromium browser engine."
      : "Only Chromium/Blink tested; Firefox or WebKit verification still required.",
  });

  // 10. functionalFidelity
  // The CLI also rejects failed interactions, rejected runs, and incomplete interactions
  // even when all recorded standalone assertions pass.
  const totalFailSignals = failures.length + rejectedRuns.length + incompleteInteractions.length;
  const fidelity =
    totalFailSignals > 0
      ? "fail"
      : assertionsSummary.passed > 0
        ? "pass"
        : "unverified";
  const measuredParts = [`${assertionsSummary.passed}/${assertionsSummary.total} assertions passed`];
  if (assertionsSummary.skipped > 0) measuredParts.push(`${assertionsSummary.skipped} skipped`);
  if (rejectedRuns.length > 0) measuredParts.push(`${rejectedRuns.length} rejected run(s)`);
  if (incompleteInteractions.length > 0) {
    measuredParts.push(`${incompleteInteractions.length} incomplete interaction(s)`);
  }
  measuredParts.push(`${failures.length} failure records`);
  budgets.push({
    id: "functionalFidelity",
    label: "Functional fidelity",
    threshold: "0 failed assertions, rejected runs, incomplete interactions, or runtime errors",
    measured: measuredParts.join(", "),
    status: fidelity,
    reason: {
      fail: "See the recorded assertion, interaction, rejected-run, incomplete-interaction, and runtime failures.",
      pass: "Functional checks passed with no recorded failures, rejected runs, or incomplete interactions.",
      unverified: "No functional checks completed.",
    }[fidelity],
  });

  const interactionBudgetsByClass = {
    "desktop-hw": desktopHwSummary,
    "desktop-non-hw": summarizeWarmGroupBucket(byClass["desktop-non-hw"]),
    "emulated-touch": emulatedTouchSummary,
    "cpu-stress": cpuStressSummary,
    "physical-lower-end": physicalLowerEndSummary,
  };

  return { budgets, interactionBudgetsByClass };
}

/**
 * Aggregate a full benchmark run into distributions, A/B comparisons, trace attributions,
 * memory/idle lifetime verdicts, provisional budget evaluations, and failure lists.
 */
export function analyzeRun({ manifest = {}, rawResults = {}, traceLoader = null } = {}) {
  const {
    coldLoads,
    interactions,
    memorySnapshots,
    assertions,
    companionChecks,
    idleChecks,
    rejectedRuns,
    errors,
  } = collectWorkloadRecords(rawResults);

  const coldLoading = buildColdLoading(coldLoads);
  const companionSummary = buildCompanionChecks(companionChecks);
  // Keep the original list intact for failure, rejection and completeness checks.
  // Legacy ordinary records may omit the flag.
  const interactionGroups = buildInteractions(interactions.filter((s) => s.traced !== true));
  const tracedInteractions = buildInteractions(interactions.filter((s) => s.traced === true));
  const comparisons = buildComparisons(coldLoading, interactionGroups);
  const traceAttributions = buildTraceAttributions(manifest, traceLoader, idleChecks);
  const memoryLifetime = buildMemoryLifetime(memorySnapshots, traceAttributions.idleVerdicts);

  const failures = [];
  let assertPassed = 0;
  let assertFailed = 0;
  let assertSkipped = 0;

  for (const a of assertions) {
    if (a.passed === true) assertPassed += 1;
    else if (a.passed === false) {
      assertFailed += 1;
      failures.push({
        source: "assertion",
        workload: a.workload ?? null,
        controlName: a.controlName ?? null,
        condition: a.condition ?? null,
        message: a.failureReason ?? a.message ?? a.name ?? "assertion failed",
        detail: a,
      });
    } else assertSkipped += 1;
  }

  for (const s of interactions) {
    if (s.passed === true && assertions.length === 0) assertPassed += 1;
    else if (s.passed === false) {
      if (assertions.length === 0) assertFailed += 1;
      failures.push({
        source: "interaction",
        traced: s.traced === true,
        profile: s.profile ?? null,
        visit: s.visit ?? null,
        rep: s.rep ?? null,
        workload: s.workload ?? null,
        controlName: s.controlName ?? null,
        condition: s.condition ?? null,
        message: s.failureReason ?? "interaction assertion failed",
        detail: s.assertions ?? null,
      });
    } else if (s.passed == null && assertions.length === 0) {
      assertSkipped += 1;
    }
  }

  for (const c of coldLoads) {
    const pr = c.primaryReadiness;
    if (pr && (pr.ready === false || pr.controlResponded === false)) {
      failures.push({
        source: "readiness",
        workload: c.workload ?? null,
        controlName: pr.controlSelector ?? c.controlName ?? null,
        condition: c.condition ?? null,
        message:
          pr.failureReason ??
          (pr.timedOut ? "primary readiness timed out" : "primary readiness failed"),
        detail: pr,
      });
    }
  }

  for (const cc of companionChecks) {
    if (cc.passed === false) {
      const brokenDesc =
        Array.isArray(cc.brokenCompanions) && cc.brokenCompanions.length > 0
          ? ` (${cc.brokenCompanions.length} broken)`
          : "";
      failures.push({
        source: "companion",
        workload: cc.workload ?? null,
        controlName: null,
        condition: cc.condition ?? null,
        message: cc.failureReason ?? `post-scroll companion check failed${brokenDesc}`,
        detail: cc,
      });
    }
  }

  const normalizedRejectedRuns = [];
  const existingErrorMessages = new Set(
    errors.map((e) => String(e.message ?? e).trim()).filter(Boolean),
  );
  for (const r of rejectedRuns) {
    const rawMsg =
      typeof r === "string"
        ? r
        : r?.reason ?? r?.failureReason ?? r?.message ?? "run rejected";
    const trimmed = String(rawMsg).trim();
    const record = {
      source: "rejected-run",
      workload: typeof r === "object" && r !== null ? (r.workload ?? null) : null,
      profile: typeof r === "object" && r !== null ? (r.profile ?? null) : null,
      condition: typeof r === "object" && r !== null ? (r.condition ?? null) : null,
      visit: typeof r === "object" && r !== null ? (r.visit ?? null) : null,
      stage: typeof r === "object" && r !== null ? (r.stage ?? null) : null,
      controlName: typeof r === "object" && r !== null ? (r.controlName ?? null) : null,
      reason: trimmed || "run rejected",
      detail: r,
    };
    normalizedRejectedRuns.push(record);
    if (trimmed && existingErrorMessages.has(trimmed)) continue;
    failures.push({
      source: "rejected-run",
      workload: record.workload,
      controlName: record.controlName,
      condition: record.condition,
      message: record.reason,
      detail: r,
    });
  }

  const incompleteInteractions = detectIncompleteInteractions(interactions);
  for (const inc of incompleteInteractions) {
    if (inc.claimedPassed) {
      failures.push({
        source: "incomplete-interaction",
        workload: inc.workload,
        controlName: inc.controlName,
        condition: inc.condition,
        message: `Incomplete interaction claimed passed: ${inc.reasons.join("; ")}`,
        detail: inc,
      });
    }
  }

  for (const e of errors) {
    failures.push({
      source: "error",
      workload: e.source ?? null,
      controlName: null,
      condition: null,
      message: e.message ?? String(e),
      detail: e,
    });
  }

  const assertionsSummary = {
    total: assertPassed + assertFailed + assertSkipped,
    passed: assertPassed,
    failed: assertFailed,
    skipped: assertSkipped,
  };

  const { budgets, interactionBudgetsByClass } = evaluateBudgets({
    manifest,
    coldLoading,
    interactions: interactionGroups,
    companionChecks: companionSummary,
    traceAttributions,
    memoryLifetime,
    assertionsSummary,
    rejectedRuns: normalizedRejectedRuns,
    incompleteInteractions,
    failures,
  });

  return {
    coldLoading,
    companionChecks: companionSummary,
    interactions: interactionGroups,
    tracedInteractions,
    interactionBudgetsByClass,
    comparisons,
    traceAttributions,
    memoryLifetime,
    budgets,
    assertionsSummary,
    rejectedRuns: normalizedRejectedRuns,
    rejectedRunCount: normalizedRejectedRuns.length,
    incompleteInteractions,
    failures,
  };
}

/**
 * Pair and diff matching cold-loading, interaction, and companion-check rows
 * across two analyzed benchmark runs (`delta = candidate - baseline`).
 */
export function compareRuns({
  baselineAnalysis = {},
  candidateAnalysis = {},
  baselineManifest = {},
  candidateManifest = {},
} = {}) {
  const coldKey = (r) => `${r.workload ?? ""}|${r.profile ?? "default"}|${r.condition ?? "default"}`;
  const intKey = (r) =>
    [
      r.workload ?? "",
      r.profile ?? "default",
      r.condition ?? "default",
      r.controlScope ?? "unknown",
      r.controlName ?? "unknown",
      r.phase ?? "warm",
      r.motionState ?? "normal",
      r.inputKind ?? "pointer",
    ].join("|");

  const indexBy = (list, keyFn) => {
    const map = new Map();
    for (const item of Array.isArray(list) ? list : []) {
      map.set(keyFn(item), item);
    }
    return map;
  };
  const unionKeys = (a, b) => [...new Set([...a.keys(), ...b.keys()])];

  const baseCold = indexBy(baselineAnalysis?.coldLoading, coldKey);
  const candCold = indexBy(candidateAnalysis?.coldLoading, coldKey);
  const coldComparisons = unionKeys(baseCold, candCold).map((key) => {
    const base = baseCold.get(key) ?? null;
    const cand = candCold.get(key) ?? null;
    const ref = cand ?? base;

    const basePrimary =
      base?.primaryControlReadyMs?.median ?? base?.firstUsableControlMs?.median ?? null;
    const candPrimary =
      cand?.primaryControlReadyMs?.median ?? cand?.firstUsableControlMs?.median ?? null;
    const baseEmbeds =
      base?.preScrollReadyEmbedFrames?.median ?? base?.readyEmbedFrames?.median ?? null;
    const candEmbeds =
      cand?.preScrollReadyEmbedFrames?.median ?? cand?.readyEmbedFrames?.median ?? null;
    const baseWasm =
      base?.preScrollTotalWasmBytes?.median ?? base?.totalWasmBytes?.median ?? null;
    const candWasm =
      cand?.preScrollTotalWasmBytes?.median ?? cand?.totalWasmBytes?.median ?? null;
    const baseDeferred = base?.preScrollDeferredPlaceholders?.median ?? null;
    const candDeferred = cand?.preScrollDeferredPlaceholders?.median ?? null;
    const baseCls = base?.cls?.median ?? null;
    const candCls = cand?.cls?.median ?? null;
    const baseAccum = base?.accumulatedLayoutShift?.median ?? baseCls;
    const candAccum = cand?.accumulatedLayoutShift?.median ?? candCls;
    const baseSessionCls = base?.sessionWindowCls?.median ?? null;
    const candSessionCls = cand?.sessionWindowCls?.median ?? null;
    const baseLcp = base?.lcpMs?.median ?? null;
    const candLcp = cand?.lcpMs?.median ?? null;

    return {
      key,
      workload: ref.workload ?? "",
      profile: ref.profile ?? "default",
      condition: ref.condition ?? "default",
      paired: Boolean(base && cand),
      primaryControlReadyMs: {
        baselineMedian: basePrimary,
        candidateMedian: candPrimary,
        deltaMs: deltaOrNull(basePrimary, candPrimary),
      },
      preScrollReadyEmbedFrames: {
        baselineMedian: baseEmbeds,
        candidateMedian: candEmbeds,
        delta: deltaOrNull(baseEmbeds, candEmbeds),
      },
      preScrollTotalWasmBytes: {
        baselineMedian: baseWasm,
        candidateMedian: candWasm,
        deltaBytes: deltaOrNull(baseWasm, candWasm),
      },
      preScrollDeferredPlaceholders: {
        baselineMedian: baseDeferred,
        candidateMedian: candDeferred,
        delta: deltaOrNull(baseDeferred, candDeferred),
      },
      cls: {
        baselineMedian: baseCls,
        candidateMedian: candCls,
        delta: deltaOrNull(baseCls, candCls),
      },
      accumulatedLayoutShift: {
        baselineMedian: baseAccum,
        candidateMedian: candAccum,
        delta: deltaOrNull(baseAccum, candAccum),
      },
      sessionWindowCls: {
        baselineMedian: baseSessionCls,
        candidateMedian: candSessionCls,
        delta: deltaOrNull(baseSessionCls, candSessionCls),
      },
      lcpMs: {
        baselineMedian: baseLcp,
        candidateMedian: candLcp,
        deltaMs: deltaOrNull(baseLcp, candLcp),
      },
    };
  });

  const baseInts = indexBy(baselineAnalysis?.interactions, intKey);
  const candInts = indexBy(candidateAnalysis?.interactions, intKey);
  const interactionComparisons = unionKeys(baseInts, candInts).map((key) => {
    const base = baseInts.get(key) ?? null;
    const cand = candInts.get(key) ?? null;
    const ref = cand ?? base;

    const metricDelta = (metric) => ({
      baselineMedianMs: base?.[metric]?.median ?? null,
      candidateMedianMs: cand?.[metric]?.median ?? null,
      medianDeltaMs: deltaOrNull(base?.[metric]?.median ?? null, cand?.[metric]?.median ?? null),
      baselineP95Ms: base?.[metric]?.p95 ?? null,
      candidateP95Ms: cand?.[metric]?.p95 ?? null,
      p95DeltaMs: deltaOrNull(base?.[metric]?.p95 ?? null, cand?.[metric]?.p95 ?? null),
    });

    return {
      key,
      workload: ref.workload ?? "",
      profile: ref.profile ?? "default",
      condition: ref.condition ?? "default",
      controlScope: ref.controlScope ?? "unknown",
      controlName: ref.controlName ?? "unknown",
      phase: ref.phase ?? "warm",
      motionState: ref.motionState ?? "normal",
      inputKind: ref.inputKind ?? "pointer",
      paired: Boolean(base && cand),
      eventTimingDurationMs: metricDelta("eventTimingDurationMs"),
      presentationDelayMs: metricDelta("presentationDelayMs"),
      usableMenuMs: metricDelta("usableMenuMs"),
      domObservationMs: metricDelta("domObservationMs"),
    };
  });

  const baseComp = indexBy(baselineAnalysis?.companionChecks, coldKey);
  const candComp = indexBy(candidateAnalysis?.companionChecks, coldKey);
  const companionComparisons = unionKeys(baseComp, candComp).map((key) => {
    const base = baseComp.get(key) ?? null;
    const cand = candComp.get(key) ?? null;
    const ref = cand ?? base;
    return {
      key,
      workload: ref.workload ?? "",
      profile: ref.profile ?? "default",
      condition: ref.condition ?? "default",
      paired: Boolean(base && cand),
      baselinePassCount: base?.passCount ?? null,
      candidatePassCount: cand?.passCount ?? null,
      baselineFailCount: base?.failCount ?? null,
      candidateFailCount: cand?.failCount ?? null,
      baselineBrokenCount: base?.brokenCompanionCount ?? null,
      candidateBrokenCount: cand?.brokenCompanionCount ?? null,
      brokenCountDelta: deltaOrNull(
        base?.brokenCompanionCount ?? null,
        cand?.brokenCompanionCount ?? null,
      ),
      baselinePostScrollReady: base?.postScrollReadyCompanions ?? null,
      candidatePostScrollReady: cand?.postScrollReadyCompanions ?? null,
      postScrollReadyDelta: deltaOrNull(
        base?.postScrollReadyCompanions ?? null,
        cand?.postScrollReadyCompanions ?? null,
      ),
    };
  });

  const baselineFailures = Array.isArray(baselineAnalysis?.failures)
    ? baselineAnalysis.failures.length
    : 0;
  const candidateFailures = Array.isArray(candidateAnalysis?.failures)
    ? candidateAnalysis.failures.length
    : 0;

  return {
    baselineRunId: baselineManifest?.runId ?? null,
    candidateRunId: candidateManifest?.runId ?? null,
    baselineFailures,
    candidateFailures,
    failureDelta: candidateFailures - baselineFailures,
    coldComparisons,
    interactionComparisons,
    companionComparisons,
  };
}

function fmtMs(v) {
  return isFiniteNumber(v) ? `${v.toFixed(1)}` : "null";
}

function fmtLatency(dist) {
  return `${fmtMs(dist?.median)} / ${fmtMs(dist?.p95)}`;
}

function fmtOpeningLatency(dist) {
  const peak = dist.maxVisit == null ? "" : ` (visit ${dist.maxVisit})`;
  return `${dist.validCount}/${dist.count} · ${fmtLatency(dist)} / ${fmtMs(dist.max)}${peak}`;
}

function fmtBytes(v) {
  if (!isFiniteNumber(v)) return "null";
  if (Math.abs(v) >= MIB) return `${(v / MIB).toFixed(2)} MiB`;
  if (Math.abs(v) >= 1024) return `${(v / 1024).toFixed(1)} KiB`;
  return `${v} B`;
}

/**
 * Render a GitHub-Flavored Markdown report covering provenance, environment, assets,
 * cold loading, interaction distributions/outliers, A/B comparisons, trace attribution,
 * memory/idle lifetime, provisional budgets, and outstanding hardware/browser gaps.
 */
function fmtTriState(v) {
  if (v === true) return "yes";
  if (v === false) return "NO";
  return "n/a";
}

export function renderMarkdownReport({ manifest = {}, analysis = {} } = {}) {
  const lines = [];
  const env = manifest.environment ?? {};
  const browser = env.browser ?? {};
  const host = env.host ?? env.system ?? {};
  const display = env.display ?? {};
  const cold = analysis.coldLoading ?? [];
  const companions = analysis.companionChecks ?? [];
  const readinessVersion =
    manifest.readinessVersion ??
    cold.find((c) => c.readinessVersion)?.readinessVersion ??
    (manifest.schemaVersion === "2.0" || companions.length > 0 ? "2.0" : "1.0");

  lines.push(
    manifest.schemaVersion === "2.0"
      ? "# ARIADYNE UI Phase 9.2 Performance Report"
      : "# ARIADYNE UI Phase 9.1 Performance Report",
  );
  lines.push("");

  // 1. Run Summary & Verified Provenance
  lines.push("## 1. Run Summary & Verified Provenance");
  lines.push("");
  lines.push("| Field | Value |");
  lines.push("| --- | --- |");
  lines.push(`| Target URL | ${manifest.targetUrl ?? manifest.url ?? "unknown"} |`);
  lines.push(`| Deployment SHA | ${manifest.deploymentSha ?? "unverified"} |`);
  lines.push(`| Deployment Status | ${manifest.deploymentStatus ?? "unverified"} |`);
  lines.push(`| Run ID | ${manifest.runId ?? "unknown"} |`);
  lines.push(`| Readiness Version | ${readinessVersion} |`);
  const preset = manifest.preset ?? manifest.args?.preset ?? null;
  if (preset) {
    const presetNote =
      preset === "quick"
        ? " (quick dev check; use --preset=standard or --preset=full for phase gates)"
        : "";
    lines.push(`| Preset | \`${preset}\`${presetNote} |`);
  }
  lines.push(`| Command | \`${manifest.command ?? "unknown"}\` |`);
  lines.push(`| Seed | ${manifest.seed ?? "none"} |`);
  lines.push(`| Assertions | ${analysis.assertionsSummary?.passed ?? 0}/${analysis.assertionsSummary?.total ?? 0} passed (${analysis.assertionsSummary?.failed ?? 0} failed, ${analysis.assertionsSummary?.skipped ?? 0} skipped) |`);
  lines.push(`| Rejected Runs | ${(analysis.rejectedRuns ?? []).length} |`);
  lines.push(`| Incomplete Interactions | ${(analysis.incompleteInteractions ?? []).length} |`);
  lines.push(`| Recorded Errors / Failures | ${(analysis.failures ?? []).length} |`);
  lines.push("");

  const rejList = analysis.rejectedRuns ?? [];
  const incList = analysis.incompleteInteractions ?? [];
  if (rejList.length > 0 || incList.length > 0) {
    lines.push("## Rejected Runs & Incomplete Interactions");
    lines.push("");
    if (rejList.length > 0) {
      lines.push("| Workload | Profile | Condition | Visit | Stage | Reason |");
      lines.push("| --- | --- | --- | ---: | --- | --- |");
      for (const r of rejList) {
        const cleanReason = String(r.reason ?? "").replace(/\s+/g, " ").trim().slice(0, 200);
        lines.push(`| ${r.workload ?? "-"} | ${r.profile ?? "-"} | ${r.condition ?? "-"} | ${r.visit ?? "-"} | ${r.stage ?? "-"} | ${cleanReason} |`);
      }
      lines.push("");
    }
    if (incList.length > 0) {
      lines.push("| Workload | Profile | Condition | Control | Visit / Rep | Claimed Passed | Reasons |");
      lines.push("| --- | --- | --- | --- | --- | --- | --- |");
      for (const inc of incList) {
        lines.push(`| ${inc.workload ?? "-"} | ${inc.profile ?? "-"} | ${inc.condition ?? "-"} | ${inc.controlName ?? "-"} | ${inc.visit ?? "-"} / ${inc.rep ?? "-"} | ${inc.claimedPassed} | ${inc.reasons.join("; ")} |`);
      }
      lines.push("");
    }
  }

  // 2. Environment & Hardware
  lines.push("## 2. Environment & Hardware");
  lines.push("");
  lines.push("| Property | Value |");
  lines.push("| --- | --- |");
  lines.push(`| CPU | ${host.cpu ?? env.cpu ?? "unknown"} (${host.cpus ?? env.cpus ?? "?"} logical cores) |`);
  lines.push(`| RAM | ${isFiniteNumber(host.totalMemBytes ?? env.totalMemBytes) ? fmtBytes(host.totalMemBytes ?? env.totalMemBytes) : "unknown"} |`);
  lines.push(`| Load Avg | ${Array.isArray(host.loadAvg ?? env.loadAvg) ? (host.loadAvg ?? env.loadAvg).map((n) => Number(n).toFixed(2)).join(", ") : "unknown"} |`);
  lines.push(`| Browser | ${browser.name ?? "chromium"} ${browser.version ?? "unknown"} |`);
  lines.push(`| GPU Renderer | ${browser.gpuRenderer ?? env.gpuRenderer ?? "unknown"} |`);
  lines.push(`| hardwareAccelerated | ${browser.hardwareAccelerated ?? env.hardwareAccelerated ?? "unknown"} |`);
  lines.push(`| DPR | ${display.dpr ?? browser.dpr ?? "unknown"} |`);
  lines.push(`| Refresh Hz | ${display.refreshHz ?? browser.refreshHz ?? env.refreshHz ?? "unknown"} |`);
  lines.push(`| CPU Throttle | ${env.cpuThrottleRate ?? env.throttling?.cpuThrottleRate ?? 1}x |`);
  lines.push(`| Toolchain | ${env.toolchain ?? "unknown"} |`);
  const wasmOptLabel = env.releaseFlags?.wasmOptApplied
    ? "applied (CI pages.yml -Oz)"
    : env.wasmOpt
      ? String(env.wasmOpt)
      : "absent (not applied)";
  lines.push(`| wasm-opt | ${wasmOptLabel} |`);
  lines.push("");

  // 3. Asset Sizes & SHA-256 Hashes
  lines.push("## 3. Asset Sizes & SHA-256 Hashes");
  lines.push("");
  const rawAssets = manifest.assets ?? [];
  const assetList = Array.isArray(rawAssets)
    ? rawAssets
    : Object.entries(rawAssets).map(([name, info]) => ({ name, ...info }));
  if (assetList.length === 0) {
    lines.push("No asset hash metadata recorded.");
  } else {
    lines.push("| Asset | Raw bytes | Gzip -9 bytes | SHA-256 |");
    lines.push("| --- | ---: | ---: | --- |");
    for (const a of assetList) {
      lines.push(
        `| ${a.name ?? a.path ?? "asset"} | ${isFiniteNumber(a.bytes) ? a.bytes.toLocaleString("en-US") : "null"} | ${isFiniteNumber(a.gzipBytes ?? a.gzip9Bytes) ? (a.gzipBytes ?? a.gzip9Bytes).toLocaleString("en-US") : "null"} | \`${a.sha256 ?? "unknown"}\` |`,
      );
    }
  }
  lines.push("");

  // 4. Cold Loading & Resource Scope
  lines.push("## 4. Cold Loading & Resource Scope");
  lines.push("");
  lines.push("> **Layout shift note:** `Accum. shift sum` is the total sum of all `!hadRecentInput` `layout-shift` entries across the window (equivalent to legacy `cls` fields). `Session-window CLS` uses the Web Vitals max session window (`<= 1 s` gap, `<= 5 s` max duration) and is `null` for legacy artifacts that recorded only the sum.");
  lines.push("");
  if (cold.length === 0) {
    lines.push("No cold-loading samples recorded.");
  } else {
    lines.push("| Workload | Profile | Condition | n | Primary ready (ms) | Pre-scroll embeds | Deferred cards | Pre-scroll Wasm | Accum. shift sum med | Session-window CLS med | LCP med | DCL med | Load med |");
    lines.push("| --- | --- | --- | ---: | ---: | ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: |");
    for (const c of cold) {
      const preEmbeds = c.preScrollReadyEmbedFrames?.median ?? c.readyEmbedFrames?.median;
      const preWasm = c.preScrollTotalWasmBytes?.median ?? c.totalWasmBytes?.median;
      const preReady = c.primaryControlReadyMs?.median ?? c.firstUsableControlMs?.median;
      const accumMed = c.accumulatedLayoutShift?.median ?? c.cls?.median;
      const sessionClsMed = c.sessionWindowCls?.median;
      lines.push(
        `| ${c.workload} | ${c.profile} | ${c.condition} | ${c.sampleCount} | ${fmtMs(preReady)} | ${isFiniteNumber(preEmbeds) ? preEmbeds : "null"} | ${isFiniteNumber(c.preScrollDeferredPlaceholders?.median) ? c.preScrollDeferredPlaceholders.median : "null"} | ${fmtBytes(preWasm)} | ${isFiniteNumber(accumMed) ? accumMed.toFixed(3) : "null"} | ${isFiniteNumber(sessionClsMed) ? sessionClsMed.toFixed(3) : "null"} | ${fmtMs(c.lcpMs?.median)} | ${fmtMs(c.domContentLoadedMs?.median)} | ${fmtMs(c.loadEventMs?.median)} |`,
      );
    }
  }
  lines.push("");

  if (companions.length > 0) {
    lines.push("### Post-Scroll Companion Gallery Verification");
    lines.push("");
    lines.push("| Workload | Profile | Condition | Expected | Pre-scroll ready / deferred | Post-scroll ready | Broken | Settings before load | Keyboard activate | Return visit retained | Accum. shift sum after scroll | Session-window CLS after scroll | Pass / Fail / Skip |");
    lines.push("| --- | --- | --- | ---: | --- | ---: | ---: | --- | --- | --- | ---: | ---: | --- |");
    for (const cc of companions) {
      const accumAfter = cc.accumulatedLayoutShiftAfterScrollMax ?? cc.clsAfterScrollMax;
      const sessionAfter = cc.sessionWindowClsAfterScrollMax;
      lines.push(
        `| ${cc.workload} | ${cc.profile} | ${cc.condition} | ${cc.expectedCompanionCount} | ${cc.preScrollReadyCompanions} / ${cc.preScrollDeferredPlaceholders} | ${isFiniteNumber(cc.postScrollReadyCompanions) ? cc.postScrollReadyCompanions : "null"} | ${cc.brokenCompanionCount} | ${fmtTriState(cc.settingsBeforeLoadVerified)} | ${fmtTriState(cc.keyboardActivateVerified)} | ${fmtTriState(cc.returnVisitRetained)} | ${isFiniteNumber(accumAfter) ? accumAfter.toFixed(3) : "null"} | ${isFiniteNumber(sessionAfter) ? sessionAfter.toFixed(3) : "null"} | ${cc.passCount} / ${cc.failCount} / ${cc.skippedCount} |`,
      );
    }
    lines.push("");
  }

  // 5. P1-P3 Interaction Distributions & Preserved Outliers
  lines.push("## 5. P1–P3 Interaction Distributions & Preserved Outliers");
  lines.push("");
  lines.push("> **Measurement note:** `presentationDelayMs` and `eventTimingDurationMs` come strictly from matched Event Timing entries (`null` when absent, never `0`). `rafCallbackProxyMs` is reported separately and never represents presented pixels.");
  lines.push("");
  const ints = analysis.interactions ?? [];
  const diagnostics = analysis.tracedInteractions;
  if (diagnostics) {
    const count = (groups) => groups.reduce((sum, g) => sum + g.sampleCount, 0);
    lines.push(`Ordinary actions **${count(ints)}**. Traced diagnostics **${count(diagnostics)}**. Only ordinary actions enter latency budgets, comparisons and the outlier table. Both sets count for functional checks.`);
    lines.push("");
  }
  if (ints.length === 0) {
    lines.push(diagnostics ? "No ordinary interaction samples recorded." : "No interaction samples recorded.");
  } else {
    lines.push("| Workload | Profile | Condition | Control | Phase / Motion / Input | ET matched/missing | Event Timing med/p95/max (ms) | Pres. Delay med/p95 (ms) | DOM obs med/p95 (ms) | rAF proxy med/p95 (ms) | Usable med/p95 (ms) | Pass |");
    lines.push("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
    for (const g of ints) {
      lines.push(
        `| ${g.workload} | ${g.profile} | ${g.condition} | ${g.controlScope}:${g.controlName} | ${g.phase} / ${g.motionState} / ${g.inputKind} | ${g.eventTimingMatchedCount}/${g.eventTimingMissingCount} | ${fmtLatency(g.eventTimingDurationMs)} / ${fmtMs(g.eventTimingDurationMs?.max)} | ${fmtLatency(g.presentationDelayMs)} | ${fmtLatency(g.domObservationMs)} | ${fmtLatency(g.rafCallbackProxyMs)} | ${fmtLatency(g.usableMenuMs)} | ${g.passedCount}/${g.passedCount + g.failedCount} |`,
      );
    }

    if (ints.some((g) => g.openings?.length)) {
      lines.push("");
      lines.push("### First and repeat openings");
      lines.push("");
      lines.push("The phase summary retains the original labels. Warm budgets exclude known first openings. This breakdown follows each control’s attempt sequence. P3 Select opens first with Escape dismissal, then reopens for Weekly. P1 Variant opens during motion. Standard P2 Variant and P3 Menubar were exercised during setup.");
      lines.push("");
      lines.push("ET and usable show valid/total and median / p95 / max in ms with the peak visit. Worst ET visit uses the highest per-visit median. Delay components show median / p95 in ms.");
      lines.push("");
      lines.push("| Workload / Profile | Condition | Control | Phase / Motion / Input | Opening | ET | Worst ET visit (median ms) | Input delay | Processing | Presentation delay | Usable |");
      lines.push("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
      for (const g of ints) {
        for (const o of g.openings ?? []) {
          const worst = o.eventTimingDurationMs.worstVisit;
          const visit = worst ? `${worst.visit} (${fmtMs(worst.median)})` : "null";
          lines.push(
            `| ${g.workload} / ${g.profile} | ${g.condition} | ${g.controlScope}:${g.controlName} | ${g.phase} / ${g.motionState} / ${g.inputKind} | ${o.kind} | ${fmtOpeningLatency(o.eventTimingDurationMs)} | ${visit} | ${fmtLatency(o.inputDelayMs)} | ${fmtLatency(o.processingDurationMs)} | ${fmtLatency(o.presentationDelayMs)} | ${fmtOpeningLatency(o.usableMenuMs)} |`,
          );
        }
      }
    }

    const allOutliers = ints.flatMap((g) =>
      (g.outliers ?? []).map((o) => ({
        workload: g.workload,
        profile: g.profile,
        condition: g.condition,
        control: `${g.controlScope}:${g.controlName}`,
        phase: g.phase,
        ...o,
      })),
    );
    lines.push("");
    lines.push("### Preserved Outliers");
    lines.push("");
    if (allOutliers.length === 0) {
      lines.push("No outliers exceeded the threshold (`>= 200 ms` or `> 2 * p95` when `p95 >= 50 ms`).");
    } else {
      lines.push("| Workload | Profile | Condition | Control | Phase | Metric | Value (ms) | Visit | Rep |");
      lines.push("| --- | --- | --- | --- | --- | --- | ---: | --- | --- |");
      for (const o of allOutliers) {
        lines.push(
          `| ${o.workload} | ${o.profile} | ${o.condition} | ${o.control} | ${o.phase} | ${o.metric} | ${fmtMs(o.value)} | ${o.visit ?? "-"} | ${o.rep ?? "-"} |`,
        );
      }
    }
  }
  lines.push("");

  if (diagnostics?.length) {
    lines.push("### Traced interactions (diagnostic only)");
    lines.push("");
    lines.push("| Workload / Profile | Condition | Control | Phase / Motion / Input | n | ET valid/total · med/p95/max (ms) | Usable valid/total · med/p95/max (ms) | Pass / Fail / Skip |");
    lines.push("| --- | --- | --- | --- | ---: | --- | --- | --- |");
    for (const g of diagnostics) {
      lines.push(
        `| ${g.workload} / ${g.profile} | ${g.condition} | ${g.controlScope}:${g.controlName} | ${g.phase} / ${g.motionState} / ${g.inputKind} | ${g.sampleCount} | ${fmtOpeningLatency(g.eventTimingDurationMs)} | ${fmtOpeningLatency(g.usableMenuMs)} | ${g.passedCount} / ${g.failedCount} / ${g.skippedCount} |`,
      );
    }
    lines.push("");
  }

  // 6. A/B Comparisons
  lines.push("## 6. A/B Comparisons");
  lines.push("");
  const comps = analysis.comparisons ?? [];
  if (comps.length === 0) {
    lines.push("No paired A/B condition comparisons available.");
  } else {
    lines.push("| Workload | Control | Phase | Baseline vs Candidate | Metric | Median Δ (ms) | p95 Δ (ms) | Wasm mem Δ | Embeds Δ |");
    lines.push("| --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: |");
    for (const c of comps) {
      lines.push(
        `| ${c.workload} | ${c.controlScope}:${c.controlName} | ${c.phase} | ${c.baselineCondition} -> ${c.candidateCondition} | ${c.metric} | ${fmtMs(c.medianDeltaMs)} | ${fmtMs(c.p95DeltaMs)} | ${fmtBytes(c.wasmMemoryDeltaBytes)} | ${isFiniteNumber(c.readyEmbedDelta) ? c.readyEmbedDelta : "null"} |`,
      );
    }
  }
  lines.push("");

  // 7. Trace Analysis & Style Recalculation Initiators
  lines.push("## 7. Trace Analysis & Style Recalculation Initiators");
  lines.push("");
  const traceEntries = analysis.traceAttributions?.entries ?? [];
  const topInitiators = analysis.traceAttributions?.topInitiators ?? [];
  const idleVerdicts = analysis.traceAttributions?.idleVerdicts ?? [];
  if (traceEntries.length === 0 && idleVerdicts.length === 0) {
    lines.push("No trace attributions loaded.");
  } else {
    const fnOutliers = [];
    for (const entry of traceEntries) {
      for (const w of entry.windows ?? []) {
        if (!w.found) continue;
        lines.push(
          `- **${entry.relPath}** (\`${w.matchedMarkName ?? w.markName ?? "window"}\`): ` +
          `UpdateLayoutTree ${w.updateLayoutTree.count} (${fmtMs(w.updateLayoutTree.totalMs)} ms), ` +
          `Layout ${w.layout.count} (${fmtMs(w.layout.totalMs)} ms), ` +
          `FunctionCall ${w.functionCall.count} (${fmtMs(w.functionCall.totalMs)} ms) — ` +
          `split host=${w.documentSplit.host.styleCount} style, embeds=${w.documentSplit.childEmbeds.styleCount} style, unattributed=${w.documentSplit.sharedThreadUnattributed.styleCount} style`,
        );
        for (const fo of w.functionCall.outliersOver200ms ?? []) {
          fnOutliers.push({ trace: entry.relPath, mark: w.matchedMarkName ?? w.markName ?? "", ...fo });
        }
      }
    }

    if (idleVerdicts.length > 0) {
      lines.push("");
      lines.push("### Idle Traces");
      lines.push("");
      lines.push("| Trace | Label | Idle mode | Pair key | Hit target | Pattern | Duration (ms) | FireAnimationFrame | UpdateLayoutTree | Layout | Paint | FunctionCall | Attributed | Capture |");
      lines.push("| --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |");
      for (const idle of idleVerdicts) {
        const mode = idle.idleMode ?? "pointer-near";
        const hitDesc = idle.hitTarget?.descriptor ?? (idle.hitTarget?.tag ?? "-");
        const attrLabel = idle.attributedIntentional
          ? `${idle.intentionalAttribution?.kind}:${idle.intentionalAttribution?.selector}`
          : "-";
        lines.push(
          `| ${idle.relPath} | ${idle.label} | \`${mode}\` | ${idle.pairKey ?? "incomplete"} | ${hitDesc} | \`${idle.callbackPattern ?? "none"}\` | ${fmtMs(idle.durationMs)} | ${idle.fireAnimationFrameCount ?? "null"} | ${idle.updateLayoutTreeCount ?? "null"} | ${idle.layoutCount ?? "null"} | ${idle.paintCount ?? "null"} | ${idle.functionCallCount ?? "null"} | ${attrLabel} | ${idle.captureStatus ?? "ok"} |`,
        );
      }

      const idlePairs = analysis.traceAttributions?.idlePairs ?? [];
      if (idlePairs.length > 0) {
        lines.push("");
        lines.push("### Paired Idle Verification");
        lines.push("");
        lines.push("| Pair key | Neutral/near result | Outside-synthetic result | Status | Reasons |");
        lines.push("| --- | --- | --- | --- | --- |");
        const fmtSide = (v) => {
          if (!v) return "MISSING";
          if (v.captureFailed) return `FAILED (${v.error ?? "capture error"})`;
          return `${v.fireAnimationFrameCount} rAF (${v.callbackPattern}${v.attributedIntentional ? ", attributed" : ""})`;
        };
        for (const p of idlePairs) {
          lines.push(
            `| ${p.pairKey} | ${fmtSide(p.neutral)} | ${fmtSide(p.outside)} | \`${p.status}\` | ${p.reasons.length > 0 ? p.reasons.join("; ") : "-"} |`,
          );
        }
      }
    }

    if (fnOutliers.length > 0) {
      lines.push("");
      lines.push("### FunctionCall Outliers (>= 200 ms)");
      lines.push("");
      lines.push("| Trace | Mark | Function | URL | Line | Duration (ms) |");
      lines.push("| --- | --- | --- | --- | ---: | ---: |");
      for (const fo of fnOutliers) {
        lines.push(`| ${fo.trace} | ${fo.mark} | ${fo.functionName} | ${fo.url || "-"} | ${fo.lineNumber ?? "-"} | ${fmtMs(fo.durMs)} |`);
      }
    }

    if (topInitiators.length > 0) {
      lines.push("");
      lines.push("### Top Style & Layout Initiators");
      lines.push("");
      lines.push("| Function | URL | Reason | Source | Count | Style (ms) | Layout (ms) |");
      lines.push("| --- | --- | --- | --- | ---: | ---: | ---: |");
      for (const init of topInitiators) {
        lines.push(
          `| ${init.functionName} | ${init.url || "-"} | ${init.reason || "-"} | ${init.sampleSource} | ${init.count} | ${fmtMs(init.totalStyleMs)} | ${fmtMs(init.totalLayoutMs)} |`,
        );
      }
    }
  }
  lines.push("");

  // 8. Memory Lifetime & Post-Settle Idle RAF Check
  lines.push("## 8. Memory Lifetime & Post-Settle Idle RAF Check");
  lines.push("");
  const mem = analysis.memoryLifetime ?? {};
  lines.push(`- Memory snapshots: ${mem.snapshotCount ?? 0}`);
  lines.push(`- Wasm linear capacity growth: ${fmtBytes(mem.wasmGrowthBytes)}`);
  lines.push(`- JS heap delta: ${fmtBytes(mem.jsHeapDeltaBytes)}`);
  lines.push(`- DOM node delta: ${isFiniteNumber(mem.domDelta) ? mem.domDelta : "null"}`);
  lines.push(`- Monotonic Wasm leak detected: ${mem.leakDetected ? "YES" : "no"}`);
  const idles = mem.idleTraces ?? [];
  if (idles.length === 0) {
    lines.push("- Idle traces: none captured");
  } else {
    for (const idle of idles) {
      const hitNote = idle.hitTarget?.descriptor ? `, hit=${idle.hitTarget.descriptor}` : "";
      const attrNote = idle.attributedIntentional
        ? `, attributed=${idle.intentionalAttribution?.kind}:${idle.intentionalAttribution?.selector}`
        : "";
      const statusText = idle.captureFailed
        ? `capture FAILED (${idle.error ?? "unknown"})`
        : `${idle.fireAnimationFrameCount} \`FireAnimationFrame\` callback(s) over ${fmtMs(idle.durationMs)} ms (pattern=${idle.callbackPattern ?? "unknown"}, hasRecurringRaf=${idle.hasRecurringRaf}${hitNote}${attrNote})`;
      lines.push(
        `- Idle trace **${idle.label}** (\`${idle.idleMode ?? "pointer-near"}\`, pair=${idle.pairKey ?? "incomplete"}): ${statusText}`,
      );
    }
  }
  lines.push("");

  // 9. Provisional Budget Evaluation
  lines.push("## 9. Provisional Budget Evaluation");
  lines.push("");
  lines.push("| Budget | Threshold | Measured | Status | Reason |");
  lines.push("| --- | --- | --- | --- | --- |");
  for (const b of analysis.budgets ?? []) {
    lines.push(`| ${b.label} | ${b.threshold} | ${b.measured} | \`${b.status}\` | ${b.reason} |`);
  }
  lines.push("");

  const byClass = analysis.interactionBudgetsByClass ?? null;
  if (byClass) {
    const classRows = Object.entries(byClass).filter(([, s]) => s && s.groupCount > 0);
    if (classRows.length > 0) {
      lines.push("### Interaction Summary by Environment Class");
      lines.push("");
      lines.push("> Emulated touch viewports and calibrated CPU throttle stress are reported separately from desktop hardware-accelerated runs and never count as physical phone acceptance.");
      lines.push("");
      lines.push("| Environment class | Groups | ET matched | Worst warm ET p95 (ms) | Worst warm usable p95 (ms) |");
      lines.push("| --- | ---: | ---: | ---: | ---: |");
      for (const [cls, s] of classRows) {
        lines.push(`| \`${cls}\` | ${s.groupCount} | ${s.eventTimingMatchedCount} | ${fmtMs(s.worstWarmEventTimingP95Ms)} | ${fmtMs(s.worstWarmUsableP95Ms)} |`);
      }
      lines.push("");
    }
  }

  // 10. Outstanding Hardware & Browser Gaps
  lines.push("## 10. Outstanding Hardware & Browser Gaps");
  lines.push("");
  const unverified = (analysis.budgets ?? []).filter((b) => b.status === "unverified");
  if (unverified.length === 0) {
    lines.push("All provisional budgets were evaluated under verified conditions.");
  } else {
    for (const u of unverified) {
      lines.push(`- **${u.label}** (\`unverified\`): ${u.reason}`);
    }
  }
  lines.push("");

  return lines.join("\n");
}
