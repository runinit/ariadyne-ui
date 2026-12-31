# Performance and refactoring queue

## Integration checkpoint · 2026-12-31

Local main integrated the build and parity branches at `4a7bb5c9` on top of
`0064240b`. The merge tree matches the tested export. The older CI alignment,
phase 8, Scroll Area styling and release compilation work are already present
through equivalent or squashed commits. The remaining one-off UI work has a
separate owner on `fix/docs-one-off-parity`, based on `42094528`.

| Owner | Work in progress | Handoff before the next pass |
| --- | --- | --- |
| Build reuse · `perf/build-reuse` | Local commit `ac888229` shares dev-web compilation | Recheck combined styles, uncontended edit timings and release size |
| Systematic parity · `fix/docs-systematic-parity` | `b932cb90` plus Drawer and preview fixes at `5e5df4cf` | Review changed routes against the original visual evidence |
| Visual comparison | Baseline and one-off triage complete | Recheck overlapping cases on parity SHA. Keep unmatched and inconclusive cases separate. |

The visual audit separates 167 remaining findings into 3 specific failures,
90 example differences, 57 comparisons to repeat and 17 product decisions.
Only the first three go straight to reproduction. Do not count all 167 as bugs.

The branches combine without conflicts. The first export of `ac888229` plus
`b932cb90` passed generated CSS and token checks and 75 tooling tests with
no skips. The follow-up at `5e5df4cf` changed only CSS and the parity test.
The combined root dev-web bundle used one UI library. All 45 smoke checks,
5 Select checks and 17 startup, layout-shift and parity checks passed. The
installed dx 0.7.12 flagged Dioxus 0.7.10. Repeat on the pinned CI toolchain.
On `5b37c265` the local integration gate passed, including 45 smoke checks
and five Select cases. The three-worker functional group passed all 143 tests
against the dev-web bundle in 119.89 s without skips. This is a development
run. The complete release, Pages and physical-device checks remain open.

Rebaseline the larger examples before attributing timing changes to build reuse. Give heavy builds and timed
browser runs separate slots. Keep compiled UI libraries local to each worktree
because they embed absolute CSS paths.

## 1. Shorten edit to verified result

**Next experiment — attribute snippet and native test compilation.** With six Cargo jobs
the integrated `5b37c265` check measured native Clippy at 159.76 s and Wasm
Clippy at 164.59 s in parallel. Native Clippy was followed by workspace tests
at 190.65 s (about 165 s compiling) and rustdoc at 79.24 s. The workspace tests
passed 1,418 with one ignored. These were shared-machine measurements with a
cold native target. Compare Cargo compile and link timings for the largest
test binaries before changing how the targets are grouped.

All 14 feature checks passed. The five snippet test configurations passed
101 tests. Cargo reported about 352 s compiling them and 0.09 s executing
them. The full-tier invocation alone compiled for about 109 s. The two full
UI rlibs were each about 509 MB. Their features and Cargo profile matched, but js-sys, dioxus, web-sys,
dioxus-primitives and wasm-bindgen dependency fingerprints differed. Retain
the standalone full-tier check because the workspace graph can mask missing
dependencies. First measure test-only debug information and link costs in a
disposable target. Keep normal debugging intact.

During documentation, rustc emitted UI metadata while rustdoc processed
the crate. Native Clippy and the documentation metadata unit had equal recorded features,
profile, flags and dependency fingerprints, but Cargo assigned different unit
identities. The test build separately emitted an rlib with different dependencies
and profile. Keep Cargo's separation. Do not copy or relabel artifacts.

For stage timings run
`just mirror node tools/bench-pipeline.mjs --stages=check,docs-build-dev --json`.
For the same markers in local integration logs use
`ARIADYNE_CHECK_TIMING=1 just mirror just verify-local`. Compare elapsed time
with the same job count, background load and cache state. The earlier
`ac888229` cold check and docs build took 7m16.74s with six Cargo jobs and a
populated compiler cache. The four-job trial took 8m18s. Both had competing
work. The 16.74 s gap to seven minutes is smaller than run-to-run variation.

Run the [existing measurements](DEVELOPER_WORKFLOW.md) on matched machines and
toolchains. Record cold, unchanged, host-only, embed-only, shared Rust and CSS
edits separately. Include first failure and total time through focused smoke,
then integration and release. Repeat warm edits at least three times and report
the median and range. A faster cold build can still make common edits slower.

The initial build-reuse trial produced one UI library instead of two and
used 2.8 GiB instead of 4.2 GiB. The 125 s and 268 s builds ran under different
loads. Treat those times as provisional. On the committed repeat, an unchanged
check and docs build took 25.94 s.
A host edit took 12.03 s and a shared Button edit took 48.85 s before smoke.
Compare a visible Button edit through
`just dev button --smoke` separately from rebuilding both documentation apps.
For BarChart and ShapeScene edits, expect both dev-web apps to rebuild while
the isolated Button and narrow release host remain reusable.

- Check root and Pages asset URLs in both documents. Mutate shared CSS, the
  builder and feature selection. Require stale outputs to be rejected. Compare
  release gzip sizes and retain explicit optimizer and consumer checks.
- Systematic parity now runs with the functional tests in
  [verify-run](../tools/verify-run.mjs). On the combined dev-web bundle the
  showcase and systematic suites took 68.78 s and 56.82 s serially. A two-worker
  rerun took 75.16 s for all 11 tests, zero skips. The same pair with the
  Drawer follow-up passed in 75.07 s. The first comparison saved about 50 s
  for the pair. It does not establish a CI gain. Alternate the runs
  and compare the full functional group and both performance shards on CI. Keep startup and layout-shift probes serial.
