// What to do to a specimen before comparing it. Every component is always compared at rest;
// list its other states here. `run` gets a Playwright page and must act the same on both sides.
//
// `at` turns on motion: the shared clock is frozen before `run`, then the page is compared at each
// listed millisecond. Without it the page has reduced motion and is compared once, settled.
export default {};
