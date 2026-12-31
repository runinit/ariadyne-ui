# Performance and refactoring queue

## Integration checkpoint · 2026-12-31

Local main merged `fix/docs-one-off-parity` at `667901b4` after the build
reuse and systematic parity work. The [parity register](visual-comparison/one-offs.md)
records 138 fixes, 12 cases already covered and 17 intentional choices.
The [evidence index](visual-comparison/evidence.md) describes the separate archive. Earlier CI alignment,
phase 8, Scroll Area and release compilation changes are present through
equivalent or squashed commits.

When `feat/retro-parity-checks` landed, 33 patch-equivalent commits were
already present. Local main took the four new commits through `abf2cc67` as
`80b0aa6c` through `695ff70b`. These add the Code tab compile gate, fix six
sample generators, preserve the original audit observations and exercise
Swapy, Caret Swap and Particle Text.

Eight more changes through `65d1d44b` cover Toggle Group keyboard setup,
drawer focus, touch targets, narrow Select popovers and the revised browser
examples. Both retro branches through `8e616231` and `2a9e80b6` now have
no unmatched patches. The startup suite at `b72da701` exercises both Chat
and Profile. Profile is inert while its parts move into place. The test
measures width from mount and continues checking for 1.8 s after the first
successful hit test. It verifies Follow with mouse, touch, Enter and reduced
motion.

The release gallery passed 31 tests. The dev docs bundle passed all 144
functional tests and a separate 32-test run covering startup, overlays,
interaction regressions and parity. These groups overlap. Neither run
skipped a test.

Remote main then merged both parity branches at `b4a44110`. The local
merge at `93d6c9b0` has the identical tree to the verified `502ec040`.
Both conflicts were in files whose incoming versions exactly matched
`65d1d44b`. The merge retains the later startup test and exporter edits.

The final `just mirror just verify-local` passed 1,425 native tests,
14 native and Wasm feature checks, 101 tiered snippet tests, the generated
examples, 58 smoke checks and five Select cases. The workspace run ignores
the exporter, which runs separately, and one existing Field doc test.
The warm export reused the same native binary, with Cargo taking 0.11 s.
Checking the generated library for Wasm still took 38.56 s.

### Earlier integration checks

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

### Reuse the docs exporter during local integration

`just verify-local` already runs `cargo test --workspace`. Starting at
`8975852e`, the Code tab export selects the same workspace with
`--bin docs`, reusing the native test executable that just passed. Standalone
snippet checks and CI still build `-p docs` with its own feature set. Both
paths compile the generated Rust for Wasm against the docs-embed manifest.

On `b72da701` the workspace export finished in 0.23 s. Package-only export
rebuilt the UI and docs crates and took 54.27 s including a Cargo lock wait.
The two output directories matched byte for byte across the module index
and all 957 samples from 195 pages. This isolates the export step. It does
not measure the end-to-end saving or reduce the Wasm type check.

### Test debug information

Keep the existing line tables. With six jobs and fresh targets, the
`CARGO_PROFILE_TEST_DEBUG=0` trial reduced the two full UI libraries from
509 MB each to 429 MB each. The total size of executable files without
extensions under `target/debug/deps` fell from 2.20 GB to 1.03 GB. Neither
time target was met.

| Command, seconds | Normal | Test debug off |
| --- | ---: | ---: |
| `just check` | 289.94 | 338.97 |
| Native tests within check | 125.98 | 174.93 |
| `just docs-build-dev` | 97.57 | 137.86 |
| Check plus dev docs, target under 300 | 387.51 | 476.83 |
| Five snippet tiers, target under 180 | 229.68 | 267.82 |
| Total | 617.19 | 744.65 |

These are single local runs on `667901b4` and `8616923f` respectively.
The second includes the disclosure and spinner changes and one new test.
The builds overlapped other work, including gallery compilation. Cache
reuse and background load differed. The results give no reason to change
defaults or attribute the elapsed difference to debug information alone.
Both runs passed 101 snippet tests before the new Code tab gate landed.

The first run of the new gate took 113 s to build the package-only exporter
and 150 s to check the generated library for Wasm. Measure the Wasm check
separately from the five snippet tiers on repeated runs. Verify which Cargo
units are fresh before changing target sharing.

