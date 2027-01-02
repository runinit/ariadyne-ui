# Developer workflow

This is the standing workflow for [Phase 10](PHASE_10.md) and later work. Use focused checks while editing and keep the full release checks for integration.

## Working on a feature

| When | Owner | Evidence |
| --- | --- | --- |
| Editing | Implementer | Run `just quick <name>` for the minimum-tier native tests and Wasm check. Use `--no-wasm` for a native-only iteration and record that limitation. Try `just dev <name>` for registered specimens. |
| Feature ready | Implementer | Run `just smoke <selector...>` on verified inputs. Inspect `--list` first. Exercise affected consumers and add focused fixtures under [D17](PLAN.md#decisions). |
| Integration | Wave owner | Run `just check` before every commit. Use `just verify-local [selectors...]` on the integrated candidate. Add selectors for affected controls and workflows. |
| Release candidate | Wave owner and CI | Run `just verify` locally for root smoke, hydration, gallery-backed regressions and Pages-path smoke. Keep both optimized site checks in CI, the Composition menu clipping regression and zero skips. Record tool versions, optimization and bundle sizes. |

In non-login shells where `just` lives in `$HOME/.cargo/bin` and local Binaryen `wasm-opt` lives in `$HOME/.local/bin`, prepend `export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"` before running `just` recipes.

**Adding an opt-in feature tier crate** ([ADR-004](adr/ADR-004-opt-in-feature-tier-crates.md)): update `Cargo.toml`, `crates/ariadyne-ui/Cargo.toml`, `crates/ariadyne-ui/src/ui/mod.rs` (post-ADR-002 path — not `src/ui.rs`), `crates/ariadyne-ui/src/styles.rs` (compile-time `#[cfg(...)]` arms), `crates/ariadyne-ui/styles/order.txt`, `tools/css.py` (`TIER_STEMS` and `OPT_IN_TIERS`), `tools/build-provenance.mjs`, `tools/api-ledger.mjs`, `tools/quick.mjs`, `tools/check-displayed-snippets.sh`, `justfile`, `.github/workflows/ci.yml`, and `tools/perf/test/css_isolation.test.mjs`. Keep regexes and directory lookups hyphen-safe (`[\w-]+`, `[a-z-]+`, `replaceAll("-", "_")`). Run `just check-tools` to verify tier-list parity across `justfile`, CI, snippet checks, and `tools/css.py`. Keep root `Cargo.toml` workspace member wiring in the same commit as the new crate (isolate only version bumps in release commits) so every commit stays bisect-compilable.

Use `just mirror just …` for long worktree paths. A smoke selector identifies checks to execute. It does not narrow the build by itself. `--skip-build` is valid only for verified inputs. Keep `dev-web` for iteration and `release-fast` for intermediate checks. Local `release` can lack `wasm-opt`. Only report optimized release evidence when the tested artifact actually received `-Oz`. To invoke a single `tools/perf/test/*.test.mjs` suite against a `dev-web` bundle directly, pass `DOCS_REQUIRED=1 DOCS_ALLOWED_PROFILES=dev-web DOCS_PUBLIC_DIR=<bundle>/public`. In a fresh linked git worktree, run `node tools/preflight.mjs --browser` once beforehand to seed a private `tools/node_modules` from the primary checkout (do not symlink `tools/node_modules`). For quick visual, computed-style, or DOM inspection against the active mirror bundle, use `just mirror just inspect <route> --mode=dark --selector=<css> --eval=<js> --screenshot=<path>`. For multi-step browser probes, import `launchBrowser()` and `serveDir()` (`{ origin, url, server, close }`) from [tools/browser.mjs](../tools/browser.mjs) rather than invoking `playwright-core` directly, and include those entry points in browser-debugging task briefs.

On a fresh mirror, avoid running separate `-p docs` or `-p docs-embed` cold checks before `just check`: each package resolves a distinct `web-sys` and `ariadyne-ui` feature closure, causing redundant full rebuilds. Warm once with `just check` or `--workspace` (for example, `cargo test --workspace --bin docs --bin docs-embed`) so `ariadyne-ui` compiles once per mode. All three apps set `[web.wasm_opt] level = "0"` in `Dioxus.toml` so `dev-web` and `release-fast` skip `dx`'s implicit `-Oz` pass while release builds still run standalone `wasm-opt -Oz` via `tools/docs-build.mjs`. Keep `strip = "none"` in `[profile.dev-web]` so CI's pinned `dx 0.7.10` + LLVM 23 preserves `__wasm_bindgen_unstable` (local `dx 0.7.12` masks inherited `strip = true`), and keep `tools/order_embed_css.py --host` injecting `<link rel="preload" as="font">` for `dm-sans-variable.woff2` and `bricolage-grotesque-variable.woff2` to prevent `ubuntu-latest` `DejaVu Sans` cold-load CLS (guarded by `tools/perf/test/embed_layout_shift.test.mjs`).

To time `just check` and `just docs-build-dev` together, run `just mirror node tools/bench-pipeline.mjs --stages=check,docs-build-dev --json`. For a cold sample, use a fresh private `ARIADYNE_MIRROR_ROOT` and confirm `targetKiBBefore` is zero. Record concurrent builds and compiler cache state. Repeat in the same mirror for unchanged reuse. The development stage is opt-in and leaves the default benchmark stages unchanged.

The manifest's `wasmOptApplied` tracks the builder's explicit pass after dx. The CLI can run its own Binaryen pass even when `wasm-opt` is absent from `PATH`. See the [verification audit](VERIFICATION_AUDIT.md) for the measurements behind the local and release gates.

`just mirror just verify-local` runs `check`, `check-features`, `check-snippets`, then `smoke --dev desktop mobile reduced-motion select`. This covers the full root scenario matrix and the four Select checks, including Composition menu clipping at both widths. Extra selectors are additive. For a selection control inside a resources table, run `just mirror just verify-local table resources`. This also checks compact header height and touch targets. Use `just dev hydration --smoke` for affected SSR paths. The local checkpoint writes no release pass records. Keep `just verify` for candidates and `just wasm-budget` for size evidence.

`just mirror just check-displayed-snippets input-group swapy` compiles the Rust shown on those two pages.
Omit the page names to cover the catalog. The check varies each control individually from its opening
value and deduplicates identical examples per page. It checks full examples as written and wraps RSX
fragments in a function with the UI and Dioxus prelude imports. Errors name the page and sample number.

Locally, `just check-snippets` exports the samples first, then splits the available Cargo jobs between
the WebAssembly check and the native tier tests. It waits for both and fails if either fails.
Set `CARGO_BUILD_JOBS=1` to run them sequentially. CI runs the tier tests first, then the standalone
WebAssembly check. For preview changes, run `just mirror just smoke --dev swapy caret-swap particle-text` before the
full smoke suite. The [shared component audit](visual-comparison/one-offs.md) records the original findings.

`just mirror just wasm-budget --require-wasm-opt --json` builds each consumer separately in a fresh temporary workspace. Cargo keeps intermediate files in `target/wasm-budget` across runs. For a clean comparison, set `CARGO_BUILD_BUILD_DIR` to an empty directory, or use a relative path such as `CARGO_BUILD_BUILD_DIR=./scratch` to keep intermediates inside the temporary workspace. See the [compiler measurements](VERIFICATION_AUDIT.md#consumer-compilation).

Keep the same checkout and mirror for release verification and retries. When modifying an existing workflow or shared control, run the affected cross-cutting selectors from `tools/smoke-run.mjs` and preserve public API conventions (`Hash` on unit/copy enums, `#[must_use]` on pure constructors and helpers).

One owner schedules heavy builds, browser timings and integration checks on the workstation. During verification, prepare the next change's contracts, fixtures, review and independent source work. Give each workstream separate files and identify one integrator for shared exports, selectors, CSS generation and registries. Hand off the slot as soon as the run finishes. Do not idle it for an unready branch. Keep one writer per mirror and retain warm targets within the disk budget. Reclaim inactive caches under the mirror lock when needed.

## Delivery order and acceptance

### 1. Correct build reuse in 10C-2

Both docs binaries compile `apps/docs-embed/src/config.rs` and `routing.rs`. Changing either must invalidate both app manifests and the combined site, leaving the gallery valid. A host-only or embed-only edit must invalidate only that app and the assembled site. Keep the regression matrix in [the provenance tests](../tools/perf/test/build_provenance.test.mjs). Verify marker propagation into the expected Wasm files, then remove the marker and verify the clean outputs.

### 2. Shorten the component loop alongside 10D

`just dev <name>` builds and serves only the selected [gallery specimens](../apps/gallery/src/specimens/mod.rs) with their minimum features under `dev-web`. The full gallery's `?only=` filter selects at runtime. Use `just dev --list` to see valid names. Combine `button`, `input` and `login-block` (primitives) with `select` (overlays) as needed. Empty or unknown selections fail. Use `just dev button select --smoke` for Chromium interactions, `--build-only` to stop after packaging or `--skip-build` to require an existing verified selection.

Run `just dev hydration --smoke` separately. The [hydration test](../tools/perf/test/ssr_hydration.test.mjs) delays Wasm while editing server-rendered controls, then checks node identity, IDs, ARIA references, focus, value and selection. Desktop, 390px touch and reduced-motion cases cover Button, Select keyboard navigation, login submission and browser errors. Keep the host, iframe and full gallery checks for integration.

[Bundle provenance](../tools/build-provenance.mjs) uses Cargo `.d` dep-info to narrow Rust source hashing per app. Missing, stale, incomplete or ambiguous records fall back to broad hashing. A `.d` may predate its sibling `.wasm` by up to 10,000 ms. An explicit `minMtimeMs` remains strict. Keep manifests, lockfile, build scripts, host inventory, shared imports, assets and applicable generated CSS in scope. If the feature or tier mapping is unclear, hash all styles.

The docs builder rechecks current dependency lists. Isolated specimens and downloaded bundles recheck the files listed in `provenance.json` without needing local Cargo output. Check invalidation for shared Button, motion, CSS, host imports and a newly registered module. Confirm changes reach the rendered result.

Schema 2 adds `publicSha256` to each app and assembled site manifest. It covers the relative paths and bytes of every file in `public/`, including JavaScript, CSS, HTML, fonts and hidden files. The builder records it after packaging, including any hydration HTML or embed rewriting. Reuse verifies the entire directory and the individual Wasm records. A first build after upgrading regenerates schema 1 caches. Keep diagnostic files outside `public/` so they do not invalidate a verified bundle.

For `dev-web` only, the [docs builder](../tools/docs-build.mjs) adds `ariadyne-ui/default` and `web-sys/UrlSearchParams` to the host and `dioxus/router` to the embed. Both apps can then link the same UI library. Each app still has its own Wasm, asset root and manifest. As in release, the browser reads the base path from the HTML head. Check both root and nested deployments when changing these flags.

The development host now loads the combined stylesheet in the static head. A BarChart or ShapeScene edit invalidates **both** development apps. With `release` and `release-fast`, the host still uses tiered CSS and can reuse its bundle while the embed rebuilds. In all cases an isolated Button specimen should remain reusable. Host-only and embed-only edits still rebuild just the affected app and the site. Direct `dx` commands keep the manifests' original feature selections.

### 3. Resume interrupted verification alongside 10D

`just verify` resumes by default (`--resume`). Defaults are `release` and `/ariadyne-ui`. Use `--fast` for `release-fast` or `--base-path=<path>` to change the Pages path. `dev-web` is rejected. Each stage reports its elapsed time. The runner stops at the first failed stage.

1. Build the root site and run `smoke-root`. Run independent functional files in `test-docs` with three workers when Node reports at least 16 available CPUs and two otherwise. Run the remaining docs suites serially in `perf-docs`, including the Composition menu clipping regression. New `*.test.mjs` files run serially by default.
2. Build the gallery and run `perf-release` with only the gallery. This covers every `*.gallery.mjs` file. The six Phase 9.2 docs interactions run in `test-docs`, the layout-shift measurement in `perf-docs`, and the four gallery cases in `perf-release`.
3. Build the hydration fixture and run `smoke-hydration`.
4. Build the Pages site and run `smoke-pages`. Recheck the artifacts and test definitions before reporting success.

The [docs builder](../tools/docs-build.mjs) still calls `dx build --release` for each base path. It enables `debug-assertions` for `dioxus-cli-config` in both apps and the full gallery, so the gallery can reuse the embed library build. This selects the [Dioxus 0.7.10 browser lookup](https://github.com/DioxusLabs/dioxus/blob/v0.7.10/packages/cli-config/src/lib.rs#L257-L272) for `DIOXUS_ASSET_ROOT`. The builder puts the path in the HTML head and omits the tag at the site root. Cargo can reuse compiled code while Dioxus generates the correct links for each deployment. Release optimization, hydration, minimal consumers and direct `dx` commands retain their existing settings.

For a release under a base path, the builder compares each app's raw Wasm length and SHA-256 with
its verified root bundle. If they match, it copies the optimized bytes into the new package. The
toolchain check includes the `wasm-opt` executable digest and the builder digest covers its flags.
A miss runs the optimizer. Use `--force` to rebuild and optimize both apps from scratch.

[CI](../.github/workflows/ci.yml) compiles `docs` and `docs-embed` on separate runners. Each packages both base paths and uploads its app bundles and Cargo dependency record. The existing `build-docs-root` and `build-docs-pages` jobs each require both producers. Their [assembly step](../.github/actions/assemble-docs/action.yml) uses `--assemble-only --require-wasm-opt` to verify the apps, require matching toolchains and build a fresh site without invoking Rust. Missing or invalid inputs fail the job. The site artifact names, size reports, browser checks and deployment handoff stay the same.

For branch pushes and pull requests, [the release build action](../.github/actions/build-release-app/action.yml) caches `docs`, `docs-embed` and `gallery` independently. Each key covers the app's sources, shared library, build tooling and tool versions without relying on cached Cargo dependency records. On an exact hit the builder verifies the bundle against its restored Cargo record and current sources. A rejected bundle is rebuilt. Pushes to `main` force all three builds. Both site assemblies and all browser checks run every time, including the gallery regressions on the full release fixture.

When upgrading Dioxus, check both sites from a clean target. Verify the host and embed paths separately, including a deep link and the Pages fallback. Confirm the second build reuses Cargo output and run both browser smokes. The builder and [provenance checks](../tools/build-provenance.mjs) must agree on the metadata before a cached package is eligible.

The [runner](../tools/verify-run.mjs) atomically records each stage in `target/bundles/verify/<profile>/state.json` and logs each reuse or rerun reason. Only successes with zero skips qualify. The worktree, command, tool versions, profile, features, base path, required settings and test definitions must match. The runner rechecks bundle inputs and compares hashes of the manifest and all public files. Keep secrets out of records and logs.

To exercise recovery, run `just verify --fresh --stop-after=smoke-root`, then `just verify --resume`. With unchanged inputs, the next stage is `test-docs`. [Resume tests](../tools/perf/test/verify_resume.test.mjs) cover changed inputs, invalid records and missing outputs. `--fresh` and `--no-resume` ignore prior stage results and rerun every stage. Builders can still reuse verified bundles. Pre-commit `just check` and independent CI remain required.

### 4. Make additions independently testable from the first expansion

Each new interactive component or block ships with minimum-tier tests, a reusable specimen, a named browser scenario and at least one assertion about user-visible behaviour. An original feature gets an explicit contract and examples. Keep the generated Cojeev inventory for pinned upstream entries. Add selectors to existing components as they change.

**Deferred until after the first expansion.** `just new <component>` is a proposal only. Start tooling once the first integrated expansion demonstrates the minimum-tier tests, reusable specimens and named smoke scenarios above. Use that pattern to scaffold source, test, specimen and scenario files and prepare registrations. Test in a temporary checkout, rejecting invalid names and collisions without overwriting work. Leave behaviour and assertions to the author. Do not create passing placeholders, hand-edit generated assets or mark components done.

### 5. Remove duplicate CI and cache work

Native Clippy and snippet tests run in parallel with separate Cargo caches. The required `feature-tiers-native` job passes only when both `clippy-tiers-native` and `test-snippets` succeed.

In [CI](../.github/workflows/ci.yml), root and Pages smoke each wait only for their own optimized release build. Four runners download the same root artifact. `smoke-root` exercises the site, `test-docs-root` runs functional tests, and `perf-docs-root` and `perf-docs-root-2` each run a serial half of the performance suite. The required `smoke-docs-root` job checks all four results, including failures, cancellations and skips. Only four successes pass. `perf-gallery` waits only for the gallery build.

CI, `just verify` and `just perf-test-release` share [suite selection and concurrency](../tools/verify-run.mjs). The standalone command requires explicit docs and a matching gallery, either supplied or resolved from the same build. SSR hydration has its own Cargo cache and forces a fresh fixture before testing. Each regression suite requires zero skips.

Only a push to `main` uploads `pages-validated-<sha>` after Pages smoke. [Pages](../.github/workflows/pages.yml) accepts it only from a successful CI push in the same repository on `main` with automatic base path `/ariadyne-ui`. It checks the run ID, revision, base path, release profile, `-Oz` status, source inputs and Wasm hashes. Missing or invalid artifacts stop deployment. Pull request artifacts are ineligible.

Manual dispatch (including custom paths) and other automatic base paths build and smoke a separate optimized site. Only `public/` is uploaded to Pages, including `404.html` and `.nojekyll`. Keep `provenance.json` and `deploy-meta.json` private. Compare hosted job times and total runner minutes, then verify the served revision and asset hashes after deployment.

Measure retained disk, warm dependency reuse and clean-checkout cost across two successive waves. Keep caches bounded, isolate writers and never reuse another worktree's app bundle. Compare cold and warm runs before changing eviction defaults. Revert changes that cost more than they save or weaken validation.

## Measurements and handoff

### Shared development library · 2026-12-31

On the Ryzen 9 8945HS, two empty Wasm targets built the same sources from `0064240b`, first with the original builder and then with the development flags above. Both used Rust 1.98.0, Dioxus 0.7.10, dx 0.7.12 and four Cargo jobs. The CLI warned about the version mismatch. Concurrent builds and differing compiler cache states limit the timing comparison.

| Root development build | Original | Shared |
| --- | ---: | ---: |
| Host build and link | 138.87 s | 107.18 s |
| Embed build and link | 128.15 s | 17.29 s |
| Wall time including packaging | 267.64 s | 125.17 s |
| Fresh target after packaging | 4.2 GiB | 2.8 GiB |
| Distinct `libariadyne_ui-*.rlib` files | 2 | 1 |

In the shared build, the second dx invocation compiled only the embed binary. To confirm reuse after a feature change, start with an empty target and inspect `target/wasm32-unknown-unknown/dev-web/deps/` for a single UI library. An unchanged run took 0.36 s. A temporary brand string reached only the host in 13.91 s. A Button class change reached both Wasm files in 45.27 s with one UI compilation. Both markers disappeared on rebuild after restoring the sources.

A separate empty target ran `just check` in 383.34 s (1,408 passed, one ignored) and `just docs-build-dev` in 114.43 s. The 497.78 s total exceeded seven minutes by 78 s and left 15.5 GiB of build files. This run used idle scheduling and four jobs per Cargo process while another worktree was building. The compiler cache was already populated. Repeating both commands without edits took 24.66 s, including 0.23 s for the docs. Packaging `/ariadyne-ui` took another 19.33 s without recompiling Rust. Each app's Wasm matched its root deployment byte for byte.

All five embed startup tests passed. Each site passed 44 of 45 smoke checks. The same Navigation Menu timeout reproduced on the original build. The scenario looks for a Collections button on the default Directory view, which displays a heading. Selecting Shelf first let the interaction reach “Collection: Ideas” on both builds.

Keep this reuse inside one checkout. An isolated sccache 0.19.0 probe compiled the actual `styles.rs` with the full feature and identical CSS in two directories. A same-directory repeat hit. The other directory missed even with both cache base directories and a rustc path remap. A plain Rust control produced identical libraries after remapping, but each stylesheet library still contained its own absolute asset paths. Copying those artifacts between mirrors could package the wrong checkout's files.

### Release verification after Expansion Batch 4

On 2026-12-30, a clean export of `e8b3b2e` with the verification changes and an empty target ran `just verify --profile=release`. The local tools were Rust 1.98.0, Dioxus 0.7.10, dx 0.7.12, Node 26.15.1 and Chromium 159.0.8154.58. The CLI warned about the version mismatch. No local `wasm-opt` was available.

| Stage | Seconds | Result |
| --- | ---: | --- |
| Root build | 346.36 | Host and embed |
| Root smoke | 47.92 | 42/42 |
| Functional docs | 43.68 | 95/95 |
| Serial docs | 84.18 | 31/31, including table density and Composition clipping |
| Gallery build | 207.26 | All specimens |
| Gallery and mixed regressions | 45.29 | 26/26 |
| Hydration build | 158.30 | Wasm client and native SSR |
| Hydration smoke | 7.04 | 8/8 |
| Pages build | 11.29 | Separate host and embed packages under `/ariadyne-ui` |
| Pages smoke | 48.61 | 42/42 |

The successful stages totaled **16 min 40 s**. All 20 test files ran exactly once across those stages with zero skips. A missing `axe-core` interrupted the first attempt after root smoke. Installing the locked dependencies and resuming took the total elapsed time to **17 min 21 s**, including that interruption. The recipe now checks the browser dependencies before starting. An unchanged rerun validated and reused all ten stages in **1.31 s**. These times exclude the Rust integration gates and minimal-consumer budgets.

The Node test reporter measured 43.57 s with two workers for the 95 functional tests. A serial rerun on the same bundle took 77.53 s with the same 95 passes and zero skips. Timing-sensitive suites stayed serial throughout.

The host Wasm (5,396,994 bytes, 1,939,144 gzip -9) and embed Wasm (6,463,442 bytes, 2,295,459 gzip -9) each matched byte for byte across both sites. Both `404.html` files matched their respective host indexes. For context, the previous builder spent about 315 s on Pages during a Batch 5 retry. That was a different candidate and cache state.

### Wave 10D Stage 3 · local results

Measured on 2026-12-29 with the uncommitted 10D changes over `f0e1c04` on a Ryzen 9 8945HS (16 logical CPUs, 30 GiB RAM). The one-minute load average was 2.04 at the start of the specimen runs and 5.99 before release verification. One build or browser suite ran at a time in a new short mirror. Rust 1.98.0, Dioxus 0.7.10, Node 26.15.1 and Chromium 159.0.8154.58 were installed. The 0.7.12 Dioxus CLI reported a version mismatch and completed the builds. No local `wasm-opt` was available.

#### Isolated development and hydration

Each row is one `just mirror just dev <selection> --smoke --json` sample unless marked build-only. The inner timer includes input verification, any build and the requested Chromium interactions. Wall time also includes mirror sync and launch. The first Button run started with no `dev-web` target. The first Select run had no Select bundle and shared the existing Cargo dependencies. Warm runs followed each first run immediately.

| Selection and change | Bundle | Inner ms | Wall ms | Library sources in dep-info |
| --- | --- | ---: | ---: | ---: |
| Button, first | Built | 50,745 | 51,014 | 122 / 269 |
| Button, unchanged | Reused | 683 | 945 | 122 / 269 |
| Select, first | Built | 36,873 | 37,127 | 145 / 269 |
| Select, unchanged | Reused | 1,003 | 1,275 | 145 / 269 |
| Button + Select | Built | 7,315 | 7,574 | 145 / 269 |
| Input | Built | 5,124 | 5,384 | 122 / 269 |
| LoginBlock | Built | 5,269 | 5,526 | 122 / 269 |
| Button, unrelated edit, build-only | Reused | 64 | 313 | 122 / 269 |
| Select, unrelated edit, build-only | Reused | 67 | 322 | 145 / 269 |
| Button, shared edit | Rebuilt | 10,282 | 10,539 | 122 / 269 |

All requested interactions passed. Both manifests used `inputs.mode = "dep-info"`. A temporary comment in both BarChart and ShapeScene preserved both bundles. A comment in Button invalidated the saved Button digest. This warm edit met the 15 s focused Chromium goal. The two first builds exceeded it. These comment edits test invalidation, not the time to see a changed design.

| Hydration profile | Build + smoke ms | Wall ms | Node test duration ms | Passed / skipped |
| --- | ---: | ---: | ---: | ---: |
| `dev-web` | 121,622 | 121,880 | 2,472.723958 | 4 / 0 |
| `release` | 108,155 | 108,416 | 2,399.485428 | 4 / 0 |

Each count includes the parent test and desktop, 390px touch and reduced-motion cases. Chromium retained the original DOM nodes, focus, draft value and selection, IDs and ARIA references. LoginBlock used POST, blocked submission before hydration and submitted the credentials typed before Wasm loaded. The browser error collector stayed empty.

#### Docs dependency coverage

Both app manifests used real Cargo `.d` files. The first `just mirror just docs-build-dev --json` took 175,101 ms including mirror sync and site assembly. A temporary BarChart edit took 41,379 ms. The host passed validation and the embed digest changed. The probes were removed after each measurement.

| App | Tracked / available library sources | First build/link + pack | BarChart edit |
| --- | ---: | ---: | --- |
| `docs` | 224 / 269 | 85.01 + 0.06 s | Reused in 0.05 s |
| `docs-embed` | 261 / 269 | 89.43 + 0.06 s | Rebuilt in 40.64 + 0.07 s |
| Combined site | Both app digests | 0.23 s | Repacked in 0.22 s |

#### Release interruption and resume

`just mirror just verify --profile=release --fresh --stop-after=smoke-root` finished in **996,493 ms**. The immediately following `just mirror just verify --profile=release` finished in **205,759 ms**. It validated all five earlier successes and reached the first unfinished stage in 644 ms. Stage times below run from the runner's rerun line until the next stage or exit. Total wall time also includes process startup and shutdown.

| Stage | First run ms | Resume | Result |
| --- | ---: | ---: | --- |
| `build-root` | 334,709 | Reused | Root site |
| `build-gallery` | 205,494 | Reused | Full gallery |
| `build-pages` | 313,748 | Reused | `/ariadyne-ui` site |
| `build-hydration` | 93,801 | Reused | SSR and client |
| `smoke-root` | 48,410 | Reused | 42/42 in 48,208 ms |
| `smoke-hydration` | — | 2,438 ms | 4/4 |
| `perf-release` | — | 154,136 ms | 110/110, one test file at a time |
| `smoke-pages` | — | 48,515 ms | 42/42 in 48,304 ms |

All eight stages finished with zero skips. The 11,463-byte state file was outside `public/`. Only the expected fields and environment keys were present. A scan found no credentials. Both smoke runs reported zero console or page errors. Composition's last option stayed above the scroll arrow at 1280 × 578 and 390 × 620.

The [gallery regressions](../tools/perf/test/phase92_corrections.gallery.mjs) reproduced Tab stopping at the RadioGroup and ToggleGroup wrappers after an item click. With the root mouse handler restricted to its own target, Tab entered the selected item and ArrowRight reached its neighbour, including after clicking an already-focused item. In the radio form, ARIA, native checked inputs and `FormData` agreed on `daily/sketch` initially, `weekly/bare` after edits and a cancelled reset, then `weekly/sketch` after reset. The controlled value stayed selected and the uncontrolled group returned to its default.

#### Minimal consumer release sizes

`just mirror just wasm-budget --json` took 206,783 ms. Each package built separately using its own feature selection. Sizes are bytes, with each file compressed at gzip level 9. All three reported `wasmOptApplied: false`, so no `-Oz` sizes are available. The consumers render different controls. Their size difference does not isolate the cost of a feature tier. CI only runs the dry run for these consumers.

| Consumer | Wasm | Wasm gzip -9 | CSS | CSS gzip -9 |
| --- | ---: | ---: | ---: | ---: |
| `primitives-minimal` | 749,385 | 322,467 | 453,387 | 64,923 |
| `core-minimal` | 742,641 | 320,426 | 551,521 | 80,563 |
| `primitives-blocks-login` | 900,617 | 379,894 | 453,387 | 64,923 |

#### Parity regression check *(historical — Wave 10D, pre-[ADR-003](adr/ADR-003-drop-dioxus-primitives-and-upstream-parity-tooling.md))*

The 12-component `just mirror just parity` run took 913,341 ms and exited 1. It covered light and dark modes at 390px and 1280px with one worker and sequential rendering. The first run included two 390px Tabs keyboard timeouts. The historical keyboard scenario (`tools/parity/states.mjs`, retired in [ADR-003](adr/ADR-003-drop-dioxus-primitives-and-upstream-parity-tooling.md)) was updated to follow the tablist's orientation, so the stacked rail received ArrowRight and the vertical rail received ArrowDown. The 55,779 ms Tabs rerun reached the expected selection in both layouts. The strict comparator still reported the layout and styling differences.

| Component | Exact matches | Differences |
| --- | ---: | ---: |
| Button | 0 | 84 |
| Select | 0 | 28 |
| Slider | 32 | 0 |
| Tabs | 0 | 32 |
| Checkbox | 16 | 8 |
| Switch | 36 | 0 |
| Calendar | 0 | 28 |
| Toast | 14 | 26 |
| RadioGroup | 20 | 16 |
| ToggleGroup | 0 | 40 |
| Input | 20 | 0 |
| Textarea | 0 | 16 |
| **Total** | **138** | **278** |

The same tests on an isolated export of `f0e1c04` took 735,119 ms for the nine affected components. All 278 failing frames reproduced, with identical pixel counts against pinned React. Of the 278 saved gallery screenshots, 277 were byte-identical. The 480 ms Select opening frame in dark mode at 390px varied by 19 pixels and matched the earlier commit on both reruns. Only Textarea's attribute counts changed. Seven `data-state` attributes and one `data-disabled` attribute per frame reflect the [reactive disabled contract](API_MIGRATION.md#primitives-organisms-and-sidebar). All 16 Textarea screenshots were identical across revisions. The comparison rules and tolerances stayed unchanged.

#### Mirror retention

After restoring the source and refreshing the development bundles, all 18 app and site manifests validated. `tools/mirror.sh --status` reported one idle mirror with a 50G target. `du -shx "$(tools/mirror.sh --path)"` also reported 50G for the whole mirror (52,153,692 KiB). The separate baseline build target was reclaimed after comparison. The default 32 GiB and seven-day retention limits apply to eviction candidates. The active mirror, locked mirrors and mirrors idle for less than 3,600 seconds are protected, so a single verification run can exceed the size limit.

The post-fix gates took 149,483 ms for `just check`, 190,628 ms for all seven native and Wasm feature tiers and 86,102 ms for the five snippet configurations. Automatic eviction failed while deleting another checkout's changing cache before the first feature check started. The retry and remaining checks used `ARIADYNE_MIRROR_DISABLE_GC=1` for those commands only.

The mirror grew to 70,901,308 KiB during the gates. Removing only this mirror's native debug and wasm32 Clippy incremental directories under its exclusive lock brought it to **27G (27,416,764 KiB)**. All 18 bundles still validated, including both release sites and hydration. The `dev-web` incremental cache, compiled dependencies and verification state remained available. A later native or Clippy source edit will have to rebuild its incremental data.

#### Batch 5 & Release Verification Pipeline Measurements (2026-12-30)

Measured serially in a single mirror (`16 CPUs`, `31 GiB RAM`, `rustc 1.98.0 (88d9e12ae 2026-08-18)`, `dx 0.7.12 (a616002)` warning against pinned Dioxus `0.7.10`, `node v26.15.1`, `wasm-opt` and `sccache` unavailable locally) on Batch 5 (`d0d968d`) with `node tools/bench-pipeline.mjs`:

| Measurement | Baseline (cold / pre-opt) | Optimized (warm / post-opt) | Notes |
| --- | ---: | ---: | --- |
| Focused smoke (`just smoke --dev bulk-action-bar`) | — | **36.99s** | 3 auto-expanded suites (`surfaces_priority`, `reference_workflows`, `resources`), 0 skips |
| Unchanged `just verify --profile=release` | 1.06s | **0.95s** | All 10 stages reused via provenance |
| `just check` (1,398 passed, 1 ignored) | 297.99s (cold) | **105.36s** (edit) / **27.75s** (warm) | Single-component edit (`bulk_action_bar.rs`) |
| `just check-features` (7×2 tiers) | 292.28s (cold) / 106.29s (edit) | **87.51s** (edit) / **1.35s** (warm) | Targeted native test targets (eliminates 22 redundant test clips) |
| `just check-snippets` (5 configs, 101 SSR tests) | 240.18s (cold) / 89.97s (edit) | **71.45s** (edit) | 5th run uses `full`. [Later measurements](VERIFICATION_AUDIT.md#local-integration-result) found a separate native dependency graph |
| `just verify --profile=release` (258 checks, 0 skips) | **1,004.22s (16m 44s)** | **728.28s (12m 08s)** | Full `ariadyne-ui` + 4-binary fat-LTO rebuild (`-275.9s` / `-27.5%`) |
| `just wasm-budget --json` | 217.66s | **207.55s** | `primitives-minimal` 322,435 B gz9; `core-minimal` 320,494 B gz9; `login` 379,935 B gz9 |

Verify sub-stage breakdown (full fat-LTO `codegen-units = 1`, `opt-level = "z"`, 0 skips):

| Sub-stage | Baseline | Optimized | Delta | Cause |
| --- | ---: | ---: | ---: | --- |
| `build-root` (`docs` + `docs-embed`) | 360.52s | **305.14s** | -55.38s | Warm deps; still two serial single-threaded fat-LTO links |
| `build-gallery` | 205.08s | **96.99s** | **-108.09s** | Reuses `docs-embed`'s `ariadyne-ui` rlib (`+3 B` gz9 on `docs-embed`) |
| `build-hydration` | 143.72s | **90.80s** | -52.92s | Warm `ssr_render` + fat-LTO hydration Wasm |
| `build-pages` | 11.83s | **10.60s** | -1.23s | Runtime `DIOXUS_ASSET_ROOT` meta tag; reuses root Wasm |
| `smoke-root` + `smoke-pages` | 95.50s | **51.43s** | **-44.07s** | 2-lane `docs-smoke.mjs` (`desktop` ∥ `mobile`/`mobile-320`/`reduced-motion`) |
| `perf-release` | 49.85s | **38.65s** | -11.20s | Matches CI `--test-concurrency=2`; `perf-docs` remains serial (`82.31s`) |

**Rejected experiments (recorded to avoid repeat work):**
- `CARGO_INCREMENTAL=0` on `check-features` nearly doubled warm component-edit time (`182.42s` vs `95.93s`).
- `codegen-units = 16` in `[profile.wasm-release]` (even scoped to `package.ariadyne-ui` with binary `cgu = 1` + `lto = true`) cut compile time by ~60–150s but inflated `docs-embed` Wasm by `+78–88 KiB` `gzip -9` (`+215–245 KiB` raw); rejected to preserve production sizes (`docs` `1,975,387 B` gz9 exact, `docs-embed` `2,295,453 B` gz9 `+3 B`, `gallery` `3,089,725 B` gz9 `+645 B`, `hydration` `2,014,762 B` raw exact).
- Shared CSS edits (`ariadyne*.css`) still trigger full Rust/Wasm rebuilds because `asset!()` hashes CSS files at compile time inside `crates/ariadyne-ui/src/styles.rs`.

### Earlier measurements and targets

The 10C-2 candidate based on `006f316` recorded a 239.64 s cold dev build, 0.38–0.41 s unchanged reuse, a 22.43 s host edit and an 86.51 s shared Button edit. Button smoke on a prepared bundle took 7.52 s. Grouped workspace tests fell from 78.67 s to 52.71 s, while isolated `quick button` rose from 14.00 s to 17.50 s. These local samples predate the host cache correction. The selector lists matched all 172 upstream names for `quick` and 28 for `smoke`. Names measure direct selection, not total coverage.

| Proposed feedback target | Measure from the edit through the result |
| --- | --- |
| Native checks in 5–10 s | Record native-only separately from the 5–15 s minimum-tier native plus Wasm goal. |
| Isolated live update in 2–10 s | Warm fixture, changed control visible and interactive. |
| Focused Chromium in under 15 s | One component, including any required rebuild. |
| Related checks in under 30 s | Multiple affected controls, including build and launch. |

For each wave record revision, hardware and load, toolchain, cold start, repeated serial warm edits, unchanged reuse, focused and full browser times, skipped tests, bytes, disk usage and any regressions. Report time to first failure separately from total verification. Treat these as targets until measured. A faster run with missing coverage or stale output fails acceptance.
