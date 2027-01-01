# Performance and refactoring queue

## Current release measurements

The [verification pipeline measurements](#verification-pipeline) cover Pages packaging and local snippet checks.
The [large-list measurements](#large-list-registration-and-keyboard-updates)
cover Command, Combobox and Select. See the [remaining work](#next-investigations)
for follow-ups. The [original handoff comparison](#duplicate-readiness-since-the-original-handoff)
covers Duplicate. The previous wave measured
[opening Menubar, Select and Combobox](#time-to-a-target-that-passes-hit-testing)
and [selection in large groups](#isolate-selection-updates-in-tabs-and-choice-groups).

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

The combined follow-up at `3a301372` passed the same local gate, including
1,425 native tests, 14 feature checks, 101 snippet tests, all generated
samples, 58 smoke checks and five Select cases. The two workspace ignores
are unchanged. The dev-web docs bundle passed 145 functional tests and
29 focused tests, including composition, startup and overlays. These groups
overlap. The release gallery passed 33 tests. No browser tests were skipped.
Full release verification, hosted CI and physical-device testing remain open.

The menu follow-up at `6c947372` passed `just mirror just verify-local dropdown-menu`
on a complete retry after an interrupted feature check. It covered 1,425
native tests, 14 feature checks, 101 snippet tests, 957 generated samples
across 195 pages, 58 smoke checks and eight overlay cases. The existing
workspace ignores are unchanged. The release gallery passed 34 tests,
including live motion overrides on Skeleton, Spinner and both chart types.
The new docs test exercises keyboard selection after moving the trigger,
scrolling and shrinking the viewport. The dev-web docs passed 145
functional and 30 focused browser tests. The groups overlap. No browser
checks were skipped. Full release and Pages verification, hosted CI and
physical phones remain open.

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
and 150 s to check the generated library for Wasm.

### Reuse unchanged Code tab sources

At `e9f49316` the [snippet check](../tools/check-displayed-snippets.sh)
exports into a fresh directory, compares the complete source tree and
keeps the previous paths and timestamps when the bytes match. A lock
protects export through `cargo check` in each checkout. Cargo still checks
the manifests, dependencies and generated library on every run.

With six jobs and the workspace exporter already built, a changed export
took 40.69 s end to end, including 39.07 s in the Wasm check. An immediate
repeat took 1.60 s including 0.11 s in the Wasm check. Both covered 957
examples on 195 pages. This measures reuse of unchanged input. A changed
UI dependency can still force a full check. Separate concurrent runs for
Swapy and Input Group checked two and eleven examples. The combined filter
checked thirteen. An invalid route failed and preserved the last export.

The combined run rechecked the changed UI dependency and generated library
in 33.33 s. Three consecutive unchanged runs of
`ARIADYNE_WORKSPACE_EXPORT=1 CARGO_BUILD_JOBS=6 just mirror just check-displayed-snippets`
took 0.809, 0.801 and 0.824 s end to end. Cargo spent 0.10–0.11 s checking
Wasm each time. A separate invocation queued behind integration spent over
eight minutes waiting for the mirror and is excluded from the warm timings.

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

### Measure time to a clickable menu item

Use [menu-readiness](../tools/perf/menu-readiness.mjs) with two verified release
gallery mirrors from this checkout. Keep both mirrors unchanged during the run.
Set `BASE` and `CANDIDATE` to their repository roots and run from the source
checkout without other builds or timings.

```bash
gallery=target/bundles/apps/gallery/release/root/public
args=(--baseline "$BASE/$gallery" --baseline-root "$BASE"
      --candidate "$CANDIDATE/$gallery" --candidate-root "$CANDIDATE")
node tools/perf/menu-readiness.mjs "${args[@]}" > target/menu-forward.json
node tools/perf/menu-readiness.mjs "${args[@]}" --reverse > target/menu-reverse.json
```

The default alternates ten visits per build. Each opens the menu six times,
dismisses five times with Escape and clicks Duplicate on the last open.
The benchmark verifies the resulting status and reports unattempted opens,
missed hits and failed actions separately. It checks both bundles before and
after each run. Supply `--baseline-sha` and `--candidate-sha` to pin the Wasm
digests. A single pair of directory and root flags measures one build.

Time starts at pointerdown. On each animation callback the probe checks
whether the center of Duplicate hits that item or a descendant. The query
can flush layout. Element discovery, ARIA mutation and callback timestamps
are separate observations. None measures actual display presentation.
Use `--motion` for a separate normal-motion run.

By default each visit gets a new browser context in one Chromium process.
Use `--fresh-browser` on **both** runs to launch a new process for each
visit to each build. This separates first-use costs such as font fallback
that can be cached across contexts. The timer still starts at pointerdown,
and the operating system can retain its own caches.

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

### Motion and composition follow-up

The Duplicate observer fired about 88% of the way to the first successful
hit test. The trace shows the item already has its ID before the browser
finishes styling and laying out the menu. Reading the trigger rectangle
in [measure_and_apply](../crates/ariadyne-ui/src/motion/browser/position.rs)
can flush that work before observer delivery. The wrapper and content
measurements still require current geometry.

At `ed7abc15` the browser shares one live reduced-motion query. AnimatedIcon
and StateChevron use the SVG painter without installing a second set of
motion hooks. Instrumenting first open and reopen with each motion setting
counted 48 new `matchMedia` calls per open before and zero after. Normal
Accordion closes went from two inner lookups to one in three cycles. Opens
still had one lookup and two height reads. These counters exclude startup.

At `3a301372` the 41 AssemblyPart sites share the same props builder up to
the per-part slot and children. The largest function in the Rust Wasm,
OrganismComposition, shrank from 154,189 to 119,003 bytes before wasm-bindgen.
Across all seven composition choices, 59 settled parts matched the baseline
in identity, element type, tone, bounds, text, accessibility labels and
interaction state. The gallery tests also exercise keyed tool and task
state after rerenders.

| Release gallery | Wasm SHA-256 prefix | Raw bytes | gzip -9 bytes |
| --- | --- | ---: | ---: |
| Starting build from `93d6c9b0` | `fafb7b77c8a9` | 10,308,726 | 3,158,823 |
| Motion changes | `5683d1129c63` | 10,310,244 | 3,159,555 |
| Motion and composition | `d1a22621669b` | 10,275,631 | 3,157,366 |

The combined saving was 33,095 bytes raw and 1,457 bytes compressed.
All three used the same release profile without a separate wasm-opt pass.
The local dx 0.7.12 warning about Dioxus 0.7.10 still applies.

### Alternating release checks

In Chromium 159 the previous and combined Rust builds each completed
560/560 actions. The table reports milliseconds before → after. The range
covers per-visit warm medians. Desktop with reduced motion is the default.

| Component | Visits × actions | First median | Warm median | Warm p95 | Warm maximum | Warm range | Warm second callback median |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dropdown Menu | 8 × 21 | 37.45 → 36.70 | 15.50 → 15.20 | 16.80 → 16.50 | 17.90 → 20.90 | 14.80–15.75 → 14.50–15.45 | 28.70 → 28.80 |
| Select | 5 × 21 | 19.20 → 19.20 | 7.60 → 7.50 | 8.50 → 8.40 | 8.60 → 9.10 | 7.40–7.65 → 7.40–7.55 | 29.90 → 29.80 |
| Accordion | 5 × 21 | 3.70 → 3.50 | 0.70 → 0.70 | 0.90 → 0.90 | 1.00 → 1.00 | 0.70–0.80 → 0.70–0.80 | 29.60 → 29.70 |
| Accordion, normal motion | 6 × 7 | 5.80 → 5.80 | 2.15 → 2.30 | 3.35 → 3.33 | 3.70 → 3.60 | 2.15–2.35 → 2.25–2.35 | 30.20 → 30.35 |
| Organism Assembly | 5 × 21 | 16.10 → 15.40 | 6.60 → 6.55 | 8.30 → 8.50 | 8.80 → 9.50 | 6.25–7.15 → 6.35–7.00 | 27.50 → 27.40 |
| Dropdown Menu, emulated touch | 5 × 7 | 38.20 → 38.20 | 18.15 → 17.60 | 18.96 → 18.30 | 19.50 → 18.50 | 17.80–18.25 → 17.30–17.95 | 32.50 → 32.40 |

All warm ranges overlap. With normal motion, separate warm Accordion
medians were 2.90 ms to open and 1.80 ms to close in both builds.
The main gains here are reduced work and smaller Wasm. These samples
do not establish an improvement in presentation time.

Two more alternating runs reversed which build went first. Each build had
20 visits, each with five Escape dismissals and one successful Duplicate
action. All 120 opens per side hit Duplicate on the first animation callback.
From pointerdown to that hit, the first median went from 41.50 to 41.05 ms,
p95 from 43.98 to 44.31 ms and maximum from 54.90 to 57.70 ms. The slowest
visit in each run belonged to whichever build went first. The warm median
went from 19.05 to 18.70 ms, p95 from 20.90 to 20.10 ms and maximum from
23.20 to 21.70 ms. Warm visit medians ranged from 18.20–19.40 ms before
and 18.20–19.20 ms after. The hit test can itself force layout.

### Matched upstream check on the combined release

Alternating five visits of 21 actions per component with upstream
`81f1bc03` in desktop Chromium 159 with reduced motion gave 420/420
successes per implementation. Values show ARIADYNE / upstream, in ms.
The timings exclude startup. The second callback is a scheduling proxy.

| Component | First median | Warm median | Warm p95 | Warm maximum | Warm range | Warm second callback median |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Dropdown Menu | 35.80 / 46.10 | 14.80 / 28.35 | 17.18 / 32.51 | 19.50 / 36.40 | 14.55–15.30 / 27.95–28.80 | 29.00 / 37.85 |
| Select | 18.50 / 23.30 | 7.55 / 16.70 | 8.50 / 19.44 | 9.00 / 27.10 | 7.25–7.65 / 16.25–16.90 | 29.80 / 29.60 |
| Organism Assembly | 16.10 / 25.90 | 6.55 / 18.35 | 8.21 / 21.52 | 9.20 / 26.70 | 5.90–6.95 / 17.70–19.05 | 27.70 / 26.15 |
| Accordion | 3.50 / 4.50 | 0.70 / 2.70 | 0.90 / 3.30 | 1.00 / 3.60 | 0.70–0.80 / 2.70–2.75 | 29.70 / 29.70 |

### Dropdown Menu selector cost

The `30c1ca3d` trace showed two expensive style passes on reopen. The
first ran before the trigger rectangle read, apparently during
`showPopover()`. The second followed placement and appearance writes. Most
attributes were set on detached nodes. Suppressing the Popper variable
writes alone in a diagnostic did not materially shorten the open. The
first open in a new browser also spent time finding a fallback font for
the shortcut. The shortcut, live geometry and overlay lifecycle are unchanged.

Two motion rules searched ancestors for any of four classes on every
descendant, including unrelated menu items. In
[flow-press.css](../crates/ariadyne-ui/styles/flow-press.css) `395c8dc8`
lists the four ancestor classes separately for both reduced motion and
explicit flow-off. Specificity and the paused state stay the same.
In a traced warm open, Chromium rejected 24 of 640 attempts early for the
original two selectors and all 2,560 for the expanded selectors. None
matched the menu. Selector time summed over the two passes went from
955 to 57 µs. Tracing adds overhead. A separate trial regrouping media
rules under shared theme scopes added only 0.1 ms to the warm hit-test
saving over this change alone, so the generator stayed unchanged.

The two release builds used rustc 1.98.0, dx 0.7.12 and Dioxus 0.7.10
with the same version warning and no separate wasm-opt. All 737 baseline
inputs matched `30c1ca3d`. Only the sidecar and generated full and
primitives stylesheets changed. Wasm stayed at 10,275,631 raw bytes
(`d1a22621669b` → `50ddbf6202e6`, 3,157,366 → 3,157,367 gzip -9).
Served CSS grew from 778,656 to 778,846 bytes, or 111,848 → 111,874 gzip -9.

Open-menu screenshots were byte-identical in light and dark themes at
1280×900 and 390×340 with emulated touch at the smaller size. Escape
returned focus to the trigger in each case. A separate probe compared
selected computed styles across three widths, both themes, both motion
preferences and both flow settings. Twelve of 72 initial comparisons
sampled Calendar at different points in its entrance animation. All 72
matched after allowing 1.4 s for normal-motion Calendar to settle,
including nested theme and toast fixtures.

### Duplicate readiness on the release gallery

Two runs reversed the starting build in desktop Chromium 159 at 1280×900,
light theme and reduced motion. Each build had 20 fresh contexts, each
with five Escape dismissals then a confirmed Duplicate action. All
120/120 opens per build hit the item at its center on the first animation
callback. The interval starts at pointerdown and includes the hit test,
which can flush layout. No trace or DOM wrappers ran during these visits.
Values are in ms, baseline → candidate. The range covers visit medians.

| Hit test | Samples per build | Median | p95 | Worst | Range |
| --- | ---: | ---: | ---: | ---: | ---: |
| First | 20 | 41.15 → 40.45 | 44.17 → 42.57 | 55.10 → 57.10 | 37.70–55.10 → 37.30–57.10 |
| Warm | 100 | 18.70 → 17.80 | 19.80 → 19.20 | 20.30 → 19.70 | 18.40–19.20 → 17.30–19.00 |

Warm medians improved on 19 of 20 paired visits. With the candidate
starting, they went from 18.60 to 17.70 ms. With the baseline starting,
they went from 18.70 to 17.90 ms. Each run's first visit had its worst
first open. Treat the first-use tail as sensitive to order. The separate
expanded-state observer in the hit probe fired at 36.00 → 35.15 ms first
and 16.50 → 15.70 ms warm.

### State changes and frame callbacks

A separate alternating run completed all 560 actions per build, with zero
missed or unattempted actions. These are observed state changes in ms,
with the warm median time to the second animation callback in the last
column. The default is desktop with reduced motion. The menu gains were
consistent on desktop and emulated touch. Other warm ranges overlapped.
Callback timing does not establish faster screen presentation.

| Component | Visits × actions | First median | Warm median | Warm p95 | Warm worst | Warm range | Second callback |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Dropdown Menu | 8 × 21 | 36.60 → 35.55 | 15.50 → 14.60 | 17.30 → 15.91 | 20.60 → 20.10 | 14.95–15.75 → 13.90–14.90 | 28.90 → 28.80 |
| Dropdown Menu, touch | 5 × 7 | 38.10 → 37.70 | 18.00 → 17.00 | 19.15 → 18.26 | 19.50 → 18.30 | 17.75–18.40 → 15.60–17.45 | 32.50 → 32.50 |
| Select | 5 × 21 | 19.20 → 19.50 | 7.50 → 7.30 | 8.51 → 8.21 | 9.30 → 8.80 | 7.35–7.70 → 7.10–7.50 | 29.90 → 29.70 |
| Accordion | 5 × 21 | 3.70 → 3.50 | 0.70 → 0.80 | 0.90 → 0.90 | 1.00 → 1.00 | 0.70–0.80 → 0.70–0.80 | 29.80 → 29.70 |
| Accordion, normal motion | 6 × 7 | 5.80 → 5.80 | 2.40 → 2.25 | 3.25 → 3.13 | 3.60 → 3.40 | 2.30–2.55 → 2.25–2.35 | 30.35 → 30.10 |
| Organism Assembly | 5 × 21 | 15.80 → 15.80 | 6.70 → 6.55 | 8.41 → 8.20 | 8.80 → 8.80 | 6.55–7.05 → 6.20–6.90 | 27.50 → 27.80 |

The [upstream comparison](../tools/perf/upstream-accordion.mjs) paired
`6c947372` with `81f1bc03` for five visits of 21 actions per component,
desktop with reduced motion. Both completed 420/420 actions. The table
shows ARIADYNE / upstream in ms. Only Dropdown Menu also showed a clear
lead by the second callback.

| Component | First median | Warm median | Warm p95 | Warm worst | Warm range | Warm second callback |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Dropdown Menu | 35.20 / 46.80 | 14.50 / 28.30 | 16.00 / 31.81 | 16.50 / 36.10 | 14.30–14.60 / 27.95–28.60 | 29.00 / 37.70 |
| Select | 19.30 / 24.30 | 7.40 / 16.50 | 8.20 / 18.02 | 9.20 / 19.60 | 7.35–7.55 / 16.35–17.00 | 29.90 / 29.50 |
| Organism Assembly | 15.80 / 24.60 | 6.20 / 18.50 | 8.11 / 21.81 | 8.80 / 23.60 | 6.10–6.95 / 18.25–18.70 | 27.80 / 26.00 |
| Accordion | 3.60 / 4.50 | 0.70 / 2.70 | 0.90 / 3.30 | 1.00 / 4.00 | 0.70–0.80 / 2.70–2.80 | 29.70 / 29.60 |

### Live overlays, keyboard ownership and build reuse

The previous release (`9b73ae01`) left the panel behind when a trigger moved
without resizing. All eleven overlay call sites now pass live placement
options. An observer uses the anchor bounds already read for placement and
schedules a new measurement when the anchor moves. It uses the anchor's own
document inside an iframe. No geometry is reused across opens. Tests cover
translation, reflow, partial clipping, scrolling and changing a Popover's side
and offset without dismissing it or moving focus.

The probe opened each component by keyboard, moved its trigger 31.5 px and
closed it four times. After settling, neither component produced animation
callbacks or intersection deliveries for 750 ms. All 16 Dropdown Menu and
12 Select observers disconnected by the final close. Fully clipped anchors can
wait until re-entry. Movement of the outer iframe alone was not tested.

The Watchlist now keeps grid navigation on the viewport and names the active
row only while mounted. End on a row button previously scrolled its own row
away. ArrowDown now opens its menu without advancing the grid, and Escape
returns focus. Combobox passes names to the actual input, preserves explicit
input names and lets composed inputs use an external label.

Bundle schema 2 covers every public file. Disposable release site and gallery
copies passed intact and failed independently with missing CSS, JavaScript
or Wasm. A worktree test now isolates its seed from the outer mirror. The
unchanged release command revalidated all ten stages in 3.6 s.

### Duplicate readiness after the overlay fixes

Separate mirrors held `9b73ae01` and `6204d1a7`. All 737 gallery inputs
matched the corresponding commit. Both used rustc 1.98.0, dx 0.7.12
and Dioxus 0.7.10 without wasm-opt. The CLI reported its version mismatch.
The old schema needed its original verifier plus an independent digest of
each public file. The new verifier checked the candidate directly. Gallery
Wasm changed from `50ddbf6202e6` to `58fa1b45b3b1`, 10,275,631 → 10,266,025
bytes raw and 3,157,367 → 3,156,195 bytes with gzip -9.

A separate instrumented run counted `.v-menu__item` queries. Reusing the
owned items inside one flow update cut queries before the first successful
hit from 6 to 4 on first open and 4 to 3 warm, with both motion settings.
At 350 ms after opening, reduced-motion counts were 18 → 10 first and
16 → 9 warm. The group still queries again when seating changes the host
class or child order. No list survives into the next update.

The [readiness probe](../tools/perf/menu-readiness.mjs) ran in Chromium 159,
1280×900, light theme, reduced motion. Two alternating runs reversed the
starting build. There was no sampled compiler overlap in these 20 pairs.
Earlier runs with stalls over 500 ms or concurrent compilation are separate.
Each build hit 120/120 opens on the first callback, observed all expanded
state changes and completed 20/20 Duplicate actions. No misses or unattempted
actions. Times below are in ms, previous → current. The range covers visit
medians. The hit test can flush layout.

| Hit test | Samples per build | Median | p95 | Worst | Range |
| --- | ---: | ---: | ---: | ---: | ---: |
| First | 20 | 42.00 → 42.05 | 72.43 → 46.52 | 133.70 → 58.20 | 38.50–133.70 → 39.80–58.20 |
| Warm | 100 | 17.90 → 17.90 | 25.83 → 22.91 | 40.60 → 28.30 | 15.70–25.80 → 15.90–23.10 |

Warm medians went 18.25 → 17.80 with the baseline starting and
17.65 → 17.90 in reverse. Warm p95 also reversed direction. The combined
tail is sensitive to a few slow visits. Retain the change for fewer scans
and correct placement. There is no repeatable speedup here.

| Median since pointerdown | First | Warm |
| --- | ---: | ---: |
| Expanded state observed | 36.80 → 36.85 | 15.50 → 15.60 |
| First animation callback | 41.95 → 42.00 | 17.85 → 17.85 |
| Second animation callback | 43.55 → 43.45 | 30.50 → 30.45 |

Callbacks do not measure screen presentation. A separate normal-motion
candidate check hit 6/6 opens and completed both Duplicate actions.

The separate [upstream probe](../tools/perf/upstream-accordion.mjs) compared
Dropdown Menu against `81f1bc03` over five visits of 21 actions each, with
reduced motion. Each side completed all 105 actions per profile. These are
expanded-state timings for ARIADYNE / upstream in ms. The final column measures
the second callback after mutation from the same pointerdown.

| Profile | First median | Warm median | Warm p95 | Warm worst | Warm range | Warm second callback |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Desktop | 36.80 / 46.30 | 14.90 / 28.80 | 16.71 / 33.53 | 17.50 / 40.50 | 14.45–15.10 / 28.65–29.05 | 29.00 / 38.60 |
| Emulated touch, 390 px | 40.40 / 60.40 | 16.40 / 31.00 | 24.92 / 48.91 | 45.50 / 70.10 | 14.95–22.15 / 28.75–39.70 | 32.60 / 42.30 |

The touch run was repeated after a compiler overlapped the first attempt.
Both profiles above ran without sampled compiler activity. Touch timings
varied widely between visits and only describe this desktop emulation.

`just mirror just verify-local dropdown-menu` passed with 1,427 Rust tests,
14 feature checks, 101 tier snippets, 957 displayed examples, 58 smoke checks
and eight focused checks. The two standard ignores were the separately run
example export and the Field doctest. `just mirror just verify --profile=release`
passed 149 functional, 42 docs performance, 36 gallery and eight hydration
checks, plus 58 smoke checks each at the root and Pages path. Hosted CI,
deployed Pages and physical phones remain separate checks.

### Dropdown Menu placement before first focus

Compared `42397931` with `3b00d1c5`. A portalled Dropdown Menu can read the
live trigger and clipped viewport while hidden. For a bottom menu with
collision handling and at least as much space below as above, the available
size and transform origin can be set before the browser styles the subtree.
When there is more room above, measuring the natural menu first preserves
the flip decision. The regular pass always measures the live trigger and
panel after `showPopover()`. No previous geometry is retained.

The menu now sets up motion and locks scrolling before placement. On a page
where locking the body changes the trigger's containing block, the old panel
was 80 px too high at focus and in the first animation callback. The new
[gallery regression](../tools/perf/test/releases.gallery.mjs) verifies the gap
at focus, then resizes and moves the trigger and checks a flipped reopen.
The menu chevrons use the current expanded state from the first render.
ScrollArea starts with its built-in vertical rail enabled, removing a second
render while preserving overflow overrides and optional horizontal rails.

A warm Chromium selector trace showed two large style passes with 87,841
and 88,584 selector attempts previously and one with 88,052 after the change.
This is a diagnostic count. The separate timing runs used the
[readiness probe](../tools/perf/menu-readiness.mjs) without tracing in
Chromium 159, 1280×900, light mode. Each visit used a fresh context with
five Escape dismissals and one confirmed Duplicate action. Runs alternated
builds and reversed starting order. No compiler activity was sampled.
Times run from pointerdown to a successful hit at the center of Duplicate.

| Motion and hit test | Samples per build | Median ms | p95 ms | Worst ms | Visit median range ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Reduced, first | 20 | 40.55 → 36.70 | 43.77 → 38.74 | 54.60 → 50.90 | 37.20–54.60 → 32.90–50.90 |
| Reduced, warm | 100 | 17.90 → 14.40 | 19.61 → 15.60 | 20.00 → 16.20 | 17.30–18.50 → 13.90–14.90 |
| Normal, first | 10 | 38.45 → 35.35 | 47.17 → 44.74 | 53.20 → 50.50 | 36.20–53.20 → 33.90–50.50 |
| Normal, warm | 50 | 15.75 → 13.60 | 17.16 → 14.57 | 18.20 → 14.90 | 15.30–16.20 → 13.20–14.10 |

Warm medians improved in both orders with reduced motion (18.10 → 14.40
and 17.70 → 14.45 ms) and normal motion (15.70 → 13.60 and 15.80 → 13.60 ms).
The candidate's warm median was lower on all 30 paired visits. Each build
hit Duplicate on the first callback in 180/180 opens and completed all
30/30 actions with no missed or unattempted opens. The next table gives
median times in ms from pointerdown. The hit test can flush layout. Animation
callbacks do not measure when pixels reach the screen.

| Motion | First expanded state | Warm expanded state | Warm first callback | Warm second callback |
| --- | ---: | ---: | ---: | ---: |
| Reduced | 35.50 → 31.85 | 15.80 → 12.50 | 17.80 → 14.40 | 29.90 → 29.90 |
| Normal | 33.45 → 30.85 | 13.80 → 11.50 | 15.75 → 13.60 | 29.90 → 30.00 |

The separate mirrors matched their respective 737 inputs. Four Rust files
changed. CSS was byte-identical. Wasm `58fa1b45b3b1` → `99f63832a050`
went from 10,266,025 to 10,266,030 bytes raw and 3,156,195 to 3,156,450
gzip -9. Both builds used rustc 1.98.0, Dioxus 0.7.10 and dx 0.7.12 with
the same version warning and no separate wasm-opt.

All 18 placement comparisons matched, including scaled triggers, custom
sizing, collision boundaries and movement during opening. Light and dark
open-menu screenshots matched byte-for-byte at 1280×900 and 390×340 with
emulated touch at the smaller size. The observer probe found no new frames
or deliveries during a 750 ms settled interval for Dropdown Menu and Select.

The separate [upstream comparison](../tools/perf/upstream-accordion.mjs)
used reduced motion and alternated builds over five visits of 21 opens
per profile. Each side completed 105/105 opens on each profile. No compiler
activity was sampled. Values are ms for ARIADYNE / upstream `81f1bc03`
from pointerdown to the expanded-state mutation. The range covers visit
medians. The last column times the second callback after mutation from
the same pointerdown.

| Profile | First median | Warm median | Warm p95 | Warm worst | Warm range | Warm second callback |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Desktop | 32.30 / 48.40 | 11.60 / 28.40 | 12.80 / 32.11 | 13.10 / 34.80 | 11.20–11.70 / 28.20–28.70 | 29.00 / 37.85 |
| Emulated touch, 390 px | 34.70 / 48.50 | 13.30 / 29.25 | 14.21 / 32.31 | 14.60 / 34.60 | 12.25–13.45 / 29.15–29.40 | 32.50 / 38.60 |

Both local gates passed. `just mirror just verify-local dropdown-menu`
took 7m22s with 1,429 Rust tests, 14 native and Wasm feature checks,
101 tier snippets, 957 displayed samples, 58 smoke and eight focused checks.
The example export ran separately and passed. The Field doctest remained
ignored. `just mirror just verify --profile=release` took 9m44s with 149
functional, 42 docs performance, 37 gallery and eight hydration checks,
plus 58 smoke checks each at the site root and Pages path. Hosted CI and
Pages passed for `42397931`. The subsequent push included this runtime in
`09309f8a`.

### Skip inactive outlines and quiet icon interactions

Compared `09309f8a` with `a5d657c6`. The default Dropdown Menu requests
outlines for the panel and eight items. Their categories are disabled by
default. The [morph engine](../crates/ariadyne-ui/src/motion/browser/morph.rs)
now keeps the observers but skips queuing these hosts until a setting or
explicit request makes them eligible. For a queued rebuild, markup matching
runs before suppressing CSS transitions. Eligible hosts share the computed
style read for overflow and paint. Scroll containers remain excluded, and
the engine still samples the final background color with transitions paused.

[AnimatedIcon](../crates/ariadyne-ui/src/ui/animated_icon.rs) now uses its
existing visibility hook for motion preferences. While disabled it drops
the interaction listeners, clears pending replay and keeps observing
visibility. When motion resumes, it checks the control's current focus,
hover and disabled state. Two [gallery tests](../tools/perf/test/releases.gallery.mjs)
failed on the baseline and passed on the candidate. A click during reduced
motion no longer plays later when motion resumes. A `data-morph="none"`
item no longer temporarily overrides its transitions.

On a warm open, the nine hosts stopped writing and restoring
`transition-property` (18 writes → 0) and skipped 225 tuning and state
attribute reads. With reduced motion, listener registrations on menu items
fell from 96 to 24. Normal motion kept all 96. A separate Chromium trace
showed the candidate avoided one style pass with 12,926 selector attempts.
The largest pass still had 88,052 attempts. The timing runs below excluded
this instrumentation.

The [readiness probe](../tools/perf/menu-readiness.mjs) alternated the
release builds in Chromium 159 at 1280×900 with the light theme. A second
run reversed the starting build in each mode. Each fresh context opened
the menu six times, with five Escape dismissals and a confirmed Duplicate
action. The times below run from pointerdown to a successful hit test at
the center of Duplicate. The range covers visit medians. No compiler
activity was sampled.

| Motion and hit test | Samples per build | Median ms | p95 ms | Worst ms | Visit median range ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Reduced, first | 20 | 36.90 → 33.85 | 42.75 → 36.73 | 53.20 → 48.60 | 35.10–53.20 → 31.40–48.60 |
| Reduced, warm | 100 | 14.50 → 13.50 | 15.51 → 14.61 | 16.10 → 15.60 | 14.10–14.90 → 13.10–13.90 |
| Normal, first | 10 | 35.25 → 32.85 | 45.61 → 41.85 | 49.70 → 48.60 | 34.40–49.70 → 32.40–48.60 |
| Normal, warm | 50 | 13.90 → 13.40 | 14.66 → 14.10 | 15.00 → 14.20 | 13.50–14.00 → 13.20–14.00 |

The warm median improved in 20/20 reduced-motion pairs and 8/10 normal
pairs. Reduced-motion medians went 14.50 → 13.50 and 14.50 → 13.45 ms in
reverse. Normal motion went 13.90 → 13.40 and 13.80 → 13.40 ms. The normal
motion effect is smaller and the visit ranges overlap. Each build hit
180/180 opens on the first callback and completed 30/30 Duplicate actions.
There were no missed expanded states, failed actions or unattempted opens.

| Median ms since pointerdown | First expanded state | Warm expanded state | Warm first callback | Warm second callback |
| --- | ---: | ---: | ---: | ---: |
| Reduced | 32.30 → 31.20 | 12.55 → 12.30 | 14.40 → 13.40 | 30.10 → 30.00 |
| Normal | 30.85 → 30.60 | 11.75 → 11.60 | 13.80 → 13.30 | 30.10 → 30.00 |

The hit test can flush layout. The second callback barely changed. Neither
callback measures screen presentation. These runs measured both code
changes together and cannot isolate each one's contribution.

All 737 gallery inputs in each mirror matched the corresponding commit.
Three Rust inputs changed. CSS was byte-identical. Wasm `99f63832a050` →
`5fc798b26a7a` grew from 10,266,030 to 10,267,590 bytes raw and 3,156,450
to 3,157,316 gzip -9. Both builds used rustc 1.98.0 and dx 0.7.12 with the
same Dioxus 0.7.10 version warning and no separate wasm-opt.

All 18 placement comparisons matched. Light and dark screenshots were
byte-identical at 1280×900 and 390×340 with emulated touch at the smaller
size. Live category changes kept focus, explicit outlines restored authored
transition priority and a retuned button sampled the target color during a
two-second transition. Hover, keyboard replay, local flow settings and
touch passed. Dropdown Menu and Select had no new animation callbacks
or observer deliveries during a 750 ms settled interval.

The [pinned upstream probe](../tools/perf/upstream-accordion.mjs) used
reduced motion and five alternating visits of 21 opens per profile.
Both sides completed 105/105 opens per profile without sampled compiler
activity. Values are ms for ARIADYNE / upstream `81f1bc03`, from pointerdown
to the expanded-state mutation. The range covers visit medians. The last
column measures the second callback after mutation from the same pointerdown.

| Profile | First median | Warm median | Warm p95 | Warm worst | Warm range | Warm second callback |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Desktop | 32.10 / 47.70 | 11.50 / 28.75 | 12.51 / 32.34 | 13.30 / 39.20 | 11.30–11.60 / 28.55–28.95 | 29.10 / 38.50 |
| Emulated touch, 390 px | 33.60 / 47.00 | 13.10 / 29.50 | 14.00 / 32.52 | 14.60 / 34.90 | 12.95–13.20 / 29.10–29.75 | 32.60 / 39.00 |

All 28 focused Rust tests passed. `just mirror just verify-local dropdown-menu`
took 7m35s with 1,429 workspace tests, 14 native and Wasm feature checks,
101 tier snippets, 957 displayed samples, 58 smoke checks and eight focused
checks. The example export passed separately. The Field doctest remained
ignored. `just mirror just verify --profile=release` passed in 9m41s with
149 functional, 42 docs performance, 39 gallery and eight hydration checks,
plus 58 smoke checks each at the site root and Pages path. Hosted CI and
Pages passed for `09309f8a`. Physical phones and hosted checks for the new
runtime remain unverified.

### Share the motion reset and resolve the Command glyph

Compared `e1a995e6` with `d4c909a8` in Chromium 159 on Linux. In a fresh
browser process the median time from pointerdown to a clickable Duplicate
item fell **58.05 → 46.20 ms**. Most of that gain came from resolving the
⌘ in the shortcut on this machine. Reopening a menu has a different cost.

#### Two independent changes

* In `8a570757` the [CSS bundler](../tools/css.py) skips exact copies of
  the reduced-motion reset from 23 slot families plus the narrower Calendar
  and Multi Select resets. The upstream sidecars remain intact. The full
  and primitives bundles already apply these values to every element,
  `::before` and `::after` through the final accessibility layer. This relies
  on the published layer order and on loading primitives with higher tiers.
  A modified declaration keeps the entire rule.
* [The default text stack](../crates/ariadyne-ui/styles/tokens.css) now
  falls back to a [local face](../crates/ariadyne-ui/styles/fonts.css)
  restricted to U+2318 after all previous families. No font file was added.
  The Linux host already used DejaVu Sans for ⌘. A system that lacks it
  still uses browser fallback. A host with a different fallback choice can
  see a different glyph or width. Custom text stacks retain control.

In a separate reduced-motion trace, the largest warm style pass dropped
from 88,052 to 79,473 selector attempts with the reset change alone.
Attempts containing `[data-slot` fell from 70,834 to 62,573. Normal motion
went from 75,519 to 75,463 total. Timings below exclude selector
tracing. Splitting several unrelated `:is()` lists changed warm medians by at
most 0.10 ms in trials. Those selectors and the icon markup are unchanged.

Across 20 paired visits with five warm opens each, the reset alone brought
the reduced-motion warm median from 13.80 to 13.50 ms and p95 from 14.90 to
14.20 ms. The candidate won 16/20 visit medians. Normal motion was slightly
slower. The initial ten pairs and a separate 20-pair repeat both moved
13.50 → 13.60 ms. In the repeat p95 went 14.31 → 14.70 ms and worst went
14.80 → 17.40 ms. Both builds completed all 300 opens and 50 actions across
these three comparisons.

The first layout that included ⌘ took 21.67–24.09 ms in six diagnostic
browser launches. Substituting an ASCII character **only in the probe**
removed the fallback calls. With the real shortcut and the reset already
applied, the local face alone cut the fresh-process first hit median from
57.05 to 45.95 ms, p95 from 58.76 to 49.48 ms and worst from 58.80 to
51.50 ms. Both builds completed 20/20 opens and 10/10 Duplicate actions.
All subsequent comparisons use the original shortcut without tracing.

#### Combined release builds

The [readiness probe](../tools/perf/menu-readiness.mjs) ran in light mode
at 1280×900, alternating builds and reversing the starting build in a
second run. Fresh-process visits used `--fresh-browser --visits 5 --opens 2`
with reduced motion. The standard runs shared one process per order, used
a fresh context per visit and opened the menu six times. Each visit ended
with a confirmed Duplicate action. Times run from pointerdown to a hit at
the item's center. Ranges cover visit medians.

| Motion and hit test | Samples per build | Median ms | p95 ms | Worst ms | Visit median range ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Fresh process, first | 10 | 58.05 → 46.20 | 60.06 → 46.57 | 60.10 → 46.70 | 56.10–60.10 → 44.70–46.70 |
| Fresh process, reopen | 10 | 14.00 → 13.85 | 14.51 → 14.17 | 14.60 → 14.30 | 13.40–14.60 → 13.10–14.30 |
| Shared process, reduced, first | 20 | 39.80 → 39.15 | 50.53 → 41.24 | 58.70 → 45.80 | 38.00–58.70 → 38.30–45.80 |
| Shared process, reduced, warm | 100 | 13.90 → 13.40 | 14.81 → 14.21 | 17.40 → 15.00 | 13.60–14.40 → 13.10–14.00 |
| Shared process, normal, first | 10 | 40.50 → 39.35 | 53.03 → 43.48 | 55.50 → 46.40 | 38.50–55.50 → 38.30–46.40 |
| Shared process, normal, warm | 50 | 13.45 → 13.60 | 14.16 → 14.61 | 14.40 → 14.80 | 13.20–13.80 → 13.30–13.80 |

Fresh-process first hits improved in both orders, 58.30 → 46.20 and
57.80 → 46.20 ms. With a shared browser, first-open tails depend on
which build pays for the first glyph lookup. The warm reduced-motion
median improved in 18/20 pairs, 13.80 → 13.40 and 14.00 → 13.50 ms.
Normal motion improved in only 3/10, 13.60 → 13.50 and 13.30 → 13.60 ms.
The small normal-motion slowdown and overlapping ranges warrant a repeat
on other machines.

| Median ms from pointerdown | Expanded state | First callback | Second callback |
| --- | ---: | ---: | ---: |
| Fresh process, first | 54.45 → 42.85 | 57.95 → 46.15 | 59.90 → 47.85 |
| Fresh process, reopen | 13.10 → 12.35 | 14.00 → 13.65 | 29.40 → 30.00 |
| Shared process, reduced, first | 36.65 → 36.05 | 39.75 → 39.05 | 41.40 → 40.70 |
| Shared process, reduced, warm | 12.70 → 12.00 | 13.85 → 13.35 | 29.90 → 29.80 |
| Shared process, normal, first | 37.35 → 36.20 | 40.45 → 39.25 | 42.50 → 41.05 |
| Shared process, normal, warm | 12.00 → 11.80 | 13.40 → 13.50 | 29.95 → 30.10 |

Each build hit 200/200 opens on the first callback and completed 40/40
Duplicate actions. There were no missed expanded states or unattempted
opens. The hit test can flush layout. Neither frame callback measures
display presentation. These times exclude startup and input queue delay.

#### Pinned upstream and verification

The [upstream probe](../tools/perf/upstream-accordion.mjs) recorded 105/105
opens per build in each profile. Values are ARIADYNE / upstream `81f1bc03`
in ms from pointerdown to expanded state, with the second callback measured
from the same pointerdown. No compiler activity was sampled during timings.

| Profile | First median | Warm median | Warm p95 | Warm worst | Warm range | Warm second callback |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Desktop | 35.70 / 56.10 | 11.40 / 32.80 | 12.70 / 36.43 | 15.20 / 38.50 | 11.25–11.60 / 32.50–33.35 | 29.30 / 44.40 |
| Emulated touch, 390 px | 38.50 / 56.70 | 12.70 / 33.85 | 14.10 / 36.84 | 14.20 / 38.70 | 12.40–13.00 / 33.50–34.05 | 32.50 / 45.60 |

All 737 gallery inputs matched each corresponding commit across the three
mirrors. Only generated CSS changed among the build inputs. Release CSS
fell from 778,846 to 769,623 bytes raw and 111,874 to 111,094 gzip -9.
Wasm `5fc798b26a7a` → `e61c7af85306` stayed at 10,267,590 raw and
3,157,316 gzip -9 bytes. Both builds used Rust 1.98.0 and dx 0.7.12 with
the Dioxus 0.7.10 warning and no separate wasm-opt.

All 18 placement cases matched the pushed build. Light and dark screenshots
were identical at 1280×900 and 390×340 with touch emulation. The font-only
comparison matched in all 12 cases across those settings with the default
stack, a simulated missing local face and a custom monospace stack. No new
font requests appeared. For the reset alone, computed properties matched
on 204 elements and their pseudo-elements across nested themes and both
motion settings in full, primitives plus overlays, and minified CSS.
Across all eight gallery fixtures containing ⌘, the visible shortcut boxes
and a screenshot of the first shortcut in each matched the pushed build.

`just mirror just verify-local dropdown-menu` passed in 2m24s with
1,429 workspace tests, 14 native and Wasm feature checks, 101 tier snippets,
957 Code tab samples, 58 smoke checks and eight focused checks. The example
export passed separately. The Field doctest remains ignored.
`just mirror just verify --profile=release` passed in 5m29s with 150 docs
functional, 42 docs performance, 40 gallery and eight hydration checks,
plus 58 smoke checks each at the root and Pages path. CI and Pages passed
on `e1a995e6` and the subsequent push `8fd41040`. Physical phones and other
platforms' font choices remain unverified.

### Keyboard focus, Select registration and icon state

Compared the pushed release `8fd41040` with `803fcd3c`. The combined release
includes the Select form update and shared keyboard navigation measured
separately below.

* [Calendar](../crates/ariadyne-ui/src/ui/calendar.rs) borrows the month
  grid, formats each display month once and reuses the ISO date for the
  cell key and attribute. Focus search stops at the first eligible focused
  day. Only the previous and next targets rerender when the tab stop moves.
  When adjacent months show the same selected date, only the copy in its
  own month gets the tab stop. The
  [regression](../crates/ariadyne-ui/tests/tiers/primitives/calendar.rs)
  reproduced two tab stops for October 1 in a September–October grid.
* [Select](../crates/ariadyne-ui/src/ui/select.rs) reuses each registration
  lookup, consumes the existing sorted copy for form options, and borrows
  the options and labels when displaying them. Typeahead searches in DOM
  order and stops at the first match. It no longer constructs two extra
  lists of labels per search. A mounted item's explicit `text_value` now
  updates the trigger without a remount. The
  [live-label test](../crates/ariadyne-ui/tests/tiers/overlays/select.rs) showed “Daily” after the label changed to “Every day” before the fix.
  Registrations still search a vector and keyboard handling still sorts
  current DOM order so dynamically reordered items remain navigable.
* [Icon motion](../crates/ariadyne-ui/src/ui/icon/motion.rs) checks a
  second element for disabled state only when a label has an associated
  control. A warm opening reduced these selector calls from 17 to 9 on
  Dropdown Menu, 12 to 6 on rich Select and 9 to 5 on Menubar. The nine
  animated menu icons still register eight handlers each. Timing from the
  first to last registration in each group totaled about 0.1 ms per open,
  near timer resolution. The tracked handlers were removed on close.
  Shared event ownership would add lifecycle complexity for little
  demonstrated gain.

A native comparison of the old and new Select matching functions agreed
on 688,128 queries across disabled masks, cursor positions, repeated keys
and Unicode labels. With 1,000 synthetic options, the median of seven
300-search batches for a missing prefix fell from about 52 to 18 µs per
query. This isolates matching and the old label copies. It excludes Wasm,
DOM sorting and focus.

#### Matched gallery releases

The baseline and three intermediate releases matched all 737 tracked
gallery inputs at their respective commits. The combined release matched
all 738, including the new roving navigation module. Only Rust inputs
changed. Wasm `e61c7af85306` → `d39aa8f1a66d` went from 10,267,590 to
10,269,739 raw bytes and from 3,157,316 to 3,158,102 gzip -9. The stylesheet
was byte-identical. The builds used rustc 1.98.0 and dx 0.7.12 with the
same Dioxus 0.7.10 warning and no separate wasm-opt.

For each row below the reduced-motion probe alternated builds for five
visits, then repeated with reversed order. Each build completed 10 first
and 200 warm actions per row without misses. The range covers per-visit
warm medians. All times are ms, pushed → local. Keyboard timings run from
captured keydown to focusin. Every target was checked as the arrows
alternated between September 10 and 11 or Daily and Weekly.

| Interaction | First median | Warm median | Warm p95 | Warm worst | Warm range |
| --- | ---: | ---: | ---: | ---: | ---: |
| Calendar arrows | 3.10 → 2.30 | 1.60 → 1.35 | 2.10 → 1.805 | 2.50 → 2.30 | 1.50–1.90 → 1.20–1.55 |
| Select arrows | 1.60 → 1.75 | 0.50 → 0.50 | 0.80 → 0.80 | 0.90 → 1.00 | 0.40–0.50 → 0.45–0.70 |
| Calendar desktop | 2.80 → 2.55 | 1.80 → 1.80 | 2.20 → 2.20 | 2.40 → 3.10 | 1.70–1.90 → 1.75–1.90 |
| Calendar touch | 2.95 → 2.70 | 1.70 → 1.70 | 2.10 → 2.20 | 2.70 → 2.70 | 1.60–1.75 → 1.65–1.80 |
| Select desktop | 21.50 → 21.70 | 6.90 → 7.00 | 7.90 → 7.90 | 8.80 → 8.30 | 6.75–7.15 → 6.85–7.25 |
| Select touch | 23.05 → 23.60 | 8.20 → 8.10 | 9.40 → 9.30 | 9.90 → 10.30 | 7.90–8.40 → 8.00–8.40 |

Calendar's warm keyboard median fell 16% overall and improved in both
visit orders. The five-option Select and the pointer and emulated touch
cases showed no clear gain. The last four rows measure click to selected
day state for Calendar and pointerdown to expanded state for Select. Warm
second callback medians from those events, desktop then touch, were
26.55 → 26.70 and 27.60 → 27.90 for Calendar and
29.80 → 29.90 and 31.80 → 31.80 for Select.

#### Dropdown Menu readiness

The [readiness probe](../tools/perf/menu-readiness.mjs) alternated both
visit orders with six opens per visit, 20 visits per build with reduced
motion and 10 with normal motion. Each build hit Duplicate on the first
frame callback on 180/180 opens and completed 30/30 actions. There were
no missed states or unattempted opens. Warm medians increased by 0.10 ms
with reduced motion and 0.20 ms with normal motion. The visit ranges
overlap. There is no evidence here for a menu latency improvement.

| Pointerdown to hit, ms | First median | Warm median | Warm p95 | Warm worst | Warm range |
| --- | ---: | ---: | ---: | ---: | ---: |
| Reduced | 39.30 → 39.15 | 13.40 → 13.50 | 14.41 → 14.20 | 15.60 → 15.30 | 12.90–13.90 → 13.10–14.10 |
| Normal | 39.10 → 39.30 | 13.35 → 13.55 | 14.15 → 14.20 | 14.20 → 14.80 | 12.80–13.70 → 13.00–13.80 |

| Median ms from pointerdown | Expanded state | First callback | Second callback |
| --- | ---: | ---: | ---: |
| Reduced, first | 35.80 → 35.80 | 39.25 → 39.10 | 40.95 → 40.70 |
| Reduced, warm | 12.10 → 12.20 | 13.30 → 13.40 | 29.70 → 29.80 |
| Normal, first | 36.20 → 36.20 | 39.05 → 39.30 | 40.80 → 41.15 |
| Normal, warm | 11.90 → 11.90 | 13.30 → 13.50 | 29.80 → 30.10 |

The hit test can flush layout. The frame callbacks do not measure display
presentation. These probes exclude startup and input queue delay.

#### Pinned upstream

The [upstream probe](../tools/perf/upstream-accordion.mjs) used reduced
motion, five alternating visits and 21 actions per visit. Both builds
completed 105/105 in each row. The first five columns of measurements
use the same state changes as above. The final column is the warm second
callback from the same event. Values are ARIADYNE / upstream `81f1bc03`
in ms. No compiler activity was sampled during the comparisons.

| Component and input | First median | Warm median | Warm p95 | Warm worst | Warm range | Second callback |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Dropdown Menu, desktop | 36.60 / 56.60 | 11.40 / 33.45 | 12.51 / 37.40 | 13.20 / 38.80 | 11.25–11.50 / 33.10–33.60 | 29.30 / 45.20 |
| Dropdown Menu, touch | 38.50 / 57.40 | 12.85 / 34.05 | 14.01 / 38.70 | 14.60 / 41.60 | 12.55–12.95 / 33.75–34.50 | 32.50 / 45.80 |
| Calendar, desktop | 2.60 / 8.10 | 1.90 / 5.40 | 2.20 / 6.50 | 2.70 / 7.10 | 1.80–1.90 / 5.30–5.45 | 26.40 / 23.25 |
| Calendar, touch | 2.60 / 8.40 | 1.70 / 5.40 | 2.20 / 6.40 | 2.40 / 7.30 | 1.70–1.80 / 5.30–5.65 | 28.00 / 24.80 |
| Select, desktop | 21.20 / 28.50 | 7.05 / 18.30 | 8.00 / 19.61 | 8.60 / 20.30 | 6.90–7.15 / 18.20–18.40 | 30.05 / 30.60 |
| Select, touch | 23.40 / 32.20 | 8.30 / 19.80 | 9.40 / 22.20 | 10.10 / 23.40 | 8.10–8.60 / 19.45–20.10 | 31.80 / 31.45 |

Calendar reached the new selected state sooner. Its second callback
arrived about 3 ms later than upstream on both profiles. The probe does
not isolate how much of this gap comes from click timing within a frame.

#### Further checks

A diagnostic on the Shelf Navigation Menu opened Collections, moved to
Resources with the keyboard, resized the viewport nine times and closed
with Escape. All 25 measured indicator callbacks ran across three trials.
No pending callback was replaced, and final width and offset matched
the active trigger. Cancellation counts alone included already-fired
frames. Keep the existing scheduler.

A separate probe counted 17, 10, 26 and 9 synchronous `contains` checks
inside document-wide filtered attribute observers on one normal-motion
open of Dropdown Menu, Menubar, rich Select and Accordion respectively.
Other observers with the same options would also be counted. They do not establish
a bottleneck or justify changing the shared observer pool.

All 18 Dropdown Menu placement cases matched the baseline. Light and dark
open-menu screenshots matched at 1280×900 and 390×340 with touch emulation
on the smaller viewport. Icon hover, focus, replay, disabled state and
motion toggling passed. A diagnostic inserted labels before control
discovery to test disabled changes on both nested and explicitly linked
inputs. The [gallery tests](../tools/perf/test/releases.gallery.mjs) now
exercise Calendar navigation past a disabled day and across months, plus
Select typeahead, disabled options and focus restoration.

### Batch Select form updates

A larger form exposed quadratic work in the first opening of a named
[Select](../crates/ariadyne-ui/src/ui/select.rs). The registration
effect sorted and published a growing list of native options after each
item mounted. At 1,000 items, a diagnostic counted 499,500 calls to
`compareDocumentPosition` for the hidden field, then 999 for initial focus.
The same fixture without a field name took just the 999 focus comparisons.

`d527ee92` queues a single microtask to read the latest items for the
hidden field. It checks that the content still exists, preserves the
previous options when closed and retains live DOM ordering. A new
[browser test](../tools/perf/test/overlay_regressions.test.mjs) checks
all option values and disabled states at first focus and verifies that
the hidden field changes to Weekly after Enter closes the list.

#### Large-list experiment

These results use an isolated release gallery with a replacement Select
specimen, separate from the standard releases above. Both used the same
fixture and build settings. The Wasm served for each visit was checked
against `2940fe03afe3` for `9857049c` and `93249d7752d3` for `d527ee92`.
The form field was named `item`, with an automatic trigger label, explicit
item text, values `v0` through `vN-1`, the first selected and the third
disabled. Results exclude application startup. The counters ran separately
from the timings.

| Options | Comparisons to first focus | First median ms | First p95 ms | First worst ms |
| ---: | ---: | ---: | ---: | ---: |
| 5 | 14 → 8 | 33.25 → 33.75 | 38.19 → 35.79 | 40.80 → 36.60 |
| 100 | 5,049 → 198 | 100.25 → 85.65 | 101.40 → 90.90 | 101.40 → 94.10 |
| 1,000 | 500,499 → 1,998 | 1,703.80 → 498.60 | 1,747.14 → 504.87 | 1,750.60 → 507.80 |

| Options | Warm median ms | Warm p95 ms | Warm worst ms | Visit median range ms |
| ---: | ---: | ---: | ---: | ---: |
| 5 | 15.70 → 15.60 | 16.86 → 16.52 | 17.20 → 17.40 | 14.90–16.70 → 15.20–16.00 |
| 100 | 36.40 → 37.00 | 45.96 → 47.27 | 46.40 → 47.50 | 35.80–40.90 → 36.20–37.60 |
| 1,000 | 264.40 → 267.30 | 321.59 → 317.28 | 324.50 → 333.20 | 262.70–278.00 → 262.10–308.60 |

Each size used five paired visits then five with reversed order on a
1280×900 reduced-motion viewport. Each visit measured pointerdown to
option focus on the first open and three reopens. All 120 opens per
build and the following arrows, typeahead and Escape succeeded. Separate
interaction checks passed after a live reorder and confirmed the selected
value through `FormData`. No compiler activity was sampled.

The 1,000-item first median fell by 71% and improved in both visit orders.
Small lists and warm opens showed no reliable improvement. The 1,000-item
first open still took about half a second. This synthetic case measures
a long list mounted in full. It does not predict typical five-item latency.

### Share keyboard navigation across Tabs, Radio Group and Toggle Group

`803fcd3c` replaces three implementations of keyboard navigation with a
[shared search](../crates/ariadyne-ui/src/ui/roving.rs). The controls keep
their activation and selection rules. The search resolves the direction
before querying, takes a fresh list in DOM order, verifies the current
owner and checks candidates until it finds an enabled item in the same
group. Group entry still considers the active and remembered tab stops.
The search still queries all matching nodes and can scan to the current
item. A move near the end of a long group can cost more.

On each default three-item fixture, ArrowRight from the first item reduced
owner checks from three to two and disabled attribute checks from five or
six to two. With 100 or 1,000 candidate elements, the same move dropped
from checking every owner and up to two attributes per item to two owner
and two attribute checks. All cases used one DOM query.

The browser comparison used `d527ee92` → `803fcd3c`, five paired visits in
each order, 21 alternating arrows per visit and reduced motion. All 1,260
focus destinations per build were correct. Times in ms run from keydown
to focusin. No measurement hooks on DOM methods were active during timings.
The larger case appends plain matching buttons after the real items and
moves between the original first two controls. It measures navigation,
excluding mounting or rendering 1,000 components.

| Component, candidates | First median | Warm median | Warm p95 | Warm worst | Visit median range |
| --- | ---: | ---: | ---: | ---: | ---: |
| Tabs, 3 | 1.70 → 1.80 | 0.40 → 0.40 | 0.70 → 0.60 | 0.80 → 0.90 | 0.40–0.45 → 0.40–0.50 |
| Radio Group, 3 | 2.55 → 2.30 | 1.10 → 1.10 | 1.31 → 1.40 | 1.60 → 1.60 | 1.05–1.15 → 1.00–1.15 |
| Toggle Group, 3 | 1.55 → 1.60 | 0.50 → 0.50 | 0.70 → 0.80 | 1.30 → 1.10 | 0.45–0.55 → 0.40–0.60 |
| Tabs, 1,000 | 3.25 → 1.70 | 1.50 → 0.50 | 1.90 → 0.70 | 2.30 → 0.90 | 1.40–1.60 → 0.40–0.50 |
| Radio Group, 1,000 | 4.70 → 2.50 | 2.30 → 1.10 | 2.90 → 1.40 | 3.10 → 1.90 | 2.25–2.40 → 1.10–1.20 |
| Toggle Group, 1,000 | 3.80 → 1.65 | 1.70 → 0.50 | 2.30 → 0.90 | 3.30 → 1.10 | 1.55–1.90 → 0.40–0.80 |

All three larger cases improved in both orders. The small controls had
unchanged warm medians. A native comparison of the old and new selection
functions agreed on 5,309,280 inputs including every enabled mask through
ten items, RTL, vertical and horizontal movement, wrapping, Home, End and
Page keys. The [Tabs test](../tools/perf/test/phase92_corrections.gallery.mjs)
checks nested owners and reordered controls. Separate browser probes checked
both cases on Radio Group and Toggle Group, including selection on radio
movement and focus without selection on toggle movement.

#### Combined verification

On `803fcd3c`, `just mirror just verify-local` passed in 13m13s with
two Cargo jobs. An earlier run after the Select batching change exited
143. Its cause was unresolved. The combined rerun passed 1,433 workspace
tests, 14 feature checks, 101 snippet cases, 957 distinct Code tab samples,
58 smoke checks and eight focused tests. The workspace ignores the export
test that runs separately for Code tabs and the Field doctest.

`just mirror just verify --profile=release` passed all ten stages in
11m43s, including 150 functional docs tests, 43 docs performance tests,
43 gallery tests, eight hydration tests and 58 smoke checks each at root
and at the Pages path. The hosted CI and Pages results apply to `8fd41040`.
These local checks used Chromium, including touch emulation. Physical phones
remain untested.

### Consolidate adjacent theme scopes

`38327fac` lets a media query share an enclosing `@scope` when its rules
all have the same scope. The [generator](../tools/css.py) leaves mixed
queries, global rules, layers and containers in place. The full stylesheet
went from 499 scopes to 218 and lost 18,590 source bytes, 633 at gzip -9.
The primitive, overlay and organism bundles lost 9,567, 1,453 and 2,238
source bytes respectively. The other three tiers were unchanged.

An independent walk of generated CSS matched every ordered selector,
declaration and enclosing condition, treating one scope around a media
query as equivalent to the same scope inside it. It checked 5,687 full
bundle entries and all six tiers. The browser comparison used the verified
`803fcd3c` Wasm with the two generated stylesheets substituted at the same
URL. Full CSS, primitives and primitives plus overlays were compared at
1,280 and 390 px, light and dark, both motion settings, forced colors on and
off. The first pass sampled different phases of transitions and morphing.
With animations sampled at the same time, computed properties and both
pseudo-elements agreed for all 24,544 node pairs across Calendar, an open
Dropdown Menu and nested synthetic ThemeScope and Toast markup. The 24
reduced-motion screenshots without forced colors were byte-identical.
This comparison covers settled rendering and synthetic toast boundaries.
It does not cover the whole animation or a real toast portal.

#### Selector experiments

One instrumented warm open recorded 109,177 selector attempts, 86,577
involving `data-slot`, and 2,909 matches on both full stylesheets.
Co-qualifying selected rules with an existing class at equal specificity
dropped 499 attempts for two Select slots and 1,747 for eight slots across
Select, Accordion and Table. Neither rewrite shipped. Some renderers can
supply their own classes. An intentionally non-shippable diagnostic made
rules for 289 unrelated slot names ineligible on this fixture. It cut
attempts to 64,313 while retaining 2,909 matches. Attempt counts depend on
browser version, instrumentation and trace boundaries.

The separate reduced-motion timings alternated four stylesheets and
repeated in reverse. Each had eight first and 40 warm opens at 1,280 × 900.
All 192 opens hit Duplicate and all 32 final item clicks changed the status.
Times in ms start at pointerdown. The range covers warm visit medians.

| Readable CSS injected | First hit | Warm hit | Warm p95 | Warm worst | Range | Warm ARIA observer |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Original | 38.65 | 13.70 | 14.40 | 15.00 | 13.50–14.20 | 12.10 |
| Shared scopes | 38.25 | 13.80 | 14.30 | 14.80 | 13.50–14.20 | 12.00 |
| Eight slot types | 39.00 | 13.70 | 14.20 | 14.30 | 13.30–14.10 | 12.00 |
| Inactive-slot diagnostic | 37.20 | 13.70 | 14.61 | 14.80 | 12.90–14.30 | 11.05 |

The median successful hit was on the first callback in every variant.
Earlier observer delivery in the diagnostic did not yield a repeatable
warm hit improvement. Retain the scope change for its size saving.
These measurements do not establish presentation time.

### Reuse keyboard navigation and skip unused option sorting

`bf47d660` removes Accordion's separate ownership scan and index arithmetic.
[Accordion](../crates/ariadyne-ui/src/ui/accordion.rs) now uses the same
[roving search](../crates/ariadyne-ui/src/ui/roving.rs) as the three groups.
The search checks the current trigger's owner and the candidates it visits.
It keeps Accordion's `data-disabled="false"` rule and still queries the
live DOM. It can still walk the whole set for distant targets.

In a reduced-motion comparison of `803fcd3c` and `d3277f94`, each build
completed 420 correct moves. There were five visits per order, ten first
and 200 warm samples per row and build. The larger fixture added 1,000
plain matching buttons after the three real triggers. Arrow keys moved
between the first two real triggers. These are keydown-to-focus times in
ms. They measure a short move in a large DOM, not mounting 1,003 components.

| Candidates | First median | Warm median | Warm p95 | Warm worst | Warm visit median range |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.90 → 2.00 | 0.30 → 0.30 | 0.60 → 0.50 | 0.80 → 0.60 | 0.20–0.50 → 0.25–0.40 |
| 1,003 | 5.35 → 2.25 | 1.60 → 0.30 | 2.20 → 0.60 | 2.50 → 0.70 | 1.50–1.90 → 0.30–0.50 |

Separate counters on the first move found one list query on each side.
Owner checks fell from 1,003 to two in the large case and from three to
two on the stock fixture. Both orders gave 1.60 → 0.30 ms at scale.

The [Select](../crates/ariadyne-ui/src/ui/select.rs) key handler now sorts
only for keys that consume the order. Shift followed by Control+x made
21 option comparisons on the stock control and zero after the change.
[Gallery tests](../tools/perf/test/releases.gallery.mjs) also exercise
modified Space, nested triggers and disabled markers. In the two scratch
builds below, a synthetic Shift keydown with 1,000 real options made 999
comparisons before and zero after, twice in each case. Across 40 warm
dispatches per build the median dropped from 2.30 ms to below clock
resolution. At five options, four comparisons became zero and both warm
medians were below clock resolution. This measures synchronous dispatch
with focus retained and default behavior intact.

### Isolate selection updates in Tabs and choice groups

The shared navigation search addresses DOM traversal. A second experiment
measured how long it takes the selected state to update after focus moves.
Each trigger or option now subscribes to its own selected and current
booleans together. Item value changes remain reactive. All affected memos
can still run when the group changes. Equal results avoid rendering those
items again. There is no new group controller or change to public props.

The scratch gallery mounted 5 and 250 actual components in otherwise
identical fixtures, with single-selection Toggle Group, automatic Tabs and
horizontal Radio Group. The two builds used the original stylesheet and
the same release settings. The second build also included the independent
Select key change, tested on a different route. HTML and JS entry points
resolved to Wasm `8a7d0df85af3` and `f4111ed49b8c`. Each build completed
1,008 correct focus moves at reduced motion over four visits in each
order, with 21 alternating arrows per visit. The metrics below are in ms
from keydown to observing `aria-selected` or `aria-checked`. Each row had
eight first and 160 warm observations per build. No compilers ran during
timing.

| Real items | First median | Warm median | Warm p95 | Warm worst | Warm visit median range |
| --- | ---: | ---: | ---: | ---: | ---: |
| Tabs, 5 | 3.50 → 3.65 | 1.30 → 1.40 | 1.80 → 1.90 | 2.30 → 2.50 | 1.30–1.50 → 1.20–1.60 |
| Tabs, 250 | 8.95 → 7.15 | 5.40 → 3.90 | 6.50 → 5.30 | 7.60 → 7.50 | 5.25–5.70 → 3.75–4.75 |
| Radio Group, 5 | 6.40 → 6.20 | 3.00 → 3.00 | 3.80 → 3.60 | 4.50 → 4.40 | 2.85–3.55 → 2.85–3.05 |
| Radio Group, 250 | 12.05 → 8.55 | 7.85 → 5.50 | 9.10 → 6.50 | 10.40 → 7.90 | 7.60–8.75 → 5.40–5.80 |

Both larger selection cases improved in both orders. Toggle Group arrows
only move focus. For Enter, one activation per visit, selection medians
were 2.35 → 2.35 ms at five items and 6.25 → 4.75 at 250. The latter p95
was 6.53 → 5.63 and worst 6.60 → 5.80 over eight activations per build.
Warm arrow-to-focus medians at 250 items were 0.60 → 0.60 for Tabs,
1.30 → 1.40 for Radio Group and 0.80 → 0.70 for Toggle Group. These
measurements do not establish faster focus or cheaper mounts.

The first implementation left a stale checkmark in Color Swatch Picker
when a controlled value changed owners. The existing test reproduced it
ten times in isolation. The final version resolves the group's active
selection during the parent render, before item memos consume it. The
table uses the corrected build. The original swatch test and
[new ownership checks](../crates/ariadyne-ui/tests/tiers/primitives/roving.rs)
cover the single-render requirement. A gallery check also exercises
multiple independent toggles.

### Narrow mutation delivery for inactive motion

`d3277f94` keeps one direct observer per morph host. When a host has no
live outline, no explicit override and its category or motion is off,
the observer watches only `data-morph`. The same observer expands its
filter on activation. This keeps explicit overrides live even in shadow
trees. A shared document observer would miss those trees.

Separate instrumented gallery runs counted callbacks over three cycles.
In normal and reduced motion respectively, inactive Dropdown Menu delivery
fell from 96 and 12 callbacks to zero. Inactive Select delivery fell from
105 and 18 to zero. Active Select delivery stayed at 19 callbacks in each
profile. Table had none. The runs still allocated 27 host observers for
Dropdown Menu and 17 for Select. This saves callback work, with no claim
of a lower observer count or lower memory use.

The checked-in menu test removes and restores an override and checks the
actual SVG for a stroke width, a fill change and scrollable fallback.
Additional Button and menu checks covered 38 states per build across
both motion profiles, including live mode and category changes, edits
while inactive, reopening and unmounting.

### Prepare floating surfaces before opening the top layer

`6cba7e56` extends the Dropdown Menu change to element-anchored portals.
[Placement](../crates/ariadyne-ui/src/motion/browser/position.rs) can
publish initial size variables when collision handling is enabled, the
preferred side has at least as much padded room as its opposite, and
the empty-panel calculation keeps the side, alignment and reference.
Top and left transform origins wait for live panel dimensions. Point
anchors, including context clicks, skip the early calculation. Every
path still measures the live boxes after `showPopover()`. The other ten
hook sites now follow the root menu's ordering for surface motion and
positioning. Scroll locking and exit handling remain local to the
components that need them.

The `d3277f94` control and this build used the same CSS, toolchain and
release flags. All 738 gallery inputs in each mirror matched its Git
revision. Wasm changed from `501ac99dd302` to `93143b158b09` (+129 bytes
raw, +104 gzip -9). A separate instrumented pass counted seven wrapper
property changes after the start of `showPopover()` and before the second
frame on Menubar, Select, Combobox, Popover, Hover Card and Tooltip.
That became two on first and repeat opens. Dropdown Menu stayed at two.
The other writes happen earlier. Combobox wrapper reads in that interval
fell from three to one.

#### Time to a target that passes hit testing

Chromium at 1,280 × 900, reduced motion, four visits per order. Each
row has eight first and 48 warm observations per build in ms. The clock
starts at ArrowDown for Menubar and Select, and at pointerdown for
Combobox and Popover. Each frame checks the center of the first option,
New item or Done button. All 448 planned checks hit, with zero misses or
unattempted opens. Escape closed each panel. This measures eligibility
to receive a pointer event. It does not activate those items. The probe
can flush layout.

| Control | First median | Warm median | Warm p95 | Warm worst | Warm visit range | Warm, order A | Warm, order B |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Menubar | 41.15 → 37.45 | 15.40 → 13.00 | 16.70 → 14.03 | 17.10 → 14.60 | 14.70–15.75 → 12.50–13.25 | 15.35 → 13.10 | 15.65 → 13.00 |
| Select | 24.05 → 22.70 | 8.85 → 7.15 | 9.40 → 7.83 | 10.40 → 8.00 | 8.55–9.15 → 7.00–7.45 | 8.80 → 7.20 | 8.85 → 7.10 |
| Combobox | 35.60 → 31.60 | 14.60 → 13.20 | 15.36 → 13.96 | 19.30 → 14.10 | 14.50–14.80 → 13.00–13.35 | 14.55 → 13.15 | 14.65 → 13.20 |
| Popover | 15.95 → 15.75 | 14.50 → 14.50 | 15.26 → 15.17 | 15.40 → 15.30 | 13.90–14.80 → 14.00–14.95 | 14.55 → 14.45 | 14.50 → 14.70 |

The first three improved in both orders. Popover was flat. The following
warm medians separate observed expansion and the first two frame callbacks
from hit testing. Neither callback measures presentation.

| Control | Observed expansion ms | First callback ms | Second callback ms |
| --- | ---: | ---: | ---: |
| Menubar | 13.35 → 11.00 | 15.00 → 12.60 | 17.30 → 14.90 |
| Select | 8.20 → 6.40 | 8.60 → 6.80 | 13.00 → 12.65 |
| Combobox | 11.30 → 8.90 | 14.50 → 13.10 | 30.10 → 30.10 |
| Popover | 3.10 → 3.00 | 14.40 → 14.50 | 31.00 → 31.00 |

Geometry, focus, pointer targets, side, alignment and custom properties
matched in 40 pairs at open, after moving and resizing, and after scrolling.
The check allowed one pixel for numeric geometry and included both desktop
and emulated mobile viewports. Twelve additional Popover pairs combined
LTR and RTL, clipped same-origin frames, scaled triggers and custom
width and height constraints, then changed the content while open.
The [gallery test](../tools/perf/test/releases.gallery.mjs) moves and
widens the trigger during opening and checks the flip and live width.
Unit tests cover four sides, three alignments and both directions.
These checks sample specific layouts and settled rendering. The timing
comparison measures placement and hook ordering together.

### Share the opening focus search across menus

`04e3e9c8` gives Dropdown Menu, Context Menu and Menubar a lazy,
double-ended [owned-item iterator](../crates/ariadyne-ui/src/ui/menu_shared.rs).
A keyboard open stops at the first eligible item from the requested end.
A pointer open that focuses Menubar itself can skip the item query.
Directional navigation and typeahead still collect the full live list.
Each caller keeps its existing disabled, hidden, viewport and fallback
rules.

Compared with `6cba7e56`, on both initial and repeat keyboard opens the
stock Dropdown Menu went from seven owner checks and seven hidden reads
to one each. Menubar's first and last actions went from five owner checks
and ten disabled-attribute checks to one and two. Pointer opens went from
five and ten to zero. The other panel-focus cases already skipped these
checks. The browser can still enumerate every selector match. This is a
reduction in DOM calls at a cost of 824 raw Wasm bytes and 504 gzip bytes.

Tracking the opening action matters for focus restoration. Tests cover
the panel and both edges of Menubar, entering and leaving a Context Menu
submenu, and scrolling items into view. Separate probes inserted nested
and disabled candidates at both ends and checked the selected element
after opening.

### Combined menu and release checks

Matched `803fcd3c` against `04e3e9c8` before changing the release tools.
Both used rustc 1.98.0, dx 0.7.12, the same release flags and no additional
optimizer pass after dx. Each saved mirror matched all 738 tracked gallery
inputs in Git. The gallery Wasm went from `d39aa8f1a66d` to `bd3b459ab880`,
10,269,739 → 10,282,224 bytes raw and 3,158,102 → 3,160,420 at gzip
level 9. Packaged CSS went from 769,623 → 752,969 bytes, or 111,094 →
110,577 compressed. Combined Wasm and CSS grew 1,801 compressed bytes.

The [readiness probe](../tools/perf/menu-readiness.mjs) alternated the
builds and ran again with the starting order reversed. Per build there
were 20 first and 100 warm reduced-motion opens, then ten first and 50
warm normal-motion opens. All 180 hit Duplicate on the first frame
callback. All 30 Duplicate clicks per build produced Duplicated. There
were no missed or skipped actions. Times start at pointerdown, in ms.

| Motion | First hit median | Warm hit median | Warm p95 | Warm worst | Warm visit median range |
| --- | ---: | ---: | ---: | ---: | ---: |
| Reduced | 38.70 → 39.05 | 13.50 → 13.30 | 14.51 → 14.41 | 14.90 → 15.20 | 13.00–14.00 → 12.90–14.40 |
| Normal | 38.95 → 39.45 | 13.50 → 13.50 | 14.20 → 14.41 | 14.60 → 14.60 | 13.00–13.90 → 13.20–13.70 |

| Motion and sample | ARIA observer | First frame callback | Second frame callback |
| --- | ---: | ---: | ---: |
| Reduced, first | 35.40 → 35.50 | 38.65 → 38.95 | 40.25 → 40.60 |
| Reduced, warm | 12.00 → 11.75 | 13.40 → 13.20 | 29.80 → 29.85 |
| Normal, first | 35.85 → 36.40 | 38.85 → 39.40 | 40.70 → 41.20 |
| Normal, warm | 11.85 → 11.60 | 13.50 → 13.40 | 30.00 → 30.10 |

The small differences overlap visit variation. There is no clear Duplicate
latency gain. These probes can force layout and do not time screen
presentation. The final four reduced-motion Dropdown Menu screenshots
were byte-identical at 1,280 × 900 and 390 × 340 in light and dark themes.
Geometry and Escape checks passed, as did the 18 separate cases for edge
placement, transformed triggers and live updates.

#### Pinned upstream comparison

[Upstream probe](../tools/perf/upstream-accordion.mjs) against
`81f1bc03`, assets `b06cf201d999`. Chromium 159, reduced motion,
desktop 1,280 and emulated touch 390. Each cell shows ARIADYNE / upstream,
in ms. Both sides completed all 105 actions in each of six cases.
Dropdown Menu and Select measure pointerdown to observed expansion.
Calendar measures click to observed state. The last column is the second
frame callback after that mutation. Calendar changed state earlier but
had a later second callback. These are distinct from the Duplicate test.

| Component | First median | Warm median | Warm p95 | Warm worst | Warm visit range | Warm second callback |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| dropdown-menu | 34.70 / 58.50 | 11.10 / 33.55 | 12.00 / 37.84 | 12.80 / 41.90 | 11.00–11.15 / 33.10–34.60 | 29.10 / 45.45 |
| dropdown-menu-touch | 37.10 / 56.50 | 12.50 / 33.90 | 13.40 / 39.11 | 13.80 / 45.00 | 12.40–12.65 / 33.60–34.85 | 32.55 / 45.70 |
| calendar | 2.50 / 8.10 | 1.80 / 5.40 | 2.20 / 6.50 | 2.30 / 7.00 | 1.75–1.90 / 5.30–5.55 | 26.70 / 23.40 |
| calendar-touch | 2.70 / 8.20 | 1.70 / 5.30 | 2.30 / 6.20 | 2.50 / 6.60 | 1.65–1.70 / 5.15–5.35 | 27.80 / 24.60 |
| select | 19.80 / 28.00 | 5.80 / 18.20 | 6.80 / 20.01 | 7.60 / 21.20 | 5.75–5.85 / 18.05–18.25 | 29.90 / 30.40 |
| select-touch | 21.40 / 31.80 | 7.00 / 19.60 | 8.01 / 21.30 | 8.50 / 25.80 | 6.85–7.20 / 19.55–19.80 | 31.80 / 31.50 |

### Keep release Wasm compatible with browsers

The [release builder](../tools/docs-build.mjs) already runs Binaryen
when available. An additional packaging experiment on the combined
gallery exposed a startup failure with Binaryen 134. The previous
`-Oz --all-features` produced `33abd45916af`. Chromium 159 rejected its
compact imports before the first component mounted. A second run serving
the optimized file directly reproduced the failure. Node 26.15.1 also
returned false for `WebAssembly.validate` on those bytes. This reproduces
a local version-specific failure. It does not establish an outage on
the deployed site.

`8d6055fa` shares `-Oz` between the builder and
[consumer budgets](../tools/wasm-budget.mjs), preserving the module's
target features. On the identical `bd3b459ab880` input, all three
outputs below loaded and passed a Duplicate click, Select typeahead
and Accordion keyboard focus. Each browser response was checked against
the expected Wasm hash. Sizes use Node gzip level 9 throughout.

| Pass after dx | Wasm SHA-256 prefix | Raw bytes | Gzip bytes |
| --- | --- | ---: | ---: |
| None | `bd3b459ab880` | 10,282,224 | 3,160,420 |
| Binaryen 117 | `4725a8f9ebab` | 9,049,659 | 3,120,703 |
| Binaryen 129 | `ee2fbdc6da86` | 9,043,467 | 3,118,956 |
| Binaryen 134 | `a206b69797cc` | 9,040,054 | 3,117,315 |

The builder with `--require-wasm-opt` and Binaryen 134 rejected the
old input digest, produced the same `a206b69797cc` output and passed
all 49 gallery tests. Packing and optimization took 12.76 s. A second
build reused the verified artifact in 0.08 s. The pass saved 1,242,170
raw bytes and 43,105 compressed bytes. The comparison is for size and
compatibility, with no startup timing claim. The three minimal consumers
were checked in dry-run mode only. The local CLI still warns about
dx 0.7.12 versus Dioxus 0.7.10. CI derives its CLI version from
`Cargo.lock`. The local toolchain stayed fixed for the comparisons.

#### Duplicate readiness since the original handoff

A final comparison isolates the cumulative result from the smaller
increment above. Both sides ran without a second optimizer pass.
The preserved `30c1ca3d` gallery (`d1a22621669b`) and the final
`4fd8468c` gallery (`09442299face`) used the same toolchain, feature
selection and release profile. The local copy of the readiness probe
selected each revision's provenance reader for the two different
manifest versions. All 737 original and 738 final inputs matched Git.
The original release remained untouched. Rebuilding the optimized
candidate restored the same `7b4c7f0186a4` Wasm hash.

The same two visit orders, profiles, counts and hit criteria apply.
These are new paired timings of both binaries on the same machine.
The older 18.70 ms warm figure was recorded in a different session.
The following differences include earlier waves already pushed to main.

| Motion | First hit median | Warm hit median | Warm p95 | Warm worst | Warm visit median range |
| --- | ---: | ---: | ---: | ---: | ---: |
| Reduced | 50.50 → 38.30 | 20.50 → 13.40 | 23.20 → 14.31 | 26.20 → 15.30 | 19.20–21.80 → 13.10–14.30 |
| Normal | 48.05 → 39.65 | 17.10 → 13.60 | 19.07 → 14.46 | 23.00 → 17.60 | 16.70–18.40 → 13.30–14.20 |

| Motion and sample | ARIA observer | First frame callback | Second frame callback |
| --- | ---: | ---: | ---: |
| Reduced, first | 43.15 → 34.55 | 50.45 → 38.20 | 52.40 → 39.85 |
| Reduced, warm | 17.90 → 11.60 | 20.40 → 13.30 | 30.00 → 29.95 |
| Normal, first | 41.35 → 36.45 | 47.90 → 39.55 | 50.20 → 41.50 |
| Normal, warm | 14.50 → 11.05 | 17.05 → 13.50 | 30.20 → 30.20 |

Both builds hit Duplicate on all 180 opens in the first frame callback
and completed 30 verified clicks. There were no missed expansions,
missed hits or unattempted opens. The warm hit median fell about 35%
with reduced motion and 20% with normal motion. The second callback
was essentially unchanged. This is a gain in measured hit readiness.
The probes cannot establish when a display presented the item.

#### Final verification

The first full pass stopped on a Clippy warning about nested conditions.
`4fd8468c` combined the submenu guards. The final optimized gallery was
`7b4c7f0186a4`, 9,040,068 bytes or 3,117,314 compressed. The changed
binary went through the full release suite.

* `just mirror just verify-local` passed in 10m39s with two Cargo jobs.
  This included 1,436 workspace tests, 14 feature checks, 101 snippet
  cases, 957 distinct Code tab samples on 195 pages, 58 smoke checks and
  five Select tests. The existing export test runs separately for Code
  tabs and the Field doctest is still ignored.
* With Binaryen 134 on PATH, `just mirror just verify --profile=release`
  passed all ten stages in 15m20s. There were 151 functional docs tests,
  43 performance tests, 49 gallery tests, eight hydration tests and 58
  smoke checks each at root and under the Pages base path. No browser
  tests were skipped. All 738 inputs matched the final code revision.
* Hosted CI and Pages passed on the earlier push `8fd41040`. This local
  run used Chromium, including touch emulation. Physical phones and hosted
  checks on these newer commits remain untested.

### Large-list registration and keyboard updates

The starting revision was `314bf472`. Its hosted CI and Pages runs passed.
The baseline and candidates used the same local gallery release profile
and Chromium at 1280 × 900 with reduced motion. The scale fixtures used
real components in a separate build mirror. They replaced three gallery
routes during measurement only. Command and Combobox had ten groups of
keyed rows with one match per ten items. Command started with the query
already set. Combobox opened unfiltered before receiving an input event.
Select had one disabled item, with and without a native field name.

#### Where the work went

In a separate instrumented build, 1,000 items required 499,500 comparisons
to register and 500,500 to remove in each list. Select also compared label
keys 499,500 times. At 500 items the corresponding counts were 124,750,
125,250 and 124,750. The filter already visited each item once.

A registry-only experiment (`f6e0abef7121`) reduced median removal from
133.8 to 128.0 ms for Command and 75.1 to 68.8 ms for Combobox at 1,000
items. Command mount took 1,957 versus 1,919 ms and Combobox open took
1,009 versus 1,007 ms. Those two visits per build, in reversed order,
were enough to justify looking at the render work separately.

[Command](../crates/ariadyne-ui/src/ui/command.rs) and
[Combobox](../crates/ariadyne-ui/src/ui/combobox.rs) now share registration,
filtering and selection reconciliation. A mount keeps its numeric key when
its HTML ID changes. Item and group rendering reads filtered membership
only during a search. Item highlight and selection now use per-item memos.
Keyboard navigation uses the ID order already collected for result motion
unless the filter applied CSS ranks. No extra DOM scan runs on a keypress.

[Select](../crates/ariadyne-ui/src/ui/select.rs) keeps its live DOM sort.
Its item registry uses the same kind of stable key. Label lookup is indexed
by value. When values repeat, the last mounted item supplies the label,
navigation entry and form option. Changing a focused item's value preserves
the highlight. A named list also observes moves in the content subtree
and shares its existing queued update with registration changes.

| Instrumented work | Baseline | Candidate |
| --- | ---: | ---: |
| Command, initial renders with 1,000 items | 3,000 | 1,001 |
| Command, initial renders with a query | 4,000 | 3,001 |
| Combobox, initial renders with 1,000 items | 3,000 | 1,001 |
| Command or Combobox, renders per ArrowDown at 100 items | 100 | 2 |
| Named Select, native option visits at 1,000 items | 1,000 | 1,000 |

The candidate also rendered only two items per arrow at 1,000 items.
Select visited 1,000 labels. Tree lookups still perform key comparisons.
The counts above cover the linear scans that were removed.

#### Matched list timings

Baseline `723198102283` and candidate `79dd97fa5951` ran four times each per
case and size, alternating which went first. Each visit created a new page.
The runner verified the loaded Wasm asset. All 552 scripted actions across
144 visits reached the expected state without a page error. Compilation
and instrumentation were off. The largest sampled CPU pressure average
over ten seconds was 0.03%.

The table shows medians from baseline → candidate. The last column gives
the minimum and maximum in each build. With four visits, nearest-rank p95
equals the worst sample, so this run cannot establish tail latency. For
mount, open and search, the endpoint was the first animation callback
with the expected number of rows and active item, followed by a geometry
read that could force layout. Named Select also required the native option
count. For arrows and removal it was the first mutation observer delivery
with the changed active item or absent list. The actions were scripted.
These endpoints measure neither hardware input latency nor presentation.

| Action in ms | 100 items | 500 items | 1,000 items | 1,000-item ranges |
| --- | ---: | ---: | ---: | ---: |
| Command mount | 255.4 → 244.7 | 961.5 → 947.3 | 1904.3 → 1892.3 | 1895.5–1907.0 → 1880.5–1939.4 |
| Command with search | 189.8 → 190.8 | 717.2 → 722.3 | 1359.9 → 1357.3 | 1349.8–1438.6 → 1354.7–1362.8 |
| Combobox open | 136.3 → 132.8 | 523.7 → 505.3 | 1011.5 → 1001.0 | 1007.6–1015.8 → 995.0–1007.5 |
| Combobox search | 21.0 → 20.3 | 69.4 → 69.9 | 137.1 → 128.5 | 136.2–139.0 → 128.2–131.3 |
| Select open | 76.8 → 75.3 | 235.3 → 233.5 | 430.5 → 428.2 | 428.6–436.8 → 424.8–431.3 |
| Named Select open | 79.1 → 81.8 | 252.8 → 251.4 | 458.1 → 450.5 | 453.6–460.8 → 446.3–452.8 |
| Command ArrowDown | 4.7 → 3.4 | 11.2 → 7.8 | 20.5 → 12.7 | 20.1–20.7 → 12.3–13.0 |
| Combobox ArrowDown | 6.3 → 4.2 | 13.4 → 7.9 | 23.8 → 12.8 | 23.4–25.3 → 12.6–13.5 |
| Command removal | 11.5 → 11.8 | 58.4 → 49.8 | 127.6 → 122.9 | 126.8–130.4 → 122.6–124.0 |
| Combobox removal | 10.9 → 11.6 | 36.1 → 35.8 | 73.4 → 69.4 | 73.3–75.2 → 68.4–70.6 |
| Select removal | 7.8 → 8.1 | 16.4 → 15.3 | 28.9 → 26.8 | 28.6–29.2 → 26.2–27.2 |
| Named Select removal | 8.0 → 8.3 | 16.9 → 16.1 | 30.2 → 27.4 | 29.9–31.1 → 26.8–28.0 |

The clearest change was keyboard navigation. At 1,000 items the first
observed highlight changed 38% sooner in Command and 46% sooner in
Combobox. Removal saved 2–5 ms at 1,000 items but was slightly slower at
100 items. Mount and open changed by about 1% or less at the largest size.
Command still took close to two seconds to mount the largest list.

Two separate Chromium performance runs per build in opposite order
measured the mount or open and two extra frame callbacks. At 1,000 rows,
candidate style recalculation took 1,264–1,339 ms in Command, 642–648 ms
in Combobox and 255–269 ms in Select. Layout took 80–82, 45 and 18–19 ms
respectively. These counters can overlap script execution. They cannot
be added to the table times. Select made 999 DOM order comparisons without
a name and 1,998 with a name on each build. The new observer did not add
a third sort on initial open.

#### List verification

Separate browser probes used the same source with two additional dynamic
fixtures (`1b191aa70065`). On the baseline, changing an item ID left both
Command and Combobox pointing at the old ID. In the candidate the renamed
item resolved, a replacement took its place and Enter activated it. After
a keyed reversal, Home and End went to positions 1 and 100 instead of 10
and 91. Reordered Select options also updated their native order.

With a focused Select item still mounted and its label unchanged, changing
its value from `v0` to `v9` updated the native option. ArrowDown and ArrowUp
returned to the renamed item, Enter submitted `v9` and focus returned to
the trigger. Removing that item, adding another and focusing the first
survivor allowed ArrowDown to skip a disabled row. End and Enter submitted
the appended value. A controlled update then submitted `v1`.

The stock gallery used Binaryen 134. Wasm went from `7b4c7f0186a4`
to `f71ecad40404`, 9,040,068 to 9,037,849 bytes. Gzip -9 increased by
4,771 bytes, from 3,117,314 to 3,122,085. This includes the named Select
specimen. Both builds used dx 0.7.12 with the existing Dioxus 0.7.10
version warning.

`just mirror just verify-local` passed in 15m02s with 1,440 workspace
tests, 14 feature checks, 101 snippet cases, 957 Code tab samples on 195
pages, 58 smoke checks and five Select checks. The Code tab export runs
separately. The Field doctest remains ignored.

With Binaryen 134, `just mirror just verify --profile=release` passed
all ten stages. Both paths passed 58 smoke checks each. The run passed
151 functional docs, 43 docs performance, 52 gallery and eight hydration
tests without skips. The 738 tracked gallery inputs matched their Git
blobs for each revision. These are local Chromium results. Hosted checks
apply to `314bf472`, and physical phones remain untested.

#### Release time by stage

Compare the same ten release stages with the separate local gate left
out of the total. Build columns include packaging. Browser time sums the
remaining six stages. Stage times are rounded and exclude a few seconds
of orchestration.

| Run | Local gate | Full release | Root docs + embed | Gallery | Hydration | Pages | Browser checks |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Motion reset and glyph | 2m24s | 5m29s | 8 s | <1 s | 2 s | 8 s | 309 s |
| Earlier Rust changes at `803fcd3c` | 13m13s | 11m43s | 246 s | <1 s | 125 s | 8 s | 321 s |
| Previous combined wave | 10m39s | 15m20s | 352 s | 114 s | 117 s | 26 s | 309 s |
| List changes at `7075457d` | 15m02s | 18m24s | 407 s | 131 s | 170 s | 55 s | 339 s |

The 5m29s run spent 3.14 s and 3.47 s on the two docs build/link steps
and reused a verified gallery. This wave changed shared Rust, so the
root build recompiled the UI for both docs targets. Build/link took
186.74 s and 199.98 s, plus 8.79 s and 10.77 s for optimization and
packaging. The local and release gates ran sequentially after the
isolated performance experiments. Each experiment also had its own
build cost. A separate Cargo job was active during the final Pages
stages. The logs do not isolate the cause of every timing difference.

Against the previous combined run, builds and packaging accounted for
153 of the extra 184 seconds. Repeating the same release command with
unchanged inputs verified and reused all ten stages in 3.17 seconds.
For the next wave, keep functional probes on one shared fixture when
possible, reserve release comparisons for measured candidates and keep
the stock bundle eligible for reuse. Count experimental builds separately
from the time spent in either gate.

#### Verification pipeline

For each docs app, the root and Pages builds produced identical raw Wasm.
Using the same warm mirror, I built a separate `/pipeline-check` site on
`b5018525` and again with `3dbaf6f2`. Both runs used two Cargo jobs,
two Binaryen workers, `wasm-opt -Oz`, gzip level 9 and the release
profile. The second run started with a newly verified root. These times
exclude the root build and include the mirror sync.

| Pages work | Before | Reusing verified root Wasm |
| --- | ---: | ---: |
| Host and embed build/link | 8.41 s | 8.40 s |
| Host and embed optimization and packaging | 23.18 s | 1.88 s |
| Site assembly | 0.27 s | 0.42 s |
| **Wall time including orchestration** | **33.78 s** | **11.41 s** |

The probe site kept the same public digest (SHA-256 prefix `a4e263d9e0f9`).
The optimized host and embed kept `4c6a152135a2` and `71c23e80e473`.
The 22.37 s saving is one paired sample. Other projects were building
on the host. Use the repeated elimination of two optimizer calls as the
reproducible result. The earlier 18m24s run included shared Rust changes
and cannot serve as a baseline for this tooling-only wave.

The builder still runs dx for both base paths. A changed raw input, a
different optimizer executable even at the same version, an invalid
root bundle or `--force` requires fresh optimization. In a local replay
of the CI build step with stand-in tools, both docs jobs on `main` each
ran dx twice and the optimizer once. A fresh standalone Pages build
without root artifacts runs both optimizations as before.

The ten-stage release check took 11m16s including mirror sync. It
reused the prepared root and hydration bundles, rebuilt the gallery and
took 14.58 s to build Pages with both optimizations reused. Root and
`/ariadyne-ui` retained the same public digests (`9b33aa949282` and
`51666e6a9266`). Each passed 58 smoke checks. All 153 functional,
43 docs performance, 52 gallery and eight hydration tests passed with
zero skips. Under load the serial docs performance stage alone took
299.91 s. An unchanged `just verify --profile=release` inside the same
mirror verified and reused all ten stages in 1.34 s. Local dx 0.7.12
still warns about Dioxus 0.7.10.

**Local snippet checks.** At `e2888252`, export finished before the
five native tiers started. The Wasm check finished during the second
tier. With two Cargo jobs and warm artifacts, the old schedule took
1.61 s and 1.37 s, with the new schedule taking 1.24 s and 1.32 s
between those runs. All four runs covered the same 101 tier tests
and 957 displayed samples across 195 pages. This measures warm
scheduling only. The 84 s Wasm check in the previous edited build
is an upper bound on what overlap could have saved there.

The local gate took 2m01s in that mirror. It passed 1,440 workspace
tests, 14 feature checks, both snippet checks, 58 dev smoke checks and
five Select cases. The workspace ignores the exporter, which ran
separately, and the existing Field example. CI and Pages passed for
`b5018525`. The new pipeline changes have only been tested locally.

**Next pipeline measurement.** Repeat the comparison after equivalent
shared Rust edits with independent warm targets on an idle machine.
Measure the two branches separately and record total time before changing
the worker limits. Keep CI's separate `--all-features` coverage and measure
its job on the hosted runner before changing the snippet schedule there.

**Shared Rust recompilation wave.** Measured in isolated `git archive`
slots of `b2e0a1f0b54c876b776fe1ee614db88c2a6fdd13` (tree
`d3b2aec173984adbe8f638af7045bbdd407d0e81`, `upstream` `81f1bc03`) on an
AMD Ryzen 9 8945HS (8C/16T, 30 GiB RAM) with `rustc 1.98.0`,
`cargo 1.98.0`, `dx 0.7.12` (emitting the Dioxus `0.7.10` version
warning), `node v26.15.1`, Chromium `159.0.8154.58`,
`BOARDSTUDIO_SCCACHE_BYPASS=1`, and default `CARGO_BUILD_JOBS`
(parallel branches capped at half of available CPUs). No code changes
were landed in this wave after stopping further benchmark runs.

* **Cold setup (Slot A, empty `target/`):** `just check` took 336.61 s
  uncontended (`native-clippy` 113.26 s, `wasm-clippy` 117.76 s,
  `native-test` 163.14 s, `native-doc` 57.85 s); `just check-features`
  took 272.06 s uncontended; `ARIADYNE_WORKSPACE_EXPORT=1 just
  check-snippets` took 306.14 s (contended); `just smoke --dev desktop
  mobile reduced-motion select` took 200.90 s (contended). Cold
  `target/` reached 31.7 GiB (`debug` 23G, `wasm-check` 6.6G,
  `wasm32-unknown-unknown` 2.2G, `dev-web` 467M). Exact counts: 1,440
  workspace tests (+2 ignored: exporter and `Field` doctest), 14 feature
  checks, 101 snippet tests (`16+18+20+22+25`), 957 displayed samples
  across 195 pages, 58 smoke checks and five Select cases, zero skips.
* **Unchanged warm hits (uncontended):** `just check` took 23.44 s
  (`native-clippy` 0.48 s, `wasm-clippy` 0.47 s, `native-test` 20.31 s,
  `native-doc` 0.25 s); the 12 runnable test binaries totaled 9.62 s,
  leaving ~10 s around `Doc-tests ariadyne_ui` (`0 passed; 1 ignored`
  from `crates/ariadyne-ui/src/ui/field.rs:8`). `just check-features`
  took 1.48 s and `just check-snippets` took 1.26 s. Reversed-order
  unchanged `just verify-local` baselines took 84.15 s and 83.45 s.
* **Shared Rust edit (`button.rs` body edit, uncontended Slot A):**
  Full `just verify-local` finished in **416.55 s (6m57s)** (`user`
  683.05 s, `sys` 118.39 s, avg 1.92/16 cores = 12.0%, `target/`
  52.2 GiB; Wasm probe propagation verified in both `docs` and
  `docs-embed`):
  * `just check`: `wasm-clippy` 33.22 s alongside `native-clippy`
    34.91 s → `native-test` 53.71 s (33.58 s build + run) →
    `native-doc` 30.05 s.
  * `just check-features`: 7 native and 7 wasm32 tiers ran in parallel
    (`9.74`, `13.64`, `13.64`, `18.53`, `17.22`, `13.04`, `14.69`,
    `15.63`, `16.45`, `16.33`, `10.93`, `11.53`, `17.32`, `17.61` s in
    completion order; combined 206.30 s, ~103 s wall time). The
    interleaved stdout does not assign the final two durations between
    native and wasm32 `webgl`.
  * `ARIADYNE_WORKSPACE_EXPORT=1 just check-snippets`: export 0.36 s;
    five native `doc_snippets` tiers totaled **83.98 s** (`primitives`
    10.75 s, `core` 14.29 s, `overlays` 17.08 s, `charts` 17.34 s,
    `full` 24.52 s), completely hiding the **39.27 s** 957-sample Wasm
    check — confirming the `e2888252` overlap already eliminated the
    prior sequential Wasm wait.
  * `docs-build-dev`: 42.94 s (`docs` 30.81 s + 0.12 s, `docs-embed`
    11.56 s + 0.12 s, site pack 0.33 s); `smoke` 59.43 s (`docs-smoke`
    47.66 s + five Select cases).
* **Rejected experiments (discarded, not landed):**
  * A 2-lane native/Wasm pipeline script (`tools/verify-local.sh`) cut
    the `button.rs` `verify-local` run only from 416.55 s to 407.20 s
    (`contended=true` late in smoke; `smoke` 63.89 s, `user` 625.33 s;
    reversed run hit 496.93 s under concurrent test load). The native
    lane dominates Wasm roughly 2:1 and existing stages already overlap
    Wasm, so the added orchestration complexity did not pay for itself.
  * Setting `opt-level = 2` on `[profile.dev.build-override]` and
    `[profile.dev-web.build-override]` (combined with the rejected
    candidate above) raised cold `just check` CPU time from 1,205.29 s
    to 2,055.00 s `user` (contended) without improving warm
    `doc_snippets` (83.98 → 88.70 s) or `docs-build-dev` (42.94 →
    45.72 s).
* **Remaining limits & next targets (deferred unverified):**
  * `cold_inventory.json` recorded 28 distinct `ariadyne-ui`
    fingerprint directories across `target/` (15 native `debug`, 3
    native test, 9 `wasm-check`, 1 `dev-web`). Low average CPU
    utilization (12.0%) stems from Cargo serializing native units
    behind one `target/` lock, plus fingerprint splits from
    `dioxus/router` → `syn/fold`, standalone `doc_snippets (full)` vs
    `--workspace`, and duplicate 91.8k-LOC `organisms` vs `core` clippy
    passes.
  * Small low-risk candidates identified by inspection (not yet
    isolated/verified, intentionally left unlanded):
    `[profile.dev.package."*"] debug = 0` (~2.1 GiB smaller cold
    `target/` in the combined Slot B build: 29.6 vs 31.7 GiB),
    `test = false` on zero-test `apps/gallery` (`gallery` and
    `ssr_render` binaries), runtime `common::full_css()` for the six
    `include_str!("../../../assets/ariadyne.css")` tests, and the
    unchanged-run `Doc-tests ariadyne_ui` overhead (`0 passed;
    1 ignored`).
  * **Primary architectural next target:** split monolithic `ariadyne-ui`
    into feature-free internal subcrates behind the `ariadyne-ui` facade
    (retaining `styles.rs` and `assets/` in the facade so
    `manganis::asset!()` paths remain stable) once concurrent UI edits
    settle.

#### Next investigations

**Next runtime target** is style recalculation on large lists.
In separate selector traces for 100 items Chromium attempted 3,369,293
matches in Command, 1,524,726 in Combobox and 1,385,484 in named Select.
These traces enable expensive instrumentation and are useful for counts.
The reduced-motion selector `[data-flow-owned].v-glide *` accounted for
6,505 attempts in Command and 3,081 in Combobox. Removing it in a disposable
stylesheet allowed a custom child in the same cascade layer to retain
200 ms of transition delay and 300 ms of animation delay. Keep the
[delay reset](../crates/ariadyne-ui/styles/flow-press.css).

Measure the contribution of the default adornment subtree by comparing
the same list with its existing explicit `ItemAdornmentValue::None` option.
Compare built-in labels and custom children as well as normal and reduced
motion. Use this as an attribution experiment and preserve the public
defaults. Split initial style calculation from later invalidations before
choosing which selectors or mount writes to change.

The observer review found different requirements across components.
[Agent State](../crates/ariadyne-ui/src/ui/agent_state.rs) needs a 40 px
root margin. Table and Command observe different targets. Replacing
their constructors with a shared wrapper would still install the
observers. Measure how often
[Message Scroller](../crates/ariadyne-ui/src/ui/message_scroller.rs)
disconnects and observes every child again during streaming. Count the
hover media listeners across multiple Shape Scene and Sculpture Renderer
instances before introducing a pool.

The generated icon module contains 1,722 constants. Several sampled names
were absent from the release Wasm. Source size alone cannot establish the
transfer cost. Compare a single-icon consumer with one using the complete
catalog before changing features. Isolate the cost of the large composition,
activity and milestone templates in similarly small consumers.

Other candidates remain unmeasured.

* Count predicate calls when [DataTable](../crates/ariadyne-ui/src/ui/data_table.rs)
  updates rows with an active filter. Compare the cost of recomputing the
  active filter with the memory cost of retaining per-filter indices.
* Measure settled draw calls in [PortalField](../crates/ariadyne-ui/src/ui/portal_field.rs)
  at zero speed and zero intensity. Verify pointer easing, resize and
  restart before changing the frame loop.

### Shared behavior and build inputs

The simplification pass from `35e410fe` through `6a278081` kept the public APIs.

* Eleven surfaces use [one exit hook](../crates/ariadyne-ui/src/ui/presence.rs).
  A late callback must leave a reopened panel alone. Alert Dialog shares
  [portal settings](../crates/ariadyne-ui/src/ui/portal.rs) but coordinates its
  own backdrop and top layer. Menu panels also have a distinct non-browser exit.
* Five [live examples](../apps/docs-embed/src/examples/phase3_overlays/)
  supply their own Code tabs. The exported Rust stayed byte-identical.
  Both docs builds track that directory, including when dependency data is absent.
  Examples with configuration substitutions still generate their own snippets.
* Six root and submenu panels share [mount callbacks](../crates/ariadyne-ui/src/ui/menu_shared.rs).
  Registration still follows motion setup. Dropdown Menu and Menubar also
  share the rule that consumes the click following a handled mouse press.
* Living Shader and Portal Field use [one scheduler implementation](../crates/ariadyne-ui/src/ui/living_shader.rs)
  with independent clocks and pending frames per canvas. The gallery checks
  pause, repaint, resume, WebGL context recovery and unmount. This establishes
  behavior only. No latency or bundle-size improvement was measured.

Local checks passed with 54 dev gallery tests at `6a278081`. After a test-only
lint fix, `just check` passed at `1a1d8eed` along with 14 focused dev docs
browser tests. All five shared examples produced their expected status in
Chromium. The 58 build provenance tests include both cache invalidation paths.
Release builds, Pages, hosted CI and real phones remain separate checks.

#### Packaging and presentation decisions

Keep the seven generated CSS files available on checkout. The package list
includes all 243 CSS sources and 1,792,103 bytes of generated CSS. Ordinary
builds resolve literal [asset paths](../crates/ariadyne-ui/src/styles.rs)
and six test files include the full bundle at compile time. Packaging alone
runs too late. Revisit this only with a clean build that can generate the
assets before compilation and preserve feature selection, stylesheet order
and [cache invalidation](../tools/build-provenance.mjs).

Keep presentation branches where their interactions differ. Activity Feed
already shares `EntryContent` across three layouts. Organism Composition
shares a branch for Side Panel and Dashboard. Its chat composer, timer and
invitation each own different controls and callbacks. Milestone Path has
just two SVG path and view box pairs. None warrants a new configuration layer.

#### Activity Feed exit scans

[Activity Feed](../crates/ariadyne-ui/src/ui/activity_feed.rs) now borrows
the previous row order and both exit maps. Scene sync and the effect that
runs after exiting nodes mount share one scan. Both triggers remain because
the DOM can become ready on either pass. Empty exit maps skip the scan.

In Chromium, the Thread gallery ran through mount, Show 2 more, Undo,
immediate Reset, Undo to completion, Reset, Clear and Reset. With motion on,
reads of the list's `children` fell from 41 to 36 and calls to
`HTMLCollection.item` fell from 242 to 210. Reduced motion stayed at 22 and
136 respectively. Both run orders agreed on totals, focus and row order.
These are dev-web operation counts under load, with no latency claim.

The verified Wasm builds were `0dbb477ff9a1` (baseline) and `2d3a7a63a3f7`
(`1a6a0b49`). The [gallery regression](../tools/perf/test/releases.gallery.mjs)
passed on both. Ledger and Bursts also passed focused candidate checks
with motion on and off. A simulated hidden document exercised synchronous
exit completion. For larger feeds, measure the cost of finding insertion
positions during bulk removal before changing the ordering logic.

#### DataTable filtering and Activity Feed audit fixes

Five findings from the simplification and audit pass landed locally (`96a7c822`,
`3cee6eac`, `8508fdcb`, `d947139c`), keeping public APIs unchanged:

* **DataTable reserved `"all"` filter ID** (`96a7c822`): custom filters with
  `id == "all"` are excluded from evaluation, counts and pills; the built-in
  All pill explicitly bypasses predicates and stays the only pressed button.
  If every supplied filter collides with `"all"`, the filter bar is omitted.
* **DataTable single-pass active filter & synchronous cache** (`96a7c822`):
  `evaluate_filter_pass` captures matching indices for the first active custom
  filter during counting while keeping inactive filters count-only. Replacing
  the three `use_memo` hooks with a synchronous `TableCache` backed by
  `ReactiveContext::new_with_callback` dirty flags also eliminated a Dioxus
  0.7.10 `Memo` double-recompute triggered on `data` updates (where an async
  `spawn_isomorphic` recompute ran after a synchronous `read()`). Verified by
  SSR and reactive `VirtualDom` predicate-call assertions (`10` calls per
  filter on mount, `0` inactive calls on filter switch, `10` active calls on
  a 10-row `data` update, `0` extra calls when switching to `"all"`).
* **Activity Feed unified ISO-8601 parser** (`3cee6eac`): removed the
  `js_sys::Date::parse` branch on `wasm32` so SSR and browser share
  `parse_iso_ms` (`YYYY-MM-DD` or
  `YYYY-MM-DD[T|t| ]HH:MM[:SS[.fff]][Z|z|±HH[:MM]|±HHMM]`, omitted offset
  treated as UTC). Added ASCII-digit and internal-whitespace checks so `+05`
  and cross-offset `+05`/`Z` timestamps group identically while malformed
  offsets are rejected.
* **Activity Feed batched exit merges** (`3cee6eac`): `merge_leaving_items`
  now groups consecutive departing items and splices each run before its next
  surviving neighbor, reusing `cur_entry_map`/`cur_label_map` via `is_active`
  and removing `find_insert_pos`. Isolated native helper timings recorded in
  `target/activity-review/evidence.txt` dropped 512-entry middle-half removal
  from ~31.8–33.8 ms to ~26–29 µs (and tail/all similarly) while preserving
  exact ordering across 20,000 mixed cases.
* **Activity Feed deduplicated snapshots** (`3cee6eac`): replaced the
  three-field `SnapshotItem` struct (which duplicated row IDs) with
  `enum SnapshotItem { GroupLabel(String), Row(String) }` and empty-initialized
  `latest_*` hooks before replacing them on render.

Local verification passed:

* `just check` (generated files, `cargo fmt --check`, native and `wasm32`
  Clippy `-D warnings`, `cargo doc -D warnings`, **1,450 passed, 0 failed,
  2 ignored** across 14 test suites/doctests).
* Focused `organisms` unit/markup tests, `hook_order`, and native/`wasm32`
  Clippy on both `96a7c822` and `3cee6eac`.
* Fresh `dev-web` gallery build (`4b77507b3f79`, `32,894,987` raw bytes,
  `wasmOptApplied: false`, built in 84.29 s at `CARGO_BUILD_JOBS=1`): 2/2
  targeted [releases.gallery.mjs](../tools/perf/test/releases.gallery.mjs)
  Chromium checks (`Activity Feed` and the new `DataTable` test covering
  filters, `Clear filters` recovery, and `Pin` vs row click separation) plus
  Thread, Ledger and Bursts probes (`"2 updates"`, toggle, clear, prepend,
  reset) with both `reducedMotion: "reduce"` and `"no-preference"` and zero
  console/page errors.

Release/Pages builds (`just verify`), hosted CI, release Wasm benchmarks, and
physical-device checks remain separate unrun verifications.

#### Large-list recalc, cold-load CSS, and internal subcrate split (`8baba9fe..3ea7dba3`)

Three remaining gaps from the `a145ffb8` checkpoint were addressed incrementally on `main` without breaking public APIs, accessibility contracts, or visual parity:

* **Gap 1 — Large-list style recalculation (1,000 items):**
  * Attribution probes established that stripping 289 unrelated `[data-slot]` rules produced 0% speedup (`829.5 → 854.0 ms` Command, `623.4 → 623.9 ms` Combobox, `721.8 → 723.5 ms` Select), so `[data-slot]` selector rewrites were dropped. `contain: layout style` alone also gave 0% gain.
  * Landed four targeted changes: removed dead `--cmdk-list-height` `ResizeObserver` (`b71730ba`), skipped settled inherited `--command-results-opacity` writes (`f8b0f649`), short-circuited redundant initial `ShapeMorph` path queries and `d` rewrites (`cf315a68`), and added `content-visibility: auto; contain-intrinsic-block-size: auto <46|44|64>px` in Command, Combobox, and Select (`e24a1690`).
  * Combined 1,000-item Chromium measurements (both reduced and normal motion, `End` landing on `Item 999`/`Option 999`):
    * Command: wall `1,540 → 788.9 ms` (−48.8%), `RecalcStyle` `829.5 → 99.5 ms` (−88.0%)
    * Combobox: wall `1,003.7 → 453.7 ms` (−54.8%), `RecalcStyle` `623.4 → 87.4 ms` (−86.0%)
    * Select: wall `1,081.5 → 568.1 ms` (−47.5%), `RecalcStyle` `721.8 → 190.1 ms` (−73.7%)
* **Gap 2 — Cold startup, shared CSS, and minimal-consumer bundle weight:**
  * Minimal-consumer release DCE probes proved fat LTO already dead-strips unused icons (`primitives-icon` +19.3 KB gz9 vs `icons::ALL` +143.2 KB gz9), so icon feature-splitting was dropped.
  * Moved `DOCS_CSS` to `#[used] static` with `.with_static_head(true)`, switched `apps/docs` to `features = ["full"]` so host and `embed/index.html` share one static-head `ariadyne-*.css`, and added `--host` ordering in `tools/order_embed_css.py` (`bfa5b7a1`): docs host Wasm stayed flat (`7,204,418 → 7,189,315` raw B, +10 B gz9), cold unique stylesheets dropped `5 → 2` on `/docs/button` and `7 → 3` on embedded routes, and desktop cold CLS fell to `0.0002–0.0009`. Passed `embed_startup.test.mjs`, `embed_layout_shift.test.mjs` (65/65), and `overlay_regressions.test.mjs` (18/18).
  * Expanded `tools/wasm-budget.mjs` (`primitives-icon`, `organisms-composition`, per-file CSS, `--twiggy`) and added desktop `buffered: true` cold CLS and shared-CSS assertions (`03236a0a`).
* **Gap 3 — Compile latency (Tier 0 wins + 7 acyclic internal subcrates):**
  * Tier 0 wins: `test = false` on zero-test gallery binaries (`8baba9fe`), `OnceLock`-cached runtime `full_css()` replacing 6 `include_str!("../../../assets/ariadyne.css")` sites (`96f38913`), moved `FieldControl` doc snippet to `tests/doc_snippets.rs` with `[lib] doctest = false` (`c9d882a2`, unchanged `native-test` `16.750 → 7.966 s`), and `[profile.dev.package."*"] debug = 0` (`0dbe2d0e`).
  * Extracted seven feature-free internal tier crates behind the unchanged 233-LOC `ariadyne-ui` facade (`bb7763c5`, `81896787`, `b2c163a8`, `c83dfd9b`, `bed12f46`, `bce22113`, `8d71c611`, `2f5d50e9`): `ariadyne-foundation`, `ariadyne-primitives`, `ariadyne-organisms`, `ariadyne-overlays`, `ariadyne-effects`, `ariadyne-charts`, `ariadyne-webgl`. Added `[lib] doc = false` on the 7 internal crates (`3ea7dba3`) so `cargo doc --workspace` documents the complete inlined public API through `ariadyne-ui` once instead of eight times.
  * Matched post-split edit timings at `3ea7dba3` vs pre-split `1f230cbf` baseline (`just check` ~152 s, `just check-features` ~103 s, combined ~255 s):
    * Shared `button.rs` body edit: `just check` **111.09 s** (`wasm-clippy` 23.73 s, `native-clippy` 24.15 s, `native-test` 31.81 s, `native-doc` 53.16 s) + `just check-features` **40.28 s** (−60.9%) → **151.36 s** combined (−40.6%).
    * Leaf-tier `bar_chart.rs` body edit: `just check` **74.89 s** (`wasm-clippy` 10.61 s, `native-clippy` 10.87 s, `native-test` 18.59 s, `native-doc` 43.53 s) + `just check-features` **2.98 s** (−97.1%) → **77.87 s** combined (−69.5%).
  * Final post-split gates at `3ea7dba3`: `just check`, `just doc`, `just check-features` (14 native + wasm32 feature tiers), `build_provenance.test.mjs` (58/58), `ARIADYNE_WORKSPACE_EXPORT=1 just check-snippets` (957 Code tab samples across 195 pages + 5 snippet tiers), and `just wasm-budget --json` (5 release minimal consumers, pre-`wasm-opt`: `primitives-minimal` 327,266 gz9 Wasm / 67,571 gz9 CSS, `primitives-icon` 342,692 gz9, `core-minimal` 325,407 gz9, `organisms-composition` 551,533 gz9, `primitives-blocks-login` 386,510 gz9).
  * Unrun checks remaining open: hosted CI, Pages deployment, Playwright Firefox (patched binary not installed locally), and physical Android device run (Samsung Galaxy S24 Ultra detected on wireless ADB; deferred until requested).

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
