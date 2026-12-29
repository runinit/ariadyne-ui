# Phase 9 · Responsive foundations and application blocks

**Status** — [9.2F local review](PERFORMANCE.md#92f-component-navigation-and-startup) completed on 2026-12-29. Retain the E fixes, warm primary preview, prompt route scroll reset and cold delivery changes for local preview. Hold before [9.2G](#92g--active-motion-and-geometry) and [9.2H](#92h--firefox-and-device-validation). Performance acceptance remains open.

ARIADYNE is an independent Rust and Dioxus design system. Cojeev gives us a visual and behavioural baseline while we find better Rust APIs. Preserve attribution, familiar defaults and the motion people came for. The first test of success is opening a dropdown on a busy composition page without a perceptible stall.

[Decisions D17–D20](PLAN.md#decisions) set the direction. This document tracks the work after the 172-entry port. Keep the generated [inventory](INVENTORY.md) focused on upstream.

## Execution order

| Wave | Work and dependency | Exit evidence | Status |
| --- | --- | --- | --- |
| 9.1 lab | Reproduce the published composition and menu stalls. | Runner and tests at `cce4a3e`, results at `d8d0a46`. Desktop GPU, software rendering, CPU stress, touch emulation and local release. | Baseline captured with [known measurement limits](PERFORMANCE.md#baseline-review-and-next-experiment) |
| 9.1 validation | Reproduce the original setup and collect device evidence against the unchanged baseline and the candidate. | Actual user browser and network, lower-end physical phone, second browser engine and presented-frame evidence. Keep toolchain differences explicit. | Open, required for sign-off |
| 9.2A–B | Deferred gallery, D14 startup, overlay and menu changes through `7d84ae3`. | [Candidate results](PERFORMANCE.md#review-of-7d84ae3) include six failed mobile selections. | Implemented, acceptance open |
| 9.2 corrections | Restore keyboard visibility and focus, fix mobile Select, release gesture listeners and stabilize gallery heights. Validate idle evidence independently. | [Paired results and verification](PERFORMANCE.md#phase-92-corrections--2026-12-28) across `d95559f..3eb92e7` (`just check`, 7/7 tiers, `docs-smoke` 40/40, `perf-test-release` 49/49, `touch` 359/359, `hwgpu` 189/190 with pre-existing `scatter-assemble-toggle`, `cpu4x` 139/139 with 1 `sort-notes` timeout, `23/23` paired idle 0 rAF). | Reviewed at `5c61ff0`. Carry failures and unmet budgets into 9.2C |
| 9.2C1–C2 | Isolate the two interaction failures, measure morph scaling and reduce measured costs on busy menus. | [9.2C review checks](#92c--interaction-reliability-and-morph-scaling) and matched release runs. | Implemented through `de79e92`. [Review](#92c-review--2026-12-28) |
| 9.2C3 | Separate diagnostic traces, validate geometry and repeat affected workloads. | [Validation and performance acceptance](#92c3--validation-and-performance-acceptance) with matched evidence and explicit decisions on unmet budgets. | Reviewed at `85acee9`, acceptance open |
| 9.2C4 | Diagnose Assembly's first immediate host Variant Select reopen on desktop and emulated touch. | [Traces, falsified `cand1` screening and blocker decision](PERFORMANCE.md#92c4-immediate-assembly-reopen). Experimental edits reverted; C3 `fix1` retained. | Reviewed at `747fb3b`, acceptance open |
| 9.2D1 | [Menu style recalculation](#92d1--menu-style-recalculation) | Isolate which writes affect the menu subtree. Measure immediate reopen and verify behaviour. | [Rejected layer-local samples](PERFORMANCE.md#92d1-menu-style-recalculation), regression open |
| 9.2D2 | [Dense SVG motion](#92d2--dense-svg-motion) | Reduce measured path work without losing sparse gains or outline fidelity. | [Rejected faster serializer](PERFORMANCE.md#92d2-dense-svg-motion), dense and touch gates open |
| 9.2D3 | [Coordinate graphics and input](#92d3--frame-priorities) | Verify foreground response, frame timing, suspension and recovery under combined load. | [Independent scheduling retained](PERFORMANCE.md#92d3-frame-priorities-and-review) at `df7134a` |
| 9.2E0 | [Published docs and measurement](#92e0--published-docs-and-measurement) | Identify the dominant delay and bound probe overhead. | [Reproduced on live and loopback](PERFORMANCE.md#92e0-published-comparison), local mounting cost remains |
| 9.2E1 | [Overlay lifecycle](#92e1--overlay-lifecycle) | Test one change on first open, exit reversal and remount. | [Fixed center hit, clip residual open](PERFORMANCE.md#92e1-overlay-lifecycle) |
| 9.2E2 | [Scaling and invalidation](#92e2--scaling-and-invalidation) | Prove counts and correctness before deciding whether to change traversal. | [Counts verified, resting scroll reuse retained](PERFORMANCE.md#scroll-only-reuse) |
| 9.2E3 | [Shared animated geometry](#92e3--shared-animated-geometry) | Check end-of-frame alignment and price the current reads before sharing data. | [Read cost small, pose offset confirmed](PERFORMANCE.md#92e3-particle-pose-and-read-cost) |
| 9.2E4 | [Rendering efficiency](#92e4--rendering-efficiency) | Resolve the D2 touch tradeoff before adopting a faster path. | [D2 still fails immediate touch](PERFORMANCE.md#92e4-rendering-efficiency) |
| 9.2E5 | [Low-end hardware and quality](#92e5--low-end-hardware-and-quality) | Report device evidence, remaining limits and a decision on quality controls. | [Full retained, device work open](PERFORMANCE.md#92e5-device-evidence-and-review) |
| 9.2F | [Component navigation and startup](#92f--component-navigation-and-startup) | Paired real routes, correct demo resets, cleanup, delivery and cold-load evidence. | [Retained locally, review before G](PERFORMANCE.md#92f-component-navigation-and-startup) |
| 9.2G | [Active motion and geometry](#92g--active-motion-and-geometry) | Attribute frame stalls, verify intermediate shapes, interaction and invalidation. | After 9.2F review |
| 9.2H | [Firefox and device validation](#92h--firefox-and-device-validation) | Physical phone comparisons, frame pacing, resource use and quality decision. | Review before 9.3 |
| 9.3 | Build the [four reference workflows](#93-and-96--preset-blocks) with existing controls and sustained updates. | Repeatable state and focus checks. Record performance and bundle sizes before changing APIs. | Gated on 9.1 validation and 9.2 review through 9.2H |
| 9.4 | Resolve theme roles and scoped presentation. Exercise Paper, Tide, Rosé Pine and a complete application theme in 9.3. | Default parity, accessible final colours, deterministic SSR and real browser hydration, local updates across overlays and embeds. | Planned |
| 9.5 | Prove surface ownership, independent density and motion using Button, ButtonGroup, Tabs and Bento. | Consistent hit, focus, selection and geometry through live changes, including narrow touch layouts. | Planned |
| 9.6 | Extract reusable blocks from the four 9.3 examples. Finish docs, generation checks and migration notes. | Copyable compiling Rust examples, scoped switching during edits, minimum-feature consumers, performance and accessibility evidence. | Planned |
| 9.7 | [Review the Rust and Dioxus API](#97--rust-and-dioxus-api-review) against the working consumers. | External consumer builds, customization examples and tested migration paths. | After 9.6 |
| 9.8 | [Verify release readiness](#98--release-readiness) on the intended distribution artifact. | Browser, device, accessibility, lifetime and packaging evidence with explicit support limits. | After 9.7 |

The lab evidence permits reversible 9.2 experiments while 9.1 validation remains open. Preserve the unchanged baseline for paired runs. Do not declare the reported issue fixed or advance to 9.3 until both gates are reviewed. Each change should be independently reversible. Keep measurement tooling separate from runtime fixes. Update this table with a revision, the conditions tested and outstanding gaps when a wave is reviewed. A synthetic run alone cannot close a device-specific report.

## 9.2C · Interaction reliability and morph scaling

Use the [correction measurements](PERFORMANCE.md#phase-92-corrections--2026-12-28) as leads. Preserve the `post2` release and raw runs. Compare the same harness on unchanged and candidate releases. Record Git revisions, host and embed digests, input, viewport, seed, visit counts, throttle, toolchain and failed or missing samples. Run timings serially on an idle machine.

### C1 · Reproduce failures and verify the tests

- **Measurement owner** — Start with P3 full-page visit 2 under 4× CPU slowdown. The four-second Sort Notes timeout rejected a run before later assertions could execute. Capture the exact step, hit target, focus, visible frame bounds, open state and event sequence. Check every open and close in the 20-cycle test. Report rejected runs separately and fail incomplete interactions even if all recorded assertions pass.
- Trace P1 main-only visit 1 from replay through both transport clicks, phase transitions and the final assembled state. It failed on both releases. Distinguish a missed input, a product state error and a test observing the wrong transition. Retain the original failure even if replay succeeds. Avoid longer sleeps, forced clicks and retries that hide failures.
- Cover real neutral and synthetic outside idle separately in standalone tests. Check menu usability through both child and host hit tests, including a clipped or covered item as a negative control. Separate desktop budgets from touch emulation and CPU stress. Neither emulation establishes physical phone performance.
- **Product owner** — Reproduce each confirmed defect against the unchanged build, fix it separately, then rerun the same regression. If inconclusive, record the missing evidence and keep that case open. C2 measurement may proceed in parallel.

### C2 · Find the cost of one active control

1. Use a deterministic opt-in Rust fixture outside normal docs and consumer builds. Mount 10, 100 and 500 identical controls. Hold one active, then hold 500 mounted and vary active count (0, 1, 10, 100). Verify actual active counts and separate visible from offscreen controls. Fix geometry, pointer path, viewport, warm-up and time window. Include a busy Composition menu as a real-world control.
2. Count live visits, geometry reads, body steps, changed SVG paths and writes per frame. Record allocations where observable, main-thread p50/p95, stalls, idle callbacks and footprint after 20 mount cycles. Separate diagnostic builds from uninstrumented release timings. Report missing presentation data explicitly. A callback count cannot establish displayed frames.
3. [Morph tick](../crates/ariadyne-ui/src/motion/browser/morph.rs) batches dirty repaints but still visits live hosts. Test one [small optimization](PERFORMANCE.md#c-make-morph-work-proportional-to-active-surfaces) at a time. Check actual reads and writes before changing traversal. Test Select style invalidation separately from scheduling. Treat selector cost as a hypothesis until a controlled comparison isolates it.

### Review and rollback

The measurement owner supplies independent controls and tests. The integration owner reviews them, runs the combined release checks and records results in [PERFORMANCE.md](PERFORMANCE.md). Keep tooling, product fixes and each optimization independently reversible.

- Repeat standard desktop GPU, touch (390 and 320 px) and 4× CPU runs. Require complete interactions, zero rejected runs and both idle modes clean. Compare desktop Select warm Event Timing p95 against 64 ms and the 50 ms target. Report usable menu latency separately. Investigate every response at or above 200 ms. Follow the [existing budgets](PERFORMANCE.md#provisional-acceptance-criteria).
- Keep a change only when repeated runs show the predicted work or resource reduction beyond baseline variation without a responsiveness or fidelity regression. Otherwise revert that experiment and retain the measurements. Check focus, collision, scroll, visibility re-entry, live theme changes, reduced motion, ordinary animation and final paths. Require release tests with matching digests and zero skips, smoke, affected parity and [workspace checks](#generation-and-release-checks).
- Record raw and gzip Wasm and CSS separately, with optimization status. Carry the [delivery plan](PERFORMANCE.md#unmet-budgets-delivery-size-reduction-plan--next-gate) forward. Review unresolved budgets before 9.2D. Keep physical lower-end hardware, a second engine, presented frames and the original published-site conditions open until verified.

## 9.2C review · 2026-12-28

**Decision** — Retain the candidate for validation. Defer a new scheduler. The current loop still visits 500 hosts, but with one pointer-active control it now computes one body and reuses 499. Profile the cost of genuinely active surfaces before changing traversal. Keep the published-site complaint open.

### Evidence at the checkpoint

- **Reliability.** In both the Assembly and throttled Sort Notes reproductions, smooth scrolling moved the iframe during test input. The clicks landed on the host. The corrected runner checks both documents and all 20 open/close cycles. Both releases passed 192/192 desktop and 359/359 emulated touch assertions, zero rejected runs and 8/8 and 12/12 paired idle checks respectively. The integration run reported 40/40 smoke and 54/54 release tests. A separate comparison of 72 desktop states found zero pixel differences, with 10 DOM differences involving retained `data-hover`. This comparison covers the two local builds only.
- **CPU stress.** The matched 4× runs each passed 143/143 assertions with zero rejected runs, zero skips and all three idle pairs clean. The host and embed digests match the desktop and touch runs. Recalculate the latency budgets after separating diagnostic traces. CPU throttling cannot establish physical device performance.
- **Morph cost.** On the Radeon 780M, 1280 × 900, 100 visible and 400 offscreen, the traced p95 duration of a browser animation callback in the uninstrumented fixture fell from 32.783 to 0.993 ms with one pointer-active control. Rect reads averaged 34.148 then 0.118 per tick in the counter build. With 100 simultaneous keyboard pulses the callback p95 was still 31.8 ms and the p95 callback interval was 50 ms. These are individual runs. Presented frames and run-to-run variation remain unmeasured.
- **Interaction latency.** The desktop report gives 59.2 ms p95 for full-page Select and 40 ms isolated. The full-page group mixes one diagnostic trace with six ordinary samples. Removing the traced row on each side changes the apparent direction from 61.6 → 59.2 ms to 56 → 60 ms. The candidate's three ordinary first opens took 64, 48 and 40 ms. The 50 ms target remains open. The worst desktop menu usability p95 was 42.4 ms, inside the 100 ms target.
- **Recheck the tails.** Host Variant on 390 px touch emulation, main only, went from 80.8 to 120 ms p95 over 30 interactions per build. Desktop Assembly full-gallery median readiness went from 981 to 1,103 ms. Neither observation alone establishes a regression. Report the median and slow samples separately for touch, and repeat cold startup independently of warm interaction.

**Evidence locations** — Under local `target/perf/`, preserve `phase92c-{pre,post}-{hwgpu,touch,cpu4x}` and `c2-morph/{baseline,post-exp2}-{diag,uninst}`. Use the manifest hashes and standard seed `20261227`. The docs pairs use host/embed SHA-256 prefixes `38e277d59b/9b26f9f68b` and `7940fc21da/0fb236a4c7`. The fixture measures engine changes through `ae7b1d1`. The release includes the embed selector change at `a6f9b1f`. Keep these experiments separate.

### 9.2C3 · Validation and performance acceptance

Keep analysis, serialization and browser checks independently reviewable. One integration owner runs the timing batches serially, verifies bundle digests and records the results in [PERFORMANCE.md](PERFORMANCE.md). Keep the measured builds unchanged during diagnosis. If a control exposes a product defect, add a failing regression first and test the correction in a separate candidate.

1. **Audit the completed runs.** Use the saved 4× CPU baseline and candidate. Verify the original Sort Notes sequence and both idle modes against the raw events. Keep the six completed runs intact and use fresh IDs for follow-ups. Attribute every response ≥200 ms. Keep stress and phone evidence separate.
2. **Make the release decision reproducible.** [P3](../tools/perf/workloads/p3_dropdowns.mjs) appends traced actions to ordinary interactions. [Analysis](../tools/perf/analyze.mjs) groups them together. Exclude traced durations from latency budgets, retain their failures, and show first open separately from repeat open. Add a control where a slow trace cannot move p95 and a rejected interaction still fails. Fix [artifact serialization](../tools/perf/artifacts.mjs) so shared pre-scroll snapshots survive a round trip. Compare live and saved resource counts. Reanalyze both releases using identical rules.
3. **Challenge the cached geometry.** [Morph measurement](../crates/ariadyne-ui/src/motion/browser/morph.rs) uses cached proximity and a document-height change signal. Move a settled control by reordering equal-size siblings without changing page height or scrolling. Approach its new edge without entering it and verify the old location no longer reacts. Also resize the actual trigger and verify its outline fits after resize and restore. The [current probe](../tools/c2-morph/select_attribution.mjs) accepted a 400 × 40 trigger at every width. Check hidden and offscreen drawing, re-entry, pointer leave and cancellation on the 10 hover differences. If a case fails, isolate invalidation before changing the scheduler.
4. **Repeat selectively for acceptance.** Use [focused checks during development](#verification-throughout-phase-9). For the candidate under review, alternate baseline and candidate on an idle host for at least three paired batches. Collect at least 30 untraced first opens per build and condition on the affected routes, reporting raw counts, median, p95 and worst visit. Split input delay, processing and presentation before tuning Select. Repeat the 500-host sweeps and 20-cycle lifetime test. Check the direction of the touch and startup changes and isolate any reproducible regression by testing the engine and embed commits separately. Revert the responsible change if correctness or responsiveness deteriorates.
5. **Review before graphics work.** Require trustworthy measurements, passing interaction and geometry controls, and a decision on each unresolved budget. If the dense stress case remains slow, profile active path construction, SVG writes, layout and paint independently. Carry only demonstrated graphics costs into [9.2D](PERFORMANCE.md#d-reduce-assembly-and-graphics-costs-where-measured). Keep delivery size, optimized builds, actual published conditions, physical low-end hardware, a second engine and presented-frame evidence on the [release checklist](#generation-and-release-checks) before 9.3.

**2026-12-28 checkpoint** — [Results and artifacts](PERFORMANCE.md#92c3-validation) cover the six preserved runs and three new paired batches per affected condition. The corrected build passed 12 geometry checks and 20 hover checks. On full pages, desktop repeat processing and usable menus reached 10 ms p95 for Composition Variant, Select and Sort notes. Event Timing p95 still ranged from 28.4 to 40 ms on those repeats. Immediate Assembly reopen regressed in the paired desktop and emulated touch samples. The 100-active stress case still missed the callback budget. Keep visible response, upstream parity, delivery, presented frames and device evidence open. No later phase starts at this checkpoint.

### 9.2C4 · First immediate Assembly reopen

**Scope** — Only the first immediate reopen (`rep0`) of Assembly's host Variant Select (`#studio-variant`) on desktop `1280 × 900` (`full-gallery`) and `390 × 844` emulated touch (`main-only`), keeping the C3 `fix1` checkpoint (`85acee9`) and `pre` (`5c61ff0`) references intact.

**Outcome (`2026-12-28`)** — **Revert `cand1`, retain C3 `fix1`, hold 9.2D pending review.** See [measurements and traces](PERFORMANCE.md#92c4-immediate-assembly-reopen).

- **Finding.** During the first reopen, Assembly’s iframe animation overlaps the host menu animation. The sampled main frames took 13.5–16.0 ms of a 16.7 ms interval. Longer dismissals often coincided with slower reopens. See the [trace breakdown](PERFORMANCE.md#per-visit-correlation-and-cdp-trace-attribution).
- **Refuted hypothesis (`cand1`).** Moving `Host::sync()` in-place repaints synchronously out of `BeginMainFrame` (reusing the already-read `CssStyleDeclaration` when opaque) and flushing remaining morph repaints before `lane::tick` did **not** recover `rep0` (`screen1` desktop immediate p95 `52 ms` vs `fix1` `52 ms` vs `pre` `40 ms`; touch immediate p95 `132 ms` vs `fix1` `132 ms` vs `pre` `114 ms`) and gave back `+0.7–1.6 ms` of processing speed. The experimental Rust changes were reverted; all `phase92c4/` artifacts remain preserved.
- **Review decision.** Retain `fix1` as the reference. Test the host menu first in 9.2D1. Both releases show overlapping animation work, so the traces alone cannot explain the difference between releases. Carry the first reopen through all three waves and withhold performance acceptance until it is resolved.

### Responsiveness objectives

Keep the [existing acceptance criteria](PERFORMANCE.md#provisional-acceptance-criteria) and historical results intact. Use these tighter p95 objectives to guide experiments from 9.2C3 onward. Report first and repeat opens, pointer, keyboard and touch, refresh rate and device class separately.

| Measure | Aim | Stretch |
| --- | ---: | ---: |
| Input to visible feedback | 20 ms | 10 ms |
| Application event processing | 10 ms | 5 ms |
| First usable menu | 20 ms | 10 ms |
| Repeat usable menu | 10 ms | 5 ms |
| Application main-thread work per active frame | 5 ms | 2 ms |

Verify that a menu can actually receive focus and selection. Report input delay, processing, usability and presentation separately. Keep diagnostic traces out of timing distributions and keep their failures visible. Record missing samples and measurement resolution. A quick handler or animation callback alone cannot prove when pixels appeared. Use presentation evidence for visible-response claims and mark targets below measurement resolution unverified. Require zero recurring work from settled, inactive controls. Check startup, retained memory and normal motion before accepting a latency win.

## 9.2D · Graphics and frame priorities

Use the same Assembly interaction throughout D1–D3. Compare each candidate with the last retained build and keep the original `pre` and C3 `fix1` results visible. Open Variant, dismiss with Escape and immediately reopen on the initially scattered page. Confirm gathering separately by triggering Replay and observing `data-phase="assembling"`. Only the hero auto-assembles. See the [D3 workload correction](PERFORMANCE.md#92d3-frame-priorities-and-review). Separate the first open, first reopen and later repeats. Check desktop full gallery and 390 px emulated touch main only. Repeat at matched cadence and record actual input spacing, dismissal, focus, input delay, processing, presentation and usability. Keep the [response objectives](#responsiveness-objectives) and [acceptance sampling](#92c3--validation-and-performance-acceptance) distinct from quick screens.

Timebox initial diagnosis to ten minutes per wave. Test one hypothesis at a time using existing artifacts and a short control. Only run affected acceptance pairs for a viable change. Record the evidence and keep or revert each change separately before continuing. A negative result can close an experiment. It cannot close the regression. Preserve startup, visual parity, normal motion, touch, keyboard, reduced motion and cleanup. Stop on a correctness regression that cannot be safely isolated.

### 9.2D1 · Menu style recalculation

Trace [Select](../crates/ariadyne-ui/src/ui/select.rs) through [presence](../crates/ariadyne-ui/src/motion/browser/flow_presence.rs) and [flow layers](../crates/ariadyne-ui/src/motion/browser/flow_group.rs). Distinguish writes to the popup itself from inherited custom properties and independent iframe work. Isolate one source with a reversible diagnostic control before changing ownership or CSS. Compare affected elements and style time over the same animation interval, then check untraced reopen times. Keep positioning, highlight, exit reversal, focus return and application overrides intact. Verify a shared menu consumer and Composition as controls.

**Checkpoint** — [D1 controls and result](PERFORMANCE.md#92d1-menu-style-recalculation) at `a9d0e3a`. Moving seven animated values onto Select layers roughly halved host style time in the traced window. Untraced desktop and touch reopen medians and later repeats worsened. Reverted the experiment and retained the browser control. Keep `fix1` for D2.

### 9.2D2 · Dense SVG motion

Use the [500-host results](PERFORMANCE.md#92c3-validation) to target path construction or SVG writes. Separate point generation, serialization and DOM cost. Compare one and 100 active controls at equal progress, including resize, theme changes, re-entry and settling. Check outline geometry at intermediate frames and preserve zero idle work. Reject shortcuts that drop frames, change the contour or trade speed for unbounded retained buffers.

**Checkpoint** — [D2 paired results](PERFORMANCE.md#92d2-dense-svg-motion) at `64eeb8b`. Dense serialization fell from 6.887 to 1.252 ms/tick and all 29,500 sampled paths matched. The untraced dense interval p95 remained 33.4 ms. Immediate touch reopen p95 increased 120 → 136 ms. Reverted the formatter and retained the tests. Both reference and candidate showed an intermittent Composition scroll check failure, reproduced independently of menu input. Carry the C3 runtime into D3.

### 9.2D3 · Frame priorities

Run [the graphics experiments](PERFORMANCE.md#d-reduce-assembly-and-graphics-costs-where-measured) against the retained D2 checkpoint and the C3 reference. Establish each renderer's cost alone, then open a menu during Assembly replay and Composition updates with a visible chart and a decorative scene. Use a development fixture so the default examples and minimal consumers stay unchanged.

1. Trace input alongside the [shared clock](../crates/ariadyne-ui/src/motion/browser/frame.rs), [Composition particles](../crates/ariadyne-ui/src/ui/organism_composition.rs), [shape scenes](../crates/ariadyne-ui/src/ui/shape_scene/browser.rs) and [living shaders](../crates/ariadyne-ui/src/ui/living_shader.rs). Record scheduling, geometry reads, draw calls, backing resolution, paint, context count and missed refreshes. Mark GPU cost unknown if only CPU traces are available.
2. Test a common priority policy. Handle input, focus, selection and accessibility first, then placement and immediate feedback, then direct manipulation and visible data, then idle motion and ambient effects. Let renderers own their resources. Compare coordination with existing independent loops before consolidating any of them.
3. Hide the tab, scroll the scene and its containing iframe out of view separately, restore them, then lose and restore a graphics context. Exercise reduced motion, Motion Off and unmount during playback. Verify suspension, elapsed-time behaviour, still fallbacks, correct final state and cleanup.
4. **Exit** with a paired result per change. Preserve keyboard and touch response, intermediate particle alignment, visual parity and re-entry. Revert changes that trade input delay for missed frames or hide active examples. Try explicit lighter decoration only when measured raster or GPU cost warrants it. Keep user motion preferences authoritative.

**Review checkpoint** — [D3 evidence and limitations](PERFORMANCE.md#92d3-frame-priorities-and-review). Independent callbacks already put foreground work first in both desktop pointer controls. Priority sorting had mixed results and touch reopen during gathering went from 72 to 96 ms in the combined screen. Keep the development controls and the C3 runtime. Preserve the original Assembly latency and dense motion gates. Review the Composition scroll handoff, upstream differences, delivery, presentation and device evidence before advancing.

## 9.2E · Menu latency and rendering costs

Start with what a person does on the docs site. Use `df7134a` as the source reference. Its production runtime matches C3 `fix1`. Preserve the [earlier artifacts](PERFORMANCE.md#exact-artifacts), [D3 workload correction](PERFORMANCE.md#92d3-frame-priorities-and-review) and the [responsiveness objectives](#responsiveness-objectives). Keep default Cojeev motion, accessibility and Rust-owned rendering.

**Working method.** Limit initial exploration to ten minutes per wave. Start with the cheapest control that could disprove one hypothesis. Report the finding and implement the smallest supported change or record why the experiment stops. Reuse matching builds and run [focused checks](#verification-throughout-phase-9). Reserve [paired acceptance runs](#92c3--validation-and-performance-acceptance) for viable changes on the affected paths. Keep each candidate independently reversible. A negative result can end a wave while the underlying performance issue remains open.

| Review dimension | Evidence needed to retain a change |
| --- | --- |
| Correctness | Preserve placement, intermediate geometry, keyboard, focus, touch, dismissal, selection, scroll and user motion preferences. Keep failed samples. |
| Responsiveness | Report queueing, processing, usable target and visible feedback separately. Block adoption on a reproducible regression. Keep uncertain tradeoffs experimental. |
| Efficiency | Measure CPU time, allocations, DOM work, retained memory and bundle cost where available. A repeatable resource saving can stand on its own if responsiveness and fidelity hold. |
| Scalability | Vary mounted, visible and active counts independently. Check wake-up, settling and cleanup. |

Record the reference, candidate, sample sizes, failures, retained benefits and remaining risks in [PERFORMANCE.md](PERFORMANCE.md). For each wave, keep a tested fix, revert an unsuccessful candidate or defer a conditional change with its evidence. Do not combine unproven changes.

### 9.2E0 · Published docs and measurement

1. Start with the [published Composition Variant and Sort notes interactions](PERFORMANCE.md#92e0-measurement-contract). Compare a live page visit, a verified snapshot served locally and a matched local release. Separate startup from interaction. Record any unavailable condition and continue with the verified controls.
2. Change one source of work at a time. Compare standalone Select, the same control in the docs host, idle Composition, Assembly’s initial scattered state with particles, confirmed Replay gathering and the settled state. Keep the embedded DropdownMenu as a separate control. Use the [D3 fixture](../tools/perf/d3-fixture.mjs) to verify state. Only the hero auto-gathers.
3. Compare a minimally observed input with the full probe and record the overlay lifecycle. Keep full correctness checks. Identify which interval dominates on each affected route and input type, or state exactly what prevents attribution. Choose the first E1 edit from those results.

### 9.2E1 · Overlay lifecycle

Trace [Select](../crates/ariadyne-ui/src/ui/select.rs), [shared menu logic](../crates/ariadyne-ui/src/ui/menu_shared.rs), [positioning](../crates/ariadyne-ui/src/motion/browser/position.rs) and [appearance](../crates/ariadyne-ui/src/motion/browser/flow_presence.rs). Separate mount and item registration, sizing passes, highlight and focus, first feedback, exit, re-entry and cleanup. Check whether the next input reverses a mounted exit or builds a new instance.

Test one attributable cost, such as duplicated setup or a synchronous measurement after a write. Preserve first placement, collision handling, typeahead, focus return and rapid reversal. If remount dominates, compare bounded reuse during exit and prove cleanup after close. Avoid keeping hidden menus mounted or moving the cost into startup. Recheck the published complaint locally on both Select and DropdownMenu, including the Assembly immediate reopen guard.

### 9.2E2 · Scaling and invalidation

**Question.** How much work does an unrelated mounted control add to one interaction? The [morph tick](../crates/ariadyne-ui/src/motion/browser/morph.rs) still collects and visits live hosts. At `45531ca` a document observer invalidates cached positions on paired removals and insertions. The equal-size sibling move was reproduced and corrected. Treat the cases below as tests of the remaining assumptions.

**Prove the workload.** The [C2 fixture](../apps/gallery/src/c2_fixture.rs) clamps counts to 1,000 and the [runner](../tools/c2-morph/run.mjs) stops at 500. Extend both, preserve the small controls and reject mismatches between requested and observed counts. Check 500, 1,000, 2,500 and 5,000 connected hosts with 100 visible and the same viewport and input path. Separate zero, one and dense activity. Count the actual active bodies. Log resource limits and incomplete runs. The 10,000 logical records in 9.3 are a separate workload.

Measure collection, connectivity, repaint filtering, geometry reads and drawing separately during idle, pointer proximity, keyboard press, scroll and unrelated row churn. Record visits, body steps, path writes, allocations, frame work, input p95 and memory after warm-up. A high visit count alone cannot establish a bottleneck.

Use a small fixture to isolate position, dimensions, geometry, paint and interaction changes. Give each cached value an owner, a list of dependencies and a test that changes just one dependency. Use existing CSS and controls in 9.2E. Repeat the relevant cases in 9.3–9.5 as the real dashboard, scopes and surface treatments land.

| Change to exercise | Work to check | Evidence of correctness |
| --- | --- | --- |
| CSS grid or flex reorder, ancestor transform, sidebar expansion, scroll | Invalidate affected positions even at constant document height | Approach a moved control before entry. Its new edge responds and its old edge stays still. |
| Font load, container query, density or size change | Remeasure dimensions and dependent geometry | Outline, label, focus ring and open overlay still align. |
| Corner, seam or direction change at the same size | Recompute the changed contours and clearance | Sharp anchors, shared edges and hit regions agree at rest and mid-transition. |
| Local colour or contrast change | Refresh inherited and sampled paint in that scope | A colour-only edit leaves dimensions and unrelated geometry alone. |
| Recycled rows, rapid insertions or filtering | Rebind identity and release stale interaction state | No focus, hover, selection or listener migrates to another record. Count work outside the changed subtree. |
| Pointer, focus, press, cancellation and visibility changes | Wake affected motion and settle it again | No missed wake-up, stale frame or recurring work after rest. |

**Decision.** Keep the current scan if it meets the budgets and traversal is a minor cost. If traversal dominates with fixed activity, compare a bounded set of active and invalidated hosts with the scan. Coalesce changes, read geometry before writes and preserve same-frame theme paint and group ordering. If frequent document-wide invalidation dominates, narrow its scope first. If active drawing dominates, profile contour construction, formatting and paint instead. Keep the existing implementation as the rollback reference. Require a repeatable gain beyond noise with no missed wake-ups, accumulation of resources or fidelity loss before adopting a replacement.

### 9.2E3 · Shared animated geometry

Profile [particle frame reads](../crates/ariadyne-ui/src/ui/organism_composition.rs), parsing and map construction independently. The [D3 trace](PERFORMANCE.md#92d3-frame-priorities-and-review) counts property reads across documents. Establish their cost on the affected frame before introducing a buffer.

The [frame driver](../crates/ariadyne-ui/src/motion/browser/frame.rs) runs repeating paints before lane updates. Check particle targets against the HTML pose after all updates in the same frame, including rotation, resize, element replacement and interrupted Replay. Draw-time agreement alone can miss a one-frame offset. If measured cost warrants it, compare one Rust-owned pose per part and frame with the existing CSS path. Verify CPU, memory, cleanup, intermediate pixels and alignment before retaining it.

### 9.2E4 · Rendering efficiency

Revisit the [D2 serializer](PERFORMANCE.md#92d2-dense-svg-motion) in isolation only if serialization is still material. Use [path comparisons](../tools/c2-morph/path-control.mjs), sparse and dense frame intervals, real-page startup, immediate touch and matched-cadence opens. Keep dismissal and actual spacing in the report. A matched result cannot erase a slower immediate reopen.

If paint or raster dominates after attribution, compare equivalent dense decorative contours in a development fixture. Keep CSS for simple surfaces, SVG as the outline reference, semantic HTML controls and existing Canvas and WebGL owners. Require a measured advantage, parity, bounded memory and a Wasm cost decision before changing any rendering backend.

### 9.2E5 · Low-end hardware and quality

Use the [9.1 device checks](PERFORMANCE.md#outstanding-hardware-and-browser-gaps-91-validation-stays-open) on the retained build. Record physical device, browser, refresh rate, power conditions, presented frames and resource use where available. Report desktop throttling and touch emulation separately. Keep unavailable evidence open.

If full fidelity still misses the budget on modest hardware, compare explicit lighter decoration in isolation. Consider particle density, ambient updates and backing resolution before control geometry. Preserve the full default, direct feedback, focus, hit targets and reduced motion. Treat Full, Balanced, Lightweight and Auto as options to evaluate. Defer a public API and automatic switching until device evidence supports them, including stable transitions and user override.

**E5 checkpoint.** Reconcile [9.1 validation](#execution-order), the original published complaint, Assembly reopen, Composition scroll, upstream differences, dense motion, delivery size and presentation evidence. Record what shipped locally, what remains experimental and which gaps block progression. The [E5 review](PERFORMANCE.md#92e5-device-evidence-and-review) carries the open items into F–H.

## 9.2F · Component navigation and startup

**First question.** Can we switch between Composition and Assembly without starting the embedded app again? A Galaxy S24 Ultra user running Firefox reported a wait each time they opened a different component. The [desktop Firefox experiment](PERFORMANCE.md#firefox-component-switching) isolated a saving in the preview alone. Verify it on the full page before changing the default.

Start at `8e1e711` with the retained [E2 runtime](PERFORMANCE.md#92e5-device-evidence-and-review) at `0e03b65`. Keep the E1 phone build separate. Limit initial diagnosis to ten minutes per step. Use [focused checks](#verification-throughout-phase-9), keep the original path as a control and make each change independently reversible. Record the decision even when the change fails.

### F0 · Measure real component switches

- Follow the related links Composition → Assembly → Composition and repeat in the same tab. Cover desktop Firefox and Chromium, including a narrow viewport. Track the docs document, primary iframe node and document, Wasm requests, cache responses and fresh app starts separately. A cache hit can still lead to a new app instance.
- Measure navigation to the correct example and the first usable control. Verify usability with a successful action. Toggle Follow and start Assembly. Check an immediate Variant open and reopen while motion runs. Reject stale content, a blocked target, a missed action or a scroll jump. Keep synthetic timing probes separate from keyboard, pointer and touch checks.
- Compare a cold deep link, a new route with cached assets, a return visit and an inline page such as Button. Include a transition through an inline page. Record network, main-thread work, initialization, layout, control readiness and presentation where observable. Separate the page shell from the live example. Preserve failing visits and missing measurements.

### F1 · Retain one primary preview

Give the docs host one stable primary iframe across compatible embedded routes. Keep the child document, Wasm instance and providers alive. Replace the keyed demo inside it. Let inline pages remain inline, keep compact examples deferred and preserve the independent landing and background widgets. Release the primary frame on leaving its supported routes. Avoid a hidden frame per page.

1. Trace identity through the [component page](../apps/docs/src/pages/component.rs), [preview viewport](../apps/docs/src/preview.rs) and [example dispatch](../apps/docs/src/examples/mod.rs). Keep the iframe in a stable DOM position. Reset route-specific controls, configuration, code, title, height and readiness together. A newly selected demo starts from its documented defaults. Theme changes preserve edits. Reset replaces demo state without restarting the runtime.
2. Extend the existing [host](../apps/docs/src/examples/frame.rs) and [child](../apps/docs-embed/src/main.rs) messaging in Rust. Retain origin and window checks. Correlate configuration, readiness and size replies with the current navigation, including A → B → A. Ignore stale replies, bound dimensions and replay only the latest request after startup. Distinguish a listening frame from a mounted, usable example.
3. Preserve direct `/embed/` links, site prefixes and browser history. Fall back to a fresh frame for incompatible cases. Keep one bounded recovery path for a failed handoff. Count fallbacks so a reload cannot pass a reuse test. Leave consumer code and public APIs unchanged.

### F2 · Prove isolation and cleanup

- Start a morph, change Follow, open a menu and leave during motion. On return verify the correct initial state, current title, height, focus order, keyboard and touch, Escape, scroll and reduced motion. Exercise fast A → B → A, Back/Forward, deep links, variant changes, Reset and delayed messages. Prove a stale acknowledgement cannot pass the readiness check.
- Verify one primary document survives supported switches and old demo nodes, listeners, observers, overlays, timers, animation callbacks and graphics resources are released. Repeat 20 navigation cycles after warm-up. Check counts and memory trends separately. Reject lingering work, accumulated state or hidden examples. Include an example with a canvas or WebGL context when supported.
- Roll back reuse if correctness fails or the real routes regress. Keep the lifecycle tests and document which cost remains. Proceed with independent delivery work.

### F3 · Cold startup and asset delivery

Profile cold entry and returning visits separately. Account for the two startup long tasks seen in the [E5 sample](PERFORMANCE.md#92e5-device-evidence-and-review) before deferring any work. Try one change at a time. First test shared font URLs under both root and Pages prefixes. Verify actual transfers, font rendering, layout stability and standalone embeds. Compare cache reuse and revalidation with identical assets. Test the CI Wasm optimization pass separately, recording hashes before and after. Keep [D14 stylesheet order](PLAN.md#decisions) and avoid duplicate fetches.

If work before the first usable example still dominates, defer a measured nonessential task. Consider smaller independent bundles only with a net win including first use, deep links, additional requests and duplicated code. Preserve the [earlier split findings](PLAN.md#phase-8-release-measurements). Keep the main example eager.

### F4 · Review the retained build

Alternate control and candidate order on the affected routes. Report counts, failures, median and slowest visits, then p95 with [acceptance samples](#92c3--validation-and-performance-acceptance) for viable changes. Require repeatable improvement on real switches with no reproducible regression in cold readiness, input, motion or retained resources. Keep a delivery saving separate from any responsiveness claim. Verify release smoke and the matching performance suite.

Investigate whether the initial page and usable primary example can fit **under 2 MB transferred** and become usable in **under 1.5 seconds** on a declared mobile profile. Record the device, cache, network and optimization settings. These are exploratory goals alongside the [existing budgets](PERFORMANCE.md#provisional-acceptance-criteria). Keep the [10 ms processing and 20 ms visible feedback objectives](#responsiveness-objectives) separate.

Record commits, hashes, base path, reproduction steps and remaining gaps. Preserve a verified host and embed pair for the next preview comparison. Stop for review before 9.2G.

**F4 checkpoint, 2026-12-29.** [Results, manifests and reproduction](PERFORMANCE.md#92f-component-navigation-and-startup) cover `1859367` (controls), `6d51cc6` (handoff and cleanup), `f5349bc` (stable sidebar entries), `dfdcf3c` (font sharing), `147944c` (deferred desktop index), `13a78dc` (prefix guard) and `84de7d2` (scroll reset and controls). In three paired batches per engine, the full guide's warm control-ready median fell from 233.5 to 141.5 ms on desktop Firefox and 228 to 150 ms on Chromium. All 240 timed switches passed their action checks. The shell marker arrived later. Thirty cold Chromium visits per build improved from 732 to 589 ms median on unthrottled loopback. Neither exploratory mobile target was met on the throttled profile. Keep host memory growth, startup long tasks, active morphs, actual presentation and device validation open. No change to Full motion.

## 9.2G · Active motion and geometry

Use the retained F build. Try to reproduce stutter during active morphs in Composition and Assembly after startup has settled. Cover scattered, gathering, settled and interrupted Replay. Measure frame intervals, slow frames, input under load, geometry reads, deformation, path writes and paint. Separate callback timing from presentation. Compare equal progress and preserve intermediate poses, focus, hit areas, reduced motion and the full default appearance.

Bring forward the internal geometry work from [9.5](#95--surfaces-density-and-motion). Separate stable contour inputs from deformation and paint. Test reuse during motion with explicit invalidation for layout, CSS-only moves, size, corners, density, fonts and paint. Keep new public shape treatments in 9.5. Revisit scheduling only if traversal or conflicting frame work dominates. Carry forward the [E2 controls](PERFORMANCE.md#92e2-scaling-and-invalidation), [pose offset](PERFORMANCE.md#92e3-particle-pose-and-read-cost) and [touch regression](PERFORMANCE.md#92e4-rendering-efficiency).

## 9.2H · Firefox and device validation

Compare the original E1 experience and retained fixes on Firefox for Android on the Galaxy S24 Ultra, then on a lower-end phone. Keep local Firefox, Chromium emulation and physical results distinct. Record browser version, refresh rate, power and thermal conditions, network and asset identity. Compare repeated component switches, active morphs and rapid taps with normal and reduced motion. Check actual presented frames where available. Document unavailable evidence explicitly.

Keep full fidelity by default. Only compare lighter decoration when device evidence identifies its cost. Review [9.1 validation](PERFORMANCE.md#outstanding-hardware-and-browser-gaps-91-validation-stays-open), startup, navigation, touch, motion, resource lifetime, accessibility and outstanding parity differences before 9.3. Leave unverified targets open.

## How the parts fit

These are target responsibilities. The 9.3 workflows exercise the existing API first. Later waves change one boundary at a time and rerun those workflows.

| Owner | Input → output | Lifetime |
| --- | --- | --- |
| Application | Chosen theme, density, motion, business records, drafts and selection → values and callbacks | Application decides what survives navigation and reload |
| Preset block | Working controls, slots and application callbacks → reusable workflow | Stable across presentation changes |
| Behaviour | Controlled or local state, keyboard and pointer input → semantic state, focus and accessible actions | Interaction and mounted control |
| Pure Rust resolution | Validated colours and contrast preference → role pairs, independent chart marks, achieved contrast and diagnostics | Once per changed input set, reused within the scope |
| Dioxus scope | Resolved roles and independent presentation defaults → inherited CSS properties and aliases, narrow change notifications | Server markup and mounted subtree |
| Component | Semantic intent, explicit props, layout and state → accessible DOM, paint and focus requirements | Stable component identity |
| Browser driver | Dirty paint, geometry or motion → affected CSS, SVG, canvas or WebGL output | Mounted resources, disposed on detach |
| Developer tools | Authored definitions → verified CSS bundles, icon constants, docs indexes and compiled example checks | Development and CI only |

Keep one crate, plain layered CSS, Rust geometry, the pinned primitives where they fit and Rust-owned browser rendering. No React, Tailwind or JS build for consuming apps. Keep external tooling in development. Split crates or add feature tiers only after measuring a cost a split can remove.

### Rust and Dioxus API policy

- Break an API when a clearer Rust representation removes ambiguity, duplicate state, invalid combinations or a demonstrable runtime cost. Avoid maintaining two APIs purely to preserve upstream spelling. Keep the current appearance as the visual reference.
- Use enums for closed choices, checked constructors for values with invariants, explicit error types for invalid imports, and composition for open-ended content. Application themes are data. Adding a family should require no library enum edit.
- Follow [coding standards](CODING_STANDARDS.md) for attribute merging, slots, controlled state, unconditional hooks and narrow reactive reads. Use plain fixed values where possible. Verify the pinned Dioxus and primitives APIs before implementation.
- For each break, list old and new usage, feature requirements, CSS hooks, saved data impact and version boundary. Update the gallery, tests, docs, snippets and direct consumers together. Document export changes in the module. Preserve old saved preferences through a tested read migration or an explicit reset policy. A Rust API break should not erase a draft.
- Use a second example to challenge new shared APIs before stabilizing them. Prefer private helpers and a worked example while the design is changing.

## 9.3 and 9.6 · Preset blocks

Start with working examples and deterministic local fixtures. A **block** combines controls, slots and callbacks into a reusable workflow. A **style preset** chooses presentation defaults. Either can be used independently.

| Block | Initial workflow | Ownership and acceptance |
| --- | --- | --- |
| Standard dashboard | Responsive navigation, summary cards, chart with table alternative, filterable rows and per-row action menus | Use stable record IDs. Refresh a subset while a menu is open. Selection, anchor, focus and scroll survive. Test 1, 10 and 50 closed menu triggers with one active menu. |
| Login | Labelled identifier and password, reveal control, validation, pending, error and retry | Native form submission, autocomplete, Enter, focus on error and accessible pending status. A supplied callback handles authentication. Never log or persist passwords in the demo. |
| Order | Product or service selection, quantity, unit price, totals, review, edit and submit | Default example is a general order form. Keep raw input separate from the committed exact amount. Check scale, overflow, increments and rounding with the application. Prevent duplicate submits. Preserve partial input across presentation changes. |
| Form completion | Multi-step contact and address fields, selects, dates, optional fields, review and error summary | Draft lives above transient panels. Back, validation failure, keyboard navigation, autofill and narrow touch layouts preserve progress. Application chooses persistence and submission. |

Use semantic Table before growing [DataTable](../crates/ariadyne-ui/src/ui/data_table.rs). Feed changes into the affected records and keep ordering separate. Compare sort, filter and clone work before adding virtualization. The present [NumberInput](../crates/ariadyne-ui/src/ui/number_input.rs) uses floating point. Evaluate a small exact editor only if multiple workflows need it. Start with application-owned scaled amounts and explicit parse/commit rules.

Use the smallest existing feature set for each example. Keep login and ordinary forms independent of charts and WebGL. Give the dashboard a chart-free example. Provide Rust source and an explanation of the data and event contract. Defer brokerage state, market feeds, payment services and dedicated financial component tiers.

### 9.3 acceptance workload

- Drive the dashboard with a deterministic stream over 10,000 logical rows. Update hundreds of values per batch, synchronize multiple charts and log the update rate, changed IDs, rendered rows and input sequence. Compare the ordinary table with a windowed version if row rendering dominates. Verify keyboard navigation, row announcements, focus restoration and access to the table alternative when rows leave the viewport.
- After warm-up, run 20 deterministic interaction cycles. Aim for 30–60 seconds on a local release build. Stop when the cycles finish, with no minimum wait. Search an open dropdown, scroll, resize and change a filter while updates continue. Check focus, selection and final values against the fixture. Sample detached nodes, listeners, JS heap, Wasm capacity and graphics contexts at cycles 0, 1, 10 and 20. Report incomplete cycles and distinguish continuing growth from a one-time allocation.
- Test login with browser autofill and mobile keyboards. Change totals while the order quantity contains a partial decimal. Navigate back through a failed multi-step submission. Check actual submitted values, retained drafts, focus, selection, validation announcements and duplicate-submit prevention. Repeat while changing inner theme and density in 9.4 and 9.5.

### 9.6 extraction criteria

Extract the four workflows only after those tests exist. Keep database access, authentication, order rules and persistence in the host application. Supply editable Rust examples with replaceable content, icons, typography and callbacks. Verify a second consumer can restyle a block without copying its keyboard or focus logic. Run the same workload before and after extraction and document any feature, bundle or state migration cost.

## 9.4 · Colour, generation and scope

### First exercise

The [appearance provider](../crates/ariadyne-ui/src/ui/appearance.rs) currently writes to the document root and the [palette picker](../crates/ariadyne-ui/src/ui/appearance_tokens.rs) has six built-in IDs. Separate the authored palette from resolved theme roles, the subtree inheriting them and the application's storage policy. Accept a validated application theme without editing the built-in list. A preset supplies independent defaults for colour, typography, density, surface treatment and motion. Changing one choice must preserve the others.

Put a Paper outer shell around a Tide inner panel containing an editable field, a button group, an open popover and a bar chart. Change inner mode, contrast and palette while typing. Repeat with outer dark and inner light, an inline guide, its variants and a real embedded example. Retain the same DOM nodes, caret, open overlay, selected tab, hidden chart series and inspected observation. Check the first paint, mid-transition and settled state.

### Authored and derived values

1. Author a complete source per variant. Separate surfaces, foreground seed, accents and deliberate role overrides. Supply checked RGB input and allow explicit values for every supported colour role. Keep mode selection separate from the family picker. Test Rosé Pine Dawn for light and main or Moon for dark. Pin [source colours](https://rosepinetheme.com/palette/) and check notices before redistribution.
2. Keep colour mathematics below the picker and overlays. Resolve surfaces, readable text, action face/foreground pairs, edges, focus, statuses, chart marks and positive/negative/neutral roles. The application defines the meaning of a change. Preserve signs, labels and non-colour cues.
3. Establish legacy fixtures from [appearance_tokens.rs](../crates/ariadyne-ui/src/ui/appearance_tokens.rs) and [tokens.css](../crates/ariadyne-ui/styles/tokens.css). Verify the 79 existing Paper properties in both modes at 60. Exercise six palettes × two modes × 21 slider stops plus fractional, invalid and boundary inputs. Generate default colour declarations from the resolver only after independent comparison. Keep typography, spacing, cascade and component treatments authored.
4. Distinguish an unreachable preferred contrast from failure to meet a required minimum. The current 12.2 target at 60 exceeds white on Grove inset (about 11.53). Return achieved contrast and saturation diagnostics. Reject an unsafe explicit override with the affected role and background. Never silently replace malformed channels with zero.
5. Test the final composite. For example, Dawn rose `#D7827E` with `#14171B` scores about 6.32 opaque and about 4.44 at the current 78% Bento hint opacity under sRGB compositing. These are calculations. Verify the browser, including hover, pressed, selected and disabled treatments, focus and forced colours. Apply [WCAG 2.2](https://www.w3.org/TR/WCAG22/) to the actual use, including 4.5:1 ordinary text and 3:1 required graphical boundaries where applicable.
6. Define independent categorical series, sequential and diverging scales, selection, comparison, grid, axis and annotation roles. Keep positive, negative, neutral, warning and critical states distinguishable from decorative accents. Check light and dark backgrounds, overlapping marks, non-colour identification and hidden series.
7. Migrate all mark consumers together. [Chart geometry](../crates/ariadyne-ui/src/ui/chart_geometry.rs) currently reads decorative accents directly, with a different cycle from CSS chart aliases. Verify the existing Reading/Writing bar demo, inactive 48% opacity, legend, tooltip, gradients, rings, radar, table and keyboard inspection. Preserve series identity through filtering. Document any changed public helper or CSS variable semantics.

### Runtime and persistence

- Resolve each scope from explicit local choices plus inherited defaults. Rebind dependent aliases at the scope where their inputs change. Replace root-dependent dark selectors incrementally. Reserve documented consumer overrides independent of provider inline styles. Verify unlayered application CSS and partial bundles.
- Prefer live inherited paint. For sampled SVG fills and GPU uniforms, notify affected hosts once after the values change. Keep view-transition snapshot ordering. Invalidate measurements for density and font changes, geometry for corners and motion for policy changes. Avoid global updates for local changes and per-frame Dioxus renders.
- Top-layer content normally retains its DOM ancestry. Test both trigger and content scope placement, submenu hosts, true relocation and nested dialogs. Bridge the effective presentation explicitly when rendering elsewhere.
- Use deterministic server and first-client inputs. Restore browser-only choices through a documented bootstrap or subsequent update. Hydrate actual server markup in a browser with saved preferences and check IDs, ARIA references, chart geometry, focus, flash and retained edits. The [SSR suite](../crates/ariadyne-ui/tests/ssr_hydration.rs) remains useful for structural determinism.
- Store versioned choices such as variant IDs by mode, contrast and explicit preferences. Import `cojeev-appearance` and account for the separate docs mode preference. Preserve unknown IDs on fallback. Allow application-owned storage or none. Never store generated paths or resolved token maps as preferences.
- Share a typed presentation message across [host](../apps/docs/src/examples/frame.rs) and [embed](../apps/docs-embed/src/main.rs). Validate origin, source, version, sequence and bounded values. Send known IDs or validated theme data. Replay latest on ready. Keep presentation outside demo reset keys and debug-formatted configuration. Test delayed readiness, rapid changes, stale messages and zero frame reloads.

**Rollback** — Keep the default visual fixtures and revert individual role migrations when a parity, payload or state-retention gate fails. Avoid a permanent duplicate resolver.

## 9.5 · Surfaces, density and motion

Use one resolved surface per painted part. A component may deliberately give a selection indicator a different treatment, such as an underline. Keep three sets of constraints separate.

| Kind | Source of truth | Derived work and tests |
| --- | --- | --- |
| Decorative | Authored equation or canonical path plus supported capabilities | Reuse [shape paths](../crates/ariadyne-ui/src/motion/shapes.rs). Check mask-only Arc, the 12 compatible signature contours, interruption, export and validated extrusion subsets separately. |
| Interactive | Native control, semantic state, logical corners and treatment | Resolve the face, content clearance, hit bounds and focus together. Recalculate on size, direction or shape change. Keep press feedback independent. |
| Layout | Validated Bento rectangles, tile identity, adjacency and seed | Derive shared reversed seams, bounds and paths. Persist the layout. Recompute geometry when relevant inputs change. |

**Surface agreement** — The default [morph outline](../crates/ariadyne-ui/src/motion/browser/morph.rs) samples the top-left radius and computes one radius. The [travelling group layer](../crates/ariadyne-ui/src/motion/browser/flow_group.rs) substitutes a pill for a zero radius. Resolve logical corners, edge treatment and safe insets once per part. Distinguish an explicit square from an unspecified corner. Exercise square, rounded, cut and mixed corners before considering concave edges. Treat a deliberate indicator difference as an explicit component choice.

**First regression** — Change a selected ButtonGroup item from soft to square with identical dimensions and no selection change. Exercise [zero radius handling and placement comparison](../crates/ariadyne-ui/src/motion/browser/flow_group.rs), [pill CSS](../crates/ariadyne-ui/styles/flow-press.css) and [morph measurement](../crates/ariadyne-ui/src/motion/browser/morph.rs). Check indicator, hover, focus and resting face through keyboard and pointer use. Retain the distinct Notebook and Underline tab treatments.

**First extension** — Give a button 8px top-end and bottom-start cuts. Start with a rigid, non-interactive polygon face, a stable rectangular native control, a visible unclipped focus ring and conservative padding. Clamp cuts on small sizes and mirror them in RTL. Explicitly handle stable-hit press when no morph SVG exists. Check long labels, icons, loading, disabled, forced colours, reduced motion and 44px targets. Preserve sharp corner anchors if a later measured need warrants animated SVG. Revert to ordinary controls if the new face cannot meet these constraints.

**Bento** — The current [builder CSS](../crates/ariadyne-ui/styles/bento-builder.css) already reserves curved-seam clearance and recent fixes support tap selection. Preserve those changes. Validate the layout before [geometry allocation](../crates/ariadyne-ui/src/ui/bento_grid.rs) with unconditional hook order. Check invalid extents, shared edges, interrupted seed changes, label bounds, resizing and both axes at 320/390px. Keep editing fields outside the selection button. Retain keyboard and single-pointer alternatives to drag. Use a straight seam in precision editing if painted boundaries and hit regions cannot agree.

**Presets** — Compose theme, density, geometry, typography and motion independently. Try standard and compact settings with both light and dark colours. Keep user motion preferences authoritative and preserve focus and touch targets at either density. Changing presentation must not generate history entries, replay an entrance or rebuild an application subtree.

## 9.7 · Rust and Dioxus API review

Use the four workflows and a small standalone consumer to audit the [API policy](#rust-and-dioxus-api-policy). Start with Button, Select, a chart and an editable block. Record the smallest valid example, the controlled version and the most demanding customization for each.

- Check naming, defaults, feature flags, checked values and invalid prop combinations. Use compile checks for rejected combinations where the type system can express them. Exercise both caller-owned and local state, attribute merging, slots, event ordering, ID stability and disabled behaviour.
- Compare redraws and allocations for one changed row with the full dashboard. Narrow subscriptions to the affected state. Keep state transitions, keyboard rules, accessible names and focus handling reusable across visual treatments. Try a second appearance without duplicating behaviour before exposing a public primitive.
- **Exit** when an independent Dioxus 0.7.10 application builds the minimal and customized examples, switches presentation while editing and follows a tested migration from the previous API. Record every intentional break, preference migration, feature and CSS change. Keep aliases only where their compatibility value justifies their cost.

## 9.8 · Release readiness

Test the intended shipping artifact in a clean consumer. Record the exact toolchain, target, browser, device, refresh rate, build flags, asset hashes, supported features and known limitations.

1. **Integration.** Render the reference workflows on the server, hydrate them in a browser, then interact immediately. Exercise saved preferences, nested scopes, overlays, IDs and ARIA relationships, draft retention, application CSS and late stylesheets. Check the first paint for flashes and layout shifts.
2. **Accessibility and devices.** Run complete workflows by keyboard, touch and screen reader. Check visible focus, announcements during streaming updates, zoom, forced colours, reduced motion and touch targets. Cover Chromium, Firefox and WebKit, a physical lower-end phone and the originally reported published-site conditions. Record missing combinations explicitly.
3. **Distribution.** The [workspace](../Cargo.toml) currently disables publishing and pins primitives by Git revision. Decide whether to distribute by pinned Git or prepare a registry release with compatible versioned dependencies. Verify generated assets, fonts, licences, Cojeev attribution, feature defaults, minimal imports, installation and upgrades outside this workspace. Record raw and optimized CSS and Wasm sizes and first-use cost.
4. **Sign-off.** Record a support matrix in the project docs with evidence for each claim. Resolve failed requirements or narrow the stated support with rationale. Preserve earlier device gates. Release review does not authorize deployment or publication.

### Verification throughout Phase 9

**During development**, rerun only the affected test or interaction. Reuse matching digest-verified builds. For existing docs workloads, use the [runner](../tools/perf/run.mjs) with `--preset=quick` and the relevant `--workloads` filter. Enable traces only to diagnose a specific issue. Keep `just check` before commits and reserve paired timing batches for candidate acceptance. Use quick results for feedback only. Calculate release percentiles from the matched batches.

**Longer sessions are optional diagnostics.** If counters keep growing or a delayed failure needs reproduction, run a focused follow-up separately and stop when the trend is clear. Record elapsed time and completed cycles. A short run cannot establish long-term stability. No fixed-duration soak gates development, pull requests or phase completion.

Extend [existing CI](../.github/workflows/ci.yml) incrementally. These are planned checks. Add regression tests with each wave. Demonstrate that they fail when the behaviour they protect is removed.

| Frequency | Coverage | Enforcement |
| --- | --- | --- |
| Commit and pull request | Rust and Wasm builds, generated files, feature tiers, markup and accessibility invariants, deterministic motion counts, analysis and serialization controls | Block reproducible failures. Keep diagnostics out of normal consumer builds. |
| Pull request browser suite | Exact release bundles, docs smoke, real keyboard and touch, focus, overlay placement, hydration, listener cleanup and selected visual states | Fail on missing required fixtures, skipped required actions, rejected interactions or mismatched builds. Preserve logs and failure artifacts. |
| Scheduled and release lab | Paired timings on controlled hardware, device matrix, presentation traces, resource trends, accessibility review and upstream parity | Report variance and missing evidence. Promote timing thresholds to automated gates only after establishing repeatability. |

## Generation and release checks

- Keep authored CSS and deterministic [bundle assembly](../tools/css.py). Check explicit tier ownership, duplicates, missing styles and cross-tier cascade using computed styles under full and partial features. Check that later stylesheet loads invalidate sampled paint.
- Continue [icon extraction](../tools/icons.mjs) from the pinned upstream with notices. Test alias collisions and missing geometry. Check a minimal binary for accidental whole-catalogue references. Keep icon extraction tools out of consumer builds.
- Join the generated upstream inventory, Rust exports, feature gates, docs routes and available examples in CI. Keep separate expectations for ARIADYNE additions. Share example data or label simplified snippets. Compile displayed RSX under the stated features. Prefer Rust output for Bento and artwork copy actions using the same normalized model as the preview. Remove legacy React exporters where justified and record the change.
- Keep behaviour, keyboard and accessibility contracts, workflow logic and expected regression results independently authored. Avoid precomputing all combinations, an all-purpose registry or a shared compiler for unrelated inputs.
- Run focused native tests and genuine browser interactions, light/dark parity on changed upstream components, `just check-features`, `just docs-smoke` on optimized bundles and `just check` before commits. Use the short mirror when paths require it. Keep hosted CI, physical-device verification and local measurements distinct.
- Compare minimal Button/Input, scoped primitives, core, charts, dashboard, docs host and embed separately. Record raw and compressed CSS/Wasm, feature graph, first useful render and steady-state costs. Do not hide payload regressions in an aggregate docs total.

**Defer** — Large palette packs, named visual collections, a universal path engine, new 3D dependencies, a component schema compiler and expanded Cargo tiers. Keep Dioxus reactivity, browser layout and native controls. Avoid a second reactive framework, a renderer rewrite, GPU rendering for ordinary controls and automatic quality reduction. Reopen an option only with a working consumer, a measured constraint, a comparison against the simpler alternative and a migration cost.
