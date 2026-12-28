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
