# ADR-003: Drop `dioxus-primitives` and remove upstream parity tooling

**Status:** Accepted
**Date:** 2027-01-01
**Touches:** `Cargo.toml`, `crates/ariadyne-attributes/`, `crates/ariadyne-foundation/`, `crates/ariadyne-primitives/`, `crates/ariadyne-overlays/`, `crates/ariadyne-*/Cargo.toml`, `apps/docs/`, `tools/`, `justfile`, `.github/workflows/`

## Context

All 172 ported Cojeev components plus native ARIADYNE extensions and workflow blocks have completed their port and evolved into native Rust/Dioxus implementations. An audit at `1b2f5f60` confirmed zero components wrapped a `dioxus-primitives` UI widget; only four small utilities remained from the `DioxusLabs/components` Git pin (`rev = 8db95e8d`):

1. `dioxus_primitives::dioxus_attributes::attributes!` across 158 source files and 2 integration tests.
2. `dioxus_primitives::merge_attributes` in `crates/ariadyne-foundation/src/attributes.rs` and `crates/ariadyne-primitives/src/ui/separator.rs`.
3. `dioxus_primitives::use_controlled` in 4 components (`marquee.rs`, `data_table.rs`, `dashboard.rs`, `preview.rs`).
4. `dioxus_primitives::checkbox::CheckboxState` re-exported in `checkbox.rs` and `menubar.rs`.

Keeping `dioxus-primitives` solely for those four items blocked crates.io publishing under **D1**, forced 23 extra crates into `Cargo.lock` (including `palette`, `palette_derive`, `dioxus-sdk-time`, and `phf`), copied an unused `focus-trap.js` asset into every `dx` bundle, and silently enabled `dioxus-web/devtools` inside minimal release consumers.

Meanwhile, `tools/` and `.github/workflows/parity.yml` retained ~19k lines of React/Radix upstream parity harness (`tools/parity/**`), upstream source extraction helpers (`tools/tw.sh`, `tools/integrate.py`, `tools/inventory.py`, `tools/icons.mjs`, `tools/perf/upstream-accordion*`), upstream sidecar diff checks in `tools/css.py`, and 41 parity-only npm packages in `tools/package.json`.

## Decision

Supersede **D1** (Git primitives pin), **D5** (`dioxus-primitives` wrapping), and the upstream-parity portions of **D13** / **D16** (`docs/PLAN.md`) in two atomic waves (`8df64c8d`, `00f6dd25`):

1. **Drop `dioxus-primitives` completely:**
   - Extract a minimal internal proc-macro crate `crates/ariadyne-attributes` (`dioxus-rsx = "=0.7.10"`, `proc-macro2`, `quote`, `syn`, all already locked by `dioxus-core-macro`) and re-export `attributes!` via `ariadyne_foundation::attributes` (and as a `[dev-dependencies]` entry on `ariadyne-ui` for integration tests). Retain MIT/Apache-2.0 attribution for Dioxus Labs in `NOTICES.txt`.
   - Inline the k-way `merge_attributes` implementation inside `crates/ariadyne-foundation/src/attributes.rs` and migrate `Separator` to `crate::attributes::merge` (aligning with D12).
   - Provide `ariadyne_foundation::controlled::use_controlled` for the 4 existing `ReadSignal<Option<T>>` callers without breaking their public prop signatures.
   - Define `CheckboxState` natively in `crates/ariadyne-primitives/src/ui/checkbox.rs` (preserving `From<CheckboxState> for bool` and `Not`, plus `Default`, `Eq`, `Hash`), re-export the exact same nominal type in `crates/ariadyne-overlays/src/ui/menubar.rs`, and pin it in `tests/public_api_surface.rs`.
   - Enable `web-sys/Location` in `crates/ariadyne-foundation/Cargo.toml` to work around `dioxus-web 0.7.10` calling `Window::location()` when `devtools` is disabled in minimal consumers.
   - Remove `dioxus-primitives` from root `Cargo.toml`, all 8 library crate manifests, `Cargo.lock`, `tools/consumer-check.mjs`, `tools/wasm-budget.mjs`, and stale `apps/docs` UI strings (`component.rs`, `landing.rs`, and the unused `primitive` field in `apps/docs/src/inventory.rs` / `apps/docs/build.rs`, keeping `docs/inventory.json` schema intact).
   - Track host-compiled `crates/ariadyne-attributes/src/*.rs` in `tools/build-provenance.mjs` `mandatory` inputs (excluded from `sharedSourceRe`) and map `ariadyne-attributes` to `"primitives"` in `tools/quick.mjs`.
   - Keep `publish = false` in root `Cargo.toml` until the explicit Phase 11D crates.io release decision; crates.io publishing is no longer blocked by any Git dependency and will publish **9 workspace crates** in topological order (`ariadyne-attributes` → `ariadyne-foundation` → tier crates → `ariadyne-ui`).

