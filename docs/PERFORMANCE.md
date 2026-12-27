# Phase 9 performance investigation

**Start here** — Open the Variant dropdown on [Organism Assembly](https://runinit.github.io/ariadyne-ui/docs/organism-assembly) while parts are gathering, then again after settling. Repeat on [Organism Composition](https://runinit.github.io/ariadyne-ui/docs/organism-composition). Separately open **Sort notes** on [Dropdown Menu](https://runinit.github.io/ariadyne-ui/docs/dropdown-menu). These cover the reported slow areas on the published site. The first two exercise the host's Select. The third exercises DropdownMenu inside the example.

**Goal** — First feedback within a few frames, uninterrupted input and smooth motion on modest hardware. Preserve the default Cojeev timing, intermediate poses, physical response and accessibility while eliminating unnecessary work. Faster feedback and smoother animation are separate outcomes. Shortening an animation alone cannot close this issue.

## Initial evidence · 2026-12-27

Source inspection used `f942c42`. For the following experiment we fetched the public Pages assets and replayed them unchanged on loopback under `/ariadyne-ui/` with the project's [Chromium launcher and static server](../tools/browser.mjs). The deployed commit was not verified. Use the hashes to identify the actual snapshot.

| Asset | Bytes | Local gzip -9 bytes | SHA-256 |
| --- | ---: | ---: | --- |
| Host Wasm | 4,145,926 | 1,573,466 | `183fd452596b69bc3994e8c997c6ebe0e2473d5608b997064b19f8cdf04c8cac` |
| Embed Wasm | 5,775,721 | 2,158,231 | `d09f83d8a0a9423f6793ca49f6129b34c8d0dc2ff7081fbec833b888660ba30b` |

These compression sizes are local comparisons. Actual network transfer, caching, field vital signs, power draw and the user's graphics path remain unmeasured. Both cross the existing provisional 1.5 MiB investigation point and the embed exceeds 2 MiB. Prioritize main-thread work and per-instance resource cost alongside payload size.

**Conditions** — Headless system Chromium 159.0.8154.58, 1280×900, normal motion, no CPU throttle for this experiment. The machine exposed 16 logical CPUs with substantial concurrent load. A separate local graphics probe using the launcher reported SwiftShader. Treat the figures below as exploratory. No hardware-accelerated desktop, Firefox, physical phone or low-end acceptance claim follows from them.

### How many examples are running?

[Preview](../apps/docs/src/preview.rs) renders the primary example followed by a gallery of variants. [Host dispatch](../apps/docs/src/examples/mod.rs) creates a separate [EmbedFrame](../apps/docs/src/examples/frame.rs) for each embedded example. Compact frames default to eager loading. In the replay, Organism Composition instantiated **eight frames**, Organism Assembly **seven**, and Dropdown Menu **one**. The composition gallery can initialize below the fold while the user works on the main example.

On Assembly, the seven initialized embed instances had **17.94 MiB** of combined Wasm linear memory capacity. The main example alone used **2.56 MiB**. The difference is **15.38 MiB** for the six companion instances in that sample. This sums exported memory buffer sizes. It excludes the host and browser resources and does not measure live heap, resident memory or a leak. A shared cached download can still produce multiple runtime instances.

### What happens when the menu opens?

Diagnostic A/B on Assembly, in order. Keep the same host and main example. In the single condition, respond to only `compact=true` iframe navigations with empty HTML. Keep all frame elements present. In the full condition, serve all assets. Wait for one or seven initialized Wasm memories, then 1.4 s. Open the Variant control three times per visit with a pointer. Wait for a visible listbox, close with Escape and verify dismissal. Use the same route interception in both conditions.

| Visit | Pointer down to first DOM observation of listbox (ms) | Pointer down to second animation-frame callback after observation (ms) |
| --- | --- | --- |
| Main only, first visit | 77, 88, 98 | 98, 113, 133 |
| All seven, first visit | 204, 382, 101 | 272, 515, 135 |
| All seven, second visit | 120, 94, 88 | 165, 121, 121 |
| Main only, second visit | 173, 94, 92 | 225, 118, 120 |
| Separate Sort notes control | 98, 44, 45 | 130, 65, 63 |

The measurement starts in a capture listener. A mutation observer checks for the menu or listbox, then schedules two nested frame callbacks. These probes exclude earlier input queueing and cannot establish when pixels reached the screen. They are neither INP nor a benchmark. The gallery is a clear resource multiplier. Timing overlaps, and even a single demo has slow openings. Investigate the menu path independently.

**Trace lead** — A separate Chromium timeline capture tagged each pointer down. On the renderer thread of the marker, the three Assembly openings had 84, 96 and 99 `UpdateLayoutTree` events starting within the following 400 ms. Summed durations were 222, 233 and 231 ms. Corresponding `Layout` counts were 38, 51 and 54 with 9, 9 and 10 ms summed duration. Look first at repeated style recalculation. These thread-wide events can include other documents and unrelated work. Durations can cross the window and overlap other categories. Attribute individual call stacks before claiming a cause.

Two Sort notes windows had 61 and 63 style updates. A third had no layout events beginning inside the window and a function-call duration sum over one second. Keep that outlier for investigation. Do not average it away. Only exploratory summaries were collected. Capture reproducible raw traces in 9.1.

**Separate local probe** — A different cached release build of the Button page had 23 morph outlines. Over three roughly 900 ms hover windows, transform property calls reached 21 hosts while path writes touched four. Calls include setting or removing an already unchanged property. They need not cause layout. A separate attempt to sample a fresh idle page timed out waiting for the specimen. Repeat on the pinned deployment with a stationary pointer outside the page and instrumentation disabled for timing.

## 9.1 · Reproducible baseline

1. Record the published URL, actual host and child asset hashes, test revision, release flags and current docs version. Repeat on the actual browser/machine reporting the problem, with GPU backend, refresh rate, DPR, power mode, extensions and competing workload recorded. Keep a clean-profile comparison. Report cold load separately from warmed interaction. Match a local optimized build before attributing behaviour to a source line.
2. Create a developer-only performance runner beside [docs-smoke](../tools/docs-smoke.mjs), using [tools/browser.mjs](../tools/browser.mjs). Reuse the readiness assertions with real clocks. The parity harness freezes time for visual comparison. Use it separately. No production telemetry. Record JSON results and compressed traces under ignored build output. Include command, seed, versions, actual actions, case counts, repetitions, rejected runs and errors. Do not record real credentials or form contents.
3. For cold navigation record request waterfall, cache hits, bytes, Wasm compilation and instantiation, initial layout, first usable control, LCP and CLS. For warm interaction record event arrival, processing start/end, first visible feedback, stable position and final settle separately. Use [Event Timing and interaction guidance](https://web.dev/articles/optimize-inp), browser frame presentation evidence and [DevTools timelines](https://developer.chrome.com/docs/devtools/performance/reference). Use each frame's clock with its time origin. Record pointer move, scrolling and animation cadence separately. Missing event entries are unknown, never zero.
4. Capture both host and child work. Mark focus changes, menu mount, overlay placement passes, style/layout flushes, mutation and resize callbacks, animation ticks, active/registered bodies, geometry builds, paint samples, SVG writes, canvas pixels drawn and GPU context lifetime. Count Dioxus renders, clone/allocation volume and Wasm memory growth where available. Keep intrusive instrumentation out of timed comparisons.
5. Use matched workloads with one changed variable. Alternate baseline and candidate, record first use separately, then at least five independent visits with 20 warm interactions per condition. Report median, p95, maximum, miss rate and per-visit spread. Include traces for normal and worst runs. Separate hardware classes and foreground load. Re-run noisy comparisons under controlled conditions and retain original failures.
6. Test hardware-accelerated desktop at actual refresh, 390×844 and 320×844 touch layouts, [calibrated CPU throttling](https://developer.chrome.com/docs/devtools/settings/throttling) as a repeatable stress tool, and an actual lower-end mobile browser. Record model, browser and thermal state. Repeat prolonged mixed use. Desktop throttling cannot emulate phone GPU, memory pressure or thermal behaviour. Verify a second browser engine for the primary workflows.

### Fixed workloads and negative controls

| ID | Exercise | Control or failure to detect |
| --- | --- | --- |
| P1 | Assembly initial gather, Replay, scatter/gather, switch through all six choices, interrupt midway, open Variant while moving and after settle | Full page vs only main example vs isolated component. Count frames ready, concurrent particle loops, stale timers and wrong final part positions. |
| P2 | Composition and its variants, including the panel, chat and focus session. Scroll through gallery and return. | Keep first visible preview identical. Compare gallery postponed vs all mounted. Check live timers, keyboard reachability and retained drafts. |
| P3 | Host Variant and Background pickers, embedded Sort notes, Select, menubar and submenu. Pointer sweep, repeated same-item movement, Arrow keys, typeahead, selection, Escape, outside click and touch. | Measure separately across host and embed. Check highlight, first focus, focus return, collision flipping, scroll lock, scrollbar stability and rapid reopen during exit. |
| P4 | Dashboard with 1/10/50 triggers, only one open, updates to unrelated rows. Repeat in login, order and form workflows. | Opening cost should track active menu and visible items. Record unrelated render and DOM counts. Fail lost text, selection or blocked typing. |
| P5 | Button hover/press/release, selected group radius change, Tabs, rapid ShapeMorph retarget and theme slider during motion. | Compare gallery specimen vs docs, quiet vs full. Sample start/intermediate/end contours. Prevent invisible stale fills or dropped input. |
| P6 | Scroll offscreen, hide tab, return and navigate away/back 20 times. Include a shader and sculpture as resource controls. | Track retained documents, listener/observer counts, canvas backing stores, GL contexts, Wasm pages and post-settle work. Verify working resume and no long catch-up step. |

## Provisional acceptance criteria

These are proposed product targets. Record failures openly and revise thresholds only with a measured reason. Use controlled lab checks for regression detection and real devices for acceptance.

| Outcome | Initial budget |
| --- | --- |
| First visible menu or input response | Warm p95 ≤50 ms on reference desktop and ≤100 ms on lower-end hardware. Investigate every ≥200 ms response. Count the first press or keyboard highlight and first usable menu separately. |
| Menu usable | Warm p95 ≤100 ms desktop and ≤150 ms lower-end. A correct item can be focused and selected while decorative motion completes. No delayed invisible focus. |
| Active motion | Target display cadence for primary interaction. At 60 Hz, a refresh is ~16.7 ms. Start with ≤10 ms p95 application main-thread work per active frame, ≤5% missed refreshes and no repeated >50 ms stalls. At higher rates scale the work budget to 60% of one refresh. Check presentation tracks and visible progress, not callback frequency alone. |
| Rest and lifetime | No recurring library animation callbacks or drawing after inactive controls settle. Separate visible intentional loops and clocks. No continued hidden/offscreen decorative drawing. No accumulating detached examples, listeners, contexts or unbounded memory across 20 identical cycles after warm-up. |
| Resource scope | Only the primary embedded example initializes before comparison cards approach the viewport. No unrelated frame navigation on control changes. Compare loaded instances, linear capacity, JS heap and process footprint independently. |
| Delivery | Log minimal and full consumers separately. Investigate optimized Wasm at 1.5 MiB gzip and document a reduction plan above 2 MiB. No new optional collection in the minimal consumer. |
| Fidelity | Existing corrected parity, focus, scrolling, contrast, touch and reduced motion continue to pass. Retain all actions and final states. No performance pass by hiding an exercised example or disabling ordinary motion. |

Use the [browser rendering budget](https://web.dev/articles/rendering-performance) as context. Establish variance before making noisy timing checks blocking on hosted CI. Start CI with deterministic counts, absence of leaks, readiness, functional checks and bundle deltas.

## 9.2 · Optimization experiments in priority order

Take the smallest change supported by the traces. For each row compare against the same baseline, verify the predicted work disappeared and repeat uninstrumented. Retain a resource win even when latency stays flat only if it meets its own budget without harming responsiveness. Revert a failed experiment independently.

### A. Reduce concurrent docs work

- Keep the main preview eager. Start compact comparison frames only when near the viewport or explicitly requested by focus, link or activation. Reserve stable height with an accessible, deterministic still preview. Compare native lazy loading with an explicit visibility gate. Native prefetch distance may still start every frame.
- Recheck [frame messaging](../apps/docs/src/examples/frame.rs) and [child startup](../apps/docs-embed/src/main.rs). Send the latest state when ready, coalesce redundant height/config updates and avoid resetting the same demo on presentation changes. Test rapid scroll, back navigation, findability and keyboard access.
- First defer initialization. Then measure retaining visited examples versus suspending offscreen motion. Evict only where state can be restored safely. Never discard focused content or an active draft. Verify the memory plateau after traversing all variants. Keep the existing eager path as the comparison until accepted.
- If download and startup still dominate, compare splitting expensive optional studios from the common embed against extra requests, duplicated Wasm and first-use delays. Measure transfer and instantiated memory separately. Keep a single embed when a split offers no net benefit.

### B. Remove repeated menu work

- Trace [Select](../crates/ariadyne-ui/src/ui/select.rs) mounting position, surface morph, group and grow animation together. Compare [DropdownMenu](../crates/ariadyne-ui/src/ui/dropdown_menu.rs) item focus and highlight, [shared menu logic](../crates/ariadyne-ui/src/ui/menu_shared.rs), [body locks](../crates/ariadyne-ui/src/motion/browser/overlay.rs) and [positioning](../crates/ariadyne-ui/src/motion/browser/position.rs).
- Attribute repeated style work to exact initiators. Count synchronous measurements after class/style changes, ResizeObserver delivery, root mutations and scroll locking. Compare no animation, positioning only and full motion as diagnostics. Check which ancestors and unrelated items are invalidated.
- Preserve immediate first placement, keyboard focus and collision handling. The positioner already coalesces some callbacks and can need up to three sizing passes. Skip unchanged writes and coalesce duplicate later measurements only where proven safe. Cache item rectangles until layout, font, scroll, direction or content changes. Keep the highlighted item current without replaying every sibling.
- Validate both a viewport-constrained menu and submenu near the edge. Roll back on flash, wrong anchor, missed key, unwanted scroll, focus loss or broken exit/reopen. Avoid permanent hidden copies of every closed menu.

### C. Make morph work proportional to active surfaces

- [Frame scheduling](../crates/ariadyne-ui/src/motion/browser/frame.rs) already sleeps when work finishes. [Morph tick](../crates/ariadyne-ui/src/motion/browser/morph.rs) visits all live hosts on an outline frame, including measurement, drawing and transform handling. Instrument visits versus changed paths. Test skipping redundant style calls, sharing viewport reads and avoiding temporary per-frame collections before introducing a new scheduler.
- [Body](../crates/ariadyne-ui/src/motion/body.rs) clones a frame containing a path string and point vector even on a throttled cache hit. Test a borrowed or unchanged result with per-body scratch storage. Preserve echo, dots, overlays, colour cycling, invalidation and final rest. Profile formatting and allocation separately from browser paint.
- Prepare interpolation once per [ShapeMorph](../crates/ariadyne-ui/src/ui/shape.rs) transition using the existing [ShapeArtwork](../crates/ariadyne-ui/src/ui/shape_artwork.rs) pattern. Start interruptions from the displayed contour. Check all 12 signatures, final path equality, reduced motion and offscreen updates.
- If traversal still dominates, compare an active/dirty set with the full scan. Include proximity wake-up, focus, press release, resize, scroll, layout shifts, style changes and returning to view. Preserve lane-before-outline ordering, elapsed-time behaviour and same-frame paint during theme transitions. Avoid unbounded caches of arbitrary sizes.

### D. Reduce assembly and graphics costs where measured

- [Composition particles](../crates/ariadyne-ui/src/ui/organism_composition.rs) read inline geometry strings into a keyed map on each draw and draw particles individually. Compare a shared numeric frame buffer sourced from the same animation that moves the parts, indexed by stable ID. Invalidate on part changes and resize. Preserve the moving edge and rotation targets. Check the canvas against the HTML parts at intermediate times.
- [Assembly](../crates/ariadyne-ui/src/ui/organism_assembly.rs) already gates automatic gathering on visibility. Verify actual particle, timer and per-part work in offscreen child documents. Distinguish visibility within an iframe from visibility of the iframe in its parent. Suspend decorative work when either is inactive.
- Capture canvas resolution, DPR, particles, draw calls, GPU memory proxies, shader compilation and context recovery. [ShapeScene](../crates/ariadyne-ui/src/ui/shape_scene/browser.rs) already limits DPR and handles visibility. Check other renderers individually. Test bounded backing resolution or fewer decorative samples only when raster or GPU cost dominates.
- Keep full motion as the visual reference. If lower-end hardware still misses the budget, offer an explicit lighter setting that reduces decorative particle density, idle drift or background resolution first. Preserve control feedback, elapsed timing, readable text, state and hit targets. Keep reduced motion independent. Consider automatic quality adjustment only after sustained frame pressure is reproducible, with hysteresis and user override.

## Handoff for the first implementation

Land the P1–P3 measurement runner first. Store the raw baseline and an analysis of the slowest normal and worst openings. Try one docs-only deferred-gallery change and one independently measured menu change in separate revisions. Re-run each alone and together. Keep the host/iframe boundary and visual expectations identical except for deliberate deferred startup.

For every result record revision, deployment hashes, browser/device/load, scenario, sample count, before and after distributions, resources, trace location, functional checks, regression risk and rollback revision. Run the [Phase 9 gates](PHASE_9.md#generation-and-release-checks) before accepting a change. Leave unexplained device-specific symptoms open.
