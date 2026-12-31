// Pure numeric summary, percentile, delta, and threshold-gating math for
// ARIADYNE UI performance analysis (zero Node/DOM/IO dependencies).

export const MIB = 1024 * 1024;
export const DELIVERY_INVESTIGATE_BYTES = 1.5 * MIB; // 1,572,864
export const DELIVERY_REDUCE_BYTES = 2.0 * MIB; // 2,097,152

export function isFiniteNumber(v) {
  return typeof v === "number" && Number.isFinite(v);
}

export function round(n, digits = 3) {
  if (!isFiniteNumber(n)) return null;
  const f = 10 ** digits;
  return Math.round(n * f) / f;
}

/** R-7 linear-interpolated quantile over a pre-sorted ascending numeric array. */
export function quantile(sorted, q) {
  const n = sorted.length;
  if (n === 0) return null;
  if (n === 1) return sorted[0];
  const pos = (n - 1) * q;
  const lo = Math.floor(pos);
  const hi = Math.ceil(pos);
  const frac = pos - lo;
  return sorted[lo] + (sorted[hi] - sorted[lo]) * frac;
}

export function compareVisitKeys(a, b) {
  const na = Number(a);
  const nb = Number(b);
  if (Number.isFinite(na) && Number.isFinite(nb) && String(a) !== "" && String(b) !== "") {
    return na - nb;
  }
  return String(a).localeCompare(String(b));
}

export function extractSample(entry) {
  if (entry !== null && typeof entry === "object" && !Array.isArray(entry)) {
    const { value, ...meta } = entry;
    return { rawValue: value, meta };
  }
  return { rawValue: entry, meta: {} };
}

export function groupByKey(items, keyFn) {
  const map = new Map();
  for (const item of items) {
    const key = keyFn(item);
    if (!map.has(key)) map.set(key, []);
    map.get(key).push(item);
  }
  return map;
}

export function aggregateTriState(values) {
  let hasTrue = false;
  for (const v of values) {
    if (v === false) return false;
    if (v === true) hasTrue = true;
  }
  return hasTrue ? true : null;
}

export function deltaOrNull(a, b) {
  return isFiniteNumber(a) && isFiniteNumber(b) ? b - a : null;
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

export function buildComparisons(coldLoading, interactions) {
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

export function summarizeIdleBucket(verdicts) {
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

export function evaluateIdlePairing(idleVerdicts) {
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

export function detectMonotonicWasmLeak(wasmTotals) {
  const afterWarmupWasm = wasmTotals.slice(Math.min(1, wasmTotals.length));
  return (
    afterWarmupWasm.length >= 4 &&
    afterWarmupWasm[afterWarmupWasm.length - 1] > afterWarmupWasm[0] * 1.25 &&
    afterWarmupWasm.every((v, i) => i === 0 || v >= afterWarmupWasm[i - 1])
  );
}

export function buildMemoryLifetime(memorySnapshots, idleVerdicts) {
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

  const monotonicWasmLeak = detectMonotonicWasmLeak(wasmTotals);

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

export function getAssetGzipBytes(manifest, coldLoading = []) {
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

export function classifyProfileEnvironment(profileId, manifest = {}) {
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

export function summarizeWarmGroupBucket(groups) {
  const etMatched = groups.reduce((s, g) => s + (g.eventTimingMatchedCount ?? 0), 0);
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

export function evaluateBudgets({
  manifest = {},
  coldLoading = [],
  interactions = [],
  companionChecks = [],
  traceAttributions = { entries: [], idleVerdicts: [], idlePairs: [], idleSummary: null },
  memoryLifetime = { leakDetected: false },
  assertionsSummary = { total: 0, passed: 0, failed: 0, skipped: 0 },
  rejectedRuns = [],
  incompleteInteractions = [],
  failures = [],
} = {}) {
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
    if (!Array.isArray(g.openings) || !g.openings.some((o) => o.kind === "first-open")) return [g];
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
  const pacingWindows = (traceAttributions?.entries ?? [])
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
  const idleVerdicts = traceAttributions?.idleVerdicts ?? [];
  const idleSummary = traceAttributions?.idleSummary ?? null;
  const idlePairs = traceAttributions?.idlePairs ?? [];
  if (idleVerdicts.length === 0) {
    budgets.push({
      id: "restAndLifetime",
      label: "Rest and lifetime",
      threshold: "0 idle FireAnimationFrame callbacks, no unbounded leak",
      measured: "no idle traces",
      status: "unverified",
      reason: "Capture paired post-settle idle traces to verify zero recurring animation callbacks.",
    });
  } else if (idleSummary?.mode === "legacy-single") {
    const leakyIdle = idleVerdicts.filter(
      (v) => v.fireAnimationFrameCount > 0 && !v.attributedIntentional,
    );
    const pass = leakyIdle.length === 0 && !memoryLifetime.leakDetected;
    budgets.push({
      id: "restAndLifetime",
      label: "Rest and lifetime",
      threshold: "0 idle FireAnimationFrame callbacks, no unbounded leak",
      measured: `${idleVerdicts.length - leakyIdle.length}/${idleVerdicts.length} idle traces clean${memoryLifetime.leakDetected ? ", monotonic Wasm growth" : ""}`,
      status: pass ? "pass" : "fail",
      reason: pass
        ? "All idle traces recorded zero FireAnimationFrame callbacks and no unbounded growth."
        : `Detected ${leakyIdle.length} idle trace(s) with recurring rAF${memoryLifetime.leakDetected ? " and monotonic Wasm memory growth" : ""}.`,
    });
  } else {
    const neutralAll = idleVerdicts.filter(
      (v) => v.idleMode === "pointer-neutral" || v.idleMode === "pointer-near",
    );
    const outsideAll = idleVerdicts.filter(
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
      const peaks = rows.map((row) => row.preScrollReadyEmbedFrames?.max).filter(isFiniteNumber);
      return peaks.length ? Math.max(...peaks) : null;
    };
    const fullEmbeds = peakEmbeds(fullGalleryRows);
    const mainEmbeds = peakEmbeds(mainOnlyRows);
    const missingEmbeds = [...fullGalleryRows, ...mainOnlyRows].some(
      (row) => row.preScrollReadyEmbedFrames?.missingCount || row.preScrollReadyEmbedFrames?.min === 0,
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