2. **Remove upstream parity tooling and decouple `tools/`:**
   - Remove `tools/parity/**`, `.github/workflows/parity.yml`, `tools/tw.sh`, `tools/integrate.py`, `tools/inventory.py`, `tools/icons.mjs`, `tools/perf/upstream-accordion.mjs`, and `tools/perf/test/upstream-accordion.test.mjs`.
   - Remove upstream sidecar diff checks (`UPSTREAM`, `edited_sidecars()`, `/* deviates: */`) from `tools/css.py` while keeping all 9 CSS bundle outputs, tier consistency checks, `:dir(...)` checks, and `check_inline_size_containers()`.
   - Remove obsolete parity/upstream recipes from `justfile`, `"upstream-accordion.test.mjs"` from `tools/verify-run.mjs`, and the `upstream/` symlink helper from `tools/mirror.sh`.
   - Trim `tools/package.json` from 45 packages to the 4 active tracked packages (`@tailwindcss/cli`, `playwright-core`, `tailwindcss`, and devDependency `axe-core`) and prune `tools/package-lock.json` (`180 → 69` lockfile entries; `35` installed on Linux).
   - Keep `docs/inventory.json`, `docs/INVENTORY.md`, `apps/gallery`, `crates/ariadyne-primitives/src/ui/icon/data.rs`, `LICENSE`, `NOTICES.txt`, and all third-party attributions intact.

## Ruled out

- **Keeping `dioxus-primitives` solely for `attributes!`:** Ruled out because it retained a non-publishable Git dependency, pulled 23 unnecessary crates into `Cargo.lock`, copied dead `focus-trap.js` into every consumer bundle, and forced `dioxus-web/devtools` on release consumers.
- **Depending on an external `dioxus-attributes` Git/crates.io package:** Ruled out because no standalone Dioxus 0.7 `dioxus-attributes` release exists on crates.io and a Git dependency would perpetuate the D1 publishing blocker.
- **Deleting `docs/inventory.json` or `apps/gallery`:** Ruled out because `apps/docs/build.rs` and `tools/api-ledger.mjs` consume `docs/inventory.json`, and `apps/gallery` backs `just dev`, gallery regressions, and SSR hydration suites.

## Consequences

- **Zero Git dependencies remain** in `Cargo.toml` / `Cargo.lock`. Workspace lockfile packages dropped from **375 → 352** (`−23` net, including `+1` internal `ariadyne-attributes`); minimal external consumer compilation units dropped from **202 → 168** (`primitives`) and **203 → 169** (`core`), with **0** `focus-trap.js` assets copied.
- **Measured `just wasm-budget --json` deltas** (`1b2f5f60 → 8df64c8d`, `rustc 1.98.0`, `dx 0.7.12`, release without `wasm-opt`):

| Minimal consumer | Raw Wasm delta | Gzip -9 Wasm delta | CSS gzip -9 delta |
| --- | ---: | ---: | ---: |
| `primitives-minimal` | `761,029 → 702,512 B` (`−58,517 B`) | `327,267 → 304,100 B` (`−23,167 B`, `−7.1%`) | `67,581 → 67,581 B` (`+0 B`) |
| `primitives-icon` | `796,324 → 739,513 B` (`−56,811 B`) | `342,694 → 319,060 B` (`−23,634 B`, `−6.9%`) | `67,581 → 67,581 B` (`+0 B`) |
| `core-minimal` | `754,651 → 696,946 B` (`−57,705 B`) | `325,405 → 302,463 B` (`−22,942 B`, `−7.1%`) | `83,193 → 83,193 B` (`+0 B`) |
| `organisms-composition` | `1,379,603 → 1,312,534 B` (`−67,069 B`) | `551,531 → 525,618 B` (`−25,913 B`, `−4.7%`) | `83,193 → 83,193 B` (`+0 B`) |
| `primitives-blocks-login` | `915,469 → 855,218 B` (`−60,251 B`) | `386,508 → 361,823 B` (`−24,685 B`, `−6.4%`) | `67,581 → 67,581 B` (`+0 B`) |

- **`tools/` slimmed by ~19.1k lines** and `tools/package.json` reduced from **45 → 4** packages (`npm --prefix tools ci` finishes in `<1 s`).
- Under [ADR-002](ADR-002-internal-tier-subcrates.md) + this ADR, a future crates.io release publishes **9** workspace crates in topological order (`ariadyne-attributes`, `ariadyne-foundation`, `ariadyne-primitives`, `ariadyne-organisms`, `ariadyne-overlays`, `ariadyne-effects`, `ariadyne-charts`, `ariadyne-webgl`, `ariadyne-ui`).
