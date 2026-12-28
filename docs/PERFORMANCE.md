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

Use the P1–P3 runner with the corrections above. Preserve the original raw baseline and review the slowest normal and worst openings. Try one docs-only deferred-gallery change and one independently measured menu change in separate revisions. Re-run each alone and together. Keep the host/iframe boundary and visual expectations identical except for deliberate deferred startup.

For every result record revision, deployment hashes, browser/device/load, scenario, sample count, before and after distributions, resources, trace location, functional checks, regression risk and rollback revision. Run the [Phase 9 gates](PHASE_9.md#generation-and-release-checks) before accepting a change. Leave unexplained device-specific symptoms open.
