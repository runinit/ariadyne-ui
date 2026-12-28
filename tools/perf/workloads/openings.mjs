// The focused preset is a subset of the standard workloads. Count each
// requested visit independently so a duplicate cannot hide a missing opening.
export function incompleteVisits(id, result, { profiles, conditions, options }) {
  const missing = [];
  for (const { id: profile } of profiles) {
    for (const condition of conditions) {
      const embedded = condition === "full-page" || condition === "isolated";
      for (let visit = 0; visit < options.visits; visit++) {
        const matches = (r) => r.profile === profile && r.condition === condition && r.visit === visit;
        const rows = result.interactions.filter(matches);
        const missingStartup = id !== "p3" && result.coldLoads.filter(matches).length !== 1;
        const valid = (name, phase, repeats) => {
          const actions = rows.filter((r) => r.controlName === name);
          const first = actions.filter((r) => r.phase === phase && r.rep === 0);
          if (first.length !== 1 || actions.length !== 1 + repeats) return false;
          return Array.from({ length: repeats }, (_, rep) => rep).every((rep) =>
            actions.some((r) => r.rep === rep && r.phase === "warm"));
        };
        const select = rows.filter((r) => r.controlName === "embed-rhythm-select");
        const repeats = id === "p1" ? 0 : options.warmReps;
        const complete = embedded
          ? rows.length === 3 + options.warmReps &&
            valid("sort-notes-dropdown-menu", "first-input", options.warmReps) &&
            select.length === 2 && [0, 1].every((rep) => select.some((r) => r.rep === rep))
          : rows.length === 1 + repeats &&
            valid("host-variant-select", id === "p1" ? "mid-motion" : "first-input", repeats);
        if (missingStartup || !complete || rows.some((r) => r.traced || typeof r.passed !== "boolean")) {
          missing.push({ workload: id, profile, condition, visit, stage: "openings",
            reason: `Incomplete opening visit (${rows.length} actions)` });
        }
      }
    }
  }
  return missing;
}