- Use the existing focused targets of under 15 seconds for one Chromium check
  and under 30 seconds for related checks, including rebuild. Report misses.
  Do not use an unchanged resume as an edit measurement.

The short build mirror skips the generated visual comparison runs and screenshots
(1.2 GiB locally). Run the visual audit from the original checkout. Existing
copies in older mirrors are left intact. The mirror now compares file contents
and gives changed inputs a fresh timestamp. During the release trial an edit
at 07:48:39 was copied after the previous Cargo invocation at 07:48:50.
Preserving the earlier timestamp caused dx to repackage the old Wasm despite
the manifest correctly rejecting the cache. Use an empty target when checking
artifacts built before this fix if a build overlapped edits.

## 2. Measure against the pinned upstream

Run from the main checkout with the pinned upstream and local tools installed.
The probe rebuilds the React specimens from a clean upstream checkout before
starting the timing window and validates the release gallery at both ends.

```sh
just mirror node tools/docs-build.mjs --app=gallery --profile=release
GALLERY_PUBLIC_DIR="$(bash tools/mirror.sh --path)/target/bundles/apps/gallery/release/root/public" \
  node tools/perf/upstream-accordion.mjs > target/accordion-comparison.json
```

[The probe](../tools/perf/upstream-accordion.mjs) alternates five visits per
implementation. Each visit opens the same closed FAQ item and then toggles it
20 more times using real Chromium clicks. It checks the resulting ARIA state.
It measures from click capture to observed mutation and to a second animation
frame, with reduced motion at 1280 × 900. This excludes device input queues,
actual presentation, full-motion cost and startup. Count unattempted actions
and misses alongside latency.

### First matched Accordion sample

On `5b37c265` versus upstream `81f1bc03`, both completed 105/105 actions.
These are local measurements with Chromium 159 on a Ryzen 9 8945HS. The
gallery used Rust 1.98.0 release without an explicit post-build wasm-opt pass.
The one-minute load average was 7.23 at completion. Use this as a starting
point for investigation, not a performance budget.

| Click to event, ms | ARIADYNE | Upstream |
| --- | ---: | ---: |
| First observed ARIA change, median across five visits | 6.10 | 5.60 |
| Warm ARIA change, median | 1.80 | 3.10 |
| Warm ARIA change, p95 | 3.20 | 3.91 |
| Warm ARIA change, maximum | 4.10 | 5.10 |
| Warm second animation callback, median | 30.10 | 30.10 |
| Warm second animation callback, p95 | 30.90 | 30.81 |

Warm per-visit mutation medians ranged from 1.40 to 1.90 ms in ARIADYNE
and 2.80 to 3.20 ms upstream. The earlier pre-refactor run also favored
ARIADYNE on warm state changes. The machine load changed between runs, so
these comparisons cannot isolate the effect of the motion edit. The two-frame
result gives no evidence of earlier presentation.

Trace first opening separately from closing and subsequent openings. Compare
event dispatch, disclosure mounting and layout work before changing component
lifetimes. Repeat with motion enabled and wait for each transition to settle
outside the measured window. Check the same action at mobile widths.

### Verify the changed UI and measure startup

Compare the combined dev stylesheet against release on desktop and mobile,
including host controls alongside an embed. After parity, test Dialog,
Alert Dialog, Hover Card and Linear Modal for inline
rendering, viewport bounds, Escape and focus return. Exercise Navigation Menu
on Shelf after the variant is ready, then verify
Ideas updates the local result without a 404. The default Directory does not
provide that trigger. Check that Calendar and
Select still use the intended embed. Exercise reset and theme switching on
Radio Group, Toggle Group and Switch. Recheck Input clear with Enter, Scroll
Area thumb movement and Preview language before assigning isolated fixes.

Use [route-switch](../tools/perf/route-switch.mjs) for Composition ↔ Assembly
and Button. Compare cold first usable action separately from warm navigation,
long tasks, transferred bytes and retained frames. Require current content,
one child startup per retained document, working controls and no idle work.
Compare the same routes and theme at desktop and mobile widths. A route moved
inline needs its own before/after comparison.

## 3. Refactor the measured hot path

Follow the [performance protocol](PERFORMANCE.md). Alternate baseline and
candidate over five independent visits with 20 warm interactions each. Report
median, p95, worst, missed actions and spread. Confirm improvements without
instrumentation. Use a real phone before claiming mobile performance.

1. If startup dominates, trace host versus child initialization and first
   render. Remove one repeated initialization or defer one hidden demo, then
   retest deep links, first interaction and layout shift.
2. If menu interaction dominates, count placement reads and unchanged writes
   during assembly. Remove redundant writes first. Keep collision handling,
   keyboard navigation, focus restoration and scroll behavior.
3. `59fb2739` removes a DOM attribute read when a cached outline changes.
   If outline work dominates, compare body steps, reuse and path writes with
   [existing counters](../crates/ariadyne-ui/src/motion/browser/morph.rs).
   The production path already borrows the cached frame. Profile repeated
   active geometry generation when the resulting path stays unchanged.
   Check exact paths, interruption, reduced motion, final rest and idle frames.
   Leave scheduler and graphics policy alone unless traces implicate them.

Keep each experiment separate. Drop it if the targeted work persists, the
result falls within run noise without a resource saving, or behavior regresses.

## On each landing

Record old and new SHAs, changed inputs, affected checks, timings, skips and
remaining owner. Recheck branch overlap and retired findings. Run focused checks
first, then `just mirror just verify-local` on the combined candidate and
`just mirror just verify` for release. Keep hosted CI, Pages fallback and device
results separate. Reorder the next experiment using the new slowest step.
