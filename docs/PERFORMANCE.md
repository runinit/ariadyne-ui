# Phase 9 performance investigation

**Start here** — Open the Variant dropdown on [Organism Assembly](https://runinit.github.io/ariadyne-ui/docs/organism-assembly) during the initial scattered motion. Then press Assemble and check Variant while parts gather and after they settle. Repeat on [Organism Composition](https://runinit.github.io/ariadyne-ui/docs/organism-composition). Separately open **Sort notes** on [Dropdown Menu](https://runinit.github.io/ariadyne-ui/docs/dropdown-menu). These cover the reported slow areas on the published site. The first two exercise the host's Select. The third exercises DropdownMenu inside the example.

**Goal** — First feedback within a few frames, uninterrupted input and smooth motion on modest hardware. Preserve the default Cojeev timing, intermediate poses, physical response and accessibility while eliminating unnecessary work. Faster feedback and smoother animation are separate outcomes. Shortening an animation alone cannot close this issue.

**Latest local checkpoint** — [9.2F component navigation and startup](#92f-component-navigation-and-startup). Retain faster full-guide switching and the delivery changes for local preview. [Active motion and device validation](PHASE_9.md#execution-order) are still open. See [9.2E5](#92e5-device-evidence-and-review) and the original [Firefox experiment](#firefox-component-switching) for context.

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

## Phase 9.1 reproducible baseline · 2026-12-27

**Scope** — Measurement, attribution, validation tests and baseline evidence only. Zero runtime optimizations or product/Rust/CSS changes landed here; all fixes stay in 9.2. The lab results support [9.2 experiments](#baseline-review-and-next-experiment). Validation on real devices remains open.

### Tooling, validation and artifact locations

- Developer-only runner under `tools/perf/` (`run.mjs`, `server.mjs`, `env.mjs`, `artifacts.mjs`, `analyze.mjs`, `workloads/{common,p1_assembly,p2_composition,p3_dropdowns,index}.mjs`), reusing `tools/browser.mjs` with real browser clocks (`performance.now()` + `performance.timeOrigin` per frame). Kept separate from frozen-clock `tools/parity/` and `tools/docs-smoke.mjs`.
- Validation suite (`just perf-test` / `node --test tools/perf/test/*.test.mjs`): **15/15 passing** — 8 pure-Node analyzer tests (functional failure accounting, R-7 quantiles, missing Event Timing kept `null`, rAF proxy vs Event Timing separation, gzipped trace parsing + initiator attribution + host/embed split, idle rAF detection, budget gating on SwiftShader/throttling/single engine, report rendering) and 7 live headless Chromium negative controls (missing control, broken open, broken Escape, broken focus return, injected `deliberateStyleStorm()` style/layout thrash attribution, recurring idle rAF leak vs static page, and symmetric A/B route interception).
- Stable git-ignored artifact paths under `target/perf/`:
  - `target/perf/published-snapshot/` — verbatim loopback replay cache of `https://runinit.github.io/ariadyne-ui/` + `snapshot-meta.json`
  - `target/perf/baseline-published-hwgpu-f942c42/` — primary hardware-accelerated desktop baseline (`desktop-1280`, P1–P3, 5 visits × 20 warm reps, 16 traces, 19m25s)
  - `target/perf/baseline-published-desktop-f942c42/` — default headless SwiftShader baseline (`desktop-1280`, P1–P3, 5×20, 16 traces, 19m25s)
  - `target/perf/baseline-published-cpu4x-f942c42/` — calibrated 4× CPU throttle stress (`desktop-cpu4x`, P1+P3, 5×20, 8 traces, 35m58s)
  - `target/perf/baseline-published-touch-f942c42/` — narrow touch viewports (`mobile-390-touch,mobile-320-touch`, P1–P3, 3×10, `--no-traces`, 12 idle traces still captured, 17m15s)
  - `target/perf/baseline-local-release/` — local mirror release build verification (`desktop-1280`, P1–P3, 3×10, 16 traces, 9m48s)
  - `target/perf/latest` and `target/perf/latest.json` — pointer to the most recent run

### Verified deployment provenance and asset hashes

Published URL: `https://runinit.github.io/ariadyne-ui/`. Runs 1–3 reported provenance **`verified`** via GitHub Deployments API (`deployment.id = 8889257276`, commit `f942c4293c7e5b20e9d2948632be71255d9e0c19`, `pages.yml` run `52177538570`, built with `dx 0.7.10` + `wasm-opt -Oz --all-features`). Run 4 (`touch`) conservatively reported `unknown` due to a 2 s CDN edge header mismatch (`last-modified` `22:03:52` vs `22:03:50 GMT`, `etag` `W/"6b318b48-2a1"` vs `W/"6b318b46-2a1"`) while pointing to the same deployment SHA `f942c42`.

| Source | Asset | File | Raw bytes | Gzip -9 bytes | SHA-256 |
| --- | --- | --- | ---: | ---: | --- |
| Published `f942c42` (CI `-Oz`) | `host.wasm` | `docs_bg-dxhc0bb5e138c8fcd31.wasm` | 4,145,934 | 1,571,598 (1.50 MiB) | `a5b2f48aa18c54df242c0b94a2f7582b5202a4b958e824fc51515104330db44a` |
| Published `f942c42` (CI `-Oz`) | `embed.wasm` | `docs-embed_bg-dxh82b3cd708098a5c0.wasm` | 5,775,725 | 2,151,184 (2.05 MiB) | `ca4c980d57cc66a856f711fcfde684ca3bec0b58d591b6126f4a8acaa5f26a07` |
| Local release (`9ccc483`, no `wasm-opt`) | `host.wasm` | `docs_bg-dxh38f621188395665d.wasm` | 4,320,513 | 1,568,478 (1.50 MiB) | `887405714503048e10a649f71d717a89777d51ecb4b4670260c486a60c48a0f3` |
| Local release (`9ccc483`, no `wasm-opt`) | `embed.wasm` | `docs-embed_bg-dxhbf5323d3335ff6b.wasm` | 6,033,816 | 2,150,215 (2.05 MiB) | `747a66455062a2e960fe24a39b885950e640dbcb72ab5ecc5204cc41d1f265fd` |

Note: the local machine has `dx 0.7.12` (emitting a version mismatch warning against `dioxus 0.7.10` in `Cargo.lock`) and no `wasm-opt` binary; `[profile.wasm-release]` (`opt-level = "z"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`) produced near-identical gzip-9 sizes.

### Environment and conditions tested

- Host: AMD Ryzen 9 8945HS w/ Radeon 780M Graphics (8 cores / 16 logical CPUs), 30.6 GiB RAM (`31,365.8 MiB`), Linux `7.4.0-6-cachyos`, `loadavg` `0.47–1.46` (desktop/cpu4x) and `3.03` (touch).
- Browser: Chromium `159.0.8154.58`, clean profile, 0 extensions, DPR `1`, measured refresh `59.9 Hz`, serialized runs with `--strict-idle` (zero competing build processes).
- GPU backends compared: hardware-accelerated `ANGLE (AMD, Vulkan 1.4.363 (AMD Radeon 780M Graphics (RADV PHOENIX) (0x00001900)), radv)` (`--gpu=hardware`, `hardwareAccelerated: true`) vs default headless SwiftShader (`hardwareAccelerated: false`).

### Cold loading and resource scope (`full-gallery` vs `main-only` vs `isolated`)

| Workload | Condition | Ready embeds | Total Wasm (`hwgpu` 1×) | Workload ready (`hwgpu` 1×) | Workload ready (`cpu4x` 4×) | LCP / CLS (`hwgpu` 1×) |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| P1 Assembly | `full-gallery` | 7 | 23.56 MiB | 3,189 ms | **11,832 ms** | 600 ms / 1.017 |
| P1 Assembly | `main-only` | 1 | 8.44 MiB (`-15.13 MiB`) | 1,238 ms | 4,699 ms | 588 ms / 1.016 |
| P1 Assembly | `isolated` | 0 extra | 2.56 MiB | 389 ms | 1,426 ms | 328 ms / 0.003 |
| P2 Composition | `full-gallery` | 8 | 24.75 MiB | 2,615 ms | — | 580 ms / 1.015 |
| P2 Composition | `main-only` | 1 | 8.31 MiB (`-16.44 MiB`) | 827 ms | — | 572 ms / 1.008 |
| P2 Composition | `isolated` | 0 extra | 2.38 MiB | 324 ms | — | null / 0.057 |
| P3 Dropdown Menu | `full-page` | 1 | 7.56 MiB | 682.5 ms | 2,736.5 ms | 510 ms / 1.009 |
| P3 Dropdown Menu | `isolated` | 0 extra | 1.81 MiB | 141 ms | 494 ms | null / 0.000 |

- Desktop docs host routes show CLS `1.003–1.017` (SPA mount + dynamic `ariadyne-embed-height` resize) versus `0.000–0.003` on isolated Assembly/DropdownMenu (`0.000` on narrow touch).
- Local release build (`baseline-local-release`) closely reproduces the published snapshot: P1 `23.88` vs `8.50` vs `2.63 MiB`, P2 `25.19` vs `8.38` vs `2.44 MiB`.
- `OrganismAssembly` intentionally defaults to `default_assembled: false` / `auto_assemble: false` (starts `scattered`); the runner measures initial gather by clicking **Assemble** and runs the P1 idle trace after reaching `usable`.

### P1–P3 interaction distributions, miss rates, spread and outliers

> **Measurement separation** — `eventTimingDurationMs` and `presentationDelayMs` come strictly from matched `PerformanceEventTiming` entries (`null` when omitted, never `0`; 41 entries missed on P3 `main-only` under 4× throttle). `rafCallbackProxyMs` (pointerdown → 2nd rAF after DOM observation) is tracked separately and never represents presented pixels.

| Workload | Condition | Control (scope) | Phase / motion | `hwgpu` 1× ET med / p95 / max (ms) | `hwgpu` >50 ms / >100 ms | `hwgpu` spread (Δ) | `hwgpu` usable p95 (ms) | `cpu4x` 4× ET med / p95 / max (ms) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| P1 | `full-gallery` | Variant Select (`host`) | mid-motion | 116.0 / 180.0 / 192.0 | — | 104–192 (Δ88) | 113.4 | 476.0 / 562.0 / 584.0 |
| P1 | `main-only` | Variant Select (`host`) | mid-motion | 136.0 / 166.0 / 168.0 | — | 112–168 (Δ56) | 101.4 | 448.0 / 576.0 / 616.0 |
| P1 | `full-gallery` | Variant Select (`host`) | first-input | 72.0 / 78.4 / 80.0 | — | 72–80 (Δ8) | 56.6 | 320.0 / 334.4 / 336.0 |
| P1 | `full-gallery` | Variant Select (`host`) | warm settled | 48.0 / 80.0 / 120.0 | 25.7% / 2.0% | 48–56 (Δ8) | 58.3 | 272.0 / 312.0 / 368.0 |
| P1 | `main-only` | Variant Select (`host`) | warm settled | 56.0 / 88.0 / 128.0 | 57.4% / 3.0% | 40–72 (Δ32) | 60.6 | 264.0 / 288.0 / 368.0 |
| P2 | `full-gallery` | Variant Select (`host`) | warm settled | 48.0 / 64.0 / 112.0 | 34.7% / 1.0% | 48–56 (Δ8) | 46.0 | — |
| P2 | `main-only` | Variant Select (`host`) | warm settled | 48.0 / 88.0 / 176.0 | — | 48–80 (Δ32) | 60.8 | — |
| P2/P3 | `full-gallery` / `main-only` | Background Picker (`host`) | warm settled | 24.0–32.0 / 32.0–48.0 / 72.0 | — | 24–48 | 17.4–22.9 | 104.0 / 168.0–208.0 / 272.0 |
| P3 | `full-gallery` | Variant Select (`host`) | first-input | 120.0 / 128.0 / 128.0 | — | — | 65.4 | 376.0 / 689.6 / 760.0 |
| P3 | `full-gallery` | Variant Select (`host`) | warm settled | 48.0 / **104.0** / 128.0 | 25.7% / 8.9% | — | 80.6 | 304.0 / **608.0** / 672.0 |
| P3 | `main-only` | Variant Select (`host`) | warm settled | 48.0 / **104.0** / 120.0 | — | 48–72 (Δ24) | 83.1 | 304.0 / 597.6 / **2,064.0** |
| P3 | `full-page` | Sort notes DropdownMenu (`embed`) | first-input | 56.0 / 68.4 / 72.0 | — | — | 49.4 | 212.0 / 256.0 / 256.0 |
| P3 | `full-page` | Sort notes DropdownMenu (`embed`) | warm settled | 40.0 / 56.0 / 80.0 | 10.4% / 0.0% | — | 37.3 | 140.0 / 220.0 / 376.0 |
| P3 | `isolated` | Sort notes DropdownMenu (`isolated`) | warm settled | 32.0 / 40.0 / 72.0 | 0.9% / 0.0% | — | 26.4 | 128.0 / 166.0 / 384.0 |
| P3 | `full-page` | `Review rhythm` Select (`embed`) | warm settled | 72.0 / 96.0 / 104.0 | 54.5% / 4.5% | — | 70.9 | 280.0 / 398.8 / 512.0 |
| P3 | `isolated` | `Review rhythm` Select (`isolated`) | warm settled | 72.0 / 88.0 / 96.0 | — | — | 64.1 | 280.0 / 468.0 / 544.0 |
| P3 | `full-page` | Menubar (`embed`) | warm settled | 24.0 / 43.6 / 48.0 | 0.0% / 0.0% | — | 32.4 | 112.0 / 183.2 / 192.0 |

- **Preserved outliers** — P1 `main-only` mid-motion Variant Select `232.0 ms` ET / `202.8 ms` rAF proxy (SwiftShader run); P2 `main-only` warm Variant Select `129.9 ms` usable / `129.7 ms` DOM obs (`hwgpu`); P3 `main-only` warm Variant Select **`2,064.0 ms`** ET max (`cpu4x`).
- **Local release verification** (`baseline-local-release`, `hwgpu`, 3×10) reproduced the same profile: desktop first visible response `90.8 ms` p95 (`fail`), menu usable `62.2 ms` p95 (`pass`).
- **P2 gallery scroll** (`hwgpu`, 240 frame deltas): `p50 = 16.7 ms`, `p95 = 16.7 ms`, `max = 33.3 ms`, `0` stalls `>50 ms` (`37` frames `>16.7 ms`).
- **Key A/B takeaway** — The main-only diagnostic used **15.1–16.4 MiB less aggregate Wasm linear memory capacity**. This measures capacity across frames. Resident memory and time saved before the first usable input remain unknown because the arms [waited for different numbers of frames](#baseline-review-and-next-experiment). The settled Variant menu still exceeded 50 ms at p95 in both arms. Test gallery concurrency (9.2A) and menu/morph work (9.2B/C) separately.

### Trace analysis, style-recalculation initiators and host/child split

400 ms windows after `blink.user_timing` marks on `baseline-published-hwgpu-f942c42` (reproduced identically in `baseline-local-release`):

- **Host Variant Select open**: `89–120` `UpdateLayoutTree` events (**`178.7–220.2 ms`**, up to `253.6 ms` on P2), `38–61` `Layout` events (`5.6–24.7 ms`), predominantly on host (`80–106` host vs `0–37` embed, `0` unattributed).
- **Embedded `Sort notes` open**: `70–88` `UpdateLayoutTree` (`69.6–74.7 ms`), rising to `101–142` (`130.9–132.3 ms`) on 10 same-item pointer moves and `87–147` (`81.2–106.8 ms`) on rapid reopen; in `full-page`, **`18–65`** style updates bled onto the host document while driving only the iframe.
- **Embedded `Select` (`Review rhythm`)**: `75–78` `UpdateLayoutTree` (`177.7–200.8 ms`); **Embedded `Menubar`**: `21–29` (`24.9–33.7 ms`).

Top attributed `wasm-bindgen` call-stack initiators across `hwgpu` attribution traces (`cpu4x` confirms the same top culprits):

| Initiator | Side | Reason / target | Count | Style (ms) | Layout (ms) |
| --- | --- | --- | ---: | ---: | ---: |
| `__wbg_setProperty_7aa282a8694fc8fb` | host / embed | Inline CSS style mutated (`DIV.v-listbox.v-menu.v-glide`, `DIV.v-assembly-part`, `HTML`) | 388 / 282 | 805.6 / 537.0 | 0.0 |
| `__wbg_removeProperty_6f4bb7cb64ab039a` | embed / host | Inline CSS style mutated (`BUTTON#studio-variant.v-morph-host`, `BUTTON.v-ibtn.v-morph-host`) | 120 / 155 | 421.5 / 241.8 | 0.0 |
| `__wbg_getBoundingClientRect_ae727aef4c0bb590` | embed | Forced read interleaved with writes (host Variant single open: 38 calls / 57.7 ms) | 209 | 179.5 | 23.1 |
| `__wbg_removeAttribute_ccfe4280b03351c5` | host | Attribute mutation | 13 | 112.3 | 0.0 |
| `__wbg_setAttribute_5fe717852975bc3c` | embed / host | SVG `path d` + state attributes | 487 / 121 | 83.3 / 100.7 | 87.2 / 0.0 |
| `__wbg_prepend_44cd400d41dcfa29` | embed | `Affected by :has()` on `HTML`/morph host when prepending `svg.v-morph` (`cpu4x`: 16 / 255.0 ms) | 31 | 96.1 | 0.0 |

Additional single-window forced reads: `__wbg_getPropertyValue_0ae5a48121a1aea9` (`23` host / `44.6 ms` on Variant, `24` host / `122.9 ms` on Background Picker after `HTML` style mutation), `__wbg_focus_47bc399552d77bfa` (`6` host / `48.7 ms` across `1,349` elements), `__wbg_getTotalLength_855d581e349eac6c` (`11` host / `12.5 ms`). `FunctionCall` outliers (`344.2–348.8 ms` in host JS callback `u` on `bg-picker`/`select`; `210.6–232.8 ms` on `cpu4x`) reflect minified wasm-bindgen callback frames on the host/embed main thread.

### Memory lifetime, post-settle idle RAF and functional findings

- **20 open/close cycles (P3)**: `isolated` Sort notes stayed flat (`2.16 -> 2.23 MiB` Wasm, `5.60 -> 5.51 MiB` JS heap, `93 -> 93` DOM, `1 -> 1` morph SVG); `full-page` grew host Wasm `6.75 -> 7.47 MiB` and JS heap `21.86 -> 27.95 MiB` while DOM (`1,301`) and morph SVGs (`12`) stayed constant (monitor allocation retention over longer cycles in 9.2).
- **Post-settle idle `FireAnimationFrame`**: `p2-isolated` recorded **`0` callbacks** over `5.57 s` (`hwgpu`) and `5.29 s` (`320px`), confirming stillness detection works. Host docs pages (`p1`/`p2` `main-only` and `full-gallery`) kept firing `60/s` mutating `<path d>` while idle (pointer at `(1, 1)`), `p3-isolated` fired `51/s` mutating `<path d>` after 20 cycles, and `p1-isolated` recorded `33` callbacks in the 1 s tail after reaching `usable` (`canvas.v-assembly-particles`, `section.v-organism`).
- **Desktop functional checks failed.** Both SwiftShader and `hwgpu` passed `263/263` standalone assertions, including gallery submenu nested Escape/focus return, Replay, Scatter/Assemble, all 6 choices, mid-motion interrupt, chat draft retention across scroll, and typeahead. Separate interaction checks recorded viewport shifts opening `host-background-picker` (`23/404` SwiftShader, `28/404` `hwgpu`, `10/124` local).
- **Narrow touch findings (`390×844` and `320×844`, `hwgpu`)**: `265/289` assertions passed (`24` failed) — embedded `Select` (`Review rhythm`) `"Weekly"` option positioned outside the viewport (`12/12` `full-page`; passes `isolated`), `sort-notes` `collision` at `340px` height failed to open (`12/12` `full-page`; passes `isolated`), P2 `host-variant-select` `first-input` touch tap missed open (`0/3` per arm; warm `30/30` passed), and `host-background-picker` shifted `window.scrollY`.

### Reproduction commands

```bash
# Unit + live Chromium negative controls (15 tests)
just perf-test

# Build local release bundles in short Btrfs mirror (avoids 256-byte ConstStr limit)
just mirror just docs-build
just mirror dx build --package gallery --web --release

# Primary hardware-accelerated baseline against cached/verified published snapshot
MIRROR=$(tools/mirror.sh --path)
just docs-perf --source=published --published-url=https://runinit.github.io/ariadyne-ui/ \
  --snapshot-dir=target/perf/published-snapshot \
  --gallery-dir="$MIRROR/target/dx/gallery/release/web/public" \
  --workloads=p1,p2,p3 --conditions=full-gallery,main-only,isolated \
  --profiles=desktop-1280 --visits=5 --reps=20 --gpu=hardware --strict-idle \
  --run-id=baseline-published-hwgpu-f942c42
```

### Outstanding hardware and browser gaps (9.1 validation stays open)

- Actual user browser profile, extensions, display refresh rate, GPU path and live network/cache on GitHub Pages.
- Physical lower-end mobile browser (CPU throttling cannot emulate phone GPU, memory pressure or thermal throttling).
- Second browser engine (Firefox/Gecko or WebKit/Safari; only Chromium `159.0.8154.58` is wired in Playwright here).
- `PipelineReporter` presented-pixel frame tracks for the active-motion work budget.
- Local `wasm-opt` binary absent (`dx 0.7.12` local vs CI `dx 0.7.10` + `wasm-opt -Oz`).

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

## Baseline review and next experiment

The recorded baseline is useful for finding costs, even where it fails the product budgets. Keep the original raw data and reproducer at `d8d0a46`. Two corrections matter for interpreting results.

1. **Functional failures.** The old report could show a passing budget when standalone assertions passed but interactions failed. The CLI already returned failure. Reanalysis of the stored raw results counts both sources. All five runs fail functional fidelity. The hardware desktop recorded 28 failed background-picker interactions alongside 263 passing assertions. SwiftShader recorded 23 failed interactions, 4× CPU recorded 42 and local release recorded 10. Touch recorded 24 failed assertions and 79 failed interactions. These records can refer to the same action. Triage scroll shifts, first taps, collision and option visibility with the input sequence and viewport geometry before assigning a product defect.
2. **Readiness.** In the original runner, `firstUsableControlMs` waits for the requested embed count. P1 and P2 wait for seven and eight frames respectively in the full gallery and one in main-only. The table measures different readiness barriers. The memory difference is actionable. Remeasure the primary control directly before claiming an improvement to first interaction.

### 9.2A entry and exit

- First add a versioned primary-control measurement shared by all arms. Verify the correct live control is enabled and actionable, then confirm its response. Fail closed on timeout. Record initialized frames and memory at a consistent point before scrolling. Keep all-examples-ready as a separate post-scroll check. Retain negative controls for an absent main demo and a broken companion. Update P1, P2 and P3 readiness callers together.
- Run the corrected harness on unchanged source and the candidate with identical toolchain, release flags, hardware, browser, viewport and load. Keep the eager control, intercepted main-only diagnostic and real deferred candidate distinct. Use new run IDs. Save traces and compare first input, startup, memory and frame counts separately. Keep previous failures visible.
- Defer only offscreen comparison demos. Exercise scroll, keyboard reachability, settings updates before load, return visits, focused inputs, draft retention, reserved layout and teardown. Verify all variants eventually work and no extra Wasm instances initialize before approach. Roll back any lost action, layout regression or new failure.
- Evaluate menu latency separately in 9.2B. Warm P3 Variant p95 was 104 ms in both gallery conditions. Preserve the touch and desktop failures as explicit regression cases. A resource win alone cannot close the menu issue. Keep [device validation](#outstanding-hardware-and-browser-gaps-91-validation-stays-open) open until paired evidence is available.

## Phase 9.2A · Matched readiness baseline, failure triage and deferred companion gallery · 2026-12-27

**Scope & revisions** — Phase 9.2A ran on `phase-9-1-performance-baseline` in two independently reversible commits, leaving `crates/` untouched and keeping the original 9.1 snapshot/baselines at `d8d0a46` and `2ab804e` intact:

- `6cb0322` — **Readiness & analyzer v2.0** (`tools/perf/` only, zero product edits): shared `waitForPrimaryControlReady` barrier across `full-gallery`, `main-only`, `isolated`, and `isolated-gallery` (never waits for `compact=true` companion iframes; verifies enabled/actionable/responding; fails closed on timeout), consistent pre-scroll memory/frame snapshot, separate `verifyPostScrollCompanions` post-scroll verification (`settingsBeforeLoad`, `keyboardActivate`, `returnVisitRetained`, `clsAfterScroll`), `compareRuns`, and 4 new live Chromium negative/positive controls (`just perf-test`: **23/23 passing**).
- `79a6f61` — **9.2A deferred companion gallery** (`apps/docs/` + scroll-into-view updates in `tools/docs-smoke.mjs`; **rollback revision: `6cb0322`**): pure Rust/Dioxus + `web-sys` `IntersectionObserver` (`rootMargin: 80px 0px`, `threshold: 0.01`) gated on `PrimaryEmbedReady`, deferring only `compact == true` comparison cards while keeping the primary preview eager, reserving measured heights, coalescing/replaying latest `(query, mode)` on ready, retaining mounted iframes across return visits, and providing keyboard-focusable `.docs-embed-activate` fallback buttons and hash activation. Verified `docs-smoke.mjs` **40/40 PASS** (0 errors), `cargo test -p docs` **7/7**, `just perf-test` **23/23**, and `just mirror just check` exit 0.

### Empirical triage of the 4 baseline functional failures (unchanged product code)

All 4 failures were reproduced directly in Chromium before editing product code; none were hidden or suppressed in 9.2A and all remain open for Phase 9.2B:

1. **`host-background-picker` `scrollY` shift** (desktop & mobile; U1: 26/26 failure records, C1: 24/24, U2: 38, C2: 45): opening `.docs-bg-popover` calls `focus_first_or_self(&content)` in [popover.rs](../crates/ariadyne-ui/src/ui/popover.rs) / [overlay.rs](../crates/ariadyne-ui/src/motion/browser/overlay.rs) without `preventScroll: true`. Combined with `html { scroll-behavior: smooth }` in [docs.css](../apps/docs/assets/docs.css), focusing the popover smoothly scrolls the page across frames (`0 -> 2 -> 12 -> 35 -> 86 -> 165 -> 224 -> 262 -> 288 -> 369` desktop; `0 -> 151 -> 426` mobile) during and after dismissal.
2. **Narrow touch P2 `host-variant-select` `first-input` miss** (`0/3` per arm in U2 & C2; warm `30/30` pass): in [select.rs](../crates/ariadyne-ui/src/ui/select.rs), `SelectTrigger`'s mouse `pointerdown` sets `handled_pointer_down = true` and opens the menu under `body { pointer-events: none }`, which swallows the trailing `click` event and leaves `handled_pointer_down` stuck `true`. The very next touch `tap()` returns early without opening and clears the flag.
3. **Narrow touch P3 `full-page` `embed-rhythm-select` `"Weekly"` outside viewport** (`12/12` in U2 & C2; passes `isolated`): mobile iframe geometry places `iframeRect` at `y = 707.6..1067.6 px` at `hostScrollY = 0` inside the `844 px` host viewport; the `"Weekly"` option sits at `894.5..938.5 px` in host coordinates where the child iframe's `position: fixed` listbox cannot scroll the host document.
4. **Narrow touch P3 `full-page` `sort-notes` `collision` at `340 px` height** (`12/12` in U2 & C2; passes `isolated`): in [dropdown_menu.rs](../crates/ariadyne-ui/src/ui/dropdown_menu.rs), `DropdownMenuTrigger`'s `on_pointer_down` does not filter `pointer_type == "mouse"`, so touch `pointerdown` opens the menu immediately under the finger (`1972 -> 1998 ms`) and the synthetic `click` 7 ms later (`2005 ms`) hits `dropdown-menu-item` and closes it. On 2/6 `320 px` attempts in U2, `hostScrollY` shifted `712 -> 564` leaving `iframeRectInHost.top = -32.2 px` and focus outside the iframe so `Escape` missed, causing 2 downstream `rejected-run` timeouts (`0` rejected runs in C2).

### Matched environment and local release asset hashes

- Host: AMD Ryzen 9 8945HS w/ Radeon 780M Graphics (16 logical CPUs), 30.6 GiB RAM, `ANGLE (AMD, Vulkan 1.4.363 (AMD Radeon 780M Graphics (RADV PHOENIX) (0x00001900)), radv)`, `hardwareAccelerated: true`, DPR `1`, `59.9 Hz`, `1x` CPU, Chromium `159.0.8154.58`, `dx 0.7.12`, no `wasm-opt`.
- Serialized runs with `--strict-idle`, identical seed (`20261227`), zero competing build processes.
- Artifact paths under `target/perf/`: `baseline-92-unchanged-hwgpu` (U1, 5×20, 16 traces, 19m00s), `baseline-92-unchanged-touch` (U2, 3×10, 12 idle traces, 18m50s), `candidate-92a-deferred-hwgpu` (C1, 5×20, 16 traces, 18m52s), `candidate-92a-deferred-touch` (C2, 3×10, 12 idle traces, 17m46s).

| Revision | Asset | File | Raw bytes | Gzip -9 bytes | SHA-256 |
| --- | --- | --- | ---: | ---: | --- |
| Unchanged (`6cb0322`) | `host.wasm` | `docs_bg-dxh38f621188395665d.wasm` | 4,320,513 | 1,568,478 | `887405714503048e10a649f71d717a89777d51ecb4b4670260c486a60c48a0f3` |
| Unchanged (`6cb0322`) | `embed.wasm` | `docs-embed_bg-dxhbf5323d3335ff6b.wasm` | 6,033,816 | 2,150,215 | `747a66455062a2e960fe24a39b885950e640dbcb72ab5ecc5204cc41d1f265fd` |
| Deferred 9.2A (`79a6f61`) | `host.wasm` | `docs_bg-dxh9e78521321add226.wasm` | 4,338,855 | 1,575,368 | `d5090a19ec01c446a53275108596d0f0f4eea778211b2d1ca9e551da41ef0c4f` |
| Deferred 9.2A (`79a6f61`) | `embed.wasm` | `docs-embed_bg-dxhbf5323d3335ff6b.wasm` | 6,033,816 | 2,150,215 | `747a66455062a2e960fe24a39b885950e640dbcb72ab5ecc5204cc41d1f265fd` |

Host delta: `+18,342` raw bytes (`+6,890` gzip-9 bytes); embed delta: `0` bytes. Both remain above the provisional 1.5 / 2.0 MiB delivery thresholds (tracked separately from concurrency).

### Paired results: unchanged eager (U1/U2) vs deferred 9.2A (C1/C2) vs diagnostic `main-only`

| Workload / Profile | Condition | Primary ready U → C (ms) | Pre-scroll embeds U → C | Deferred cards U → C | Pre-scroll Wasm U → C (Δ) | Pre-scroll CLS U → C | Post-scroll CLS (C) | Companion check (C) |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| P1 `desktop-1280` | `full-gallery` | 2,651.0 → **1,012.0** (`-1,639`) | 7 → **1** | 0 → 6 | 23.94 → **8.63 MiB** (`-15.31 MiB`) | 1.016 → 1.003 (`-0.013`) | 1.015 | 6/6, settings=yes, kb=yes, return=yes |
| P1 `desktop-1280` | `main-only` | 1,037.0 → 1,003.0 (`-34`) | 1 → 1 | 0 → 6 | 8.50 → 8.56 MiB (`+64 KiB`) | 1.011 → 1.004 | — | 0/6 (intercepted) |
| P2 `desktop-1280` | `full-gallery` | 2,838.0 → **2,059.0** (`-779`) | 8 → **1** | 0 → 7 | 25.19 → **8.50 MiB** (`-16.69 MiB`) | 1.014 → 1.005 (`-0.009`) | 1.008 | 7/7, return=yes |
| P2 `desktop-1280` | `main-only` | 2,107.0 → 2,076.0 (`-31`) | 1 → 1 | 0 → 7 | 8.38 → 8.50 MiB (`+128 KiB`) | 1.009 → 1.003 | — | 0/7 (intercepted) |
| P1 `mobile-390-touch` | `full-gallery` | 2,532.0 → **884.0** (`-1,648`) | 7 → **1** | 0 → 6 | 23.94 → **8.56 MiB** (`-15.38 MiB`) | 0.000 → 0.000 | **0.176** | 6/6, settings=yes, kb=yes, return=yes |
| P1 `mobile-320-touch` | `full-gallery` | 2,486.0 → **868.0** (`-1,618`) | 7 → **1** | 0 → 6 | 23.88 → **8.56 MiB** (`-15.32 MiB`) | 0.000 → 0.000 | **0.180** | 6/6, settings=yes, kb=yes, return=yes |
| P2 `mobile-390-touch` | `full-gallery` | 2,764.0 → **2,156.0** (`-608`) | 8 → **1** | 0 → 7 | 25.25 → **8.44 MiB** (`-16.81 MiB`) | 0.000 → 0.000 | **0.324** | 7/7, return=yes |
| P2 `mobile-320-touch` | `full-gallery` | 2,705.0 → **918.0** (`-1,787`) | 8 → **1** | 0 → 7 | 25.25 → **8.44 MiB** (`-16.81 MiB`) | 0.000 → 0.000 | **0.329** | 7/7, return=yes |

- **`Resource scope` flipped `fail` → `pass`** in both C1 (10/10 companion checks, 0 broken) and C2 (12/12, 0 broken). Primary control readiness on `full-gallery` now matches diagnostic `main-only` (`1,012` vs `1,003 ms` P1 desktop; `2,059` vs `2,076 ms` P2 desktop; `2,156` vs `2,157 ms` P2 390px, where `OrganismComposition`'s Follow reveal introduces a bimodal ~1.2 s step across both arms).
- **Disclosed post-scroll CLS trade-off (narrow touch):** pre-scroll CLS stayed `0.000` on touch and improved `-0.009` to `-0.013` on desktop, but **post-scroll** CLS on mobile touch rose from `0.000` (eagerly resized before scroll) to `0.176–0.180` (P1) and `0.324–0.329` (P2) when compact placeholders resized to narrower wrapped embed heights after mounting (`ariadyne-embed-height`). Tightening per-variant/viewport height reservation can remove that shift in a follow-up.
- **Unchanged non-gallery metrics (Phase 9.2B targets):**
  - Warm Event Timing p95 still fails the 50 ms budget on desktop (`C1`: `94.8 ms` on `embed-rhythm-select`, `48–56 ms` on `host-variant-select`, `120.0 ms` max outliers on P2 Variant; `C2`: `96.0 ms`).
  - Trace initiators in C1 remain unchanged (`__wbg_setProperty`: 399 host / `725.6 ms` + 323 embed / `648.6 ms`; `__wbg_removeProperty`: 148 embed / `498.4 ms` + 163 host / `210.5 ms`; `appendChildren`: `260.9 ms`; `__wbg_getBoundingClientRect`: 183 embed / `163.9 ms` style + `21.6 ms` layout; `__wbg_prepend` `:has()`: 36 / `114.0 ms`).
  - Post-settle idle `FireAnimationFrame` loops remain (`C1`: `0/9` clean — 60/s host, 51/s isolated P3, 33/s isolated P1, 14 in isolated P2; `C2`: `1/12` clean).
  - Functional fidelity remains `fail` strictly due to the 4 triaged baseline bugs (`C1`: `369/369` assertions, `24` failure records, `0` errors/rejected runs; `C2`: `391/415` assertions, `105` failure records, `0` errors/rejected runs — vs U1 `26` and U2 `99` with `2` rejected runs).
  - All [9.1 external validation gaps](#outstanding-hardware-and-browser-gaps-91-validation-stays-open) (real user browser/network, physical lower-end mobile, second browser engine, `PipelineReporter` tracks, local `wasm-opt`) remain open.
- **Verdict:** **Keep `79a6f61`** (2.5–2.8× faster primary readiness on P1/P2 touch & desktop, `-15.3` to `-16.8 MiB` pre-scroll Wasm capacity, zero lost actions or broken companions, zero new functional failures; rollback SHA `6cb0322`). Proceed to Phase 9.2B for menu latency, idle rAF, and the 4 triaged overlay bugs.

## Independent docs-embed startup fix (D14 static head stylesheet) · 2026-12-27

**Scope & revisions** — Isolated docs-only startup change kept separate from Phase 9.2B overlay/menu/idle work:

- `7771c89` — **docs-embed static `<head>` stylesheet per D14** (**rollback SHA: `afae41d`**): switched `EMBED_CSS` in [apps/docs-embed/src/main.rs](../apps/docs-embed/src/main.rs) to `with_static_head(true)` (removing dynamic runtime `<link>` injection) and added [tools/order_embed_css.py](../tools/order_embed_css.py) to `justfile` (`just docs-build`) and `.github/workflows/pages.yml` so generated `/embed/index.html` links `ariadyne-*.css` strictly before `embed-*.css` with zero duplicate links.
- `a18a6ff` — **Embed startup & Follow stability check** (`tools/perf/test/embed_startup.test.mjs`): verifies static `<head>` stylesheet order, single link, zero `Follow` re-disable or width jump across initial mount, base-path safety, motion, focus, and reduced motion.

### Asset hashes (local release, `dx 0.7.12`, no `wasm-opt`)

| Revision | Asset | Raw bytes | Gzip -9 bytes | SHA-256 |
| --- | --- | ---: | ---: | --- |
| Before (`afae41d`, `baseline-92-embed-css-before-*`) | `host.wasm` | 4,347,668 | 1,578,105 | `ef7cc1f9142665f8ea1dd220e3ad384006f03b0a5207354eb66872fc93d54b8a` |
| Before (`afae41d`, `baseline-92-embed-css-before-*`) | `embed.wasm` | 6,046,254 | 2,154,226 | `372756218a60e752549435d4c5257c6262eac9482121f843f607c43b6b13f383` |
| After (`7771c89`, `candidate-92-embed-css-after-*`) | `host.wasm` | 4,347,668 | 1,578,105 | `ef7cc1f9142665f8ea1dd220e3ad384006f03b0a5207354eb66872fc93d54b8a` |
| After (`7771c89`, `candidate-92-embed-css-after-*`) | `embed.wasm` | 6,046,011 (`-243`) | 2,154,156 (`-70`) | `84a8c8f6d69ea9f7ab33552e1f6b20977722e1e696b810445574090e313255e1` |

### Paired P2 Organism Composition primary readiness

| Profile | Condition | Primary ready before → after (ms) | Δ (ms) | Post-scroll CLS before → after |
| --- | --- | --- | ---: | --- |
| `desktop-1280` | `full-gallery` | 2,107.0 → **1,049.0** | `-1,058.0` | 1.012 → 1.012 |
| `desktop-1280` | `isolated` | 1,439.0 → **335.0** | `-1,104.0` | — |
| `mobile-390-touch` | `full-gallery` | 2,154.0 → **894.0** | `-1,260.0` | 0.322 → 0.356 (`+0.034`) |
| `mobile-390-touch` | `isolated` | 1,722.0 → **333.0** | `-1,389.0` | — |
| `mobile-320-touch` | `full-gallery` | 943.0 → **868.0** | `-75.0` | 0.303 → 0.351 (`+0.047`) |
| `mobile-320-touch` | `isolated` | 1,570.0 → **336.0** | `-1,234.0` | — |

The mobile post-scroll CLS delta (`+0.034` / `+0.047`) is disclosed and remains separate from height-reservation work.

- **Verdict:** **Keep `7771c89`** (eliminates late embed width shift and the ~1.1–1.3 s `Follow` re-disable gap; cuts P2 primary readiness by `1.06–1.39 s` on desktop/`390px` and isolated views; rollback SHA `afae41d`).

## Phase 9.2B · Overlay bug fixes, menu style-recalc elimination and idle stillness · 2026-12-28

**Scope & independently reversible revisions** (runtime commits separated from tooling/tests; kept separate from D14 embed startup fix above):

- `0ce93f0` + `afae41d` (**rollback SHA: `f712cf7`**) — **Overlay focus-scroll & touch triggers**: `focus_no_scroll` (`FocusOptions::prevent_scroll(true)`), viewport-only Select item scrolling (`scroll_item_into_select_viewport`), gesture-scoped `TriggerGestureState` + `arm_pointer_gesture_reset` across [select.rs](../crates/ariadyne-ui/src/ui/select.rs), [dropdown_menu.rs](../crates/ariadyne-ui/src/ui/dropdown_menu.rs), and [menubar.rs](../crates/ariadyne-ui/src/ui/menubar.rs) (+12 unit tests), and live Chromium suite [tools/perf/test/overlay_regressions.test.mjs](../tools/perf/test/overlay_regressions.test.mjs).
- `d6ea259` + `fc606ea` (**rollback SHA: `a18a6ff`**) — **Menu style-recalc churn & idle stillness**: `use_modal_pointer_shield` ref-counted transparent shield replacing whole-document `body { pointer-events: none }`, skip-unchanged writes in [dom.rs](../crates/ariadyne-ui/src/motion/browser/dom.rs), selector-first [category.rs](../crates/ariadyne-ui/src/motion/browser/category.rs), single-snapshot initial style / filtered inline style tracking / `same_class_set_except_markers` / `invalidate_rect` vs `invalidate_size` / `Resizes::tracked` / throttled `measure` in [morph.rs](../crates/ariadyne-ui/src/motion/browser/morph.rs), batched [position.rs](../crates/ariadyne-ui/src/motion/browser/position.rs) and [flow_group.rs](../crates/ariadyne-ui/src/motion/browser/flow_group.rs), cached draw-line lengths in [icon/motion.rs](../crates/ariadyne-ui/src/ui/icon/motion.rs), and DPR-guarded canvas resize in [organism_composition.rs](../crates/ariadyne-ui/src/ui/organism_composition.rs). Added secondary `-idle-outside` (`pointerleave` + 700 ms settle + 1,000 ms trace) stillness traces and `pointer-outside` vs `pointer-near` budget reporting in [tools/perf/analyze.mjs](../tools/perf/analyze.mjs).
- `dc30a09` + `d2be9c8` (**rollback SHA: `fc606ea`**) — **Forced-recalc elimination, scaled-mount morph fix & benchmark presets**: read-before-write batching and conditional `needs_remeasure_pass` in [position.rs](../crates/ariadyne-ui/src/motion/browser/position.rs), cached `document.fonts.ready` settlement in [dom.rs](../crates/ariadyne-ui/src/motion/browser/dom.rs) / [flow_group.rs](../crates/ariadyne-ui/src/motion/browser/flow_group.rs), skipped redundant mount `scrollTop` read when `ResizeObserver` is active in [select.rs](../crates/ariadyne-ui/src/ui/select.rs), and untransformed `resolve_morph_size` in [morph.rs](../crates/ariadyne-ui/src/motion/browser/morph.rs) (fixing `multi-select opening` scaled-mount `43×43` lock). Tooling commit `d2be9c8` replaced Playwright retryable `locator.click()`/`tap()` (whose `_retryPointerAction` triggered synthetic `scrollIntoView` on `<Button>` press-spring rebound) with real viewport-checked coordinate dispatch in [common.mjs](../tools/perf/workloads/common.mjs), added `--preset=quick|standard|full` (`just docs-perf-quick`), gated companion checks to visit 0 (`--all-companion-visits` restores legacy), and deduplicated P3 `"full-page"` single-embed sub-sessions per `(profile, visit)`.
- `4f73f12` + `d775c21` (**rollback SHA: `d2be9c8`**) — **Closing-overlay passthrough & shield release**: `use_closing_wrapper_passthrough` sets `pointer-events: none` on closing top-layer `wrapper_el` across `select`, `dropdown_menu`, `context_menu`, and `popover` (plus closing `style` on `PopoverContentInner`), eliminating swallowed taps on `Stage background:` during `Select` exit animation; `DropdownMenuContentInner` releases its outside-click pointer shield via `arm_pointer_gesture_reset` once the outside click gesture ends instead of holding until unmount (~250 ms). Added 2 live Chromium regression tests in [overlay_regressions.test.mjs](../tools/perf/test/overlay_regressions.test.mjs).

### Verification & parity gates (final `4f73f12` / `d775c21`)

- `just mirror just check-features`: **7/7 tiers native + wasm32 PASS**.
- `just mirror just check`: **PASS** (fmt, CSS, clippy native + wasm32, tests, zero-warning rustdoc).
- `node tools/docs-smoke.mjs --dir="$DOCS"`: **40/40 PASS**.
- `DOCS_PUBLIC_DIR="$DOCS" just perf-test`: **34/34 PASS (0 failed, 0 skipped)**, including both new live Chromium regression tests.
- Parity: `popover` **32/32 exact (0 diffs, 0 px)**; `multi-select opening` `43×43` / `585 px` regression fixed (now `44×44`, matching `open`; remaining 176 px light / 1–111 px dark are breathing-phase drift); `select`, `dropdown-menu`, `combobox`, and `button` show zero regressions beyond documented baselines and the intentional `use_modal_pointer_shield` / `resolve_morph_size` divergences in [PLAN.md](PLAN.md#intentional-divergences-from-upstream-defects).
- Embed `<head>` CSS order verified in generated `/embed/index.html`: `ariadyne-dxhde58564b2a8dba6.css` followed by `embed-dxh7291e224cedda9da.css`.

### Asset hashes (local release, `dx 0.7.12`, no `wasm-opt`)

| Revision | Asset | File | Raw bytes | Gzip -9 bytes | SHA-256 |
| --- | --- | --- | ---: | ---: | --- |
| `d6ea259` (`candidate-92b-menu-*`) | `host.wasm` | — | 4,372,818 | 1,587,554 | `4123488eeb835c780e1a4f41c5551501406341bd87f798d6eb8b0368d18b88b6` |
| `d6ea259` (`candidate-92b-menu-*`) | `embed.wasm` | — | 6,071,506 | 2,164,206 | `c7e0da36563287d070fde7f69a28149d084468a2e4417499975b785382a4d415` |
| `4f73f12` (final `quick-92b-menu3`, `candidate-92b-menu3-*`) | `host.wasm` | `docs_bg-dxh8a3e7ccf58d4c9a5.wasm` | 4,377,560 | 1,589,437 (cli: 1,590,482) | `2879e9e456fa5efac982a0c5f943f03398e2f69a3f4812176871cd3e6ba130d2` |
| `4f73f12` (final `quick-92b-menu3`, `candidate-92b-menu3-*`) | `embed.wasm` | `docs-embed_bg-dxha6120b528e1d8f.wasm` | 6,076,348 | 2,166,675 (cli: 2,172,599) | `4e903bd59cf3007db3198dbac5559998f246b7c5b5c487addb3258180d398582` |

### Final uncontended benchmark suite (`--strict-idle --seed=20261227`)

Host: AMD Ryzen 9 8945HS w/ Radeon 780M Graphics (16 logical CPUs), 30.6 GiB RAM, `ANGLE (AMD, Vulkan 1.4.363 (AMD Radeon 780M Graphics (RADV PHOENIX) (0x00001900)), radv)` (`hardwareAccelerated: true`), Chromium `159.0.8154.58`, DPR `1`, `59.9 Hz`, host load `0.86–1.79` (no competing builds or browsers). Note: the earlier `candidate-92b-menu-*` (C3/C4) runs encountered mid-run host contention from an unrelated build (which aborted C5 with exit `2`); all `candidate-92b-menu3-*` runs below were fully uncontended.

| Run ID (under `target/perf/`) | Preset | Wall time | Exit | Assertions | `scrollStable === false` | `pointer-outside` idle | `resourceScope` | `menuUsableDesktop` |
| --- | --- | ---: | ---: | --- | ---: | --- | --- | --- |
| `quick-92b-menu3` | `quick` | 58.9 s | `0` | **26/26** | 0/45 | 3/3 all-zero | `pass` | `pass` (`39.9 ms`) |
| `candidate-92b-menu3-hwgpu` (C3c) | `standard` | 7m 19s | `0` | **190/190** | 0/468 | 8/8 all-zero | `pass` | `pass` (`46.2 ms`) |
| `candidate-92b-menu3-touch` (C4c, `--no-traces`) | `standard` | 11m 07s | `1` | **353/359** | 0/900 | 12/12 all-zero | `pass` | `pass` (`45.9 ms`) |
| `candidate-92b-menu3-cpu4x` (C5c, `p1,p3`) | `standard` | 11m 07s | `0` | **143/143** | 0/320 | 3/3 all-zero | `pass` | `unverified` (`206.5 ms`, 4× throttle) |

Targeted regression checks in final runs: `isolated:sort-notes-dropdown-menu collision` passed **3/3** (C3c), **6/6** (C4c), and **3/3** (C5c); `host-background-picker` passed **12/12 first-input & 130/130 warm** (C3c), **24/24 first-input & 252/252 warm** (C4c), and **6/6 first-input & 62/62 warm** (C5c); every `pointer-outside` idle trace (26/26 total) recorded `raf=0, ult=0, layout=0, paint=0, fn=0`.

### Historical comparisons (U1 and published 4× CPU runs against C3c and C5c)

The earlier runs used different sample counts and input dispatch. The 4× CPU comparison also changed from a published snapshot to a local build. Treat these as observations across runs. Use matched releases and identical workloads to attribute a change.

| Pair | Metric / control | Baseline med / p95 (ms) | Candidate med / p95 (ms) | Δ med / p95 |
| --- | --- | --- | --- | --- |
| U1 → C3c | Functional failure records | 26 | **0** | `-26` |
| U1 → C3c | P1 `full-gallery` primary ready / pre-scroll Wasm | 2,651.0 | **987.0** | `-1,664.0 ms` / `-16.12 MiB` |
| U1 → C3c | P2 `full-gallery` primary ready / pre-scroll Wasm | 2,838.0 | **997.0** | `-1,841.0 ms` / `-17.56 MiB` |
| U1 → C3c | P2 `isolated` primary ready | 1,441.0 | **324.0** | `-1,117.0 ms` |
| U1 → C3c | P1 `full-gallery` `host-variant-select` ET (warm) | 48.0 / 48.0 | **24.0 / 32.0** | `-24.0 / -16.0` (usable `-22.7 / -24.6`) |
| U1 → C3c | P2 `full-gallery` `host-variant-select` ET (warm) | 48.0 / 56.0 | **24.0 / 32.0** | `-24.0 / -24.0` |
| U1 → C3c | P2 `main-only` `host-variant-select` ET (warm) | 48.0 / 56.0 | **24.0 / 40.0** | `-24.0 / -16.0` (usable `-23.8 / -26.1`) |
| U1 → C3c | P3 `full-gallery` `host-variant-select` ET (warm) | 48.0 / 48.0 | **24.0 / 40.0** | `-24.0 / -8.0` (proc `8.1/9.1`, usable `-23.0 / -24.0`) |
| U1 → C3c | P3 `full-gallery` `host-background-picker` ET (warm) | 24.0 / 24.0 | 24.0 / 32.0 | `0.0 / +8.0` (proc `0.5/0.6`, usable `7.7/8.3`, `-6.0 / -6.7`) |
| U1 → C3c | P3 `full-page` `sort-notes` ET (warm) | 40.0 / 40.0 | **24.0 / 32.0** | `-16.0 / -8.0` (proc `11.8/16.3`, usable `-10.2 / -8.3`) |
| U1 → C3c | P3 `full-page` `embed-rhythm-select` ET (warm) | 72.0 / 87.2 | **56.0 / 67.2** | `-16.0 / -20.0` (usable `-9.8 / -15.8`) |
| U1 → C3c | P3 `isolated` `embed-rhythm-select` ET (warm) | 72.0 / 84.0 | **56.0 / 61.6** | `-16.0 / -22.4` |
| U1 → C3c | P3 `full-page` `embed-menubar` ET (warm) | 24.0 / 43.6 | **24.0 / 37.6** | `0.0 / -6.0` |
| 9.1 `cpu4x` → C5c | Functional failure records | 42 | **0** | `-42` |
| 9.1 `cpu4x` → C5c | P1 `full-gallery` readiness | 11,832.0 (gallery) | 4,086.0 (primary control) | Different endpoints, no startup delta |
| 9.1 `cpu4x` → C5c | P1 `full-gallery` `host-variant-select` ET (warm) | 272.0 / 312.0 | **104.0 / 132.0** | `-168.0 / -180.0` |
| 9.1 `cpu4x` → C5c | P3 `full-gallery` `host-variant-select` ET (warm) | 304.0 / **608.0** | **128.0 / 136.0** | `-176.0 / -472.0` (4.5× p95; usable p95 `-366.3`) |
| 9.1 `cpu4x` → C5c | P3 `full-page` `sort-notes` ET (warm) | 140.0 / 220.0 | **64.0 / 117.6** | `-76.0 / -102.4` |
| 9.1 `cpu4x` → C5c | P3 `full-page` `embed-rhythm-select` ET (warm) | 280.0 / 398.8 | **224.0 / 263.2** | `-56.0 / -135.6` |
| 9.1 `cpu4x` → C5c | P3 `full-page` `embed-menubar` ET (warm) | 112.0 / 183.2 | **76.0 / 127.6** | `-36.0 / -55.6` |

Also verified vs `candidate-92-embed-css-after-hwgpu`: failures `12 → 0`, P2 `full-gallery` primary `1,049 → 997 ms` (`-52 ms`), `host-variant-select` ET `48/88 → 24/32 ms` (usable `-24.5 / -49.9 ms`). Vs `candidate-92-embed-css-after-touch`: P2 `390px` `894 → 851 ms` (`-43 ms`), `320px` `868 → 811 ms` (`-57 ms`). Vs `candidate-92b-menu-touch`: failures `84 → 12` (`-72`).

### Raw trace `UpdateLayoutTree` progression (`C3` → `C3c`, 400 ms windows)

| Mark | C3 (`d6ea259`) | C3c (`4f73f12`) |
| --- | --- | --- |
| `p3-isolated-sort-open` | 42 / 89.5 ms (max 8.3, 1,057 el) | 42 / **59.5 ms** (max **6.1**, 874 el) |
| `p3-isolated-select` | 66 / 161.2 ms (max 7.2, 3,036 el) | 66 / **139.6 ms** (max 7.0, 2,581 el) |
| `p3-full-gallery-variant` | 81 / 174.7 ms (max 7.4, 4,399 el) | 84 / **157.6 ms** (max 7.2, 3,976 el) |
| `p1-full-gallery-variant-settled` | 99 / 133.2 ms (max 7.6) | 96 / **130.5 ms** (max 8.1) |
| `p2-full-gallery-variant` | 87 / 127.8 ms (max 9.7) | 80 / **122.9 ms** (max 9.6) |
| `p3-main-only-select` | 52 / 228.9 ms (max 64.0, 1,156 el) | 53 / 229.3 ms (max 67.7, 1,156 el) |

Peak single recalc dropped `-69%` to `-79%` versus the 9.1 baseline across host Variant and isolated Select; `p3-main-only-select` still shows one `67.7 ms (1,156 el)` host-page recalc to investigate if pursuing further Select gains.

### Reproduction commands (presets)

```bash
export PATH="$HOME/.cargo/bin:$PATH"
MIRROR=$(just mirror --path)
DOCS="$MIRROR/target/dx/docs/release/web/public"
GALLERY="$MIRROR/target/dx/gallery/release/web/public"

# Unit + live Chromium negative controls and overlay/embed regressions (34 tests)
DOCS_PUBLIC_DIR="$DOCS" just perf-test

# Fast dev check (~1 min, 1x5, desktop full-gallery, no traces)
just docs-perf-quick --source=local --dir="$DOCS" --gallery-dir="$GALLERY" --gpu=hardware --strict-idle --seed=20261227 --run-id=quick-check

# Standard gate preset (~7-11 min per profile, 3x10, visit-0 companions, P3 full-page dedup)
just docs-perf --preset=standard --source=local --dir="$DOCS" --gallery-dir="$GALLERY" --workloads=p1,p2,p3 --conditions=full-gallery,main-only,isolated --profiles=desktop-1280 --gpu=hardware --strict-idle --seed=20261227 --run-id=desktop-std

# Legacy full matrix (5x20, all companion visits)
just docs-perf --preset=full --source=local --dir="$DOCS" --gallery-dir="$GALLERY" ...
```

### Open Phase 9.2 items and external 9.1 validation gaps

- **`firstVisibleResponseDesktop`**: `67.2 ms` p95 (`fail` vs `<= 50 ms`) driven solely by embedded `embed-rhythm-select` (`67.2 ms` full-page / `61.6 ms` isolated); every other desktop control is `<= 40–48 ms`.
- **`deliverySize`**: `host 1.52 MiB / embed 2.07 MiB` local un-`wasm-opt` gzip-9 (above provisional `1.5 / 2.0 MiB` thresholds).
- **Bug #4 (narrow mobile `/docs/select` iframe fold)**: `0/6` on `390`/`320` `full-page` (`embed-rhythm-select` sits at `y = 707.6..1067.6 px` near the bottom fold where the child iframe's `position: fixed` listbox cannot scroll the host document; passes `isolated`).
- **External 9.1 validation remains open**: actual user browser/profile/extensions/network/refresh rate, physical lower-end mobile hardware, second browser engine (Firefox/Gecko or WebKit/Safari), `PipelineReporter` presented-frame tracks, and local `wasm-opt`.

## Review of 7d84ae3

On 2026-12-28 both local Wasm files matched the C3c/C4c/C5c manifests. The retained runs show faster startup and zero failed desktop interactions. The background picker scroll failures from earlier runs no longer appear. Desktop embedded Select still measured 67.2 ms warm p95 against the 50 ms target. The following issues block acceptance.

| Area | Evidence and reproduction | Required correction and test |
| --- | --- | --- |
| Menu focus | In the standalone DropdownMenu demo at 390 × 220, press ArrowDown then End. Word count had focus at y 234–280 while the list showed y 88–209 and scrollTop stayed zero. Also reproduced at 390 × 160. | Scroll only the nearest menu viewport. Check Home, End, arrows, typeahead, submenu return and Escape in DropdownMenu and Menubar. Keep the host and outer scroll containers stable. |
| Gallery focus and geometry | Tab from the main Assembly preview into the deferred Profile button. Automatic mounting removes the button and focus falls to the body. The old test forced focus without scrolling. C4c accumulated layout shifts after scrolling Composition of 0.349 at 390 px and 0.304 at 320 px. | Preserve focus through automatic replacement only if the placeholder still owns it. Check real Tab, Shift+Tab and explicit activation. Reserve responsive space and verify stable card positions, no clipping, retained drafts and one initial demo. Report the harness sum separately from session-window CLS. |
| Touch selection | Six C4c full-page Weekly selections failed. On a fresh Select route at scrollY zero the trigger was visible. Actual taps placed Weekly at y 895 on 390 × 844 and y 922 on 320 × 844. Centering the frame allowed both taps to succeed. | Respect the visible intersection of host and child. Test tapping trigger and item in the original position with real touch and verify the value. Also cover a partially scrolled page, keyboard, isolated demo and disabled items. Centering is a diagnostic only. |
| Gesture lifetime | On the standalone dropdown, a mouse open and Escape left one document capture listener each for pointerup and pointercancel after close. | Release listeners after the owning gesture ends, cancels or unmounts. Verify counts after cycling distinct controls and preserve suppression of the trailing click. |
| Idle and test identity | C3c passed the outside-only budget despite callbacks in 7/8 parked-pointer traces. C4c had callbacks in 10/12 and C5c in 3/3. Counts alone do not identify the owner or distinguish a settling tail from a persistent loop. | Pair traces by workload, condition, profile and visit. Require a settled neutral pointer and pointer outside separately. Attribute intentional active hover, clocks and offscreen work. Missing pairs cannot pass. Require the intended build for release tests and reject unrelated cached bundles. |

Keep each fix reversible. Recheck the failing cases before and after with the same tests. Record source revision, asset hashes, sample counts, input method and all failures. Run the existing [release checks](PHASE_9.md#generation-and-release-checks) and serialize performance runs on an idle host. Preserve the original artifacts. Keep comparison and device gaps visible.

For 9.2C, start with 10, 100 and 500 mounted controls at a fixed active count, then vary active count independently. Measure visits, geometry reads, path writes, allocation and frame cost. Review the existing C and D experiments below before changing scheduling. Keep reduced motion, visibility re-entry, touch and ordinary motion intact.

## Phase 9.2 corrections · 2026-12-28

**Scope & revisions** — Addresses the five blocking items from [Review of 7d84ae3](#review-of-7d84ae3) on local branch `phase-9-1-performance-baseline` (base checkpoint `f56638c`). No push, no merge to `main`, no deployment, no Phase 9.3 work, and no broader 9.2C–D scheduling/graphics rewrite. Each step sits in an independently reversible commit:

| Commit | Purpose | Rollback parent |
| --- | --- | --- |
| `d95559f` | Cherry-pick of `3db61ed` from local branch `phase-9-2-evidence` (paired idle checks, touch hit-testing, Tab focus verification, bundle provenance, `just perf-test-release`) | `f56638c` |
| `d124965` | Harness fixes: stop top-layer clip walk at `popover="manual"` / `position: fixed`, include `iframe` in `Tab` focus walk, exclude historical `InteractiveTime` markers from idle `minTs`, `neutralWaitMs = 1500` post-settle | `d95559f` |
| `e10e1d3` | New product browser regression suite [phase92_corrections.test.mjs](../tools/perf/test/phase92_corrections.test.mjs) (8 tests, including Menubar closing-`Edit`-wrapper passthrough) | `d124965` |
| `8e8696b` | Menus & gestures: nearest-viewport scroll on keyboard focus (`DropdownMenu`, `Menubar`, `ContextMenu`, submenus, Home/End/typeahead/Escape return), `use_closing_wrapper_passthrough` on `MenubarContentInner` / `MenubarSubContentInner`, and `PointerGestureResetGuard` releasing both `pointerup`/`pointercancel` capture listeners and timers safely | `e10e1d3` |
| `0ee72ed` | Gallery focus & height reservation: `FocusTransferMode` (`Explicit` / `AutoIfStillOwned`) preserving focus without stealing moved focus, variant-aware compact heights in `initial_embed_height`, no height transition on `.docs-embed-frame`, `box-sizing: border-box` on `.docs-embed-placeholder` | `8e8696b` |
| `5ea8b4a` | Mobile iframe geometry: pure `intersect_iframe_viewport` + `same_origin_ancestors` listener fold in [position.rs](../crates/ariadyne-ui/src/position.rs) / [browser/position.rs](../crates/ariadyne-ui/src/motion/browser/position.rs), Select embed top alignment, and `@media (max-width: 640px)` docs preview compaction | `0ee72ed` |
| `3eb92e7` | Select & morph repaint batching: batch non-theme `Live::repaint` into `tick()` (keeping `watch_page` `refresh()` synchronous for theme transitions), guard form option sync / `has_name` in [select.rs](../crates/ariadyne-ui/src/ui/select.rs), and scope gesture reset | `5ea8b4a` |

### Preserved artifacts & asset hashes (`dx 0.7.12`, no `wasm-opt`)

All prior `target/perf/candidate-92b-menu3-{hwgpu,touch,cpu4x}` artifacts and the intact pre-fix release copy under `target/perf/pre-fix-f56638c/` are preserved untouched.

| Build | Asset | File | Raw bytes | Runner gz-9 (CLI gz-9) | SHA-256 |
| --- | --- | --- | ---: | ---: | --- |
| Pre-fix (`f56638c`, `baseline-92-corr-pre-*`) | `host.wasm` | `docs_bg-dxh8a3e7ccf58d4c9a5.wasm` | 4,377,560 | 1,589,437 (1,590,482) | `2879e9e456fa5efac982a0c5f943f03398e2f69a3f4812176871cd3e6ba130d2` |
| Pre-fix (`f56638c`, `baseline-92-corr-pre-*`) | `embed.wasm` | `docs-embed_bg-dxha6120b528e1d8f.wasm` | 6,076,348 | 2,166,675 (2,172,599) | `4e903bd59cf3007db3198dbac5559998f246b7c5b5c487addb3258180d398582` |
| Reverted sync-focus (`candidate-92-corr-post-*`) | `host.wasm` | `docs_bg-dxh87415a6c78ca5063.wasm` | 4,389,240 | 1,594,320 | `d4c6ed378a23431eb9b43fe33ef96d99f0817c7fb1c54ca700f3bc73a696807d` |
| Reverted sync-focus (`candidate-92-corr-post-*`) | `embed.wasm` | `docs-embed_bg-dxh58f50dd3ad4f77d.wasm` | 6,085,222 | 2,170,672 | `5576deecb65410a1e417c78a44ff353c11b1d24a65db1172f1c762924bb1776d` |
| Final `post2` (`3eb92e7`, `candidate-92-corr-post2-*`) | `host.wasm` | `docs_bg-dxhb3201d5423eff6f0.wasm` | 4,388,755 | 1,594,150 (1,595,841) | `38e277d59bebe81cf2fe581d7a74d5a857f0972ef990779a87ad2282b6eecaa0` |
| Final `post2` (`3eb92e7`, `candidate-92-corr-post2-*`) | `embed.wasm` | `docs-embed_bg-dxhfdc26f4457f93.wasm` | 6,084,753 | 2,170,158 (2,175,513) | `9b26f9f68bd6bbcee0476b46825db8205ad07c1464c93fa8fc2c26a582763a9e` |

Built CSS assets inspected on `pre-fix-f56638c`: `docs` ships tiered stylesheets (`ariadyne-primitives` 383 KiB, `ariadyne-overlays` 111 KiB, `ariadyne-organisms` 93 KiB, `ariadyne-effects` 52 KiB), whereas `docs-embed` ships a monolithic `ariadyne-dxhde58564b2a8dba6.css` (668 KiB; source `crates/ariadyne-ui/assets/ariadyne.css` is 816,176 bytes / 797 KiB raw).

### Verification gates on final `post2` (`3eb92e7`)

- `just mirror just check` — **exit 0** (fmt, CSS, inventory, icons, native + wasm32 clippy `-D warnings`, 444 `ariadyne-ui` lib tests, integration tests, `docs` 9/9, `docs-embed` 5/5, zero-warning rustdoc `--all-features`).
- `just mirror just check-features` — **exit 0** (7/7 Cargo tiers native + wasm32).
- `node tools/docs-smoke.mjs --dir="$POST_DOCS"` — **40/40 PASS**, 0 console/page errors.
- Failing-before vs passing-after [phase92_corrections.test.mjs](../tools/perf/test/phase92_corrections.test.mjs) (`DOCS_REQUIRED=1`): **1 pass / 7 fail** on `target/perf/pre-fix-f56638c/` (reproducing all 7 defects, including Menubar closing-`Edit`-wrapper occlusion; note this pre-fix check ran before reverting only the `select.rs` synchronous-focus experiment) → **8/8 PASS** on `post2`.
- `just perf-test-release` (explicit `DOCS_PUBLIC_DIR`, `GALLERY_PUBLIC_DIR`, `DOCS_EXPECTED_HOST_SHA256`, `DOCS_EXPECTED_EMBED_SHA256` on `post2`) — **49/49 PASS, 0 failed, 0 skipped**.
- Targeted parity: `select`, `dropdown-menu`, `menubar`, `context-menu`, `popover`, `button`, `multi-select`, and `combobox` checked on `post` with zero regressions (`popover` 32/32 exact, `combobox` 44/44 at 0 px, `menubar` unchanged on the same 3 `submenu-close` states); `select` re-verified on `post2` with exact match (`rest light 390: 60d/1868px`, `rest dark 390: 60d/1842px`, `open light 390: 87d/383px`, 0 regressions).

### Paired `standard` benchmarks (`baseline-92-corr-pre-*` vs `candidate-92-corr-post2-*`)

Serialized on an idle host (AMD Ryzen 9 8945HS w/ Radeon 780M Graphics, 16 logical CPUs, 30.6 GiB RAM, `ANGLE (AMD, Vulkan 1.4.363 (AMD Radeon 780M Graphics (RADV PHOENIX) (0x00001900)), radv)`, Chromium `159.0.8154.58`, DPR `1`, `59.9 Hz`, `--preset=standard --seed=20261227`), using the identical corrected harness and workloads on both pre-fix and `post2` releases. No quick runs or old `candidate-92b-menu3-*` runs are mixed into these pairs.

| Run ID | Loadavg (1m/5m/15m) | Assertions | Failure records | `resourceScope` | `restAndLifetime` (paired) | `firstVisibleResponseDesktop` | `menuUsableDesktop` |
| --- | --- | ---: | ---: | --- | --- | --- | --- |
| `baseline-92-corr-pre-hwgpu` | `1.3 / 2.75 / 2.81` | 182/190 | 15 (`Tab` drop, 6× `embed-menubar`, 1 `scatter-assemble-toggle`) | `fail` (`kb=false`) | `pass` (8/8 neutral, 8/8 outside) | `fail` (`69.6 ms`) | `pass` (`47.1 ms`) |
| `candidate-92-corr-post2-hwgpu` | `1.25 / 2.05 / 2.18` | **189/190** | 1 (pre-existing `p1 main-only scatter-assemble-toggle` visit 1) | **`pass`** (`kb=true`, 2/2) | `pass` (8/8 neutral, 8/8 outside) | `fail` (`64.0 ms`) | `pass` (`44.1 ms`) |
| `baseline-92-corr-pre-touch` | `2.24 / 1.77 / 2.06` | 339/359 | 40 (2× `Tab`, 6× mobile Select `"Weekly"`, 12× `embed-menubar`) | `fail` (`kb=false`) | `pass` (12/12 neutral, 12/12 outside) | `fail` (`120.0 ms`) | `pass` (`47.7 ms`) |
| `candidate-92-corr-post2-touch` | `1.89 / 1.75 / 1.97` | **359/359** | **0** | **`pass`** (`kb=true`, 4/4) | `pass` (12/12 neutral, 12/12 outside) | `fail` (`96.0 ms`) | `pass` (`45.4 ms`) |
| `baseline-92-corr-pre-cpu4x` | `1.65 / 1.58 / 1.71` | 142/143 | 2 (`Tab` drop) | `fail` (`kb=false`) | `pass` (3/3 neutral, 3/3 outside) | `unverified` (`268.0 ms`) | `unverified` (`188.5 ms`) |
| `candidate-92-corr-post2-cpu4x` | `1.6 / 1.39 / 1.61` | **139/139** | 1 (`rejected-run`: `p3 full-page visit 2 sort-notes` 4 s timeout) | **`pass`** (`kb=true`, 1/1) | `pass` (3/3 neutral, 3/3 outside) | `unverified` (`240.8 ms`) | `unverified` (`176.6 ms`) |

- **Pre-existing flake & stress timeout recorded openly:** `p1 main-only scatter-assemble-toggle` (`{scattered: true, reassembled: false}`) appeared identically in `baseline-92-corr-pre-hwgpu`, `candidate-92-corr-post-hwgpu`, and `candidate-92-corr-post2-hwgpu`. Under 4× CPU throttle, `p3 full-page visit 2 sort-notes-dropdown-menu` timed out waiting 4 s for `[data-slot="dropdown-menu-content"][data-state="open"]` (logged in `analysis.failures` as `source: "rejected-run"`).

#### Post-scroll companion CLS (`accumulatedLayoutShift` vs `sessionWindowCls`, reported separately)

| Profile / workload | Pre-fix `accumulated` / `sessionWindow` | Post2 `accumulated` / `sessionWindow` | `keyboardActivate` |
| --- | --- | --- | --- |
| `desktop-1280` P1 `full-gallery` | `1.014` / `1.007` | `1.003` / `1.003` | `false → true` |
| `desktop-1280` P2 `full-gallery` | `1.007` / `1.003` | `1.007` / `1.007` | `null` |
| `desktop-cpu4x` P1 `full-gallery` | `1.014` / `1.007` | `1.007` / `1.007` | `false → true` |
| `mobile-390-touch` P1 `full-gallery` | `0.196` / `0.196` | **`0.000` / `0.000`** | `false → true` |
| `mobile-320-touch` P1 `full-gallery` | `0.191` / `0.191` | **`0.000` / `0.000`** | `false → true` |
| `mobile-390-touch` P2 `full-gallery` | `0.346` / `0.346` | **`0.000` / `0.000`** | `null` |
| `mobile-320-touch` P2 `full-gallery` | `0.339` / `0.339` | **`0.000` / `0.000`** | `null` |

#### Warm pointer Event Timing (`med / p95 / max ms`) and `usableMenuMs` p95

| Profile | Control | Pre-fix ET (usable p95) | Post2 ET (usable p95) | Reverted sync-focus `post` p95 (usable p95) |
| --- | --- | --- | --- | --- |
| `hwgpu` | `p1\|full-gallery\|host-variant-select` | `24.0 / 32.0 / 40.0` (`8.1`) | `24.0 / 32.0 / 40.0` (`8.2`) | `32.0` (`12.3`) |
| `hwgpu` | `p1\|main-only\|host-variant-select` | `24.0 / 32.0 / 40.0` (`8.5`) | `24.0 / 32.0 / 40.0` (`7.9`) | `32.0` (`16.3`) |
| `hwgpu` | `p2\|full-gallery\|host-variant-select` | `24.0 / 32.0 / 72.0` (`10.0`) | `24.0 / 32.0 / 56.0` (`9.4`) | `48.0` (`15.9`) |
| `hwgpu` | `p3\|full-gallery\|host-variant-select` | `24.0 / 40.0 / 104.0` (`8.9`) | `24.0 / 40.0 / 88.0` (`9.3`) | `56.0` (`14.1`) |
| `hwgpu` | `p3\|full-gallery\|host-background-picker` | `24.0 / 24.0 / 48.0` (`8.7`) | `24.0 / 24.0 / 48.0` (`8.5`) | `24.0` (`8.3`) |
| `hwgpu` | `p3\|full-page\|sort-notes-dropdown-menu` | `24.0 / 32.0 / 56.0` (`13.6`) | `24.0 / 32.0 / 72.0` (`13.7`) | `26.8` (`13.9`) |
| `hwgpu` | `p3\|isolated\|sort-notes-dropdown-menu` | `24.0 / 32.0 / 56.0` (`15.3`) | `24.0 / 24.0 / 56.0` (`14.7`) | `26.8` (`14.2`) |
| `hwgpu` | `p3\|full-page\|embed-rhythm-select` | `56.0 / 67.2 / 72.0` (`47.1`) | **`56.0 / 64.0 / 64.0`** (`44.1`, `pres=24.3`) | `80.8` (`49.1`) |
| `hwgpu` | `p3\|isolated\|embed-rhythm-select` | `56.0 / 69.6 / 72.0` (`46.1`) | **`56.0 / 64.0 / 64.0`** (`43.5`, `pres=25.2`) | `77.6` (`47.3`) |
| `hwgpu` | `p3\|full-page\|embed-menubar` | `28.0 / 38.8 / 40.0` (`23.8`) | `28.0 / 32.0 / 32.0` (`20.6`) | `38.8` (`19.4`) |
| `hwgpu` | `p3\|isolated\|embed-menubar` | `24.0 / 30.8 / 32.0` (`22.9`) | `20.0 / 30.8 / 32.0` (`22.9`) | `30.8` (`22.4`) |
| `cpu4x` | `p1\|full-gallery\|host-variant-select` | `104.0 / 152.0 / 184.0` (`112.9`) | `104.0 / 132.0 / 160.0` (`93.2`) | `119.2` (`89.2`) |
| `cpu4x` | `p3\|full-page\|embed-rhythm-select` | `224.0 / 268.0 / 280.0` (`188.5`) | **`216.0 / 240.8 / 248.0`** (`175.7`) | `340.0` (`209.7`) |
| `cpu4x` | `p3\|isolated\|embed-rhythm-select` | `224.0 / 248.8 / 256.0` (`184.9`) | **`208.0 / 232.8 / 240.0`** (`176.6`) | `302.4` (`198.1`) |
| `cpu4x` | `p3\|full-page\|sort-notes-dropdown-menu` | `64.0 / 104.0 / 232.0` (`72.5`) | `72.0 / 123.2 / 224.0` (`88.2`) | `118.4` (`77.5`) |
| `cpu4x` | `p3\|full-page\|embed-menubar` | `76.0 / 120.8 / 128.0` (`84.5`) | `80.0 / 120.8 / 128.0` (`87.3`) | `133.2` (`97.0`) |

**Why synchronous `Select` initial focus was reverted:** Subscribing `SelectContentInner`'s auto-focus effect synchronously cut total 400 ms `ULT` and `FunctionCall` work, but pulled `focus()` + `focusout` + `UpdateLayoutTree` straight into `pointerdown` (`FC max` jumped `25.2 → 36.2 ms` on `p3-isolated-select` and `24.3 → 38.2 ms` on `p3-full-gallery-variant`), regressing warm ET (`64.0 → 80.8 ms` `hwgpu`, `240.8 → 340.0 ms` `cpu4x`) and `host-variant-select` usable p95 (`7.9–9.4 → 12.3–16.3 ms`). Reverting only that effect trigger back to `timer::after(0.0)` while keeping `morph.rs` repaint batching and `has_name`/in-place registration improved ET, usable p95, and total 400 ms work together.

#### Trace 400 ms windows (`hwgpu`, `count / totalMs (maxMs)`)

| Mark | Pre-fix ULT / Lay / FC | Post2 ULT / Lay / FC | Sync-focus `post` ULT / Lay / FC |
| --- | --- | --- | --- |
| `p3-isolated-sort-open` | `42/59.0 (6.1)` / `30/3.1 (1.0)` / `141/116.2 (36.8)` | `42/58.5 (6.3)` / `30/3.0 (1.0)` / `140/115.4 (36.9)` | `43/57.9 (6.0)` / `31/3.1 (1.0)` / `141/112.9 (36.4)` |
| `p3-isolated-select` | `64/137.6 (7.0)` / `37/7.9 (1.4)` / `206/186.2 (26.2)` | **`63/126.4 (7.0)` / `35/7.7 (1.3)` / `206/168.3 (25.2)`** | `56/102.8 (6.9)` / `32/7.1 (1.3)` / `202/146.8 (36.2)` |
| `p3-full-gallery-variant` | `86/161.4 (7.2)` / `39/8.0 (0.8)` / `397/212.6 (25.2)` | `83/157.1 (7.4)` / `36/7.4 (0.9)` / `395/204.6 (24.3)` | `66/117.9 (6.8)` / `30/7.3 (1.0)` / `347/181.6 (38.2)` |
| `p1-full-gallery-variant-settled` | `99/133.5 (7.2)` / `88/47.5 (4.9)` / `343/273.3 (21.0)` | **`100/114.1 (7.2)`** / `90/56.4 (5.1)` / `365/268.8 (21.0)` | `85/108.1 (6.5)` / `70/37.6 (5.0)` / `327/230.2 (27.3)` |
| `p2-full-gallery-variant` | `88/141.1 (9.7)` / `54/14.4 (1.0)` / `387/250.5 (28.5)` | **`87/120.0 (9.4)` / `52/13.3 (0.9)` / `391/202.8 (26.4)`** | `78/115.2 (8.2)` / `48/12.9 (0.9)` / `382/198.2 (37.3)` |
| `p3-main-only-select` | `53/256.9 (67.7)` / `27/12.1 (6.7)` / `381/548.3 (323.7)` | `48/216.1 (67.5)` / `22/15.8 (6.4)` / `370/492.0 (321.1)` | `47/196.1 (68.4)` / `24/10.5 (6.9)` / `372/479.1 (325.0)` |

Raw `TimerFire` inside `p3-isolated-select` (400 ms window): `7 / 27.2 ms (max 24.8 ms)` pre-fix → `6 / 19.1 ms (max 8.8 ms)` `post2` (reverted `post` was `7 / 2.7 ms (max 0.9 ms)`).

### Idle stillness (both modes reported separately) & parked-pointer attribution

Every paired idle check used `neutralWaitMs = 1500` with zero synthetic `pointerleave` in the `pointer-neutral` arm (`@1278,2` / verified far from morph hosts) and diagnostic synthetic `pointerleave` in the separate `pointer-outside` arm:

- `hwgpu` (`pre` and `post2`): `8/8` complete pairs — **`pointer-neutral`: 8/8 clean (0 rAFs)**, **`pointer-outside` (synthetic): 8/8 clean (0 rAFs)**.
- `touch` (`pre` and `post2`): `12/12` complete pairs — **`pointer-neutral`: 12/12 clean (0 rAFs)**, **`pointer-outside` (synthetic): 12/12 clean (0 rAFs)**.
- `cpu4x` (`pre` and `post2`): `3/3` complete pairs — **`pointer-neutral`: 3/3 clean (0 rAFs)**, **`pointer-outside` (synthetic): 3/3 clean (0 rAFs)**.

**Why the old parked-pointer runs showed callbacks (no persistent leak remained):**
1. The old `(1, 1)` coordinate parked `16 px` from `ASIDE.v-sidebar.v-morph-host`, inside morph `tier.range`.
2. The old `neutralWaitMs = 300` caught the intentional finite `~1.15 s` morph `jiggle` (`741 ms`) + `hold` spring settling tail on focused triggers (and a `400 ms` icon pulse on `p2`), which settles naturally to `0` rAFs by `~1.2 s` without synthetic `pointerleave`.
3. `analyzeIdleTrace` previously included Chromium's historical `InteractiveTime` (`loading,rail`) marker from `4.5 s` earlier in `minTs`, misclassifying `p2`'s `100 ms` settling tail as `"persistent"`; fixed in `d124965`.

### Unmet budgets, delivery-size reduction plan & next gate

- **`firstVisibleResponseDesktop` (`fail`, `64.0 ms` vs `<= 50 ms`)**: Driven solely by `embed-rhythm-select` (`64.0 ms` full-page and isolated, down from `67.2–69.6 ms`; `usableMenuMs` p95 is `43.5–44.1 ms`, passing `<= 100 ms`). Remaining cost comes from forced `UpdateLayoutTree` passes (`~4–6 ms` each) against monolithic `ariadyne.css` containing `:root ... :has(> svg.v-morph)` selectors (`Affected by :has()` invalidations on `HTML` during `SelectContent` mount/open) plus `~24–25 ms` Chromium `presentationDelay`. Deferred to Phase 9.2C CSS-scoping / selector work.
- **`deliverySize` (`fail`, `host 1.52 MiB / embed 2.07 MiB` local un-`wasm-opt` gz-9 vs `1.5 / 2.0 MiB` thresholds)**:
  1. Track minimal `core`, `full`, docs host, and docs embed separately so consumer payloads are never conflated with docs totals.
  2. Install and run `wasm-opt -Oz` locally and profile Wasm sections with `twiggy` before introducing any crate or bundle splits.
  3. Audit icon/example data tables and evaluate splitting optional `webgl` studios out of the common embed only if transfer + first-use delay show a net gain.
  4. Apply the same tiered stylesheet model already used by `docs` (`primitives`/`overlays`/`organisms`/`effects`) to `docs-embed` instead of shipping the 668 KiB monolithic `ariadyne.css`.
  5. Keep the minimal `core` tier free of optional charts, WebGL, and docs data.
- **Keep Phase 9.1 external validation open** (actual user browser/profile/extensions/network/refresh rate, physical lower-end mobile, second browser engine, `PipelineReporter` presented-frame tracks, local `wasm-opt`).
- **Checkpoint:** Ready for review before broader Phase 9.2C–D scheduling/graphics work (10/100/500 mounted morph scaling first). Phase 9.3 stays gated.

## 9.2C3 validation

**2026-12-28 · Review requested.** Keep the regression tests and geometry fix. Withhold performance acceptance. Composition, Select and Sort notes met the original desktop warm goals on repeat, but Assembly's first reopen is slower and the 100-active fixture still misses cadence. The 20 ms visible-response objective is unverified. See [the measurements](#repeated-real-pages), [the timing limits](#can-visible-feedback-reach-20-ms-or-10-ms) and [the decision](#c3-review-decision).

### What changed

- `01124db` added opt-in morph counters, the C2 gallery fixture and standalone probes. `750b8da..e8c1ee8` brought the C1 hit checks, guarded clicks, 20-cycle assertions, separate hardware classes and two idle modes into this branch. `8cb8488` fixed the smooth-scroll test race.
- `b6402b9` preserves live morph identity through repaints. `ae7b1d1` reuses resting and offscreen bodies, skips unnecessary geometry and transform work and handles visibility changes. `a6f9b1f` mirrors the embedded widget on the root, removing the broad hero-background selector. `bac24dc` and `de79e92` separated Select tracing and added runtime controls.
- `24ab0f5` redacts cycles on the current recursion path and keeps repeated snapshots. `62ae097` excludes traced durations from ordinary summaries and budgets while retaining traced errors and rejected runs. The tests include a slow trace, a failing trace, missing values and diagnostic-only groups. A lost historical snapshot can be read from the same visit's primary readiness result. Without equivalent evidence the field stays unknown.
- `3cf780a` added adversarial browser checks. `ff6510b` added digest-checked fresh contexts, an analysis-only replay command and pooling with distinct visit numbers.

### Audit of the six preserved runs

All artifact names below are relative to local `target/perf/`. The original `phase92c-{pre,post}-{hwgpu,touch,cpu4x}` directories remain intact. Each arm's full host and embed hashes matched all three manifests and the files on disk. Seed `20261227`, hardware-accelerated Chromium 159 on a Radeon 780M, Ryzen 8945HS, local release builds with dx 0.7.12 and Dioxus 0.7.10. No local wasm-opt pass. Corrected reports are under `phase92c3/replay/{pre,post}-{hwgpu,touch,cpu4x}`. Counts are per arm.

| Profile | Assertions | Ordinary / traced actions | Paired idle checks | Ordinary responses ≥200 ms, pre → post | Diagnostic responses ≥200 ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desktop | 192/192 | 450 / 18 | 8/8 | 0 → 0 | 0 → 0 |
| Emulated touch | 359/359 | 900 / 0 | 12/12 | 0 → 0 | 0 → 0 |
| Desktop 4× CPU | 143/143 | 306 / 14 | 3/3 | 15 → 6 | 8 → 4 |

No skipped assertions, rejected visits, incomplete interactions or failed actions. Both the real neutral pointer and synthetic outside traces were clean in every pair. Desktop visit 0 verified 20 opens and 20 closes in each Sort notes scope. In full-page 4× CPU visit 2, Sort notes first input measured 184 → 152 ms. Both builds completed all 10 warm opens, the pointer sweep, keyboard typeahead, outside dismissal, collision and rapid reopening. The saved standard desktop **warm repeat** budget changed from 40 to 48 ms worst group p95, with menu usability 14.3 → 11.3 ms. First opens are separate. In particular the first Select press uses Escape and the second selects Weekly, even though both rows say warm. Assembly Replay precedes the settled input and Composition's standard setup already used Variant.

#### All ≥200 ms responses

The `responses-200ms.json` file beside each replay contains every qualifying action, including visit, phase, condition, trace flag and timing breakdown. All 33 were 4× CPU pointerdowns on first opens. Ranges below are milliseconds across actions, rounded independently. The components come from Event Timing, whose duration is quantized. Usability comes from the separate control probe.

| Build and sample | Route | n | Duration | Input delay | Processing | Presentation delay | Usable |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Pre ordinary | Assembly Variant | 8 | 208–312 | 10–56 | 106–132 | 57–125 | 104–129 |
| Pre ordinary | Sort notes | 1 | 208 | 10 | 163 | 36 | 158 |
| Pre ordinary | Select | 6 | 216–312 | 6–11 | 162–259 | 41–51 | 157–253 |
| Post ordinary | Assembly Variant | 6 | 200–280 | 12–54 | 96–179 | 56–83 | 94–175 |
| Pre diagnostic | Assembly Variant | 4 | 208–376 | 10–109 | 149–156 | 46–115 | 146–153 |
| Pre diagnostic | Sort notes | 2 | 232–240 | 10–12 | 188–205 | 17–40 | 184–199 |
| Pre diagnostic | Select | 2 | 240–248 | 8–10 | 183 | 49–55 | 180–181 |
| Post diagnostic | Assembly Variant | 4 | 240–304 | 44–65 | 134–160 | 62–92 | 132–156 |

Processing was the largest component in each slow input. Five of the six remaining ordinary stalls were mid-Replay, one was settled main-only. Both main-only and full-gallery remained expensive. The two candidate Replay trace windows contain 155–162 ms of UpdateLayoutTree and 16–17 ms of Layout over 400 ms. These windows include motion after the press and cannot assign that cost to a particular ordinary input. Keep the 4× CPU stress issue open. It does not establish device latency.

### Browser regression and correction

In `phase92c3/{pre-initial,post-initial,fix1-geometry}`, an equal-height peer moves before the resting Select. Its top changes from 157 to 417 px. Document height stays 900 px. There is no scroll, resize, pointer entry or CSS hover. Moving to 5 px above the new top raises the stationary control's outline by 2.92 px. The baseline also raised the moved outline by 2.92 px. The original candidate produced zero at the new location. The cache could stay stale indefinitely when the pointer was far from the old bounds.

`45531ca` adds one page-level child-list observer. A delivery with removals and insertions invalidates the shared layout epoch. The next engine pass reads fresh positions. It does not schedule a frame, observe SVG or style attributes, or change the spring, renderer or tab behavior. This covers same-delivery reorders. CSS-only positioning and moves split across separate mutation deliveries are outside this control.

- The corrected build produced 2.92 px at the new edge and zero at the old one. All 12 checks passed including real element width 400 → 260 → 400 px with fitted outline, viewport resize, scroll wakeup, offscreen suppression and return, simulated visibility change and return, reduced motion, leave and touch cancellation. Hero transparency passed in light and dark and the live embed followed light → dark → light.
- Earlier `c2-morph/pre-vs-post-parity.json` found 72/72 pixel matches and ten DOM differences. On the ten MultiSelect and Organism Composition states, the baseline lost `data-hover` while CSS hover remained active in all ten mouse cases. All ten touch cancels passed there. Both later builds passed all 20 cases with correct leave/cancel behavior. See `phase92c3/{pre-hover-gate,post-hover,fix1-hover-gate}.json`. In `parity-post-fix1-gate.json` all 72 original desktop comparisons against the corrected build matched in DOM and pixels.
- Exact local releases pre, post and fix1 each passed 68/68 `just perf-test-release` tests with zero skips and 40/40 `just docs-smoke --skip-build` checks. See `phase92c3/{pre,post,fix1}-gate`. The first Replay pilot rejected the action because it expected gathering at 100 ms. The source schedules gathering at 1550 ms. `6cc172e` verifies the transition from usable to scattered at the original 100 ms before measuring Variant. Retained `pilot/fix1-expanded-pages` records the rejection. The corrected pilots are `pilot/fix1-scatter-*`.

### Exact artifacts

SHA-256 values below identify the Wasm referenced by the active page. The gallery directories can contain stale, unreferenced files. Sizes are raw / local gzip -9 bytes, including the gzip filename. The published path, actual content encoding, caching and optimizer output remain open.

| Build | Payload | Bytes | SHA-256 |
| --- | --- | ---: | --- |
| `baseline-92c-5c61ff0` | Host | 4,388,755 / 1,595,841 | `38e277d59bebe81cf2fe581d7a74d5a857f0972ef990779a87ad2282b6eecaa0` |
| Pre | Embed | 6,084,753 / 2,175,513 | `9b26f9f68bd6bbcee0476b46825db8205ad07c1464c93fa8fc2c26a582763a9e` |
| Pre | Gallery | 8,341,052 / 2,879,099 | `a93ee67f864e745c506c723eab51d128f7cc76c570e2f6ef9f923cfa9a9dbe14` |
| `c2-builds/post-exp3-*` | Host | 4,389,692 / 1,595,737 | `7940fc21da12e1bc979c427f58bfaba564f868897511091fbe6e9725fcbaef0c` |
| Post | Embed | 6,086,033 / 2,176,402 | `0fb236a4c79d0b90c0ef53992ada634f9d0eda65dad84280938f48e88e018e5e` |
| Post | Gallery | 8,342,167 / 2,879,418 | `511af35d600f51f04c167b4175580cc9b7088eac403afe7c9d420f831dd4b0f0` |
| `phase92c3/fix1-*` | Host | 4,390,414 / 1,596,021 | `f14891d6631a41045d790a507bb19c9e5aa8e34e19237f0c1acba58ef7dbff01` |
| Fix1 | Embed | 6,086,818 / 2,176,740 | `ca2e4bde58ab64539fa24bd0e770246cb90a40251596ba4f71e8e504fcf91972` |
| Fix1 | Gallery | 8,342,918 / 2,879,360 | `0f0ebdb6220a470f5a2aba8ea450a4a896d0d8efc6a137fec1a739ac9529fd0f` |

The embed stylesheet shrank from 3,904 / 1,156 to 3,853 / 1,149 bytes. The host remains over the 1.5 MiB investigation line and the embed remains over 2 MiB compressed. Keep the delivery gate open.

### Repeated real pages

Each arm used three batches of ten fresh visits per condition. The order was baseline then candidate, candidate then baseline, baseline then candidate. The GPU, browser, seed, endpoints, verified Wasm and idle preflight were fixed within each arm. No traces contributed to these samples. Under `phase92c3/`, `c3-{pre,post}-select-{1,2,3}` is the original-build Select comparison. Its full-page first-open p95 was 64 → 40 ms and isolated was 64 → 48 ms. The table uses the separate corrected-build comparison `b-{pre,fix1}-{select,pages,touch}-{1,2,3}`. A terminated command left `b-pre-touch-3` empty before saving results. Both arms of that pair ran under fresh IDs `b2-{pre,fix1}-touch-3`. Pooled directories omit the batch suffix. Visits are zero-based with offsets 0, 10, 20.

We checked each of the 18 completed raw files against its live report after reload. The cold-load and interaction summaries matched, including all 240 cold samples. The shared pre-scroll snapshots matched the original readiness snapshots. All 3,240 resource entries agreed with their per-role counts. The 2,100 actions included one baseline failure. On `b-pre-pages-1` visit 8 Composition opened, dismissed and restored focus but scrollY moved 440 → 423 px. Its duration stays in the sample and its pooled report fails. All 1,050 corrected actions passed. Neither arm had a ≥200 ms response.

**Event Timing** in ms, shown as median / p95 / maximum (visit of maximum). The source reports also identify the worst visit by median. ET means Event Timing. Each cell has 30 observations except the two touch repeats per arm with 300 each and the corrected isolated Sort notes repeat with 28/30. Missing entries stay missing.

| Real route and condition | Pre first | Fix1 first | Pre repeat | Fix1 repeat |
| --- | ---: | ---: | ---: | ---: |
| Composition Profile Variant, full gallery | 48/52.4/56 (4) | 40/44.4/48 (16) | 24/32/32 (1) | 24/32/32 (1) |
| Select, full page | 56/56/56 (0) | 40/44.4/48 (11) | 24/32/32 (6) | 24/28.4/32 (6) |
| Select, isolated | 56/64/64 (3) | 40/48/48 (7) | 24/48/48 (0) | 32/48/48 (4) |
| Sort notes, full page | 48/48/48 (0) | 40/48/48 (11) | 24/32/40 (11) | 24/40/48 (22) |
| Sort notes, isolated | 40/48/48 (8) | 32/40/40 (7) | 24/40/40 (3) | 24/48/48 (0) |
| Assembly Replay, full gallery | 56/60.4/64 (0) | 48/72/72 (4) | — | — |
| Assembly Variant, full gallery | 88/88/88 (1) | 88/88/88 (2) | 40/40/40 (0) | 48/68.4/72 (1) |
| Assembly main only, touch 390 | 152/164.4/168 (9) | 144/160/184 (3) | 56/96/136 (4) | 56/120/136 (28) |
| Assembly main only, touch 320 | 152/160/168 (15) | 144/160/168 (23) | 56/96/136 (20) | 56/120/136 (25) |

Cold full-gallery readiness, independently measured before the menu timings, improved in every batch. Across 30 visits Assembly was 980/1049.2/1070 (10) → 954/1029/1036 (0) ms. Composition was 993.5/1021.3/1030 (5) → 916.5/942/960 (16) ms. The earlier Assembly median increase did not recur.

### Can visible feedback reach 20 ms or 10 ms?

Keep the original budgets and measure an additional objective of ≤20 ms p95 input to visible response, with 10 ms as a stretch. Aim for processing ≤10 ms and a usable menu within 20 ms on first open and 10 ms on repeat. [Event Timing](https://www.w3.org/TR/event-timing/) rounds duration to 8 ms and clamps the observer threshold to at least 16 ms. The separate first-input event can be reported below that threshold. The harness requests zero but cannot see every short event. Missing observations cannot be counted as fast, and an interpolated p95 between buckets is not sub-millisecond precision. A 60 Hz refresh takes about 16.7 ms. Neither a callback nor a DOM change proves pixels were displayed.

**Fix1 component p95s** in ms, first / repeat. Delay and processing use pointerdown. Presentation is the nonnegative residual after subtracting delay and processing from the rounded duration. Each column is a separate percentile. DOM observation and usable hit target are high-resolution proxies from the capture listener, excluding queuing before dispatch. The two-frame proxy measures elapsed time until a second animation callback after the DOM observation. On touch, Select opens on click, so pointerdown processing excludes the later opening handler.

| Full-page workload | Input delay | Processing | Presentation estimate | DOM | Usable | Two rAFs | Observed ET ≤20 ms, first / repeat |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Composition Variant | 2.5/8.9 | 26.9/6.9 | 13.8/17.5 | 26.2/6.7 | 26.4/6.8 | 40.0/31.7 | 0/30 · 3/30 |
| Select | 3.4/2.7 | 31.5/5.8 | 10.9/19.9 | 30.4/5.6 | 30.6/5.6 | 38.3/32.9 | 0/30 · 10/30 |
| Sort notes | 2.7/0.9 | 30.1/5.9 | 17.9/34.2 | 28.9/5.6 | 29.0/5.6 | 44.6/29.3 | 0/30 · 3/30 |
| Assembly Replay | 13.3 | 23.8 | 35.6 | 23.2 | 23.3 | 57.2 | 0/30 |
| Assembly Variant | 9.1/12.7 | 26.2/6.4 | 62.9/51.3 | 25.7/6.2 | 25.8/6.4 | 55.1/42.4 | 0/30 · 0/30 |
| Main only, touch 390 | 74.1/62.4 | 1.1/0.4 | 94.6/55.2 | 38.6/11.8 | 38.7/11.9 | 68.5/42.8 | 0/30 · 0/300 |
| Main only, touch 320 | 66.9/63.1 | 1.0/0.4 | 95.2/55.8 | 33.4/12.3 | 33.6/12.4 | 60.8/42.8 | 0/30 · 0/300 |

Desktop repeat processing and menu usability met the 10 ms objective. First opens exceeded 20 ms before presentation. Full-page Select first-open processing fell from 41.1 to 31.5 ms and presentation from 17.7 to 10.9 ms. The corresponding repeat changed from 13.1 to 5.8 ms processing and 19.6 to 19.9 ms presentation. The fastest full-page repeat p95 was 28.4 ms. No tested route established 20 ms p95 visible feedback, and this measurement cannot verify a 10 ms visible tail.

The saved untraced full-gallery keyboard samples are limited to three repeat actions per route. Assembly Variant ET p95 was 24 → 24 ms, processing 8.8 → 8.8 ms and usable 8.6 → 8.5 ms. Composition Variant was 31.2 → 24 ms, 12.0 → 7.2 ms and 11.6 → 6.9 ms respectively. They do not establish a first-key or device tail.

### Immediate reopen investigation

The 390 px diagnostic used the same ten repeats on each of 30 fresh visits per arm. `phase92c3/t-{pre,fixengine,post,fix1}-{1,2,3}` records discrete input timestamps and click costs with `ablation/events.patch`. The engine-only arm uses the identical pre-embed-change host code from the post release and an embed built from `ae7b1d1` (SHA-256 `2bd4cdd7fda7e4f194e48bcb67b915d9450c3fcea6f39a938a0c0e786b9f5cf2`). `a6f9b1f` changed only embed files. All 1,320 actions passed. No ≥200 ms event appeared.

| Build | All 300 repeats ET median/p95 | First repeat ET median/p95 | First repeat input delay / presentation p95 | First repeat click processing p95 | Next 270 ET median/p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Pre | 56/96 | 96/120 | 64.0/56.8 | 8.7 | 56/72 |
| Engine only | 56/120 | 120/136 | 77.4/57.9 | 5.7 | 56/72 |
| Post | 56/120 | 120/128.8 | 72.3/57.3 | 5.7 | 56/72 |
| Fix1 | 56/120 | 120/136 | 77.8/57.5 | 5.6 | 56/72 |

The regression was present with the engine changes alone. Neither the embed selector nor the new observer is necessary to reproduce it. The click itself got faster. A separate desktop diagnostic `r1-{pre,fixengine,post,fix1}-1` used 10 fresh visits per arm and three repeats, with immediate repeat p95 of 40/72/64/72 ms respectively. These are diagnostic samples. The main comparison above keeps all 30 first opens per arm.

The default harness reopens as soon as it has collected timing and checked dismissal and focus. Different input cadence could bias the result. A separate 12-visit control per arm (`tc1-*`, `rc1-*`) targeted the second action at 320 ms after the first capture, preserving the real dispatch and hit checks. The actual median pointerdown spacing was 387 → 385 ms on touch and 337 → 338 ms on desktop. Immediate reopen ET was still 88 → 120 ms median on touch and 40 → 48 ms on desktop. No production delay was added.

Two quick controls narrow the question without replacing the larger pairs. In `tmix-*`, changing only the host or only the iframe gave a 96 ms immediate-reopen median, the same as changing both in that nine-visit diagnostic. The original pair was 88 ms. The smaller run did not reproduce the full difference or isolate one document. In `texp-*`, the identity-only engine at `b6402b9` (host/embed SHA-256 prefixes `ae2cccfde9ff/c38dcea6c553`) gave 88/96 ms median/p95 on the immediate reopen versus 88/96 pre, 92/127.2 with the rest-work changes and 120/136 on fix1. The identity-only build's actual first-to-second input spacing extended to 425 ms p95, compared with 306 ms pre and 322 ms on fix1. A slower start to the next action can make its isolated duration look better.

At matched cadence (`tc2-*`, 12 visits per arm), median spacing was 385 and 388 ms on the two earlier engine builds. Immediate reopen p95 was 127.2 ms on **both**. These controls implicate the busy Assembly path but do not isolate a single safe rollback. The paired tail remains a release concern. The next check should separate the queued input and presentation intervals on this path without delaying the first response, weakening hit tests or moving menu initialization into startup.

**Bounded compositor experiment** — The positioning code already sets `will-change: transform` on high-DPR wrappers. The large presentation residual justified trying that hint at DPR 1. We injected only a stylesheet, with an empty-style control, no menu preload and no change to motion, focus, input timing or component code. Three alternating two-visit pairs per route are screening data. We verified computed `auto` versus `transform` in the measured document. See `qhint-{assembly,composition}-{0,1}` and `qinside-menus-{0,1}` with patches under their respective `*-trial` directories. The earlier `qhint-menus` and `qembed-menus` attempts left the child frame at `auto` in both arms and were excluded. All verified actions passed. First / repeat ET p95 changed from 88/56 → 88/56 ms on Assembly, 46/30 → 40/36 on Composition, 40/24 → 40/38 on Select and 40/30 → 46/32 on Sort notes. Reject the hint. It did not consistently reduce presentation cost and the trial gives no evidence of a 20 ms visible tail.

### C2 fixture, separate from real pages

The immutable `c2-builds/{baseline,post-exp2}-{uninst,diag}` fixtures use Wasm prefixes `497d54ef/551cb38f` and `121383b0/d917be7c` respectively. The fixture isolates the engine through `ae7b1d1`, before the docs embed change and the geometry correction. At 1280 × 900 with 500 hosts, 100 visible and 400 offscreen, compare the uninstrumented traced animation callbacks separately from the untraced intervals and diagnostic per-tick counts. Callback duration does not prove presented frames.

The original `c2-morph/{baseline,post-exp2}-uninst` **synthetic** busy Composition controls had ten Event Timing entries each. Select ET p95 was 28.4 → 32 ms and its fixture usability p95 was 24.2 → 50.1 ms. Dropdown ET p95 was 32 → 32 and fixture usability was 14.4 → 18.5 ms. These short mixed first/repeat samples have a different probe and cannot substitute for the full-page workloads above.

Three serial paired repeats used `--only-500`, the same seed and verified original digests. See `phase92c3/sweep-{baseline,post-exp2}-{uninst,diag}-{1,2,3}`. Each value below is one run's p95 in ms. The counter builds confirmed the requested active and visible counts. The idle case and every post-interaction idle trace recorded zero animation callbacks.

| Control | Baseline | Engine through Exp 2 |
| --- | --- | --- |
| One pointer-active, callback | 32.231 / 32.160 / 32.032 | 0.953 / 1.155 / 0.846 |
| One keyboard pulse, callback | 31.484 / 31.720 / 31.814 | 1.474 / 1.488 / 1.502 |
| Ten simultaneous, callback | 33.177 / 33.761 / 33.728 | 4.198 / 4.334 / 5.511 |
| 100 simultaneous, callback | 54.362 / 48.899 / 51.519 | 30.466 / 33.110 / 30.499 |
| 100 simultaneous, untraced callback interval | 64.11 / 50 / 50 | 33.4 / 33.4 / 33.4 |

- **Sparse activity.** Each pointer tick still visits 500 hosts. Computed bodies fell from 35.414 to 1 and rect reads from 34.540–34.552 to 0.118. The measured sparse callback is below the new 5 ms application goal. This is only one part of a frame.
- **Dense activity.** The 100-active case misses the existing 10 ms and tighter 5 ms objectives. Across the three untraced engine runs, 119/161 callback intervals exceeded 16.7 ms, with one above 50 ms. Actual missed presentations remain unknown. `phase92c3/fix1-profile/profile.patch` added diagnostic timers only in a short mirror. Build `8d1c3ef21fb6` averaged 0.934 ms generating points, 5.188 ms serializing paths and 2.844 ms writing the body SVG `d` attributes per tick across 59 dense ticks. The corresponding one-pointer means were 0.016, 0.084 and 0.101 ms. Timer overhead is included. The separate uninstrumented Exp 2 traces independently showed 379–411 ms UpdateLayoutTree, 42–45 ms Layout, 27–29 ms PrePaint and 94–104 ms Paint per 1.54–1.63 second marked interval. `trace-summary.py` merges overlapping complete events of each type on the marker thread and clips them to the marked window. Categories can overlap. Do not add them to each other or to the diagnostic Wasm timings.
- **Lifetime.** Each of the 12 runs completed 20 mount/unmount cycles in 14.48–15.01 seconds. Mounted DOM and SVG counts returned to baseline. Final unmount removed all morph SVGs. The uninstrumented listener count was 8,031 at cycles 0/1/10/20. The initial diagnostic read added 13, then stayed at 8,044 at all four checkpoints. After GC the uninstrumented heap grew 115–153 kB and the diagnostic heap 748–795 kB. These short endpoints cannot establish sustained heap growth or long-term stability.

### Reproducing the checks

Use `DOCS_PUBLIC_DIR`, `GALLERY_PUBLIC_DIR`, `DOCS_EXPECTED_HOST_SHA256` and `DOCS_EXPECTED_EMBED_SHA256` from the same row group above. Run from the branch root with the existing development tools. Substitute fresh output names each time. `--preset=openings` deliberately omits unrelated state sweeps and tracing. Retain a failed run and use a different ID for a follow-up. A pooled report exits unsuccessfully if a constituent failed.

```sh
just mirror just check
just perf-test-release
just docs-smoke --skip-build --dir="$DOCS_PUBLIC_DIR"
node --test tools/c2-morph/*.test.mjs
node tools/c2-morph/select_attribution.mjs --label="$BUILD_LABEL" --p3-check --gpu=hardware \
  --docs-dir="$DOCS_PUBLIC_DIR" --expected-host-sha256="$DOCS_EXPECTED_HOST_SHA256" \
  --expected-embed-sha256="$DOCS_EXPECTED_EMBED_SHA256" --out-dir="$NEW_GEOMETRY"
node tools/c2-morph/hover.mjs "$GALLERY_PUBLIC_DIR" "$NEW_HOVER_JSON"
node tools/perf/run.mjs --preset=openings --dir="$DOCS_PUBLIC_DIR" --gpu=hardware \
  --strict-idle --no-traces --seed=20261227 --visits=10 --out-dir="$NEW_ROOT" \
  --workloads=p3 --conditions=full-page,isolated --run-id="$FRESH_ID"
node tools/perf/reanalyze.mjs "$NEW_REPLAY" "$SAVED_RUN"
node tools/perf/reanalyze.mjs "$NEW_POOL" "$BATCH_ONE" "$BATCH_TWO" "$BATCH_THREE"
node tools/c2-morph/run.mjs --only-500 --gpu=hardware --seed=20261227 \
  --dir="$C2_GALLERY" --mode="$C2_MODE" --out-dir="$NEW_SWEEP"
```

For the real pages substitute `--workloads=p1,p2,p3 --conditions=full-gallery`. For touch use `--workloads=p3 --conditions=main-only --profiles=mobile-390-touch,mobile-320-touch --reps=10`. C2 mode is `diagnostic` or `uninstrumented` on its matching build. All cited runs live outside Git.

### C3 review decision

The short mirror passed `just check` before every commit and `just check-features` across all seven native and Wasm tiers. With `morph-metrics` enabled, all 450 library tests and both native and Wasm Clippy passed. The focused Node tests passed 34/34.

The corrected release's focused `fix1-behavior` check used one desktop visit with three warm reps, the standard assertion path and 23 diagnostic traces. It passed 74/74 assertions, 84/84 actions, 8/8 neutral/outside pairs and 20/20 Sort notes cycles in both scopes. Full-gallery keyboard Variant took 24 ms in each of Assembly and Composition. This checks behavior only.

**Upstream parity remains open.** The same upstream rest comparison of nine specimens in light and dark at 390 and 1280 px passed 12/36 on each release. Button, Select, MultiSelect, Combobox, Organism Assembly and Organism Composition differed in all four conditions. The sorted differences, counts and 24 failing gallery images matched across pre, post and fix1. See `phase92c3/parity-{pre,post,fix1}-rest`. The local comparison established no new mismatch in this set. It cannot establish full upstream equivalence.

**Keep the acceptance gate open.** Retain the tested C3 measurement and invalidation changes locally for review. A wholesale rollback would lose the verified hover correction and the sparse-activity gains. Do not advance to graphics work while the immediate Assembly reopen is unresolved. Test a narrower change against matched input cadence before accepting or reverting the engine work. Keep the active-frame and delivery budgets open. Startup improved and the initial load stayed within the primary embed scope, and the short lifetime checks found no per-cycle listener accumulation. The local runs do not verify optimized delivery, the current published site, power use, a physical low-end device, another engine or actual presented frames. The dashboard remains gated.

## 9.2C4 immediate Assembly reopen

**2026-12-28 · Review requested (experimental `cand1` reverted; C3 `fix1` retained).** Scope was limited strictly to the first immediate reopen (`rep0`) of Assembly's host Variant Select (`#studio-variant`) on desktop `1280 × 900` (`full-gallery`) and `390 × 844` emulated touch (`main-only`), reusing the digest-verified C3 `pre` (`5c61ff0`) and `fix1` (`85acee9`) builds as references. All C3 artifacts under `target/perf/phase92c3/` were left untouched.

### Per-visit correlation and CDP trace attribution

Inspecting C3 per-visit raw results (`r1-pre-1`, `r1-fix1-1`, `tc1-pre`, `tc1-fix1`, `tc2-fixexp1`) showed a correlation between first-reopen latency and `first-input` `dismissMs`:

- On desktop `r1-fix1-1`, all 4 visits with `first-input` `dismissMs` of `23.3–29.6 ms` reopened at `rep0` ET `40 ms` (`inputDelay ≤ 0.9 ms`, `presentationDelay 33.3–33.9 ms`); 5 of 6 visits with `dismissMs` of `52.2–67.0 ms` slipped to `rep0` ET `64–72 ms` (`inputDelay 12.3–13.8 ms`, `presentationDelay 45.5–53.6 ms`).
- On matched-cadence touch `tc1-fix1`, visits with `dismissMs` of `23.1–25.3 ms` reopened at `88 ms` (`click proc 5.0–5.5 ms`, `SelectContent` still mounted); visits with `dismissMs` of `51.4–65.5 ms` slipped to `120–136 ms` (`inputDelay 60.2–75.5 ms`, `presentationDelay 52.6–61.0 ms`, `click proc 14.0–15.0 ms` after `SelectContent` unmounted). The same `dismissMs` jump (`24.9 → 40.0–65.6 ms`) already appeared in `b6402b9` alone (`tc2-fixexp1`).

Paired CDP traces (`target/perf/phase92c4/diag-traces/{pre,fix1}-{desktop1280,touch390}.trace.json.gz` and `.recs.json`) covering `first-input → Escape → rep0 → Escape → rep1` separated the main-thread work on the shared renderer process:

1. **Iframe Assembly animation (`~6.8 ms`/frame).** During `first-input` and `rep0`, C4 attributed `~3.5 ms` of `FireAnimationFrame` and `~3.3 ms` of `UpdateLayoutTree` to the main embed. Later opens fell to `24–32 ms` desktop and `56–72 ms` touch. [D3 corrected the phase attribution](#92d3-frame-priorities-and-review). This route starts scattered. The timings do not establish automatic gathering or a transition to settled between repeats.
2. **Host `SelectContent` animation (`~5.0 ms`/frame):** Simultaneously, the host document runs `use_flow_appearance` / `use_flow_group` on `DIV#cojeev-select-1` (`~1.1–1.5 ms` `FireAnimationFrame` + `~3.7–4.0 ms` `UpdateLayoutTree` on `114` elements every frame during enter and exit).
3. **Saturated `16.7 ms` frame cliff + deferred morph repaint:** Host + iframe already consume `13.5–16.0 ms` per `BeginMainFrame` in both `pre` and `fix1`. In `fix1`, `b6402b9`'s deferred `Live::repaint_batch()` inside `morph::tick` (after `lane::tick`) also forced a `3.7 ms` `UpdateLayoutTree` (`els=117`, `:has(> svg.v-morph)` invalidation) inside `FireAnimationFrame`.

### Tested hypothesis (`cand1`) and screening comparison

**Hypothesis.** Completing `Host::sync()` in-place repaints synchronously during the MutationObserver microtask (reusing the already-fetched `CssStyleDeclaration` without toggling `.v-morph` when `background-color` is opaque, as on `SelectContent`) and flushing remaining morph repaints before `lane::tick` in `frame.rs` would keep `Live::repaint_batch()` out of the busy `BeginMainFrame` and restore `pre`'s `rep0` latency while keeping C3's sparse morph, geometry and hover gains.

**Artifacts.** All 9.2C4 artifacts live under `target/perf/phase92c4/`. `cand1-docs` was built serially in the short mirror with the same local release toolchain (no `wasm-opt`):

| Build | Payload | Bytes (raw / gzip -9) | SHA-256 |
| --- | --- | ---: | --- |
| `phase92c4/cand1-docs` | Host | 4,391,674 / 1,596,539 | `82e4442d86a105617bb947169fd1ac00f0358b59dfdaca8b0e79fb53096edfa9` |
| `cand1` | Embed | 6,088,104 / 2,176,565 | `7641492948847a820c165e8ca2bc369749245291a14fe4f5b6df78ee55a84ee8` |

**Focused screening (`phase92c4/screen1/`).** Six fresh visits per arm across `pre`, `fix1` and `cand1` in interleaved order on the idle Radeon 780M host, hardware GPU, seed `20261227`, zero traces, verifying exact host and embed SHA-256 digests. All 72 assertions passed (6/6 per run), 0 rejected runs, 0 responses ≥200 ms. Immediate cadence used `phase92c3/ablation/perf/run.mjs` (`--reps=3`); 320 ms matched cadence used `phase92c3/tc1-cadence/perf/run.mjs` (`--reps=1`). Values below are `median / p95` in ms for `host-variant-select` `rep0` (plus `first-input` `dismissMs`, actual `first→rep0` dispatch spacing and subsequent `rep1+` ET). Processing (`proc`) is `pointerdown` on desktop and `click` on touch; `usable` is `usableMenuMs` from capture dispatch (excluding pre-dispatch queueing).

| Condition | Arm | First `dism` | Actual spacing | `rep0` ET | `rep0` delay | `rep0` proc | `rep0` pres | `rep0` usable | `rep1+` ET |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Desktop `full-gallery`, immediate (`desk-imm`) | `pre` | 33.7/38.3 | 217.9/226.4 | 40.0/40.0 | 0.8/1.0 | 8.3/9.9 | 30.9/31.1 | 8.3/9.7 | 24.0/40.0 |
| Desktop `full-gallery`, immediate (`desk-imm`) | `fix1` | 31.0/58.8 | 219.7/267.0 | 40.0/52.0 | 0.7/1.0 | 5.9/6.5 | 33.6/44.6 | 5.8/6.4 | 24.0/32.0 |
| Desktop `full-gallery`, immediate (`desk-imm`) | `cand1` | 37.2/58.6 | 233.0/271.0 | 40.0/52.0 | 0.8/1.2 | 7.5/8.6 | 32.3/43.9 | 7.3/8.4 | 24.0/27.6 |
| Desktop `full-gallery`, 320 ms cadence (`desk-cad`) | `pre` | 28.1/40.1 | 336.5/337.6 | 36.0/40.0 | 0.8/1.0 | 8.4/10.3 | 26.7/31.2 | 8.3/10.0 | — |
| Desktop `full-gallery`, 320 ms cadence (`desk-cad`) | `fix1` | 25.3/38.4 | 336.1/351.8 | 32.0/46.0 | 0.9/10.0 | 6.0/6.8 | 25.3/31.9 | 6.0/6.7 | — |
| Desktop `full-gallery`, 320 ms cadence (`desk-cad`) | `cand1` | 25.6/37.2 | 336.6/347.1 | 40.0/48.0 | 1.1/12.4 | 7.1/7.9 | 30.1/32.0 | 7.0/7.8 | — |
| Touch 390 `main-only`, immediate (`touch-imm`) | `pre` | 24.6/54.9 | 269.9/294.3 | 96.0/114.0 | 53.0/61.1 | 7.5/8.1 | 42.5/52.9 | 10.0/13.5 | 56.0/59.6 |
| Touch 390 `main-only`, immediate (`touch-imm`) | `fix1` | 51.9/53.7 | 303.2/319.5 | 120.0/132.0 | 63.0/74.4 | 5.4/5.5 | 56.7/57.6 | 11.9/12.9 | 56.0/88.0 |
| Touch 390 `main-only`, immediate (`touch-imm`) | `cand1` | 48.9/52.4 | 302.6/315.1 | 108.0/132.0 | 58.0/74.9 | 6.1/6.6 | 49.4/56.9 | 11.0/13.1 | 56.0/79.2 |
| Touch 390 `main-only`, 320 ms cadence (`touch-cad`) | `pre` | 31.5/64.5 | 377.4/401.2 | 88.0/132.0 | 46.8/77.3 | 7.8/15.0 | 40.8/55.7 | 10.4/18.8 | — |
| Touch 390 `main-only`, 320 ms cadence (`touch-cad`) | `fix1` | 49.1/53.7 | 385.2/390.3 | 96.0/120.0 | 49.4/67.2 | 10.2/16.8 | 44.2/55.6 | 15.1/30.6 | — |
| Touch 390 `main-only`, 320 ms cadence (`touch-cad`) | `cand1` | 47.0/61.2 | 385.2/390.5 | 104.0/120.0 | 53.0/66.9 | 11.3/15.5 | 46.6/58.9 | 14.1/23.0 | — |

### C4 decision, blocker and smallest next step

- **Decision: Revert `cand1`, keep C3 `fix1`, hold 9.2D pending review.** `cand1` failed to recover `rep0` ET p95 on desktop (`desk-imm 52.0 ms`, `desk-cad 48.0 ms`) or touch (`touch-imm 132.0 ms`, `touch-cad 120.0 ms`), left the bimodal `first-input` `dismissMs` jump intact (`48.9–58.6 ms`), and gave back `+0.7–1.6 ms` of `rep0` processing speed (`5.9 → 7.5 ms` desktop, `5.4 → 6.1 ms` touch click). Only the experimental Rust edits in `morph.rs` and `frame.rs` were reverted; no acceptance sweep was run on an ineffective candidate.
- **Why the blocker persists.** Moving morph repaint timing alone cannot remove the `13.5–16.0 ms` per-frame load shared between the animating `organism-assembly` iframe (`~6.8 ms`/frame) and the host `SelectContent` enter/exit animation (`~5.0 ms`/frame, `114`-element `UpdateLayoutTree`). At matched cadence on touch (`touch-cad`), `pre` itself hit `132.0 ms` p95 (`max 136.0 ms`) while `fix1` hit `120.0 ms`, matching C3's `tc2` finding (`127.2 ms` on both earlier engine builds). Both `pre` and `fix1` keep desktop `rep0` processing and usable menu well under the `10 ms` aim (`fix1` `5.9/6.5 ms` proc, `5.8/6.4 ms` usable), while Event Timing remains quantized around `16.7 ms` VSync boundaries and the `20 ms` visible-feedback aim stays unverified.
- **Smallest next decision (pick one without rolling back C3):**
  1. **Host menu style-recalc follow-up (menu/motion scope):** Reduce the host `SelectContent` `3.7–4.0 ms` per-frame `114`-element `UpdateLayoutTree` during open/close (e.g., stop mutating inherited `--glide-*`/`--hov-*`/`--trail-*` CSS custom properties on `DIV#cojeev-select-1` when animating the three layer children) to move busy Assembly frames cleanly below `16.7 ms`.
  2. **Defer to 9.2D frame-priority coordination:** Keep `fix1` as the C3/C4 baseline (retaining sparse morph, geometry, hover and faster click processing) and address the shared-thread `organism-assembly` iframe contention directly in 9.2D.

### 9.2C4 review decision

Take the host menu follow-up first in [9.2D1](PHASE_9.md#92d1--menu-style-recalculation). Keep `fix1` as the runtime reference. The six-visit screen rules out adopting `cand1` on this evidence. It does not establish an acceptance percentile or identify the cause of the regression.

Across the complete `fix1` diagnostic traces, the 31 desktop `UpdateLayoutTree` events with 114 elements had a median duration of 3.75 ms. The 26 touch events with 111 elements had a median of 3.84 ms. These groups describe individual events, not every frame. Counts alone cannot attribute them to a given CSS property. Confirm ownership and scope before changing the shared motion driver.

## 9.2D1 menu style recalculation

**Isolation.** A changed inline style on Select can invalidate descendants even if the only consumer is a travelling highlight. In `target/perf/phase92d1/`, `identify.mjs` records the old and new CSSOM values, a trace and checked P3 actions in a fresh page. The `fix1` desktop baseline changed hover geometry 20–21 times, hover opacity 25 times and both pill and trail opacity 15 times. It also changed each presence property 27 times. These were distinct values after the existing deduplication.

Each diagnostic below covers `UpdateLayoutTree` events **starting** in the 400 ms from the first reopen mark, split by CDP frame ID. Entries give the sum of affected element counts across events (a node can recur) and the sum of event durations in ms. The last column gives time in child frames. Each arm used a fresh context, with normal Assembly motion throughout. Suppression was diagnostic only. All 20 traced actions opened, dismissed and returned focus.

| Temporary host control | Desktop elements / ms | Touch 390 elements / ms | Children ms, desktop / touch |
| --- | ---: | ---: | ---: |
| Unmodified writes (`d0/t0`) | 3,057 / 106.15 | 3,014 / 107.04 | 69.60 / 73.76 |
| Suppress flow layer custom properties (`d1/t1`) | 665 / 39.27 | 642 / 42.12 | 68.14 / 69.87 |
| Suppress scale and translate (`d2/t2`) | 1,707 / 72.20 | 2,681 / 107.72 | 76.19 / 62.64 |
| Suppress opacity (`d3/t3`) | 3,169 / 110.38 | 2,903 / 109.42 | 70.80 / 75.11 |
| Suppress all three presence properties (`d4/t4`) | 2,841 / 100.24 | 2,674 / 100.20 | 69.77 / 73.50 |

The flow control reduced host events affecting at least 80 elements from 26 to three on both profiles. Popup transforms also change the geometry measured for hover. The control isolates a **group** of writes. It cannot explain the historical difference between `pre` and `fix1` or establish a visible response time.

**Candidate `layers`.** Only on Select, route hover x, y, width and height and the three opacities to private span properties while travelling. Keep settled values on the group and let host `!important` and direct layer rules win. During travel, code reading these seven inline host values could see `initial`. The other menu consumers, iframe, presence, scheduling and motion curves were left alone. See `layers/candidate.patch`, `layers/docs` and `layers/wasm.sha256`. Like C3, the local build used dx 0.7.12 with its 0.7.10 mismatch warning and no additional Oz pass.

| Release payload | Wasm raw / gzip -9 B | CSS raw / gzip -9 B | Wasm SHA-256 |
| --- | ---: | ---: | --- |
| Host | 4,392,647 / 1,596,593 | 693,107 / 106,306 | `498932ae4e59ba58226e8d1b93f25c78da6400280f6acb22cd84c2df2c52422a` |
| Embed | 6,089,055 / 2,177,098 | 688,608 / 102,949 | `3c79bea4d20007692ab7680867c19fd85695365016286d6f65a3aec0cde7e901` |

With the actual motion running, `dc/tc` recorded 1,265 / 58.12 ms desktop and 1,061 / 53.69 ms touch in the same reopen window. The child frames still took 73.26 and 69.89 ms. The fake-clock `frames.mjs` control matched all 42 desktop observations in `frames-fix1.json` and `layers/frames.json` across light and dark, ordinary styles, host overrides and child overrides. It compared computed geometry, paint, focus, highlight and state at open, ArrowDown, exit, reversal, travel, rest and final removal. Upstream pixel parity remains open.

**Untraced screen.** `q1` then reverse-order `q2` used the C3 `ablation` and `tc1-cadence` runners, Chromium 159, Radeon 780M, seed 20261227 and verified Wasm. Desktop was 1280 × 900 full gallery, touch was emulated 390 × 844 main only. Each arm has six fresh visits per condition, one first open, one reopen and, for immediate only, two later repeats per visit. The 320 ms control targets time since first capture. Spacing below is the difference between actual pointerdown start times. Processing is pointerdown on desktop and click on touch. Presentation is the Event Timing residual for pointerdown. Usability starts at capture. Values are median / interpolated p95 ms for screening only. See `screen-6.json` for counts, maxima, readiness and capture spacing, and [C4](#tested-hypothesis-cand1-and-screening-comparison) for the preserved `pre` comparison.

| Condition | Arm | First ET | First dismissal | Spacing | Reopen ET | Delay | Processing | Residual | Usable | Later ET |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| desk-imm | fix1 | 88.0/88.0 | 31.6/65.5 | 228.3/269.8 | 40.0/68.0 | 0.8/9.8 | 5.8/7.0 | 33.8/51.9 | 5.8/6.9 | 24.0/32.0 |
| desk-imm | layers | 80.0/88.0 | 49.5/59.9 | 235.8/258.5 | 56.0/56.0 | 0.8/0.9 | 5.9/6.8 | 48.7/49.6 | 5.8/6.7 | 48.0/56.0 |
| desk-cad | fix1 | 88.0/88.0 | 30.9/58.6 | 335.9/346.9 | 44.0/60.0 | 6.5/12.2 | 6.2/7.0 | 31.4/41.8 | 6.1/6.9 | — |
| desk-cad | layers | 76.0/88.0 | 50.0/60.2 | 333.9/336.0 | 56.0/68.0 | 0.9/8.2 | 6.2/8.1 | 49.0/54.2 | 6.0/8.0 | — |
| touch-imm | fix1 | 148.0/164.0 | 38.7/61.7 | 300.9/322.4 | 108.0/136.0 | 58.1/79.4 | 5.2/5.4 | 48.9/57.2 | 9.9/12.5 | 56.0/88.0 |
| touch-imm | layers | 156.0/168.0 | 52.8/53.4 | 317.9/329.8 | 120.0/120.0 | 65.5/66.0 | 5.2/5.5 | 54.1/56.1 | 12.1/12.4 | 112.0/136.0 |
| touch-cad | fix1 | 152.0/158.0 | 52.2/66.0 | 386.0/397.9 | 128.0/136.0 | 75.7/83.0 | 16.3/19.2 | 52.9/53.7 | 29.0/35.3 | — |
| touch-cad | layers | 156.0/166.0 | 52.1/60.0 | 388.1/397.5 | 120.0/132.0 | 64.3/71.8 | 14.2/15.2 | 55.4/60.5 | 19.5/23.6 | — |

Assembly passed 144/144 actions with no rejections or ≥200 ms responses. The three-visit desktop Composition control passed 12/12 actions with first ET 40/47.2 ms and repeat 24/24 ms in both arms. The first `screen` invocation omitted expected hashes and failed before sampling. `shared-pilot` incorrectly checked removal during exit and expected pointer-open DropdownMenu to move the highlight without navigation. Both failures are retained.

The [menu diagnostic](../tools/perf/d1-menu.mjs) checks the same popup node through Escape and reopen, keyboard highlight, focus and removal, including Sort notes as an independent shared consumer. Run `node tools/perf/d1-menu.mjs <docs-root> <new-directory> desktop` and repeat with `touch`. The two releases passed all 16 arms in `probe2*`. Forced remount failed the same-node assertion in `remount`. Reduced-motion Escape, selection, stable scroll and focus passed both profiles on both releases in `quiet.log`.

**Decision — revert `layers`.** Despite less host style work and a lower immediate ET tail in this screen, median desktop reopen rose from 40 to 56 ms and touch from 108 to 120 ms. Desktop also worsened at comparable spacing. Later medians rose from 24 to 48 and 56 to 112 ms. Keep the test and the C3 runtime. No acceptance campaign for this candidate. `just mirror just check` covers the retained checkpoint. The historical regression, actual presentation and the device gates remain open.

## 9.2D2 dense SVG motion

The D1 checkpoint `a9d0e3a` left the C3 runtime intact. The [SVG serializer](../crates/ariadyne-ui/src/motion/geometry.rs) used general decimal formatting for each coordinate of each control and endpoint. The candidate writes the digits of ordinary hundredths directly into the existing path string. If multiplying the magnitude by 100 gives a half-integer, multiplication could have rounded onto that boundary from either side. Use the existing formatter there, above the four-digit range and for nonfinite inputs. There is no new cache, retained buffer, precision change, scheduler or DOM policy.

**Diagnostic pair.** All D2 artifacts are under `target/perf/phase92d2/` unless noted. Applied the original `phase92c3/fix1-profile/profile.patch` only in the short mirror. Reused the exact instrumented reference (`8d1c3ef21fb6`) and compared `fast-diag` (`04b92f9b8dcc`) on the Radeon 780M, 1280 × 900, 500 mounted and 100 visible, seed 20261227. Times include counter overhead. The first `fast-diag-1` preflight matched the parent shell containing a build command. Exclude it. `base-diag-2` and `fast-diag-2` had no competing processes.

| Activity | Ticks, base → fast | Point generation ms/tick | Serialization ms/tick | Body DOM write ms/tick | Writes per tick, both |
| --- | ---: | ---: | ---: | ---: | ---: |
| Pointer, one | 93 → 92 | 0.011 → 0.010 | 0.103 → 0.016 | 0.087 → 0.095 | 1 |
| Keyboard, one | 99 → 99 | 0.014 → 0.019 | 0.084 → 0.021 | 0.074 → 0.064 | 1 |
| Keyboard, 100 | 54 → 71 | 1.028 → 1.013 | 6.887 → 1.252 | 2.922 → 2.775 | 100 |

The original [C3 profile](#c2-fixture-separate-from-real-pages) averaged 5.188 ms of dense serialization. The new reference is slower, so use the nearby pair for the comparison. Every body attribute write corresponded to a changed path. Skipping any of these would drop distinct contours.

**Fidelity.** The five native geometry tests include differential checks on both signs, adjacent floats, signed zero, range boundaries and displaced normals. Removing the half-integer guard in `negative` failed at `0.995` (`1.00` instead of `0.99`). The initial `paths-pilot` matched the two releases but failed the one-active assertion on both. Scrolling under the pointer reached five other controls. The [path control](../tools/c2-morph/path-control.mjs) parks it in the verified neutral corner before scrolling and retains the exact changed-index check.

Run `node tools/c2-morph/path-control.mjs <base-public> <candidate-public> <new-directory>` with release C2 fixtures. Both `paths-diag` and `paths-uninst` matched all 29,500 paths across 45 sparse and 14 dense snapshots, including 16, 64, 160, 320 and 640 ms samples, settling, resize and restore, theme changes and offscreen return. The two counter modes also agreed. There were no settled body writes. The controlled clock is only for geometry.

**Release fixture.** Built `base` (`1834ae2fae9d`) and `fast-uninst` (`5f9ab6fcb71e`) serially with `--features c2-fixture`. Ran the [existing runner](../tools/c2-morph/run.mjs) with `--only-500 --mode=uninstrumented --gpu=hardware --seed=20261227`. Batches 1 and 3 ran reference first, batch 2 candidate first. The two p95 columns list each run in ms. Callback durations come from a separate trace pass. Interval counts come from the untraced pass across all three runs. The 16.7 ms threshold includes rounding near 60 Hz. These intervals cannot establish frame presentation.

| Activity | Arm | Traced callback p95 | Untraced interval p95 | >16.7 ms | >50 ms |
| --- | --- | ---: | ---: | ---: | ---: |
| Pointer, one | base | 1.003 / 0.96 / 0.949 | 16.7 / 16.8 / 16.7 | 49/270 | 0 |
| Keyboard, one | base | 1.479 / 1.581 / 1.53 | 16.755 / 16.7 / 16.7 | 56/270 | 0 |
| Keyboard, ten | base | 4.119 / 4.093 / 4.137 | 16.8 / 16.7 / 16.755 | 77/270 | 0 |
| Keyboard, 100 | base | 30.514 / 29.878 / 30.669 | 33.4 / 33.4 / 33.4 | 120/161 | 0 |
| Pointer, one | fast-uninst | 0.973 / 1.095 / 1.011 | 16.7 / 16.7 / 16.755 | 59/270 | 0 |
| Keyboard, one | fast-uninst | 1.561 / 1.546 / 1.557 | 16.7 / 16.7 / 16.8 | 74/270 | 0 |
| Keyboard, ten | fast-uninst | 3.697 / 4.359 / 3.718 | 16.8 / 16.7 / 16.7 | 60/270 | 0 |
| Keyboard, 100 | fast-uninst | 27.27 / 25.392 / 26.036 | 33.4 / 33.4 / 33.4 | 112/186 | 0 |

Dense callback p95 fell in all three pairs. The median of those p95s fell 14.7% (30.514 → 26.036 ms). Dense interval p95 stayed at 33.4 ms even with more callbacks in the fixed window. One-active p95 remained below 1.6 ms. The 100-active case misses both the 10 ms and 5 ms goals.

In the separate dense traces over 1.53–1.65 s, the candidate ran 41–43 callbacks versus 39–40. Style work stayed substantial. Merged main-thread UpdateLayoutTree durations were 392–415 → 426–470 ms, Layout 45–47 → 46–52 ms, PrePaint 28–29 → 29–32 ms and Paint 102–105 → 106–112 ms. These are per-window totals for different numbers of draws. Categories can overlap. All six release runs had zero idle callbacks, including after stimulation. Over 20 mount cycles per run the mounted listener count held at 8,031 and DOM and morph counts returned to baseline. The final unmount left 17 listeners and no morph SVGs. Post-GC heap changes were +122–130 kB in the reference and +120–145 kB in the candidate. These endpoints do not establish a long-term trend.

**Real pages.** The release host in `fast/docs` was 4,390,669 / 1,596,224 bytes raw / gzip-9 (`653bf0834b0bdad91d48c2e3556b9fbc08d9a0f1b38bdec9b06b8197a7d4a2f0`). Embed was 6,087,074 / 2,177,164 (`b767b71b2e3259d45cf201a5fec67c7a63bd77e110fb50502b872de423661f5a`). Relative to [fix1](#92c3-validation) the compressed increases were 203 and 424 bytes. CSS stayed at 692,153 / 106,132 and 687,654 / 102,758 bytes respectively. Same local dx 0.7.12 with Dioxus 0.7.10, no wasm-opt.

The three-visit screen `q1` passed 84/84 actions. Immediate Assembly reopen medians were 40 → 40 ms desktop and 120 → 88 ms touch. Matched-cadence medians moved the other way. Keep the pilot separate. The affected verification pairs `a1`, `a2`, `a3` used the same arm order as the fixture and ten fresh visits per arm and condition per batch. Each run verified its release, checked the idle host and used the C3 runners, seed 20261227, hardware Chromium 159, no traces. Desktop used 1280 × 900 full gallery, emulated touch 390 × 844 main only. Composition is the desktop comparison. `cad` targets 320 ms from first capture. Actual spacing uses pointerdown start times.

Values are median / interpolated p95 in ms across 30 first opens and 30 first reopens per row. Immediate Assembly also has 60 later repeats. ET adds the maximum and its first visit (1–30 across batches). Ready is time to primary control readiness. Processing is pointerdown on desktop and click on touch. Usability starts at capture. The pointerdown ET residual is an estimate with 8 ms event quantization. It cannot time visible feedback. See `a3.json` for counts and maxima and [C4](#92c4-immediate-assembly-reopen) for the preserved six-visit `pre` and `fix1` comparisons.

| Condition | Arm | First ET | Ready | Delay | Processing | Residual | Usable | Dismiss |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| desk-imm | fix1 | 72.0/88.0/88 v4 | 951.5/995.8 | 2.0/9.3 | 22.9/25.0 | 47.9/62.3 | 22.5/24.6 | 25.8/65.8 |
| desk-imm | fast | 88.0/88.0/88 v8 | 948.5/1011.6 | 2.1/9.6 | 22.7/26.4 | 54.2/63.2 | 22.3/25.7 | 36.7/66.2 |
| desk-cad | fix1 | 88.0/88.0/88 v1 | 935.0/1016.4 | 2.1/9.6 | 22.7/24.6 | 55.9/63.5 | 22.3/24.2 | 38.1/66.2 |
| desk-cad | fast | 84.0/88.0/88 v1 | 928.5/1007.4 | 2.0/8.9 | 22.9/24.6 | 55.0/62.7 | 22.6/24.0 | 36.5/66.2 |
| touch-imm | fix1 | 144.0/160.0/168 v15 | 770.0/850.2 | 62.9/74.7 | 21.2/22.8 | 77.5/94.4 | 31.1/33.1 | 24.5/64.0 |
| touch-imm | fast | 148.0/160.0/168 v15 | 771.0/847.6 | 63.3/75.4 | 21.6/23.1 | 78.0/96.0 | 31.2/33.3 | 51.3/71.6 |
| touch-cad | fix1 | 144.0/152.0/152 v2 | 771.5/831.1 | 62.6/75.5 | 21.1/23.2 | 77.2/91.2 | 30.9/33.3 | 52.0/65.6 |
| touch-cad | fast | 144.0/160.0/160 v5 | 770.5/833.1 | 62.3/75.6 | 21.2/23.3 | 75.8/95.9 | 31.1/33.8 | 51.4/64.5 |
| comp-imm | fix1 | 40.0/48.0/48 v2 | 917.0/1002.2 | 2.1/2.6 | 25.1/26.6 | 13.1/18.3 | 24.6/26.1 | 29.1/34.4 |
| comp-imm | fast | 40.0/44.4/48 v7 | 917.5/1006.2 | 2.1/8.0 | 25.2/26.8 | 12.5/13.6 | 24.8/26.3 | 24.4/34.6 |

| Condition | Arm | Spacing | Reopen ET | Delay | Processing | Residual | Usable | Later ET |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| desk-imm | fix1 | 217.1/269.2 | 40.0/72.0/72 v13 | 0.7/12.7 | 5.7/6.7 | 33.7/53.2 | 5.7/6.6 | 24.0/32.0/40 v15 |
| desk-imm | fast | 225.2/281.5 | 40.0/64.0/64 v19 | 0.7/12.8 | 5.7/6.5 | 33.9/49.2 | 5.6/6.4 | 24.0/32.0/40 v2 |
| desk-cad | fix1 | 335.7/343.3 | 48.0/64.0/64 v5 | 0.9/12.4 | 6.0/6.4 | 33.0/49.1 | 5.9/6.3 | — |
| desk-cad | fast | 336.2/339.9 | 40.0/64.0/72 v8 | 1.0/12.6 | 5.8/6.4 | 33.1/49.5 | 5.8/6.4 | — |
| touch-imm | fix1 | 280.7/327.4 | 96.0/120.0/136 v4 | 53.3/64.4 | 5.2/5.5 | 42.8/56.8 | 7.8/12.8 | 56.0/88.0/88 v7 |
| touch-imm | fast | 304.1/320.2 | 120.0/136.0/136 v2 | 62.8/77.2 | 5.2/5.6 | 55.0/57.4 | 12.2/13.1 | 56.0/72.0/88 v3 |
| touch-cad | fix1 | 386.9/399.4 | 120.0/136.0/136 v2 | 61.6/81.8 | 14.2/15.2 | 53.1/60.8 | 23.8/34.1 | — |
| touch-cad | fast | 386.7/400.1 | 120.0/136.0/136 v1 | 62.5/79.0 | 14.2/16.4 | 52.7/61.0 | 19.5/35.0 | — |
| comp-imm | fix1 | 130.3/145.6 | 24.0/32.0/32 v9 | 0.9/8.6 | 6.3/7.0 | 16.8/17.8 | 6.3/6.9 | — |
| comp-imm | fast | 128.9/142.4 | 24.0/32.0/40 v13 | 0.8/8.8 | 6.5/7.1 | 16.6/17.8 | 6.4/7.1 | — |

**What passed and what failed.** All 720 Assembly actions passed. Composition passed 119/120. All 840 actions matched pointerdown, reached a usable item, dismissed and returned focus. No rejected runs or responses ≥200 ms. The table includes the failed action. One touch-cad fix1 reopen had no click timing, giving 29 processing observations for that cell. The table generator initially rejected that missing sample. No value was imputed.

- In `a2/comp-imm-fix1-a2` zero-based visit 4, first open shifted scrollY 440 → 432 while width stayed 1280. The extra `repeat2` pair passed 39/40 with the same failure on fast visit 9. No replacement of the original pair. Only those visits had readiness probes over a second (1,418 and 1,434 ms). The Composition probe first operates a button in the child, scrolling the host. Then the menu probe returns to the host trigger.
- `scroll1` recorded that handoff. `scroll2` reproduced the exact 8 px shift twice without opening a menu by interrupting a smooth scroll with the instantaneous return. In `scroll3`, observing the returned position for 150 ms before the first open gave 24/24 stable checked actions, including both releases. This diagnostic stays outside the distribution. The no-input control isolates a way for this setup to move without a menu. It cannot reconstruct the two missing scroll timelines. Both failed checks still count. Keep the strict stability threshold.
- Desktop immediate reopen ET p95 improved 72 → 64 ms. Desktop first-open median worsened 72 → 88 ms. Touch immediate reopen worsened 96/120 → 120/136 ms. There were 11/30 → 18/30 first dismissals above 39 ms on touch. Short and long dismissal groups had the same reopen medians on both builds (96 and 120 ms respectively). Across the three batches immediate touch reopen medians were 120/96/96 → 120/120/96 ms. At matched cadence, with median actual spacing 386.9 → 386.7 ms, touch reopen was unchanged at 120/136 ms. The quick screen pointed in the opposite direction. Neither conditioning on dismissal nor matching input spacing rules out a change to dismissal itself.

**Other checks.** The first release suite stopped because the gallery directory was missing (`fast/tests-missing-gallery.log`). Pointing `GALLERY_PUBLIC_DIR` at the digest-verified candidate gallery gave 68/68 tests with zero skips. Docs smoke passed 40/40. `fast/geometry` passed all 12 morph checks, live theme and both hero transparency checks. D1 reversal and shared consumer checks and reduced-motion selection, focus and scroll passed on desktop and emulated touch. In `local-parity.json`, all 72 desktop DOM and pixel comparisons matched. Rest comparisons against nine upstream specimens in light and dark at 390 and 1280 passed only 12/36 on each build. The sorted difference and pixel counts are identical (`sorted.diff`). These pre-existing discrepancies still need review.

**Decision — revert the formatter.** Serialization improved substantially, yet the dense interval tail stayed at 33.4 ms and the immediate touch distribution deteriorated in the acceptance pairs. A specific cause of that deterioration remains unproven. The guard on immediate Assembly response takes precedence. Preserve `formatter.patch`, the exact builds and failed runs. Keep the differential outline tests and browser control. The retained path test also rejects the unguarded candidate. All seven native and Wasm feature checks and `just mirror just check` cover the retained source. Use the unchanged C3 runtime in D3. Delivery, upstream parity, presentation, second engine, real devices and the original Assembly regression remain open.

## 9.2D3 frame priorities and review

**Workload correction.** [The docs example](../apps/docs-embed/src/examples/phase4_content_b.rs) starts scattered. [Automatic gathering](../apps/docs-embed/src/examples/phase7_webgl.rs) belongs to the hero widget. The P3 openings path requests no response probe and never presses Assemble. In `phases2.log`, both digest-verified `pre` and `fix1` were scattered before the Variant sequence and three seconds later. The hero went from scattered to assembling to usable (196, 834 and 2,593 ms after navigation). The first observer alone missed the initial child state, so check the child DOM directly. The historical C4 attribution of the work to automatic gathering and settling was unsupported. Preserve its raw timings. D1 and D2 measured the original page opening with active particles. The explicit Replay checks below measure both scatter and actual gathering.

**Build and control.** D2 at `64eeb8b` and C3 `fix1` have identical shipping source. Reuse the [verified releases](#exact-artifacts) with the same Chromium 159, Radeon 780M and hardware Vulkan. All D3 artifacts are under `target/perf/phase92d3/`. The [development fixture](../tools/perf/d3-fixture.mjs) puts a full 1280 × 1000 docs host and four 480 × 500 sibling embeds in a 2240 × 1000 viewport. It checks actual visibility, including iframe clipping. The standalone Profile has no particle canvas. Its Follow action runs alongside the 144-particle Composition in Assembly, the visible Reading/Writing chart, ShapeScene and ContourField. The chart is stationary during the combined run. The solo control toggles Writing.

The [frame control](../tools/perf/d3-frames.mjs) counts independent callbacks, then compares a shared FIFO queue and stable priority ordering in the same browser frame. Only this same-origin test shell coordinates documents. Inputs remain synchronous. The docs host runs before Assembly and Composition, then chart, then decoration. A renderer keeps its own internal order, including lane before outline. Child timestamps use their own time origins. No clocks or renderers ship from this control. The [runner](../tools/perf/d3-run.mjs) takes a release directory, a fresh output directory and one or more cases. For example, run `node tools/perf/d3-run.mjs target/perf/phase92c3/fix1-docs target/perf/new-d3 combined:native:pointer combined:fifo:pointer combined:priority:pointer gather:native:touch gather:priority:touch`. Append `:trace` to a case for a separate trace. Solo names are `assembly`, `composition`, `chart`, `shape` and `shader`.

**Diagnostic traces.** The seven `trace` cases use 1.50–1.51 s windows. CPU times in ms merge overlapping events of each type on the marker thread. Different columns can overlap. Calls count observed animation callbacks, including diagnostic overhead. Reads count bounding rects and getter calls for the five position, size and rotation property names across the documents. They are proxies. Draws count 2D arcs and WebGL draw calls.

| Workload | Calls | Rect / property reads | Arcs / GL draws | FireAnimationFrame | Style | Layout | PrePaint | Paint |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Assembly Replay | 88 | 15 / 12,876 | 12,672 / 0 | 495.6 | 52.8 | 223.2 | 27.2 | 68.4 |
| Composition Follow | 90 | 24 / 100 | 0 / 0 | 85.4 | 14.6 | 6.0 | 8.4 | 7.3 |
| Bar chart toggle | 42 | 0 / 0 | 0 / 0 | 104.0 | 71.2 | 2.3 | 5.1 | 4.1 |
| ShapeScene | 90 | 0 / 0 | 0 / 810 | 37.6 | 0 | 0 | 7.9 | 0 |
| ContourField | 90 | 0 / 0 | 0 / 90 | 27.1 | 0 | 0 | 9.3 | 0 |
| Combined native | 336 | 174 / 11,197 | 10,944 / 760 | 552.8 | 285.1 | 149.2 | 36.0 | 64.0 |
| Combined priority | 333 | 174 / 11,137 | 10,800 / 750 | 548.7 | 285.9 | 141.3 | 34.8 | 62.7 |

At DPR 1 the visible backing surfaces were 573 × 454, 432 × 300 and 430 × 258. Observed three distinct 2D contexts including two auxiliary contexts, and two WebGL2 contexts. Each GL renderer compiled two shaders and linked one program at initialization. Assembly's 76 native particle draws issued 144 arcs each. GPU time, memory, raster bottlenecks and presented frames remain unknown. There is no basis for lighter decoration or a lower backing resolution.

**Short comparison, no tracing.** One fresh visit per cell with instrumented scheduling. First and immediate reopen values are Event Timing ms. Pointer and touch use pointerdown. Keyboard uses keydown. These are diagnostics with 8 ms quantization. The gap column counts Assembly callback intervals over 25 ms (1.5 nominal 60 Hz periods) and total intervals. They indicate missed callback opportunities only. The `gather` window includes the 1,550 ms Replay timer and runs through the second dismissal. Its counts are not comparable with the fixed 1.5 s scatter windows.

| Case | Native ET | FIFO ET | Priority ET | Native gaps | Priority gaps |
| --- | ---: | ---: | ---: | ---: | ---: |
| Scatter pointer, `order` | 48 / 48 | 48 / 48 | 56 / 40 | 7/83 | 6/84 |
| Scatter pointer, reverse `compare` | 48 / 40 | 48 / 40 | 48 / 48 | 6/84 | 7/83 |
| Scatter keyboard, `compare` | 48 / 40 | — | 56 / 48 | 6/83 | 8/81 |
| Scatter touch, `compare` | 96 / 72 | — | 88 / 72 | 8/82 | 7/83 |
| Gather pointer | 48 / 48 | — | 48 / 40 | 7/152 | 5/148 |
| Gather keyboard | 56 / 48 | — | 64 / 40 | 8/147 | 6/149 |
| Gather touch | 96 / 72 | — | 88 / 96 | 6/156 | 7/153 |

Native order already put foreground work first in all 162 batches shared by the host and decorative scenes in the two pointer visits. FIFO inverted priorities in 160/160 such batches. Priority restored the intended order in 160/160. It did not establish faster response. On keyboard during scatter, reopen input delay went from 14.9 to 16.1 ms, processing from 6.0 to 6.6 ms and ET residual from 19.1 to 25.3 ms. Touch gather reopen delay rose from 49.2 to 52.6 ms and residual from 22.6 to 43.0 ms. Keep focus events separate from first usable item and presentation.

**Original page sizes with confirmed gathering.** `real1` used the C3 hit-checked interaction on the original desktop full gallery and 390 × 844 emulated touch main only. The host was positioned with its trigger 32 px from the top to keep Replay and Variant available. Trigger Replay, observe assembling and then begin input. The phase was still assembling at the start of every action. This setup differs from the historical unscrolled P3 control. All 24 actions passed including focus return and scroll stability. One visit per row. First dismissal, actual pointerdown spacing, delay, processing (click on touch), ET residual and usability from capture are in ms. The 320 ms cadence target was exceeded even in the immediate sequence. Do not treat that target as equal actual spacing.

| Profile and order | First ET | Dismiss | Spacing | Reopen ET | Delay | Processing | Residual | Usable | Later ET |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Desktop native | 56 | 84.5 | 385.1 | 40 | 15.1 | 6.5 | 18.4 | 6.4 | 24 / 24 |
| Desktop priority | 56 | 82.1 | 384.8 | 40 | 14.5 | 5.7 | 19.8 | 5.6 | 40 / 24 |
| Touch native | 120 | 69.5 | 420.0 | 56 | 32.0 | 5.2 | 23.7 | 7.8 | 56 / 72 |
| Touch priority | 120 | 82.6 | 386.7 | 64 | 33.1 | 5.4 | 30.6 | 8.1 | 72 / 56 |
| Desktop cadence native | 48 | 61.6 | 387.9 | 40 | 14.5 | 6.0 | 19.5 | 6.0 | — |
| Desktop cadence priority | 72 | 74.6 | 420.9 | 56 | 19.8 | 16.7 | 19.5 | 16.5 | — |
| Touch cadence native | 120 | 60.9 | 452.0 | 64 | 28.9 | 14.1 | 34.9 | 16.6 | — |
| Touch cadence priority | 120 | 81.2 | 434.9 | 64 | 29.2 | 13.8 | 34.5 | 16.2 | — |

**Suspension and fidelity.**

- `life1` checked scrolling 1,300 px inside each embed and then scrolling its containing iframe outside the parent viewport separately. In both cases WebGL draws and particle arcs stopped between successive 350 ms snapshots and resumed on return. The first resumed shader time increments were zero over 718–732 ms gaps. Forced loss via WEBGL_lose_context put ShapeScene into fallback and ContourField into lost state with no further draws. Both returned to WebGL and drew again after restore. Reduced motion and stored Motion Off each produced one still draw pass (nine shape calls and one field call), zero advancing shader time, zero particle arcs and usable Assembly.
- CDP freeze did not establish hidden visibility. The headed attempts `tab1`–`tab7` had a page creation error, retained visible state or failed to establish active draws. In `tab8.log` a separate Chromium test context switched tabs and confirmed hidden in the parent and all three frames. Shape, field and particle counts held at 630, 69 and 5,880 over 1,661 ms. After return they reached 1,170, 129 and 10,920. No visibility property was mocked.
- `parts1` compared the five properties read by the particle renderer with the nine current HTML parts at the first arc of each gathering draw, including a width change from 573 to 624 px. All 1,323 native and 1,242 priority records matched, including moving positions and rotation. This checks the input to the existing particle targets. It does not compare every pixel. Removing the six child frames during a second Replay left one shell, zero pending shell callbacks and no page errors after 1.8 s in each policy. This does not prove long-term resource reclamation.
- In `numeric1`, a shadow numeric buffer tracked position, size and rotation at the style setter by part ID, refreshed for replacement and size changes. Across 1,233 part records its largest position or size discrepancy from serialized CSS was 0.000500 px rounded, with zero angle difference. That test compares values only. It cannot price a Rust buffer or prove it preserves pixel parity. Keep the existing drawing path.
- `solo.log` caught an incorrect chart name and the lack of a standalone particle canvas. `fixture.log` exposed the incorrect assumption of automatic gathering. The final fixture selects Profile first and checks a real settled → scattered → gathering transition. `pilot` grouped the host with Assembly. The later control distinguishes them. `strict` passed all ten activity checks with distinct roles, real draws, clipped-target guards, focus, scroll stability and recovery checks where applicable. Removing priority ordering failed the [clock regression](../tools/perf/test/d3_frames.test.mjs) in `negative`. The positive test also checks same-batch cancellation, stable ties and child timestamps. The digest-verified retained release passed 69/69 tests with zero skips (`release.log`). Ran `just mirror just check` before each D checkpoint.

**9.2D review — keep C3 scheduling and rendering.** D1 halved host style work but worsened immediate and later opens. D2 reduced serialization but missed dense cadence and worsened immediate touch in the paired sample. D3 changed FIFO ordering without a consistent benefit over native scheduling. No production scheduler, quality change or broad rollback. The D3 screen did not warrant acceptance batches. The immediate Assembly gate, Composition handoff stability, dense frame budget, upstream differences, actual presentation and GPU timing, delivery size, optimized builds, original published conditions, second engine and physical low-end devices remain open. Stop here for review.

## 9.2E0 measurement contract

Begin on [Organism Composition](https://runinit.github.io/ariadyne-ui/docs/organism-composition) with the host Variant picker and [Dropdown Menu](https://runinit.github.io/ariadyne-ui/docs/dropdown-menu) with Sort notes in its iframe. Repeat the reported action on [Assembly](https://runinit.github.io/ariadyne-ui/docs/organism-assembly) as a regression control. Follow the [E0–E5 plan](PHASE_9.md#92e--menu-latency-and-rendering-costs).

**Starting observation.** In D2’s three immediate touch batches on the retained `fix1` build, Assembly’s first reopen averaged 103.2 ms and the next averaged 61.9 ms. Of the 41.3 ms difference, about 22.6 ms preceded click processing and 18.7 ms followed it. Click processing itself averaged 5.2 and 5.1 ms. These are means over 30 visits on local Chromium with emulated 390 px touch. They motivate a test of the surrounding work. They do not establish the cause on the published site.

Reproduce from `target/perf/phase92d2/a{1,2,3}/touch-imm-fix1-a*/raw-results.json`. For each visit pair P3 warm repeats 0 and 1. Start at pointerdown event time, split at click processing start and end, then subtract elapsed time from pointerdown Event Timing duration. Compute means before rounding. The last interval is a residual that includes rounding and other work. It cannot establish when pixels appeared. Report missing or unmatched events separately.

### Separate the environments

| Condition | Evidence and limits |
| --- | --- |
| Live deployment | Visit the actual URL with normal motion. Record date, active host and child assets, deployment revision if available, profile, browser, viewport, refresh rate, GPU and network. Keep cold load and interaction separate. |
| Published snapshot | The [runner](../tools/perf/run.mjs) serves `--source=published` over loopback. Use a fresh snapshot directory or verify both hashes before reuse. Keep the historical snapshot intact. Compare matching assets to isolate delivery differences. |
| Local release | Record the source revision, active asset hashes, optimization flags and fixture state. Compare the same browser, input and route. Report unmatched toolchains or builds and avoid assigning their differences to one source edit. |

### Separate the events

- Check the workload state in the relevant document. Keep host and embed clocks aligned by time origin. Distinguish a cold first open, an immediate reopen, reopening during an observed exit, reopening after unmount and later repeats. Count a reversal only when the same instance is still mounted and exiting. Preserve keyboard, pointer and touch as separate inputs.
- Record dispatch, opening handler, first DOM observation, usable item, actual focus or highlight, hit test, placement, dismissal request, closed state, exit completion and removal. The [current probe](../tools/perf/workloads/common.mjs) can observe a visible item before the final hit check and report closed before removal. Report those milestones separately. For touch include pointerdown, pointerup and the opening click.
- Compare the normal probe with a low-overhead timing pass on the same action. Keep identical input and final correctness checks. Isolate the effect of the mutation observer, geometry and computed-style reads. Use traces separately for attribution. Log readiness scroll, return to the trigger and scroll completion, including a no-menu control for the [Composition shift](#92d2-dense-svg-motion). Keep the scroll tolerance unchanged.
- Preserve natural immediate input and a separate matched-cadence control. Record actual spacing and exit state. Do not insert a delay to improve an interaction. Use [paired samples](PHASE_9.md#92c3--validation-and-performance-acceptance) only on the affected routes once a change passes its screen. Keep published, local, emulated, physical and diagnostic results distinct.

**Handoff to E1.** Name the affected route, event interval and suspected work, give the smallest control that could refute the explanation and select one change. If instrumentation distorts the result, fix that first. Preserve the evidence, limitations and a rollback reference for each decision.

## 9.2E0 published comparison

**Decision, 2026-12-28 Toronto.** Reproduced long Variant processing on the deployed site and a missed Sort notes reopen. The local C3 release already avoids most repeat processing. Investigate mounting the scrolling viewport in E1. Keep the deployment report, Assembly touch delay and scroll handoff open.

**Conditions.** One fresh context per cell, normal motion, default light, unthrottled lab network, Chromium 159.0.8154.58 on Linux, Radeon 780M ANGLE Vulkan, DPR 1 and about 60 Hz by callback intervals. Desktop pointer at 1280 × 900 unless specified. No personal profile. Pages returned the SPA fallback with HTTP 404 and rendered the requested routes. The live response bodies and the verified, unchanged 27 December loopback snapshot matched both [published Wasm hashes](#verified-deployment-provenance-and-asset-hashes) associated with `f942c42`. No fresh deployment ID check. Local `df7134a` shipping sources match the [C3 fix1 release](#exact-artifacts), dx 0.7.12 without the additional Oz pass. Both local response digests matched. Deployment and local differ in toolchain, optimizations, source and loaded frames. One comparison cannot assign a gain to a single change.

Run `node tools/perf/e0-run.mjs live - target/perf/new-live composition:pointer:light sort:pointer:light scatter:pointer:light`. Substitute `snapshot target/perf/published-snapshot` or `local target/perf/phase92c3/fix1-docs`, always with a fresh output path. Raw files under `target/perf/phase92e0/{live-1,snapshot-1,local-1,start,control,verify}`. Append `:cadence` for a separate 320 ms target. Light observes dispatch and ET with common final checks. Normal adds mutations, focus, frame and geometry probes. Both verify placement, hit through the iframe, focus or highlight, Escape return and final removal. Times use the event document's clock, with host and child time origins retained. The expected opening event comes from the trigger contract. ET spans event processing including microtasks, not an isolated Rust callback. Its 8 ms duration buckets, DOM observation, opacity and hit checks cannot establish visible feedback. Exit completion is recorded only if seen, separately from removal. Light observations can be late.

**Pointer diagnostics.** Each sequence is first / immediate / next / after verified removal in ms. Immediate and next were same-node reversals where successful. The left column of times is navigation to primary readiness. The last columns show light ET, light processing and normal processing from a separate visit. All successful inputs in this table matched ET. Failed attempts stay in the evidence.

| Source and route | Ready | ET | Processing | Normal processing |
| --- | ---: | --- | --- | --- |
| Live Composition | 3514 | 88 / 48 / 56 / 72 | 69.5 / 32.5 / 35.1 / 62.0 | 76.9 / 36.5 / 36.4 / 65.2 |
| Snapshot Composition | 3365 | 88 / 48 / 48 / 72 | 69.3 / 33.1 / 33.5 / 60.9 | 68.4 / 33.8 / 34.4 / 103.8 |
| Local Composition | 1024 | 40 / 24 / 32 / 24 | 24.6 / 5.0 / 5.5 / 15.9 | 24.6 / 6.3 / 6.0 / 18.0 |
| Live Sort notes | 964 | 56 / missed | 40.7 / missed | 39.1 / missed |
| Snapshot Sort notes | 802 | 56 / missed | 39.0 / missed | 40.5 / missed |
| Local Sort notes | 778 | 40 / 16 / 24 / 24 | 25.6 / 4.8 / 5.3 / 11.9 | 30.9 / 6.4 / 6.6 / 12.3 |
| Live scattered Assembly | 2879 | 88 / 64 / 64 / 72 | 67.0 / 31.6 / 37.3 / 54.4 | 68.5 / 38.3 / 34.7 / 53.6 |
| Snapshot scattered Assembly | 3027 | 88 / 48 / 48 / 72 | 69.9 / 32.6 / 32.5 / 56.3 | 72.7 / 31.5 / 31.8 / 56.6 |
| Local scattered Assembly | 1030 | 72 / 48 / 24 / 24 | 22.9 / 5.4 / 5.1 / 14.7 | 23.2 / 5.8 / 5.5 / 16.8 |

The second Sort notes pointerdown missed the trigger while the closed instance remained mounted on all four published-asset visits. The initial live P3-style pilot also missed it. Local passed both sequences. Live Composition loaded eight frames versus one local at readiness. The snapshot reproduced the processing cost without the network. Instrumentation did not explain the large deployment gap. Single visits cannot bound noise tightly or establish p95. In local normal Composition, usable hit observations came 26.1 / 6.9 / 7.5 / 32.9 ms after input. First and post-removal processing missed 10 ms even with the light probe. Light immediate spacing was 211.7 / 202.2 / 78.2 ms for live / snapshot / local. No padding was applied.

**Other local controls.** One visit each, four attempts unless stated. Standalone rhythm Select first / reversal processing measured 31.8 / 5.1 ms light, embedded 29.6 / 5.9 normal. Keyboard first / reversal ET was 48 / 24 for Composition and 40 / 40 for Sort notes. On 390 × 844 emulated touch it was 40 / 56 and 48 / 56 respectively. In the separate P2 readiness handoff the Follow toggle and restore scrolled the host to 884 px. Returning Variant to view set 531, then scrollend reported 549 even **without opening a menu**. With the menu, scrollend preceded pointerdown dispatch. Retain the failed 18 px shift against the 2 px tolerance. Keep the natural unscrolled visit separate.

Assembly started scattered with a 144-particle canvas. As in D3, select Profile to reach usable, then explicitly Replay and observe scattered → assembling for the gathering visits. All four pre-input samples per visit matched the requested phase. First / reversal ET in gathering was 48 / 40 pointer, 48 / 40 keyboard and 88 / 72 touch. Settled pointer and keyboard were 64 / 32 and 64 / 40. Scattered touch light main-only first reversal was 96 ms at 192.3 ms spacing, split 61.1 before click, 5.6 processing and 29.3 residual. Normal natural was 96 ms at 179.0 ms spacing. Normal cadence recorded 72 ms at 321.1 ms spacing and the following 329.6 ms interval **remounted**. These different sequences cannot be pooled. Recalculated the D2 pairs above in `d2.log`, 30/30 with no missing or ambiguous events, confirming the 22.6 / 0.05 / 18.7 ms mean differences.

**E1 handoff.** Separate local Composition diagnostics in `cost.mjs`, `cost.json` and `trace.json.gz` identified a roughly 2 ms root duration-token read after inserting viewport styles and before showing the popover, absent on reversal. The subsequent popover, positioning, trigger radius and focus reads remain separate costs. In `css.mjs` / `css.log`, preloading the same scrollbar rules and disabling per-mount style sheets in ABBA order gave 13.4–15.2 ms versus 15.8–17.3 ms processing on six remounts per arm. The control changes all created style tags and cannot establish runtime parity or ET benefit. Test just the actual viewport rules in a reversible candidate against C3. Keep traces outside distributions.

## 9.2E1 overlay lifecycle

**Decision.** Reject moving viewport styles into the static bundle. Keep the separate [Select viewport correction](../crates/ariadyne-ui/styles/select.base.css). It fixes a covered option when the menu is height constrained. The latency objectives remain open. Local evidence is under `target/perf/phase92e1/`.

**Mount control.** At `8688af7`, [Select](../crates/ariadyne-ui/src/ui/select.rs) registers items during mount, starts placement, Flow highlighting and Grow appearance, and defers initial focus until the items exist. The [positioner](../crates/ariadyne-ui/src/motion/browser/position.rs) can remeasure after applying constraints. Reversing a still mounted exit avoids registration and initial popover setup. E0's separate instrumented control measured the duration read at 1.9 / absent / 2.0 ms and showPopover at 3.4 / absent / 3.3 ms for mount / reversal / remount. Reversal still had a 3.7 ms trigger style read. These are individual calls with instrumentation. We did not isolate every registration or sizing pass, or measure presentation.

Tested the real release host (`fd13a139118c`, unchanged C3 embed) with both per-mount scrollbar styles removed. E0 conditions, light observation, baseline then experiment. Two fresh pointer Composition visits each gave first processing 23.9, 25.1 → 23.9, 23.6 ms and remount 17.9, 16.7 → 13.4, 14.5. Reversals ranged 5.2–5.8 ms on both. One touch visit per arm gave first / immediate ET 40 / 56 → 56 / 56 ms and scattered main-only Assembly 152 / 120 → 136 / 120. Sort notes pointer passed both four-open sequences. These are exploratory samples. The host's own ScrollArea computed native scrollbar width `thin` instead of `none`. An unlayered consumer scrollbar rule also exposed this on Select. Reverted the hoist before further timing. See `tracked.patch`, `experiment.base.css`, `screen.log`, `hoist-final.log`, `host-hit.log` and `c3-hit.log`.

**Independent correctness control.** On C3, center Composition Variant, open with Enter at 1280 × 578 or tap at 390 × 620 with touch emulation, then press End. Dashboard received focus but its center hit the down arrow on both. The inner viewport extended 28 px below the clipping ancestor. A flex-only diagnostic still clipped part of the item when the other indicator appeared. Reserve the listbox padding, both small indicators and both gaps in the scrollable viewport when an indicator is present. Keep the existing cap on unconstrained menus. Neither motion nor mounting changed.

The [regression](../tools/perf/test/overlay_regressions.test.mjs) tests the parent clip, actual center hit, focus, scrolling, Escape, removal and reopening with reduced motion. Both cases failed on C3 and passed with the generated overlay CSS substituted alone. A separate typeahead check selected Dock on both viewport sizes. See `clip-negative.log`, `clip-positive.log`, `compare.log` and `generated-hit.log`.

**Retained release.** `just mirror just docs-build` at root with `/embed/`, dx 0.7.12 warning against Dioxus 0.7.10, no wasm-opt. `retained/` and `SHA256SUMS` preserve the host `c074b3ed4704` and child `12c1df9bd14f`. Wasm raw / GNU gzip -9 -n was 4,390,410 / 1,595,999 and 6,086,820 / 2,176,697 bytes respectively. Host overlays CSS 113,598 / 15,154 → 113,818 / 15,230 bytes, embed full CSS 683,801 / 101,577 → 684,021 / 101,659 (gzip -9 -n).

One fresh normal-probe visit per arm and case under E0 conditions, C3 then correction (`quick.log`). All 32 opens, dismissals and checks passed, including two reversals and a true remount per visit. Composition pointer ready 1,078 → 1,063 ms, processing 26.3 / 5.4 / 5.9 / 16.4 → 25.9 / 5.5 / 6.4 / 16.4 ms and first usable 28.3 → 27.6 ms. Sort notes pointer ET 40 / 32 / 16 / 24 ms both. Touch Composition ET 40 / 56 / 56 / 56 → 48 / 64 / 56 / 56. Scattered main-only Assembly 152 / 120 / 56 / 64 → 152 / 136 / 88 / 64. First reopen split 70.2 / 5.5 / 44.3 → 85.7 / 5.6 / 44.7 ms before click / processing / residual with actual spacing 215.8 → 220.0 ms.

**Release checks.** All 21 files verified. Docs smoke passed and `just perf-test-release` passed 84/84 without skips using the exact retained host/child and the C3 DropdownMenu/Menubar gallery (`0f0ebdb6220a`, active JS link). `just mirror just parity select` still failed all 28 light/dark upstream comparisons at 390 and 1280 wide, including border and overlay differences. Substituting just C3 CSS in a copy of the same debug gallery produced identical upstream difference counts in every state. 25 gallery screenshots were byte identical. At 480 ms three opening frames differed by 19 pixels (maximum channel delta 4) or 270 pixels (maximum delta 1). See `parity*.log` and `pixels.log`. This is a constrained-height fix, with no claim of new parity or speed. No deployment.

**Touch retest.** To check the 136 ms outlier, repeated only scattered main-only Assembly, two fresh visits per arm in each of three AB / BA / AB pairs. All 48 actions passed. First reversal ET was 96, 120 / 56, 96 / 96, 120 ms on C3 and 96, 96 / 88, 56 / 96, 120 on the correction. Median 96 ms both, actual first spacing 187.7–218.4 vs 174.5–216.1 ms. Before click 32.0–71.0 vs 32.2–70.0, processing 5.2–5.9 vs 5.3–5.6, residual 18.7–43.8 vs 18.4–44.7 ms. Next reversal median 64 ms both. The initial difference did not repeat consistently. These six visits per arm support the correctness review only. The touch budget and physical feedback gate stay open. Raw `guard-*`, `guard.log`, `split.log`.

**Hosted E1 follow-up.** A second observer checked the same host, embed and CSS hashes after the preview handoff of `06706d8`. With fonts loaded, centered Variant and End as soon as highlight appeared, Dashboard still exceeded the parent clip by 2.203125 px at 1280 × 578 and 2.078125 px at 390 × 620 after both 320 and 1,120 ms. Both exceed the unchanged one-pixel tolerance. Center click and tap selection succeeded, as did reduced-motion reopening. Keep this residual open despite the local passes. Evidence in `target/perf/phase92e2/hosted-e1/`. Two CSS 304 responses had matching 200 bodies. [Asset observation](../tools/perf/e0-source.mjs) now records revalidations separately and requires a preceding 200 and a unique digest for the same URL in that visit.

## 9.2E2 scaling and invalidation

**Decision.** Keep the diagnostic controls. Retain the scan provisionally, with large interactive pages still outside acceptance. Neither the cost of collecting and checking hosts alone nor the visit count justifies a new scheduler. Eight hidden row replacements forced approximately eight complete geometry scans. CSS-only moves also went undetected. Before narrowing the document observer, require a way to tell which nearby controls changed position without losing these wake-ups. Do not infer a 10,000-record capacity.

**Reproduce.** `just mirror dx build --package gallery --web --release --features c2-metrics`, isolate the active Wasm via HTML → JS → Wasm, then `node tools/c2-morph/run.mjs --dir=target/perf/phase92e2/public --mode=diagnostic --scale --out-dir=target/perf/new-scale`. Seed 20261227, 1280 × 900, same E0 Chromium and GPU, no throttling, no competing builds. The previous profiled fixture (`clamp-old.log`) returned 1,000 connected hosts, 1,000 SVGs, 100 visible and 1,000 mounted/live for 2,500 requested. The new diagnostic release (`486e9c82d2a9`, 8,370,503 raw / 2,883,135 gzip bytes, no wasm-opt) returned 2,500 on all four counts and 100 visible. This fixture and instrumentation are opt-in.

**Keyboard diagnostics.** Fresh page per count, 1.5 s neutral between cases, 500 ms observation windows, synthetic Space pulses about every 120 ms. Observation ends after the final pulse and snapshot, so the tick count can exceed the interval sample count. Zero, one or 100 requested active hosts. Verify connected DOM, actual intersection with the viewport, mounted/live counts, peak and final hosts requesting another frame. Idle produced zero engine ticks. The diagnostic splits the connectivity check out of the collection loop. Durations are mean ms/tick, including metering overhead, with active path serialization inside draw. Interval p95 is from browser callbacks, not display presentation.

| Mounted | Active | Ticks | Collect | Connected | Filter | Measure | Draw | Of which paths | Interval p95 |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 500 | 1 | 32 | 0.084 | 0.109 | 0.009 | 0.178 | 0.312 | 0.062 | 16.75 |
| 500 | 100 | 22 | 0.059 | 0.091 | 0.014 | 1.341 | 10.650 | 5.141 | 33.4 |
| 1000 | 1 | 38 | 0.139 | 0.161 | 0.016 | 0.258 | 0.387 | 0.058 | 16.8 |
| 1000 | 100 | 19 | 0.074 | 0.147 | 0.021 | 1.289 | 11.426 | 4.958 | 36.72 |
| 2500 | 1 | 33 | 0.267 | 0.397 | 0.039 | 0.276 | 0.779 | 0.045 | 16.8 |
| 2500 | 100 | 13 | 0.200 | 0.400 | 0.015 | 1.608 | 15.469 | 5.169 | 50 |
| 5000 | 1 | 22 | 0.382 | 0.773 | 0.064 | 0.450 | 1.409 | 0.041 | 33.4 |
| 5000 | 100 | 10 | 0.390 | 0.800 | 0.060 | 2.070 | 22.690 | 5.290 | 83.365 |

The initial 5,000 mount timed out at 20 s (failure preserved in `scale/`). Retried via `--scale=5000` with 100 s allowed. Setup including the 250 ms wait took 55.77 s, versus 1.43 s for the `--scale=500` control. Every active tick visited N, computed the requested bodies and wrote that many paths. Do not equate active hosts with all bodies computed on invalidation.

**Second control.** One fresh page per N in ascending order, focused real Space key, 12 keydowns alternating with releases at 38 ms target gaps. Event Timing at the 16 ms floor recorded 2/12, 12/12, 12/12 and 12/12. The 500-host sample cannot give a representative p95. At 1,000 / 2,500 / 5,000, ET p95 was 32 / 32 / 63.2 ms. Capture delay p95 from all keydowns was 0.83 / 6.63 / 11.90 / 26.36 ms across all four sizes. Longest observed keydown processing was 1.7 ms. Pointer over control 0 for 520 ms yielded 34 / 34 / 35 / 23 ticks, five rect reads per run, one computed body and one path write per tick. Eight replacements inside an unrelated hidden container during pointer movement raised total reads to 4,000 / 8,001 / 20,001 / 40,001. A 240 ms idle and 300 ms post-settle window each had zero ticks at every count. Forced-GC JS heap after warm-up was 6.0 / 8.5 / 15.6 / 25.6 MiB, after unmount 4.3 / 5.0 / 6.8 / 8.0. All returned to zero live and mounted hosts and 31 listeners. CDP still reported 1,583 / 3,083 / 7,583 / 15,083 nodes. One cycle cannot prove a plateau. No allocator counts or full Wasm footprint. See `activity.mjs`, `activity/` and `stages.py`.

**Scroll.** Discard the zero-work window scroll in that control. The fixture scrolls inside a fixed container. Verified eight 10 px alternating movements of the control via its actual scroll parent in `scale500/` and `scale5000/`. Eight ticks at both sizes, 4,000 / 40,000 reads and as many computed bodies, zero active hosts and **zero path writes**. Measure 0.79 / 8.46 ms and draw 28.88 / 284.49 ms per tick. This supports testing scroll-only invalidation independently of changing traversal.

**Position challenges.** At 1280 × 900 on the retained E1 standalone rhythm Select, a trusted pointer 5 px above the edge produced 2.92 px rise at rest, after an equal-height sibling DOM move and after scrolling. The old edge stayed quiet. CSS grid order (260 px move) and a translated ancestor (390 px move) **both missed the new edge** at constant document height, without entry or resize, on E1 and C3. Rechecked after 320 ms on C3. The old edge also stayed quiet. A 320 → 258 px size change recomputed the outline. Changing radius replaced the path, failing the first identity assertion. A follow-up allowing replacement found a different contour and live response. Changing local background alone left path geometry and sampled fill unchanged even with a changed host background. Scoped paint, container and font changes, seam and direction, row identity recycling, touch cancellation and all moved-edge cases need separate signoff before pruning work. See `edge.mjs`, `edges/`, `recheck/`, `paint/` and their logs. No claim of a new shipping regression.

### Scroll-only reuse

**Keep for local review.** Compare `a47ec18` with the independent scroll candidate using the [equal-progress control](../tools/c2-morph/scroll-control.mjs) at `9ff3a29`. Scroll still invalidates every position. [Morph](../crates/ariadyne-ui/src/motion/browser/morph.rs) preserves pending dirty work and asks [Body](../crates/ariadyne-ui/src/motion/body.rs) to reuse only inactive time-invariant outlines with no focus and exactly resting lobe, hold and press springs. The step still evaluates proximity with the fresh bounds. Keep resize, entry, drift, spinner and colour-cycle paths. This does not narrow the document observer or solve the missed CSS moves.

Artifacts under `target/perf/phase92e2/scroll/` use the same opt-in release conditions, `486e9c82d2a9` → `7189b8fe22be` (+297 raw, +359 gzip diagnostic Wasm bytes). The initial process flag matched the invoking shell, not a concurrent build. At 500 hosts eight scrolls still read 4,000 rects and wrote no paths. Computed bodies fell from 4,000 to zero, all reused. One and 100 active keyboard cases still measured one and 100 bodies, p95 intervals 16.7 and 33.4 ms. See `scale500/`. The fake-clock control passed against itself, then against the change with all eight scroll path digests, hover, stationary scroll out and back, leave and re-entry matching. The existing [path control](../tools/c2-morph/path-control.mjs) matched 29,500 paths across 45 sparse and 14 dense samples including resize, theme, offscreen, re-entry and idle. See `aa/`, `compare/` and `path/`.

**Resource check.** In `pairs.mjs` / `pairs/`, three fresh AB / BA / AB pairs, ten alternating 10 px movements per visit, 30 per arm, untraced with diagnostic counters. Every trial observed the requested control shift, one tick, 500 rect reads, zero path writes and no active hosts. Computed bodies per batch 5,000 → 0 all three times. Draw median/p95 28.95/30.51 → 0.10/0.20 ms. From assigning scroll through two callbacks, 33.0/43.37 → 27.75/29.68 ms. No idle ticks over the following 350 ms. Setup including 250 ms wait was 1,158 / 1,086 / 1,109 vs 1,078 / 1,077 / 1,081 ms. This establishes a work reduction on this fixture. The 5,000-host magnitude, actual presentation and user-input gains require separate checks. E1 preview remains frozen.

## 9.2E3 particle pose and read cost

**Decision.** Defer shared numeric storage. The measured read window is small on this machine. The [driver](../crates/ariadyne-ui/src/motion/browser/frame.rs) runs particle work before updating the HTML lanes. A shared copy taken at the same point would preserve the offset. Keep visual alignment open. A future change to sampling order needs an intermediate-frame comparison with upstream, including intentional spring trailing.

**Reproduce.** On the retained `0e03b65` release, run `node tools/perf/e3-run.mjs target/perf/phase92e2/scroll/docs <fresh-directory> pose` and separately `cost`. Same Chromium and GPU as E0, normal motion, 2240 × 1000 outer D3 fixture. Activate Profile, wait for usable, explicitly Replay and require scattered then assembling. See `target/perf/phase92e3/`. Both retained runs ended with the fixture removed, one top-level frame and zero page errors. This checks teardown of the fixture only.

**Pose.** In `current/pose.json` compare the five inline properties read by [particles](../crates/ariadyne-ui/src/ui/organism_composition.rs) to the first arc, then again as the same animation callback returns. All 10,242 part records in 1,138 callbacks matched at draw, with zero missing reads. 8,197 differed at return. Match by element identity, count 12 rebindings separately. The following subsets cover gathering only and omit transitions between actions.

| Action | Callbacks | Changed by return / part samples |
| --- | ---: | ---: |
| Narrow the enclosing frame to 1,140 px during Replay | 110 | 810 / 990 |
| Interrupt gathering with a second Replay | 122 | 892 / 1,098 |
| Switch composition and return to Profile | 251 | 1,731 / 2,259 |
| Uninterrupted Profile Replay after return | 119 | 865 / 1,071 |

On that last Replay every changed sample with a previous gathering callback (860/860, `lag.py`) exactly matched the preceding callback's final values. Maximum absolute changes were 18.355 / 16.697 CSS px for left / top, 13.753 / 15.801 for width / height and 0.820° for rotation. These measure target movement within a callback. Neither final presented pixels nor particle displacement can be inferred.

**Cost.** The initial probe in `current-cost/` failed validation by including reads from later lane work in the next sample. Keep that failure and the intermediate `cost-trial/`. The final [counter](../tools/perf/e3-cost.mjs) scopes each bracket to one callback, from first left getter through entry to particle clear. In `by-callback/cost.json`, 225 callbacks × 9 parts × 5 distinct fields, 10,125 verified reads. Of these, 118 gathering callbacks took 0.2 ms median, 0.3 ms nearest-rank p95 and 1.2 ms maximum including Wasm crossings, parsing, map creation, wrappers and validation bookkeeping before clear. Timer granularity about 0.1 ms. After settling, five batches of 100 iterations of the native JS getters on those nine parts took 0.7 ms median per batch vs 0.0 for the empty loop.

Separately, `parser.py`, `cost.rs` and `wasm.mjs` replay nine captured D3 moving-part tuples in isolated optimized Wasm. Ten 12,000-iteration batches per mode after warmup, alternating order. Median µs per nine parts were 0.033 control, 1.217 parse, 0.425 map with cloned keys, 1.604 combined. These isolated controls exclude DOM crossings and cannot be subtracted from the instrumented bracket to estimate unobserved runtime.

## 9.2E4 rendering efficiency

**Decision.** Keep the current SVG path and independent graphics owners. E2 reports 0.041–0.062 ms per tick in serialization for one active control and 4.958–5.290 ms for 100. That warrants revisiting the isolated [D2 formatter](#92d2-dense-svg-motion). There is no new explanation for its touch regression or evidence that a backend change would remove the bottleneck.

Rechecked the preserved experiment, without reintroducing its code into E2. Both D2 path comparisons passed (29,500 paths each). Path cost fell from 6.887 to 1.252 ms in the dense diagnostic. Across three uninstrumented release pairs, sparse callback p95 stayed under 1.6 ms, dense median callback p95 fell 30.514 → 26.036 ms, and all six dense interval p95s stayed at 33.4 ms. D2's style work and unequal draw counts prevent attributing the remaining cost to raster alone.

**Input gate.** `target/perf/phase92e4/verify.py` and `verify.log` re-read D2's original a1–a3 raw events, checking both Wasm hashes against the saved releases for every arm. Each cell has 30 fresh visits, ten per batch. First reopen, emulated touch, actual pointerdown start to pointerdown start for spacing, pointerdown start to click processing start for pre-click. Median / interpolated p95 in ms.

| Assembly condition | First dismissal | Spacing | Pre-click | Click work | Reopen ET |
| --- | ---: | ---: | ---: | ---: | ---: |
| Immediate C3 | 24.5 / 64.0 | 280.7 / 327.4 | 55.8 / 71.9 | 5.2 / 5.5 | 96 / 120 |
| Immediate D2 | 51.3 / 71.6 | 304.1 / 320.2 | 70.2 / 84.8 | 5.2 / 5.6 | 120 / 136 |
| Matched C3 | 52.1 / 65.6 | 386.9 / 399.4 | 70.3 / 102.1 | 14.2 / 15.2 | 120 / 136 |
| Matched D2 | 51.4 / 64.6 | 386.7 / 400.1 | 69.7 / 95.7 | 14.2 / 16.4 | 120 / 136 |

One missing matched C3 click leaves 29 pre-click and click observations. Immediate first dismissals over 39 ms rose from 11 to 18 of 30. Desktop first-open ET median rose 72 → 88 ms. The original Composition failure and failed repeat remain in D2. Similar matched-cadence ET does not resolve the longer immediate path. No new shipping candidate or acceptance sweep.

## 9.2E5 device evidence and review

**Stop for review before 9.3, 2026-12-28 Toronto.** The user's assessment of the frozen E1 preview on their phone was “They do feel a bit snappier on my phone.. still a few hiccups and stutters.. and the initial load is a bit slow”. This is qualitative feedback on `06706d8`. The user later identified [Firefox on a Galaxy S24 Ultra](#firefox-component-switching). Refresh rate, network state, thermal state and presented frames were not captured. No E2 phone comparison. Two physical Android entries were discoverable, with no designated isolated test profile. Neither was opened. No iOS simulator on this Linux host. The E5 lab used Chromium only. The [9.1 gaps](#outstanding-hardware-and-browser-gaps-91-validation-stays-open) remain open.

**Startup and delivery.** The preview operator fetched 15 recorded Composition URLs, totaling 4,233,587 HTTP body bytes including approximately 1.44 MB host and 1.94 MB embed Brotli Wasm. Two identical font pairs under distinct URLs accounted for 307,632 duplicate bytes. These are response sizes, not a phone waterfall. E1 used revalidation and no wasm-opt. A separate delivery comparison should isolate shared font URLs, cache reuse and optimized Wasm one at a time, measuring fresh and returning visits. The preview stayed frozen.

**Retained release.** E2 `0e03b65`, `target/perf/phase92e2/scroll/docs.sha256`, same local toolchain as E1. Host `376f66b279ec` 4,390,702 / 1,596,024 bytes, child `20486999e13b` 6,087,117 / 2,176,756 bytes raw / GNU gzip -9 -n. Increases over E1 were 292 / 25 and 297 / 59 bytes. Static release smoke passed 40/40. The final digest-checked `just perf-test-release` passed 93/93 with zero skips using the matching gallery. In the E0 recheck (`phase92e3/recheck`) all 16 actions passed. Light desktop Composition first / immediate / repeat / remount processing was 25.8 / 5.1 / 5.6 / 16.0 ms and Sort notes 25.6 / 4.5 / 4.6 / 11.5. First mount and remount still exceed 10 ms.

**Mobile diagnostics.** See `target/perf/phase92e5/{phone.mjs,current,explicit,tails.py}`. E0 normal probe plus a top-level callback and long-task observer, unthrottled Chromium 159, 780M Vulkan, mains power, ~60 Hz, 390 × 844 touch emulation, normal motion. Three fresh contexts against loopback, one per row, actual docs and main embed. Four taps with Escape dismissal, two reversals and confirmed removal before remount. Then drag down the page 153 px and back with touch, pause and repeat in the same document. Warm here means an already running page. The second sequence rechecks the hit target before each tap. All 24 actions passed. Assembly reported 144 particles at every tap. The third row explicitly activated Profile and Replay after readiness. All four initial taps occurred while assembling, the scroll and later four while usable.

| Route | FCP / primary ready (ms) | First sequence ET (ms) | Warm sequence ET (ms) | First / warm immediate spacing (ms) |
| --- | ---: | --- | --- | ---: |
| Composition | 448 / 872 | 48 / 64 / 56 / 64 | 56 / 56 / 72 / 64 | 95.9 / 92.8 |
| Assembly scattered | 380 / 833 | 152 / 96 / 64 / 72 | 56 / 72 / 64 / 64 | 191.6 / 100.9 |
| Assembly Replay → settled | 448 / 887 | 88 / 72 / 64 / 72 | 32 / 24 / 32 / 32 | 252.3 / 85.1 |

**Tap responsiveness.** On the slowest scattered opening, 88.9 ms elapsed before click processing, 21.5 ms in click and 41.6 ms residual. First reversal was 58.6 / 5.5 / 31.9 ms. On Composition the first reversal was 32.7 / 6.1 / 25.2. Replay and settled have different motion and spacing. Single visits cannot establish a speedup or explain the user's phone. The 20 ms visible response goal remains unmeasured.

**Slow frames.** Count adjacent top-level rAF timestamp gaps by the callback arrival window. Before the first sequence on Composition and scattered Assembly, respectively, 5/12 and 7/12 exceeded 25 ms, maxima 349.9 and 300.0 ms. Startup long tasks were 325 and 101 ms, 273 and 116 ms. The separate Replay visit had 324 and 114 ms startup tasks and a 66 ms task during setup. During the initial menu sequences, 0/47, 3/61 and 1/69 gaps exceeded 25 ms with maxima 16.8, 33.4 and 33.3 ms. All scroll (104 / 109 / 108 intervals) and warm (48 / 49 / 40) windows peaked at 16.8 ms or less. The largest stalls clustered at startup here. Callback intervals cannot count dropped or presented frames, and occasional warm phone stutter remains unresolved.

**Review.** Keep E1's center-hit correction and E2's resting scroll reuse locally. The large reduction in redundant draw work applies to the measured 500-host case. The [hosted clip residual](#92e1-overlay-lifecycle), upstream differences, Composition readiness scroll, Assembly touch delay, dense cadence, CSS-only position invalidation, pose ordering, delivery and presentation evidence remain open. Keep Full as the default. Defer Balanced, Lightweight, Auto, public settings and automatic switching until a modest device isolates decoration cost. Preserve control geometry, focus, reduced motion and direct feedback. No 9.3 work.

## Firefox component switching

**Follow-up to E5, 2026-12-28.** The user tested E1 (`06706d8`) on a Samsung Galaxy S24 Ultra with Firefox. Loading felt slow on opening each new component. The remaining stutters were most noticeable during animations and morphs. Track these as separate problems. The following desktop probe tests repeated initialization only.

**Observed route changes.** Firefox 162.0.2 on Linux, virtual X display, two isolated profiles, unmodified E1 assets served on loopback with warm asset caching. In a 390 × 844 docs viewport, programmatically follow related links from Composition to Assembly and back, twice per profile. The host document survived all eight switches. The primary iframe and its document were replaced on all eight. Each Wasm file was requested once per session. Median time to the target control check was 237 ms (223–333 ms). The hosted E1 preview used revalidation.

**Isolated comparison.** Remove the docs shell and alternate the same two demos with their captured profile configurations. Use 348 × 502 for Composition and 348 × 602 for Assembly. Compare creating a frame on each switch with sending the current [configuration message](../apps/docs/src/examples/frame.rs) into one loaded frame. The [child](../apps/docs-embed/src/main.rs) already keys the specimen by name, revision and chart variant. Run four switches per block, two blocks per method in each session. Reverse the order in the second session. Start each block with Composition. Check that Follow starts off and can toggle, and Assembly starts scattered and can begin gathering. Switch again after 320 ms.

| Target | Switches per method | Fresh document median | Reused document median |
| --- | ---: | ---: | ---: |
| Composition | 8 | 192.5 ms | 94 ms |
| Assembly | 8 | 192 ms | 113 ms |
| Combined | 16 | 192 ms | 107 ms |

Timing starts just before link activation, frame creation or message send. Wait for the expected control, the document’s font readiness signal and two test-page animation callbacks. Verify the control is connected, enabled and has width. Both approaches passed the two state checks. The **85 ms difference** belongs to the isolated preview. At that checkpoint the integrated route had no measured candidate. This probe cannot establish Android latency, visible feedback, sustained cleanup or frame pacing.

**Planned follow-up at E5.** Use [F0–F2](PHASE_9.md#f0--measure-real-component-switches) on the retained E2 runtime with actual route changes and verified input. Separate navigation cost from the [cold delivery measurements](#92e5-device-evidence-and-review). Keep an inline route as a control. Preserve the original checks alongside any stricter readiness probe.

## 9.2F component navigation and startup

**F4 local review, 2026-12-29 Toronto.** Retain the faster switches, narrow startup and font delivery changes for preview. Stop before 9.2G. The device report concerns Firefox on a Galaxy S24 Ultra using E1. This comparison uses the retained E2 release (`0e03b65`, reviewed at `8e1e711`) and the F branch from `472e39d` on Linux. No hosted or physical-device measurements. Full motion, the E1 Select correction and E2 scroll paint reuse remain in place.

### F0 to F2 · Route and demo lifetimes

- `1859367` added the [matched engine probe](../tools/perf/firefox-switch.mjs), [real Chromium clicks](../tools/perf/route-switch.mjs) and [lifecycle checks](../tools/perf/preview-lifecycle.mjs) with negative controls. Rechecked all E2 files against the saved manifest before use. A cached child startup is still a new instance. On E2 every switch kept the shell and replaced the primary frame and document. The old 192 vs 107 ms medians above describe isolated frames only.
- `6d51cc6` keeps one primary frame for compatible guides and keys the Rust demo by route generation, name, Reset revision and chart variant. The frame URL identifies the initial example and stays fixed during reuse. The mounted stage, current request and title identify the displayed example after that. A listening child gets only the latest request. Both sides check origin and source. The host ignores obsolete replies and sizes before the matching mount, clamps height and permits one replacement after a four-second warm handoff timeout. A mount says the DOM exists. Tests separately check fonts, geometry and actions. Leaving for Button or unmounting the preview releases the frame. Inline demos, widgets and deferred cards retain their own lifetimes.
- `f5349bc` keeps unchanged navigation entries stable. In 20 warmed cycles host Wasm capacity grew by 4,259,840 bytes on E2, 3,932,160 on reuse alone and 1,114,112 after the sidebar change. This reduced growth while preserving the active link. Linear memory capacity cannot establish live allocations or long-term stability.

### F3 · Delivery and startup decisions

- `dfdcf3c` keeps the static full stylesheet before the embed layout. Rewriting its URL alone failed because the runtime appended a second copy with the old font URLs. The child now uses the static link when present. [Packaging](../tools/order_embed_css.py) checks the relative dependencies and font bytes, then copies the unchanged CSS beside the host fonts and updates the assembled HTML. Standalone build output still works. The original assets remain available in the embed directory. The strengthened D14 checks rejected both the old URL and duplicate live sheet on the pre-change pair. `13a78dc` derives the site prefix from the embed layout URL. Packaging twice now preserves a prefix ending in `/embed` and conflicting font bytes fail the build.
- With identical host and child Wasm, the root cold cacheable sample fell from 17 responses / 3,922,032 body bytes to 15 / 3,614,401. The two WOFF2 bodies total 307,632 bytes. The Brotli HTML grew by one byte. Forced revalidation produced two 200 and two 304 font responses on entry, then four 304 on return. Both families loaded. The embedded Follow control remained 113 × 40 and standalone 134 × 40. Host shift without recent input was zero and the child still recorded about 0.036. Keep this as a transfer saving.
- `147944c` defers the desktop index only on entry at ≤900 CSS px. Of 1,325 host elements, 583 were inside that hidden wrapper. Removing the wrapper and contents left 741. On the same child and shared fonts, six narrow cold visits per arm (3+3, reversed order) went from 737 to 577 ms median, worst 792 to 659. In single diagnostic samples the first host task fell from 346 to 215 ms and its main callback's forced layout from 199 to 111 ms. A child task still took 99 ms. Leave the eager primary, public library and bundle split alone. The first wider viewport mounts the current tree and keeps it across rotations.
- `84de7d2` addresses a separate delay. Clicking a related link 6,323–7,619 px down the page triggered a smooth router reset through the new guide. One early click missed Assemble as the frame moved 78 px between inspection and dispatch. A second reached Assemble but only the usable state was observed after the diagnostic delay. These failed attempts remain in `narrow/{railcheck,debug,debug2}.*`. With the same Wasm and only the CSS rule overridden, four real clicks reached the new page top in 1,379–1,423 ms with smooth reset and 153–183 ms with immediate reset. The first rule excluded `:target`. Chromium retained that target after a fragment visit and a route push, leaving the reset 6,227 px short at readiness. That intermediate pair (`b60fb34de0e4` / `89c9e02f502e`) remains under `final/` for diagnosis. Its measurements are excluded below. The retained rule scopes immediate browser scroll to the docs shell, including ordinary fragment jumps. ReadingTrail still requests smooth scrolling in Full mode and immediate movement in reduced motion. Both transferred focus to the heading. The action probe now distinguishes readiness from navigating to the top, positions an offscreen example deliberately and waits two callbacks before sending one checked click.

### F4 · Warm switches

Same-origin docs page in a 390 × 844 test frame. Fresh isolated profiles per batch. Three control/candidate pairs per engine, order E2/F, F/E2, E2/F. Ten Composition → Assembly → Composition cycles per batch. Synthetic activation of the actual related link after bringing it into view. Cacheable assets for one hour on loopback. No traces, device throttling or extensions. Times are integer milliseconds from link activation. Shell is the new stage marker. Demo is the expected profile control. Ready adds child fonts and two test-page animation callbacks. Ready and top additionally requires the router to have returned within one pixel of the page top. Positioning below-fold controls, checking both hit targets, clicking and observing Follow or assembling are outside timing. Each action must succeed without a subsequent jump over one pixel during 320 ms. The probe cannot identify the presented frame.

Each row has 30 switches. Values are median / nearest-rank p95 / worst milliseconds.

| Engine and destination | Build | Shell | Demo | Ready | Ready and top |
| --- | --- | ---: | ---: | ---: | ---: |
| Firefox → Assembly | E2 | 35.5 / 42 / 45 | 162.5 / 207 / 249 | 239.5 / 314 / 480 | 262.5 / 314 / 480 |
| Firefox → Assembly | F | 88 / 108 / 146 | 88 / 108 / 146 | 148 / 184 / 259 | 148 / 185 / 259 |
| Firefox → Composition | E2 | 34 / 40 / 42 | 149.5 / 183 / 188 | 233.5 / 302 / 372 | 787 / 875 / 917 |
| Firefox → Composition | F | 83 / 94 / 105 | 83 / 94 / 105 | 140.5 / 157 / 158 | 140.5 / 157 / 158 |
| Chromium → Assembly | E2 | 41 / 50 / 52 | 159.5 / 171 / 172 | 217 / 235 / 237 | 1334.5 / 1383 / 1415 |
| Chromium → Assembly | F | 99.5 / 122 / 125 | 99.5 / 123 / 125 | 150.5 / 179 / 186 | 150.5 / 180 / 186 |
| Chromium → Composition | E2 | 49 / 55 / 56 | 162 / 172 / 244 | 228 / 251 / 310 | 1362 / 1379 / 1397 |
| Chromium → Composition | F | 99.5 / 112 / 112 | 99.5 / 112 / 112 | 149 / 167 / 169 | 150 / 167 / 169 |

Across both destinations (60 per engine per build), median / p95 / worst ready fell from 233.5 / 302 / 480 to 141.5 / 158 / 259 ms on desktop Firefox 162 and from 228 / 245 / 310 to 150 / 169 / 186 ms on Chromium 159. Ready improved in all three batches for each route and engine. The new shell marker was **later** by roughly 50–60 ms. Its first observed callback now usually included the demo. Use the shell figure to track this trade-off independently.

All 240 timed actions passed. No post-action jump, missed turn or recovery was recorded. At readiness E2 was within one pixel of the top on 14/60 Firefox and 0/60 Chromium switches. F reached it on 60/60 in each. Median ready and top moved from 614 to 141.5 ms in Firefox and 1,360 to 150 ms in Chromium. The two intervals overlap.

The server saw two Wasm fetches per batch on both builds. E2 requested 21 primary documents, F one. Positions sampled during E2 scroll also triggered 75–79 compact document requests per Firefox batch and 120 in Chromium. F triggered zero in this matched probe. Longer real pauses near the comparison cards can still activate them. See the separate no-cache runs for 304 responses.

### F4 · Cold visits and delivery

Cold Composition deep links, same batch order, 10 new contexts per batch in unthrottled headless Chromium 159, touch emulation at 390 × 844. Each batch used a fresh browser. Local HTTP, HTML revalidated with ETags, assets cacheable for one hour, Brotli quality 7 except unmodified WOFF2. Count server response body bytes through readiness. This excludes headers and TLS. Observe long tasks, long animation frames, paint, layout shift and streaming instantiation in both windows. Time to ready waits for the enabled profile Follow control, current acknowledgement on F, both font sets and two callbacks, before a real tap. All 60 taps toggled Follow. This cold recipe differs from the Firefox workload above.

| 30 visits per build | E2 median / p95 / worst ms | F median / p95 / worst ms |
| --- | ---: | ---: |
| Shell iframe present | 357.9 / 410.9 / 424.2 | 225.4 / 279.8 / 281.4 |
| Primary control present | 626.2 / 694.2 / 702.4 | 555.7 / 619.1 / 622 |
| Ready | 732.2 / 804.6 / 804.6 | 588.7 / 652.3 / 655.3 |
| First host long task | 298.5 / 348 / 359 | 167 / 215 / 218 |
| First child long task | 112 / 123 / 126 | 100 / 109 / 112 |

Host and child streaming instantiation medians changed from 24.8 and 33.3 to 25.2 and 34.9 ms. These include network overlap. Host and child FCP medians from the host time origin moved from 396 and 719.5 to 264 and 571.4 ms. The dominant startup callbacks in the two bundles contained 149.2 and 19.9 ms median forced style/layout on E2, 60.5 and 14.7 ms on F. Attribute the long tasks to individual windows once. The parent's descendant report can describe the same work as the child's self report. Example readiness improved in all three batches, but both startup tasks still exceed 50 ms.

Raw release body bytes fell from 3,917,742 to 3,615,213. Host / child Brotli Wasm went from 1,323,248 / 1,756,355 to 1,326,678 / 1,758,000. The two Wasm bodies alone exceed 2 MB. Defer any split decision until a smaller first-use path covers deep links and accounts for shared code, extra requests and subsequent routes.

**Separate cache checks.** On a repeat top-level visit after about:blank in the same context, normal caching produced two HTML 304s and readiness at 405 ms. Forced revalidation produced 18 responses, all 304, and 393 ms. Both transferred zero response body bytes and started both apps again. Standalone `/embed/?name=organism-composition&variant=profile` loaded both font families and Follow worked. One visit per policy cannot establish a speed advantage.

**Optimization experiment.** Ran the workflow command `wasm-opt -Oz --all-features` with Binaryen 117 on copies. Sizes below are bytes. The extra pass reduced raw size but increased gzip and Brotli for each app. Keep the raw release for local comparison. The CI optimization policy is unchanged.

| Bundle | SHA-256 prefix | Raw | gzip -9 -n | Brotli 7 |
| --- | --- | ---: | ---: | ---: |
| F host | `8bf122c60a65` | 4,404,317 | 1,602,597 | 1,326,678 |
| F embed | `89c9e02f502e` | 6,090,356 | 2,178,441 | 1,758,000 |
| Host after Oz | `56c1b3e0a227` | 4,228,576 | 1,605,960 | 1,333,532 |
| Embed after Oz | `9494f6566d0f` | 5,834,790 | 2,181,070 | 1,768,123 |

**Exploratory mobile goals both missed.** One cold visit each on desktop Linux Chromium with touch emulation, 390 × 844, Full motion, 4× CPU slowdown, 50 ms latency, 20 Mbps down / 5 Mbps up. Shell / ready took 1,554 / 3,641 ms raw and 1,583 / 3,706 ms after Oz. Response bodies totaled 3,615,213 and 3,632,190 bytes respectively. Both taps worked. These are local diagnostics, with no Android, physical Firefox, deployed compression or display timing evidence.

### F4 · Interaction and resource checks

The [lifecycle check](../tools/perf/preview-lifecycle.mjs) ran separately in desktop Chromium, touch emulation and reduced motion. It covered theme-preserved edits, Reset, switching variants, forward and reverse Tab, Escape and focus return. Profile started scattered in Full and usable with disabled transport in reduced motion. Variant opened, reopened and accepted keyboard input during assembly. The post-settle check left the menu open and used Forward. The old overlay disappeared. Rapid A → B → A, Back/Forward, stale same-window messages, wrong origins and sources in both directions, and a forced lost reply passed. The deliberate timeout produced one fresh document. No recovery occurred during ordinary switches. With child Wasm held across three route changes the same child received only request 4 for the last route. Changing viewport, theme, variant, menu, code tab and route restored the expected controls, title and height (574 px Assembly, 502 px Composition on desktop).

Real pointer runs used the top-level page, a revalidating server and checked host and child hit targets. Each warm route had zero new primary requests and the same single child instantiation. Narrow E2 requested a new primary document per switch, with seven Wasm 304s including companion activity each time. The F narrow run had one Wasm 304 per switch and desktop two, with compact loads recorded separately. Selecting Button on desktop and through Browse on narrow released the primary. Save changes advanced 0 → 1. Returning started a new Composition with Follow off. A 900 → 901 → 390 → 1,280 px resize verified current-route highlighting, collapsed group state and frame identity. The narrow fragment regression failed on the superseded build and passed on F.

An extra 1,280 × 844 synthetic round trip per engine/build also passed. Assembly / Composition ready was 387 / 292 → 183 / 150 ms on Firefox and 402 / 301 → 216 / 192 ms on Chromium. These are single observations, outside the narrow distributions.

Sampled after one warm-up and 1, 5, 10, 15 and 20 further desktop cycles with Follow and departure during assembly. The separate diagnostic waits 1,150 ms, forces Chromium garbage collection and samples another 200 ms of idle callbacks. JS handles to old demos use weak references. Counts include browser and test overhead. The workspace checks ran separately from the timing batches.

F kept one primary frame, five CDP documents, 3,319 nodes and 1,411 listeners at all six checkpoints. E2 had five documents, 2,859 nodes and 1,381 listeners. The absolute counts increased with reuse. Resize / mutation / intersection observer counts stayed 43 / 789 / 50 in the host and 6 / 40 / 4 in the child. No pending timers or rAFs and zero additional rAF callbacks during each idle sample. Host Wasm capacity moved from 6,488,064 to 7,602,176 bytes. Child capacity rose from 3,080,192 to 3,145,728 and stayed there from cycle 10 through 20. JS heap went from 5,655,056 to 6,194,136 bytes after collection.

The counts cover these 20 cycles only. Wasm capacity and JS heap still rose. Dioxus can keep the latest disconnected subtree until node IDs are reused. The old 573 × 454 canvas now releases its backing store down to 1 × 1. Shape Scene allocated and deleted 15 buffers, five vertex arrays, two shaders, one program, one texture, one framebuffer and one renderbuffer. After another cycle, the old scene root was gone and leaving for Button left zero iframes. No claim of all memory returning to baseline or a long-session leak fix.

### F4 · Reproduction and release identity

Preserved under `target/perf/phase92f/`. Use the whole `retained/docs/` directory at the origin root for the next local comparison. It includes both apps, `404.html` and `.nojekyll`. The raw candidate comes from `just mirror just docs-build` with no separate Binaryen pass. The local `dx` 0.7.12 prints a version mismatch against Dioxus 0.7.10 but both release builds completed. Keep the E2 gallery `7189b8fe22be` and the E2 pair under `target/perf/phase92e2/scroll/` unchanged. Do not mix host and child revisions.

```sh
root="$PWD/target/perf/phase92f"
f="$root/retained/docs"
e="$PWD/target/perf/phase92e2/scroll/docs"
(cd "$e" && sha256sum -c --quiet ../docs.sha256)
(cd "$f" && sha256sum -c --quiet ../docs.sha256)
xvfb-run -a node tools/perf/firefox-switch.mjs "$e" reload 10 390 firefox --footer
xvfb-run -a node tools/perf/firefox-switch.mjs "$f" reuse 10 390 firefox --footer
node tools/perf/route-switch.mjs "$f" --expect=reuse --narrow
node tools/perf/preview-lifecycle.mjs "$f" --expect=reuse
```

Use `chromium` for the second engine. Reverse the pair in the middle batch. Omit `--footer` for the shorter control without positioning at the related link. Omit `--narrow` for desktop clicks. Repeat the lifecycle with `--touch` and `--reduced` separately. Local diagnostics in the same evidence directory include `delivery.mjs`, `lifetime.mjs`, `edge.mjs`, `anchor-fixed.mjs`, `report.py`, build logs and per-directory checksum manifests. Run from the repository root with `node "$root/delivery.mjs" "$f" cache "" mobile` and `node "$root/lifetime.mjs" "$f" 20 reuse`. The workload files under `tools/perf` are tracked. The captured releases, one-off diagnostics and raw visits are local artifacts.

**Pages and standalone.** A fresh `just mirror just docs-build /ariadyne-ui` produced host `4e3f17cca13c` and embed `aa113b1e5b77` in `pages/docs/`. Local deep-link fallback used the copied 404 page. Delayed startup, switches, Back and standalone Follow passed. All 15 cacheable cold requests (3,615,798 body bytes) stayed under the prefix, with two font transfers from `/ariadyne-ui/assets/`. Forced revalidation again produced two font 200s and two 304s. These checks do not measure GitHub Pages cache policy. Verified all 22 files against each saved manifest, including the separate `oz/docs/` tree. The SHA-256 of `retained/docs.sha256` is `a7422ab8f62b86a594fb21b87ceb521aa4991ace2b69b3fb59f21ff9d7ee7251`.

**Release checks.** On both the retained root and the separate Oz copy, `just docs-smoke --skip-build --dir=…` passed 40/40 and `just perf-test-release` passed 100/100 with zero skips. Each run bound `DOCS_PUBLIC_DIR`, the matching `DOCS_EXPECTED_HOST_SHA256` and `DOCS_EXPECTED_EMBED_SHA256` from its manifest, and `GALLERY_PUBLIC_DIR` from E2. No local smoke console or page errors. Each local commit required `just mirror just check`. All seven feature tiers passed native and Wasm Clippy via `just mirror just check-features`.

**Hold for review.** Warm control readiness and the scroll reset improved on the actual guides. Input delay, processing time, time to visible feedback, frame pacing while assembling and the 5 ms active-frame goal have no new acceptance evidence here. The earlier Assembly reopen, Composition scroll, dense motion, upstream differences and clip residual remain open. Leave active morphs to [9.2G](PHASE_9.md#92g--active-motion-and-geometry) and device evidence to [9.2H](PHASE_9.md#92h--firefox-and-device-validation). No deployment or 9.3 decision.

## 9.2 · Optimization experiments in priority order

See the [current performance and refactoring queue](PERFORMANCE_PHASES.md) for integration order and acceptance checks.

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
- [Body](../crates/ariadyne-ui/src/motion/body.rs) already stores the frame in place. The browser calls `step_in_place` and borrows `last_frame`. Only the test helper clones it. Compare body steps, reuse and path changes with `morph-metrics` before optimizing active frames. Preserve echo, dots, overlays, colour cycling, invalidation and final rest. Profile formatting and allocation separately from browser paint.
- Prepare interpolation once per [ShapeMorph](../crates/ariadyne-ui/src/ui/shape.rs) transition using the existing [ShapeArtwork](../crates/ariadyne-ui/src/ui/shape_artwork.rs) pattern. Start interruptions from the displayed contour. Check all 12 signatures, final path equality, reduced motion and offscreen updates.
- If traversal still dominates, compare an active/dirty set with the full scan. Include proximity wake-up, focus, press release, resize, scroll, layout shifts, style changes and returning to view. Preserve lane-before-outline ordering, elapsed-time behaviour and same-frame paint during theme transitions. Avoid unbounded caches of arbitrary sizes.

### D. Reduce assembly and graphics costs where measured

- [Composition particles](../crates/ariadyne-ui/src/ui/organism_composition.rs) read inline geometry strings into a keyed map on each draw and draw particles individually. Compare a shared numeric frame buffer sourced from the same animation that moves the parts, indexed by stable ID. Invalidate on part changes and resize. Preserve the moving edge and rotation targets. Check the canvas against the HTML parts at intermediate times.
- [Assembly](../crates/ariadyne-ui/src/ui/organism_assembly.rs) already gates automatic gathering on visibility. Verify actual particle, timer and per-part work in offscreen child documents. Distinguish visibility within an iframe from visibility of the iframe in its parent. Suspend decorative work when either is inactive.
- Capture canvas resolution, DPR, particles, draw calls, GPU memory proxies, shader compilation and context recovery. [ShapeScene](../crates/ariadyne-ui/src/ui/shape_scene/browser.rs) already limits DPR and handles visibility. Check other renderers individually. Test bounded backing resolution or fewer decorative samples only when raster or GPU cost dominates.
- Keep full motion as the visual reference. If lower-end hardware still misses the budget, offer an explicit lighter setting that reduces decorative particle density, idle drift or background resolution first. Preserve control feedback, elapsed timing, readable text, state and hit targets. Keep reduced motion independent. Consider automatic quality adjustment only after sustained frame pressure is reproducible, with hysteresis and user override.

## Handoff for the first implementation

Use the P1–P3 runner with the corrections above. Preserve the original raw baseline and review the slowest normal and worst openings. Try one docs-only deferred-gallery change and one independently measured menu change in separate revisions. Re-run each alone and together. Keep the host/iframe boundary and visual expectations identical except for deliberate deferred startup.

For every result record revision, deployment hashes, browser/device/load, scenario, sample count, before and after distributions, resources, trace location, functional checks, regression risk and rollback revision. Run the [Phase 9 gates](PHASE_9.md#generation-and-release-checks) before accepting a change. Leave unexplained device-specific symptoms open.
