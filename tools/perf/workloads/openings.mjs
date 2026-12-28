// The focused preset is a subset of the standard workloads. Count each
// requested visit independently so a duplicate cannot hide a missing opening.
export function incompleteVisits(id, result, { profiles, conditions, options }) {
  const missing = [];
  for (const { id: profile } of profiles) {
    for (const condition of conditions) {
      const select = condition === "full-page" || condition === "isolated";
      for (let visit = 0; visit < options.visits; visit++) {
        const matches = (r) => r.profile === profile && r.condition === condition && r.visit === visit;
        const rows = result.interactions.filter(matches);
        const startup = id !== "p3" && result.coldLoads.filter(matches).length !== 1;
        const firstCount = rows.filter((r) => select ? r.rep === 0 : r.phase === "first-input").length;
        const expected = id === "p1" ? 0 : select ? 2 : 1 + options.warmReps;
        if (startup || rows.length !== expected || firstCount !== Number(id !== "p1") ||
            rows.some((r) => r.traced || typeof r.passed !== "boolean")) {
          missing.push({ workload: id, profile, condition, visit, stage: "openings",
            reason: `Incomplete opening visit (${rows.length}/${expected} actions, ${firstCount} first)` });
        }
      }
    }
  }
  return missing;
}