### Previous observations

With six Cargo jobs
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
dependencies.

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

[The probe](../tools/perf/upstream-accordion.mjs) alternates five fresh
Chromium contexts per implementation. Each visit reports the first action
separately from 20 warm actions. Use `--component=<name>` to choose a row.

| Component | Timed action | Observed state |
| --- | --- | --- |
| `accordion` (default) | Toggle the second FAQ from closed | `aria-expanded` |
| `select` | Open Daily | `aria-expanded` |
| `dropdown-menu` | Open Note actions | `aria-expanded` |
| `calendar` | Alternate September 13 and 12 | `data-state` |
| `bar-chart` | Toggle the Notes series | `aria-pressed` |
| `organism-assembly` | Alternate Focus and Profile | `aria-pressed` |

The menu tests start at pointerdown and reset with Escape outside timing.
Other rows start at click capture. Each records the observed state change
and the second animation callback afterwards. Count missed and unattempted
actions. These timings exclude startup, input queueing and actual presentation.
A chart selection or assembly choice can precede a completed drawing.

Default runs use reduced motion at 1280 × 900. Add `--touch` for 390 × 844
with Chromium touch emulation or `--motion` for normal motion with a 500 ms
pause between actions. Keep the profiles separate. A fixed pause does not
guarantee that a long animation has settled.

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

### Changes after the parity merge

The disclosure observer could run before the timing observer. In a diagnostic
with 30 opens and 30 closes, `a9a854c2` removed all 30 synchronous height
reads and reduced selector queries from 90 to 60. Quiet opens use natural
height. Restoring motion measures the current panel before animating again.
The [gallery regressions](../tools/perf/test/phase92_corrections.gallery.mjs)
cover both Accordion and Collapsible, dynamic content in each mode, closed
height, inertness, hidden state and reopening.

A Button hover and press trace attributed repeated SVG path reads to its
loading indicators. `342db9d3` caches the two sets of fixed spinner outlines
and reuses path buffers. The repeat probe recorded zero per-frame seed path
reads, down from 248 during the previous two-second probe. Native comparison
of both variants at each millisecond from 0 through 8,400 produced 16,802
identical paths. Three alternating optimized Rust trials generating 20,000
paths had median times of 300 ms before and 148 ms after. This isolates
path generation. It cannot establish a browser frame-rate improvement.

### Matched release results on this workstation

For the Accordion comparison, alternate the merged gallery at `667901b4`
with the disclosure and spinner build at `342db9d3`. Both used the same
release profile, Rust 1.98.0 and Chromium 159 with no extra wasm-opt pass.
The merged Wasm SHA-256 starts with `3bc733a0793f`, the candidate with
`a857be0a792d`. All 258 attempted actions per side succeeded. The table
shows milliseconds before → after.

| Input and motion | Visits × actions each | First median | Warm median | Warm p95 | Warm second callback median |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desktop, reduced | 10 × 21 | 5.60 → 3.60 | 1.40 → 0.70 | 2.30 → 0.90 | 29.75 → 29.70 |
| Emulated touch, reduced | 4 × 7 | 5.05 → 3.55 | 1.50 → 0.80 | 2.30 → 0.99 | 31.70 → 31.80 |
| Desktop, normal | 4 × 5 | 5.85 → 5.80 | 2.30 → 2.30 | 3.28 → 3.38 | 30.85 → 29.95 |

Warm reduced-motion desktop opens fell from 2.10 to 0.70 ms. Closes were
0.80 ms in both builds. Normal motion still needs a numeric target for its
height tween. There is no clear speed change with motion enabled.

Six separate instrumented visits per build had the same 117 initial elements,
2,686,976 bytes of Wasm linear memory capacity and a 16 ms click Event Timing
duration. Median first contentful paint was 136 ms before and 130 ms after.
Two traces per build showed two Layout and Paint events before and one each
after on opening, with no animation frame callbacks during 750 ms idle samples.
These small samples do not establish a startup or presentation win.

### Final gallery and upstream comparison

