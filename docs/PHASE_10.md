# Phase 10 · Trading-Scale Performance, Hardening & API 1.0

**Status (2026-12-29)** — **Wave 10A (Fast builds & CI)** (`66110bb`), **Wave 10B (Scoped invalidation & 10k-row streaming table)** (`d55718e`), **Wave 10B-2 (Critical correctness, runtime hygiene & live charts)** (`cfbeb0d`), and **Wave 10C (Surface grammar, scoped density/presentation & runtime priority)** (`3f6e449`) are shipped on `main`. Next up is **Wave 10C-2 · Developer productivity** (`track-10c2-dev-productivity`), followed by **Wave 10D (Pre-1.0 API 1.0 unification & real hydration)** with its planned scope intact.

Phase 10 builds directly on the completed [Phase 9 foundation](PHASE_9.md) and incorporates every source-verified finding from the post-Phase-9 architecture/API review and whole-repo audit.

Developer productivity continues through 10D and subsequent phases. The [developer workflow](DEVELOPER_WORKFLOW.md) defines the feedback targets, checks and ownership. The [component, block and theme expansion](ROADMAP.md#component-block-and-theme-expansion) runs concurrently in a separate worktree.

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
- **Wave 10C · Surface grammar, scoped density/presentation & runtime priority (`c908ee7..3f6e449`):**
  - Effective table density, market roles & tabular typography (`c908ee7`): wired `Table` to `--table-row` (`60px`/`44px`) and `--table-head` (`44px`/`36px`) while preserving `44×44` coarse-pointer touch targets, added 20 WCAG-validated `--v-market-*` / `--v-exec-*` tokens (`>= 4.80:1` across 60,600 checked pairs), and added `primitives`-only `NumericText` and `ChangeIndicator`.
  - Scoped presentation, nested light-in-dark isolation & `SurfaceStyle` rollout (`a52f76b`): unified `ThemeScope`/`AppearanceProvider` preference precedence (`explicit -> preset -> preferences -> parent -> defaults`), projected effective `density`/`motion`/`surface` onto portaled `Toast`, switched `tools/css.py` to sibling `BASE_SCOPE` + bounded `DARK_SCOPE` (`@scope ... to (...)`) blocks, added `SurfaceRole` + `resolve_surface(explicit, scope, role)` with RTL-safe cut selectors, and rolled out `surface: Option<SurfaceStyle>` across `Button`, `ButtonGroup`/`ButtonGroupItem`, `Card`/`CardAction`, `Badge`, `Input`/`Textarea`, `DialogContent`, `PopoverContent`, `DropdownMenuContent`/`SubContent`, and `Tabs`.
  - Foreground-aware WebGL2 priority yield (`d6b719f`): added ref-counted [priority.rs](../crates/ariadyne-ui/src/motion/browser/priority.rs) acquired by modal layers in `overlay.rs` so all 5 WebGL2 renderers pause decorative draws while modals are open and resume cleanly with zero context loss.
  - Showcases & tests (`3f6e449`): added Wave 10C snippets (`11/11..16/16`), `/workflows` presentation showcase, and [surfaces_priority.test.mjs](../tools/perf/test/surfaces_priority.test.mjs) (`check`, `check-features` 7/7, `check-snippets`, `docs-smoke` 40/40, `DOCS_REQUIRED=1 just perf-test` **53/53** with 0 skipped, `input` 20/20 & `popover` 32/32 exact parity).

---

## Remaining Phase 10 Waves

| Wave | Branch | Scope | Status |
| --- | --- | --- | --- |
| **10A · Fast builds & CI** | `main` | `[profile.release-fast]`, parallel `check-features`, `check-snippets`, Playwright & token checks in CI | **Shipped (`66110bb`)** |
| **10B · Scoped invalidation & 10k streaming table** | `track-10b-trading-scale` | `[data-morph-isolate]` in `morph.rs`, `primitives`-only `blocks::virtual_table`, 10k `/workflows` watchlist + `trading_streaming.test.mjs` | **Shipped (`d55718e`)** |
| **10B-2 · Correctness, runtime hygiene & live charts** | `track-10b2-hardening` | All 7 must-fix correctness defects (`LoginBlock` `method="post"`, `NumberInput` strict grouping parser, signed `compute_bps_tax`, snapshotted Order receipts, private token-checked `SubmitGuard`, `DataTable` strict weak ordering, `Slider` normalized bounds + step precision), 4 reactive form/block fixes (`DatePicker`, `StepIndicator`, multi-step edit confirmation, uncontrolled `PasswordField`), `morph.rs` shared `pointerup` + O(1) queue/drop hygiene, `ChartFrame` inspection isolation + bounded accessible table, install docs pin, Pages `-Oz` base-path smoke check, and `requireOrSkipBundle` dedup | **Shipped (`cfbeb0d`)** |
| **10C · Surface grammar, scoped density/presentation & priority** | `track-10c-surfaces-priority` | `ThemeScope` saved `density`/`motion` precedence + portaled `Toast`, nested light-in-dark CSS scope isolation, `Table` `--table-row`/`--table-head` density contract + financial typography & semantic market/execution roles, role-based `SurfaceStyle` inheritance across core surfaces (`Button`, `Input`, `Textarea`, `Card`, `Badge`, `Dialog`, `Popover`, `DropdownMenu`, `Tabs`), foreground-aware WebGL2 decorative yield | **Shipped (`3f6e449`)** |
| **10C-2 · Developer productivity** | `track-10c2-dev-productivity` | Dedicated incremental local Wasm dev profile (retaining `release-fast` and fat-LTO `release`/Pages), per-profile output isolation & fail-closed verified build reuse (skip unchanged repackaging & unrelated app builds), standardized native compiler flags (eliminate LLD fingerprint split), bounded mirror cache retention, benchmarked feature-grouped integration tests (adopt measured wins only), selectable fast Playwright smoke (`just quick <component>`, `just smoke <component>`, `just verify`) replacing readiness sleeps with observable state, CI parallel job split preserving all gates & Composition menu clipping check, and `AGENTS.md`/workflow alignment | **In progress** |
| **10D · Pre-1.0 API 1.0 unification & real hydration** | `track-10d-api-unification` | Unified Rust/Dioxus 0.7 API conventions (distinct controlled-empty vs uncontrolled, uniform `ReadSignal<bool>` `disabled`, native event spellings + cancellation semantics, typed `Direction`/`SliderRange`/Calendar modes/`ToastLifetime`, shared form/reset/instance-ID contracts, explicit `tools/css.py` tier mapping, updated [API_MIGRATION.md](API_MIGRATION.md), compile-checked snippets), true SSR→browser hydration fixture, and reproducible minimal-consumer release Wasm tracking | Planned |

---

## Wave 10C-2 · Developer Productivity Plan, Owners & Acceptance

Scheduled immediately after Wave 10C merges and before Wave 10D (keeping 10D's full scope unchanged). Baseline evidence measured at `ff955ee`:
- **Incremental Wasm edit:** shared `Button` edit with both apps warm dropped from `170.65 s` (`147.68 s` build/link + `22.97 s` pack/measure, `16.49 MB` raw) on `release-fast` to `84.75 s` (`40.14 s` build/link + `44.61 s` pack/measure, `23.72 MB` raw, `+44%`, 40/40 smoke passed; `255.12 s` first run after profile switch; unchanged rebuild spent `23.03 s` of `24.95 s` repackaging identical Wasm).
- **Smoke & CI latency:** one cached `docs-smoke` run took `64.7 s` with `135` fixed waits totaling `34.5 s` (focused overlay runs took `4.8 s` and `5.6 s`); CI job `52570107121` spent ~28 min before the browser step (where the Composition menu clipping check failed — preserve that assertion).
- **Native fingerprint split:** forcing `-C link-arg=-fuse-ld=lld` only inside `just check` produced byte-identical binaries to default local LLD while splitting Cargo fingerprints across 148 library crates.

### Ownership (Core-First → Disjoint Parallel Fan-Out)
- **Coordinator & Single Benchmark Owner (Orchestrator Neon, solo):** Locks artifact/manifest/command contracts first, runs all timed comparisons serially on the integration base (never concurrently), runs final integration gates, and commits.
- **Worker 1 — Build, Profile & Verified Reuse (`Codex Astra High`):** Dedicated local incremental dev profile (keeping `release-fast` and fat-LTO `release`/Pages intact), separated per-profile/base-path output directories, verified build-once reuse checking both apps, sources/assets, profile, features, base path, and worktree provenance (failing closed on stale, missing, wrong-profile, or cross-worktree output; skipping unrelated app rebuilds and unchanged repackaging).
- **Worker 2 — Selectable Fast Smoke & Browser Suite (`Codex Astra High`):** Keep Node/Playwright + real Chromium; extract selectable scenarios from `tools/docs-smoke.mjs` reusing shared helpers/`node:test`; replace readiness sleeps with observable state while preserving motion sampling, idle stillness, keyboard, focus, touch, narrow viewports, reduced motion, embed lifecycle, parity, console-error checks, and the Composition menu clipping regression; wire `just quick <component>`, `just smoke <component>`, and `just verify` (fast checks print what ran and fail closed on empty selection; full runs fail closed on missing bundles and unexpected skips; keep root + optimized Pages base-path checks).
- **Worker 3 — Native Flags, Cache Hygiene, Test Grouping & CI (`Codex Astra High` / `XHigh`):** Standardize native compiler flags across `just check`, `check-features`, `check-snippets`, and focused runs; add bounded mirror cache retention with isolated writers and safe cleanup (`sccache`-compatible); benchmark grouping the 178 integration targets by feature tier while preserving selection and tier coverage (adopt only measured wins); split independent CI jobs without dropping any gate.
- **Worker 4 — Workflow & Docs Alignment (`Native Antigravity Flash`):** Align `AGENTS.md`, `docs/PHASE_10.md`, and future worker briefs so workers iterate with focused checks while the coordinator owns shared builds and full pre-commit/release gates.

### Acceptance Checks
1. Re-measure serially on the integration base (repeated warm runs): cold, unchanged, host-only, and shared-component edits separately; focused vs full smoke; bundle size; and cache disk usage.
2. Prove a changed source edit reaches the tested Wasm output and reject stale, missing, wrong-profile and cross-worktree artifacts. Include the two shared embed modules imported by the host. Mutate `config.rs` and `routing.rs` separately and verify both apps become stale while gallery stays valid.
3. Validate engineering targets: **5–15 s** typical focused edit feedback and **< 30 s** focused browser feedback, faster full smoke with zero lost coverage, and all full gates (`check`, `check-features`, `check-snippets`, root + optimized Pages base-path `docs-smoke`, `perf-test` incl. Composition menu clipping). Record actual numbers, tradeoffs, and remaining gaps.

---

## Wave 10D handoff

Keep every API, migration, CSS tier, hydration and Wasm-budget deliverable in the wave table. Start integration from the corrected 10C-2 candidate. Prepare contracts and review fixtures during 10C-2 verification. Assign the following work alongside 10D, using the [acceptance cases](DEVELOPER_WORKFLOW.md#delivery-order-and-acceptance).

| Owner | First deliverable | Follow-through |
| --- | --- | --- |
| API and hydration | Share Button and Select specimens between a minimum-tier development mode and real SSR-to-browser hydration | Prove preserved DOM identity, focus, value and selection, then extend to the new controls |
| Build and verification | Validate compiler dependencies before narrowing cache inputs and add resumable verification | Prove interrupted runs resume safely and changed inputs invalidate affected stages |
| Expansion | Implement original controls, blocks and scoped presentation presets on the expansion branch | Supply named smoke cases and adapt shared registrations to the new tests and APIs at integration |
| CI and tooling | Start independent browser checks when their own artifacts are ready | Reuse the validated Pages build, measure bounded warm caches and automate new feature setup after the first expansion |

## Execution & Orchestration Rules

- The phase coordinator assigns a single integration owner per branch and a single heavy verification slot across worktrees. The expansion lead owns its research and implementation. Review source and plan subsequent work while the current candidate runs.
- Workers use focused checks. The wave owner runs `just check` before every commit and owns `just check-features`, `just check-snippets` and `just verify` for integration. Preserve upstream parity, real browser accessibility and optimized CI coverage.
- Use the short mirror for long worktree paths. Keep useful warm targets within the retention budget. Only prune idle targets when reclaiming space. Report the exact revision, timing, cache cost, executed checks and remaining gaps.
