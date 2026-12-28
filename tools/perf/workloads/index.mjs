// Registry of Phase 9.1 browser performance workloads.

import { PROFILES } from "./common.mjs";
import { runP1Assembly } from "./p1_assembly.mjs";
import { runP2Composition } from "./p2_composition.mjs";
import { runP3Dropdowns } from "./p3_dropdowns.mjs";

export { PROFILES };
export const WORKLOAD_IDS = ["p1", "p2", "p3"];
export const WORKLOADS = {
  p1: runP1Assembly,
  p2: runP2Composition,
  p3: runP3Dropdowns,
};