The motion refactor at `e88d4138` shares structural inputs when attaching
or retuning an outline. It takes one snapshot after setup. On five matched
Dropdown Menu visits, menu attribute reads through the first successful hit
test on Duplicate fell from 455 to 320. The earlier count at the expanded
state stayed at 49. The instrumentation includes polling and observer work.
Escape, reopen and Duplicate succeeded every time. Tests also exercise focus
and SVG identity on state and tuning changes.

The release gallery at `695ff70b` used `81920f1893f5…` with 10,305,191 raw
bytes and 3,156,863 gzip -9 bytes. The merged baseline had 10,301,485 raw and
3,157,339 gzip bytes. The net change was +3,706 raw and −476 gzip bytes.
Tool versions matched the earlier run, including dx 0.7.12 with Dioxus 0.7.10.
The CLI warned about this mismatch. There was no additional wasm-opt pass.

A fresh alternating comparison against `667901b4` repeated the same three
profiles and action counts with no misses. Reduced desktop first use was
4.60 → 2.90 ms, warm median 1.55 → 0.60 ms and warm p95 2.01 → 0.80 ms.
The second callback median stayed at 30.30 ms. Touch first use was
5.10 → 3.35 ms. Normal desktop motion was mixed at 4.70 → 4.90 ms first
and 2.15 → 2.05 ms warm. Prioritize normal motion before claiming a general win.

### Reconciled main

The `93d6c9b0` gallery used Wasm `fafb7b77c8a9…` with 10,308,726 raw
bytes and 3,158,823 gzip -9 bytes. That is +7,241 raw and +1,484 gzip
bytes relative to `667901b4`, including the new Toggle Group fixture.

Alternating this gallery with `667901b4` on the same three Accordion profiles
again completed all 258 actions per build. Times are in milliseconds before → after.

| Input and motion | First median | Warm median | Warm p95 | Warm second callback median |
| --- | ---: | ---: | ---: | ---: |
| Desktop, reduced | 5.50 → 3.50 | 1.40 → 0.70 | 2.30 → 0.90 | 29.90 → 29.80 |
| Emulated touch, reduced | 6.35 → 4.00 | 1.55 → 0.80 | 2.30 → 1.00 | 31.70 → 31.60 |
| Desktop, normal | 5.85 → 5.75 | 2.20 → 2.30 | 3.25 → 3.20 | 30.20 → 30.15 |

The separate comparison with upstream `81f1bc03` shows **ARIADYNE / upstream**
in milliseconds. All 630 actions per side succeeded. First-use medians have
only five samples per side. The last column measures callback timing.
Presentation remains unverified.

| Component | First median | Warm median | Warm p95 | Warm second callback median |
| --- | ---: | ---: | ---: | ---: |
| accordion | 3.70 / 4.40 | 0.70 / 2.70 | 0.90 / 3.21 | 29.60 / 29.80 |
| select | 18.60 / 23.40 | 7.55 / 16.35 | 8.50 / 17.85 | 29.70 / 29.45 |
| dropdown-menu | 36.70 / 47.20 | 15.55 / 28.45 | 17.40 / 32.30 | 28.80 / 38.00 |
| calendar | 2.60 / 7.50 | 1.80 / 5.25 | 2.10 / 6.11 | 26.05 / 23.60 |
| bar-chart | 3.90 / 3.80 | 2.40 / 2.80 | 3.20 / 4.02 | 29.55 / 29.60 |
| organism-assembly | 16.00 / 24.70 | 6.95 / 18.70 | 8.40 / 21.91 | 27.60 / 26.00 |

In a separate Dropdown Menu diagnostic, each side opened the menu six times
on each of five visits. Escape closed the first five opens and selecting
Duplicate on the last open produced “Duplicated”. From pointerdown, the
first animation callback that hit Duplicate at its center came at a median
41.5 / 59.6 ms on first use and 19.0 / 39.2 ms warm. These hit tests can
force layout. They ran separately from the state timing above.

**Next runtime target** is the work before the Duplicate node is observed.
It accounts for a median 88% of the time to a successful hit in ARIADYNE on
both first and warm opens. Separate item and icon creation from layout and
position updates. Preserve keyboard dismissal, focus return, scrolling
and constrained placement. Recheck Select and normal-motion disclosures.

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
