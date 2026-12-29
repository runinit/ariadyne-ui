# Phase 10 · Trading-Scale Performance, Hardening & API 1.0

**Status (2026-12-29)** — **Wave 10A (Fast builds & CI)** (`66110bb`), **Wave 10B (Scoped invalidation & 10k-row streaming table)** (`d55718e`), and **Wave 10B-2 (Critical correctness, runtime hygiene & live charts)** (`cfbeb0d`) are shipped on `main`. Next up is **Wave 10C · Surface grammar, scoped density/presentation & runtime priority** (`track-10c-surfaces-priority`), followed by **Wave 10D (Pre-1.0 API 1.0 unification & real hydration)**.

Phase 10 builds directly on the completed [Phase 9 foundation](PHASE_9.md) and incorporates every source-verified finding from the post-Phase-9 architecture/API review and whole-repo audit.

---

## Completed on `main`

- **Assembly tail-settle & batched `morph.rs` rebuilds (`6eaca5e`):**
  - Eliminated 9× per-part re-render cascades in `OrganismComposition`, skipped unused `native_paint()` DOM detach/re-attach on release, cached `contour_points`/`format_polygon` in `AssemblyPart`, and added microtask **READ-ALL → WRITE-ALL** `schedule_rebuild` in `morph.rs`.
  - Full ~2.1 s gather + settle (+250 ms post-settle) CDP trace dropped from `9` interleaved forced layouts / `19.75 ms` peak rAF (`longRafCount: 1`) to **`3` document layouts (`0.639 ms` total) / `15.196 ms` peak rAF (`longRafCount: 0`)**.
- **Wave 10A · Fast local builds & CI safeguards (`66110bb`):**
  - Added `[profile.release-fast]` (`opt-level = "s"`, `lto = "thin"`, `codegen-units = 16`) + `just docs-build-fast` (`23.3 s` warm rebuild vs ~5 min fat-LTO) and `just docs-smoke --fast`, while keeping `[profile.release]` fat-LTO `opt-level = "z"` for CI/Pages.
  - Parallelized native + `wasm32` targets in `just check-features` (`1m 29s` across all 7 tiers) and added `just check-snippets`.
  - Wired `tools/tokens.py --check`, partial-feature `doc_snippets`, `docs-smoke` (40/40), and 7 deterministic browser regression suites (33/33) into [ci.yml](../.github/workflows/ci.yml) with automatic system Chromium/Chrome discovery in [browser.mjs](../tools/browser.mjs).
- **Wave 10B · Scoped invalidation & 10k-row streaming table (`2f41f7a..d55718e`):**
  - Scoped structural and scroll invalidation in [morph.rs](../crates/ariadyne-ui/src/motion/browser/morph.rs) to `[data-morph-isolate]` boundaries (ignoring detached `!target.is_connected()` cleanup mutations so virtualized row unmounts never bump document-wide `layoutEpoch`), with unit tests and `morph-metrics` counters.
  - Added `primitives`-only [virtual_table.rs](../crates/ariadyne-ui/src/blocks/virtual_table.rs) (`VirtualWindow`, `compute_virtual_window`, `VirtualTableShell`, `VirtualListViewport`, `BasisPoints`, `QuoteTick`, drop-safe `use_stream_interval` pausing on reduced motion / hidden tabs) and `.v-block-vtable*` CSS in [blocks.css](../crates/ariadyne-ui/styles/blocks.css).
  - Added 10,000-row `"Watchlist (10k)"` tab on `/workflows` ([watchlist.rs](../apps/docs/src/workflows/watchlist.rs)) and [trading_streaming.test.mjs](../tools/perf/test/trading_streaming.test.mjs) (`46/46` `perf-test` passed: `<= 45` DOM rows out of `10,000`, deep scroll + ticks preserving row identity/selection/open menu/`"123."` draft/caret, `0` idle rAF, live Theme/Density/Motion switch survival, `390px` zero overflow, and `0` `getBoundingClientRect` reads on unrelated resting `Button`s).
