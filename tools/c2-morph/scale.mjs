export const SCALE_COUNTS = [500, 1000, 2500, 5000];
export const SCALE_VISIBLE = 100;
export const SCALE_ACTIVES = [0, 1, 100];
export const SCALE_ACTIVITY_MS = 500;

function mismatch(name, expected, actual) {
  return { name, expected, actual };
}

// Pure verdict for one scale case; missing fields fail closed.
export function evaluateScaleCase({ expected, dom, morph, errors = [], error = null }) {
  const mismatches = [];
  const eq = (name, actual, wanted) => {
    if (actual !== wanted) mismatches.push(mismatch(name, wanted, actual));
  };
  const count = expected.count;
  const visible = expected.visible;
  const offscreen = count - visible;
  const active = expected.active;

  eq("dom.total", dom?.total ?? null, count);
  eq("dom.connected", dom?.connected ?? null, count);
  eq("dom.viewportIntersecting", dom?.viewportIntersecting ?? null, visible);
  eq("dom.visibleZone", dom?.visibleZone ?? null, visible);
  eq("dom.visibleZoneConnected", dom?.visibleZoneConnected ?? null, visible);
  eq("dom.visibleZoneIntersecting", dom?.visibleZoneIntersecting ?? null, visible);
  eq("dom.offscreenZone", dom?.offscreenZone ?? null, offscreen);
  eq("dom.offscreenZoneConnected", dom?.offscreenZoneConnected ?? null, offscreen);
  eq("dom.offscreenZoneIntersecting", dom?.offscreenZoneIntersecting ?? null, 0);

  eq("morph.mounted_hosts", morph?.mounted_hosts ?? null, count);
  eq("morph.live_hosts", morph?.live_hosts ?? null, count);
  eq("morph.peak_active_hosts", morph?.peak_active_hosts ?? null, active);
  eq("morph.last_tick_active_hosts", morph?.last_tick_active_hosts ?? null, active);
  if (active === 0) eq("morph.ticks", morph?.ticks ?? null, 0);
  else if (!((morph?.ticks ?? 0) > 0)) mismatches.push(mismatch("morph.ticks", ">0", morph?.ticks ?? null));

  if (errors.length > 0) mismatches.push(mismatch("errors", [], [...errors]));
  if (error != null) mismatches.push(mismatch("error", null, error));

  return { verified: mismatches.length === 0, mismatches };
}