- **Wave 10B-2 · Critical correctness, runtime hygiene & live charts (`6c4620a..cfbeb0d`):**
  - Hardened blocks & workflows (`6c4620a`): `LoginBlock` explicit `method="post"` + pre-hydration submit guard and uncontrolled `PasswordField` reveal fix; signed half-away-from-zero `compute_bps_tax` + private attempt-token `SubmitGuard` (`SubmitAttempt`); immutable `OrderSnapshot` receipts immune to post-submit quote ticks; removed stale `StepIndicator` `use_memo` (`33 -> 67 -> 100`) and cleared review confirmation on edit-back.
  - Hardened core controls (`4e48779`): strict localized grouping/sign/exponent validation in `NumberInput` (rejecting `"1,,2"` and cross-locale `"12.50"`), strict weak/total ordering across mixed `DataTable` sort keys, normalized `Slider` bounds + `max(decimals(min), decimals(step))` grid precision, and reactive `DatePicker` `disabled: ReadSignal<bool>`.
  - Runtime & live charts (`cf6a456`): single shared `document` `pointerup` listener in `morph.rs` `Environment`, O(1) `rebuild_queued` deduplication, lazy amortized host compaction; isolated chart pointer/keyboard inspection from Cartesian SVG geometry (bars/lines skip unused paths) and bounded large `ChartFrame` accessible tables (`> 100` rows paginated in O(page_size)).
  - Docs/CI/tools (`cfbeb0d`): updated `README.md` and `getting_started.rs` install snippets to `branch = "main"`, added `{ basePath }` to `serveDir` + pre-upload `-Oz` smoke check in [pages.yml](../.github/workflows/pages.yml), deduplicated `requireOrSkipBundle` into [bundle_provenance.mjs](../tools/perf/bundle_provenance.mjs), and verified `check`, `check-features` (7/7), `check-snippets`, root & `/ariadyne-ui` `docs-smoke` (`40/40`), `perf-test` (`47/47`), and 0-regression `parity` (`slider` `36/36` exact).

---

## Remaining Phase 10 Waves

| Wave | Branch | Scope | Status |
| --- | --- | --- | --- |
| **10A · Fast builds & CI** | `main` | `[profile.release-fast]`, parallel `check-features`, `check-snippets`, Playwright & token checks in CI | **Shipped (`66110bb`)** |
| **10B · Scoped invalidation & 10k streaming table** | `track-10b-trading-scale` | `[data-morph-isolate]` in `morph.rs`, `primitives`-only `blocks::virtual_table`, 10k `/workflows` watchlist + `trading_streaming.test.mjs` | **Shipped (`d55718e`)** |
| **10B-2 · Correctness, runtime hygiene & live charts** | `track-10b2-hardening` | All 7 must-fix correctness defects (`LoginBlock` `method="post"`, `NumberInput` strict grouping parser, signed `compute_bps_tax`, snapshotted Order receipts, private token-checked `SubmitGuard`, `DataTable` strict weak ordering, `Slider` normalized bounds + step precision), 4 reactive form/block fixes (`DatePicker`, `StepIndicator`, multi-step edit confirmation, uncontrolled `PasswordField`), `morph.rs` shared `pointerup` + O(1) queue/drop hygiene, `ChartFrame` inspection isolation + bounded accessible table, install docs pin, Pages `-Oz` base-path smoke check, and `requireOrSkipBundle` dedup | **Shipped (`cfbeb0d`)** |
| **10C · Surface grammar, scoped density/presentation & priority** | `track-10c-surfaces-priority` | `ThemeScope` saved `density`/`motion` precedence + portaled `Toast`, nested light-in-dark CSS scope isolation, `Table` `--table-row`/`--table-head` density contract + financial typography & semantic market/execution roles, role-based `SurfaceStyle` inheritance across core surfaces (`Button`, `Input`, `Textarea`, `Card`, `Badge`, `Dialog`, `Popover`, `DropdownMenu`, `Tabs`), foreground-aware WebGL2 decorative yield | **Next** |
| **10D · Pre-1.0 API 1.0 unification & real hydration** | `track-10d-api-unification` | Unified Rust/Dioxus 0.7 API conventions (distinct controlled-empty vs uncontrolled, uniform `ReadSignal<bool>` `disabled`, native event spellings + cancellation semantics, typed `Direction`/`SliderRange`/Calendar modes/`ToastLifetime`, shared form/reset/instance-ID contracts, explicit `tools/css.py` tier mapping, updated [API_MIGRATION.md](API_MIGRATION.md), compile-checked snippets), true SSR→browser hydration fixture, and reproducible minimal-consumer release Wasm tracking | Planned |

---

## Execution & Orchestration Rules

- One **Orchestrator (Neon)** thread per wave on its own worktree branch, auto-reporting back to the coordinator (`notifyOnCompletion: true` + `t3_thread_send`).
- Core-first → disjoint parallel fan-out using **Native Antigravity Flash** (cheap/fast for docs, snippets, styles, mechanical updates) and **Codex Astra (`gpt-6.3-astra`) Medium → XHigh** scaled by complexity.
- Use `just mirror just docs-build-fast` for fast local iteration; run `just check`, `just check-features`, `just check-snippets`, `just docs-smoke`, and `just perf-test` before committing; prune mirror targets (`just mirror --prune-target`) and superseded worktrees at every wave boundary.
