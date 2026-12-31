# Build and verification audit · adc7c9c

Use `just mirror just verify-local` for routine integration and `just mirror just verify` for a release candidate. The [workflow](DEVELOPER_WORKFLOW.md#working-on-a-feature) explains when to add affected selectors, SSR and the separate consumer size check. Only release checks can produce release evidence.

## Changes and follow-up measurements

* The [local recipe](../justfile) keeps the three Rust gates and adds the full development root smoke plus four Select regressions. It validates extra selectors before starting a build.
* The [runner](../tools/verify-run.mjs), [CI](../.github/workflows/ci.yml) and standalone release tests now use one list of suites. Six [docs interactions](../tools/perf/test/phase92_corrections.test.mjs) join the functional group, the [layout-shift limit](../tools/perf/test/embed_layout_shift.test.mjs) runs alone, and four [gallery interactions](../tools/perf/test/phase92_corrections.gallery.mjs) join the other gallery cases. Changes to the [shared menu assertions](../tools/perf/test/menu-viewport.mjs) invalidate both interaction groups. The gallery job no longer downloads or waits for the docs site.
* The SSR job now uses the same Cargo cache action as other Rust jobs with its own key. It forces fixture generation and runs the same browser assertions. Hosted cache cost, hit rate and wall time still require a CI run.
* Both full deployment matrices, all release profiles, minimum-feature consumers, performance limits, provenance validation and the zero-skip rule remain in place.

### Local integration result

Both runs used the same mirror and a verified `dev-web` root. The first run had a warm native SSR target but had not run the integration matrices. The second used unchanged inputs. Durations come from the phase markers, so the first row includes preflight and the snippets row includes browser preparation.

| Work | First integration | Unchanged rerun |
| --- | ---: | ---: |
| Preflight and `check` | 273.31 s | 18.43 s |
| `check-features` | 241.68 s | 1.27 s |
| `check-snippets` through site reuse | 238.33 s | 1.04 s |
| Browser checks and exit | 32.06 s | 31.70 s |
| **Total** | **785.38 s** | **52.44 s** |

Both passed 1,399 workspace tests, all 14 feature checks, 101 snippet cases in five configurations, 45 root smoke checks and four named Select regressions. The workspace's [ignored Field example](../crates/ariadyne-ui/src/ui/field.rs#L8) remained ignored. Both runs reused the site. The **6m37s** estimate below is still a model for an edited tree.

The full snippet command compiled `web-sys` and `ariadyne-ui` on the first run. The native workspace and standalone full test builds selected 142 and 92 `web-sys` features respectively and produced different test executables. The repeated standalone command reused its own output. Keep the standalone check. The combined release and local target reached about 37 GiB, above the mirror’s 32 GiB warning threshold.

### Release result

After the compilation split, a full `just mirror just verify --profile=release --fresh` on warm release artifacts took **208.45 s**. Both smokes passed 45/45. The functional group passed 110 tests including the new assembly regression, serial performance passed 34, gallery passed 26 and hydration passed eight. That is **268 passed with zero skips**. The unchanged resume reused all ten stages in **1.03 s**. The size check runs separately. These local times exclude CI scheduling and artifact transfers.

Before the compilation split, `just mirror just verify --profile=release --fresh` took **205.03 s** with warm bundles. The immediate resume took **0.93 s** and reused all ten verified stages. This was a complete rerun of the checks, with build reuse. The separate first build used an empty release target. A process interruption during the first functional group exercised recovery. Resume reused the two completed stages and reran the incomplete group.

| Stage | Final warm run | Evidence |
| --- | ---: | --- |
| build-root | 0.22 s | Reused both explicitly optimized binaries |
| smoke-root | 24.67 s | 45/45 |
| test-docs | 36.87 s | 109/109, three workers |
| perf-docs | 92.50 s | 34/34, serial |
| build-gallery | 10.76 s | Repackaged after hydration replaced Cargo dependency metadata |
| perf-release | 7.45 s | 26/26 gallery cases |
| build-hydration | 0.11 s | Verified and reused the freshly regenerated fixture |
| smoke-hydration | 6.84 s | 8/8 |
| build-pages | 0.22 s | Verified and reused the independent prefixed site |
| smoke-pages | 24.46 s | 45/45 |

**267 passed, zero skipped** across two deployment smokes and 24 distinct test files. I also checked equality of the optimized Wasm hashes across paths, `404.html` equality with `index.html`, `.nojekyll` and absence of the two private JSON files in both public roots.

The initial builds alone took about **640.49 s** across the separate root build (366 s), gallery (102.24 s), hydration (157.55 s) and Pages (14.70 s). Their cache state differed from the historical 728.28 s run. A clean rebuild still exceeds seven minutes even before a browser opens.

### Local release experiments

| Node test group | Original scheduling | Final scheduling |
| --- | ---: | ---: |
| Functional docs | 37.20 s | 36.77 s |
| Serial docs | 80.79 s | 92.41 s |
| Gallery and any mixed cases | 37.30 s | 7.38 s |
| **Combined** | **155.29 s** | **136.56 s** |

Node's TAP durations exclude runner validation. The same 169 unique case names passed once in each schedule. The observed difference was **18.73 s (12.1%)** across these groups. This is a single paired comparison on warm artifacts. Suite ordering, worker count and ordinary run-to-run variation all contribute.

* I replayed the original combined file from `adc7c9c` on the same optimized root and gallery bundles with the same current tooling tests. With two workers, the intermediate split alone took **158.35 s** across the groups. The overall increase of 3.06 s includes moving the layout-shift check out of the parallel group.
* Alternating worker counts on the same root artifact gave **51.68, 37.97, 47.41, 37.72 s** for two, three, two and three workers. Each run passed all 109 functional and tooling cases. On this 16-CPU workstation the average difference was 11.70 s. Only this group now uses three workers on hosts with at least 16 available CPUs. Smaller runners keep two. Gallery remains at two and measurements stay serial.
* The first hydration build took 157.55 s, including 60 s of native compilation. A forced rebuild on the fully warm local target took 2.71 s and passed 8/8 again. The local target retained application outputs too, so the difference cannot predict a hosted Cargo cache hit.
* Both fixture builds use `gallery.d`. After hydration the current list covered 620 inputs versus 736 for the saved full gallery. This caused one conservative repack on the subsequent `--fresh` run. Keep strict dependency checks. The normal verified resume reads each bundle’s own saved list and avoided the miss. A future fix should retain per-selection dependency records and reject stale or ambiguous inputs.

### Consumer compilation

The [budget command](../tools/wasm-budget.mjs) used to throw away all Cargo intermediates on each run. Within a run, Cargo's dependency records also showed a different `DIOXUS_PRODUCT_NAME` for each executable. That invalidated `dioxus-cli-config` and its dependents, including the identical primitives library used by the first and last consumers.

Only the temporary workspace now sets one product name. It keeps three package names, separate feature resolution, the release profile and three fresh links. Cargo keeps its intermediates under `target/wasm-budget` (945 MiB here). Every invocation still creates a new workspace and output directory, packages all three apps, runs the requested optimizer and remeasures the actual files. No size report is cached.

| Serial mirror run with required Binaryen | Wall time | Library builds |
| --- | ---: | --- |
| Original, empty Cargo target | 202.43 s | Three `dioxus-primitives`, three `ariadyne-ui` |
| New, empty intermediate directory | 153.43 s | One `dioxus-primitives`, two `ariadyne-ui` |
| New, unchanged rerun | 31.89 s | Neither library recompiled |
| New, temporary shared Button edit | 119.69 s | Both affected `ariadyne-ui` feature sets recompiled |

These are single local samples with Rust 1.98.0, dx 0.7.12, Node 26.15.1 and Binaryen reporting version 127. The first run saved **48.99 s** and the unchanged rerun saved **170.54 s** relative to the original. All three dx Wasm files, all three explicitly optimized files and every CSS file matched the original byte for byte on both unedited runs. A temporary marker in Button appeared in all three optimized binaries after the edit. The probe used a separate copy of the intermediate cache and restored the source. Applying the docs' `debug-assertions` override to the consumers instead increased the smallest consumer's raw Wasm gzip size by 810 bytes, so that override stays out of the budget.

### Hosted critical path

The [compilation matrix](../.github/workflows/ci.yml) splits host and embed across two runners. On a cache miss or a push to `main`, each runs dx for both base paths with a shared Cargo target. An exact branch cache hit still requires the builder to verify each optimized package and its Cargo dependency record. [Assembly](../.github/actions/assemble-docs/action.yml) runs separately for each site and recomputes source digests from the uploaded Cargo records. Both existing build jobs run even after an unsuccessful matrix and require success before packaging. The build guards passed all eight local status cases.

The earlier empty-target root run spent 175.21 s in dx for the host and 185.47 s for the embed. Warm second-path packaging, including explicit optimization, measured 6.23 s and 7.84 s. A local model replaces roughly 366 s of serial release work with the longer embed path, about 185.47 + 2.48 + 7.84 + 0.36 = **196.15 s**. The potential **~170 s** saving assumes equal compiler speeds and immediate runner availability. Hosted queueing, independent dependency caches, transfers and setup for two extra jobs are unmeasured.

I replayed the assembly step on Node 22.23.4 in two empty target directories with only the two app artifacts and their dependency files. It took 0.36 s per site and produced public trees byte-identical to the existing optimized releases. The [fixture test](../tools/perf/test/build_provenance.test.mjs) rejects unoptimized inputs, mismatched toolchains and a missing manifest even when a previous site exists.

[CI #41](https://github.com/runinit/ariadyne-ui/actions/runs/52832123033) spent 141.2 s on combined root smoke and functional checks and 144.8 s on serial performance tests. Smoke and functional tests now have separate runners. Node splits the same sorted performance file list into two alternating groups on separate runners, each with one worker. This separates the two slowest files, composition smoothness (46.0 s) and overlay regressions (38.4 s). Local verification still runs the whole performance suite serially.

The [root browser jobs](../.github/actions/check-docs-root/action.yml) all consume the same optimized artifact. The required `smoke-docs-root` job passed a local check of all 256 combinations of success, failure, cancellation and skip. Only four successes passed. The split adds two runner setups and artifact downloads. Recheck the slowest job when adding performance files, since file order controls the split.

### Gallery compilation

[CI #43](https://github.com/runinit/ariadyne-ui/actions/runs/52836063233) restored the gallery's Rust dependency cache. The 347 s build job still spent 157 s reaching the end of `ariadyne-ui` compilation, another 134 s compiling and linking the gallery and 19 s bundling it. Gallery checks then took 65 s. The required docs root gate had already passed at 220 s.

The [shared release action](../.github/actions/build-release-app/action.yml) caches the gallery bundle and `gallery.d` independently of the docs apps. A mirror replay with just those files verified in 0.07 s and produced byte-identical output. Changing a gallery source invalidated only the gallery key. A shared Button or primitives CSS edit invalidated all three keys. Corrupt Wasm and a corrupt dependency record each triggered a rebuild. The 0.07 s excludes runner setup and transfers.

[CI #44](https://github.com/runinit/ariadyne-ui/actions/runs/52852238572) missed the gallery bundle cache, built the full release fixture and saved the new entry. The job took 325.56 s including setup and upload. Its 8,991,578-byte Wasm matched #43 exactly (SHA-256 prefix `72221021a42dc262`). Both docs apps reused their existing bundles for both base paths.

For a sense of which edits could benefit, I compared the current input paths against the 100 first-parent diffs ending at `7389c92`. Of those, 57 left gallery inputs unchanged, 42 touched both gallery and docs inputs, and only one touched gallery inputs alone. This describes change patterns. Actual cache hits depend on branch scope, tool versions and cache lifetime. Pushes to `main` always force compilation.

On [CI #42](https://github.com/runinit/ariadyne-ui/actions/runs/52835029853), the gallery checks finished at 367 s, well before the docs gate at 505 s. Speeding up gallery alone would have saved runner time only. On #43, bringing gallery below the last other gate at 274 s could have saved up to 148 s of elapsed time. This estimate holds the other jobs and queue times fixed.

I rebuilt the shared library and gallery with warm third-party dependencies in the mirror. Each pair used Rust 1.98.0, fat LTO, size optimization and one codegen unit for the binary. Only the shared library's parallelism varied within a pair. Both settings passed the same 26 Chromium checks with zero skips on each CLI version.

| Dioxus CLI | Library codegen units | Through library | Binary and link | Total with packaging | Wasm gzip -9 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 0.7.10 (CI pin) | 1 | 88.14 s | 91.38 s | 185.88 s | 3,118,776 B |
| 0.7.10 (CI pin) | 16 | 47.47 s | 99.35 s | 154.01 s | 3,217,475 B |
| 0.7.12 | 1 | 82.69 s | 82.27 s | 171.42 s | 3,118,780 B |
| 0.7.12 | 16 | 39.70 s | 90.68 s | 136.91 s | 3,217,574 B |

With the CI pin, 16 units saved 31.87 s of elapsed time but used 257 instead of 221 CPU seconds (user plus system) and added 96.4 KiB gzip to the test fixture. Repeating the 0.7.12 pair in reverse order on four CPU cores took 193.68 s with one unit and 147.35 s with 16. Each setting produced identical Wasm hashes across the two CPU configurations. The compiler override was confined to the experiment.

### Optimizer experiment

I built the release root in the mirror with an empty release target and `--require-wasm-opt`. Local dx 0.7.12 warned about the workspace's 0.7.10 pin. CI installs the matching CLI. The explicit Binaryen executable reported version 127. Sizes are bytes. Hashes are SHA-256 prefixes from the dx output and the staged release file.

| App | dx output | gzip -9 | Staged -Oz | gzip -9 | Hash before → after |
| --- | ---: | ---: | ---: | ---: | --- |
| Host | 5,640,933 | 2,021,360 | 5,392,147 | 2,024,215 | `6f3538423499` → `53bedc6271a2` |
| Embed | 6,479,333 | 2,303,427 | 6,188,336 | 2,306,137 | `65da39ee5141` → `a13cc53af18c` |

The extra pass reduced raw size by 539,783 bytes and **increased combined gzip size by 5,565 bytes**. Both outputs changed. The combined measurement, optimization and packaging steps cost 4.90 s, an upper bound on savings from dropping this pass on the root. Building and linking cost 360.96 s. Keep the explicit optimizer and its release attestation. The 35 s observed in development was inside dx with much larger inputs.

## Baseline at adc7c9c

Times come from the [Batch 5 measurements](DEVELOPER_WORKFLOW.md#batch-5--release-verification-pipeline-measurements-2026-12-30) and the supplied split of the smoke times. They combine warm dependency caches, a full release app rebuild and separate warm Rust edit samples. The benchmark found no standalone `wasm-opt` on `PATH`. The suite inventory below is from `adc7c9c`, which added catalog and overlay coverage after that sample.

| [Verify stage](../tools/verify-run.mjs#L16) | Seconds | Work and dependencies |
| --- | ---: | --- |
| build-root | 305.14 | Two serial Wasm builds. The router host uses core, overlays and effects. The iframe uses full. Each has its own app cache. |
| smoke-root | ~25.1 | Full Chromium matrix in two lanes, including touch, keyboard and reduced motion. |
| test-docs | ~44.2 | Nine files, two workers. Three tooling files and six browser suites. |
| perf-docs | 82.31 | Seven files, serial. Includes time-sensitive checks, functional cases and helper tests. |
| build-gallery | 96.99 | Full gallery Wasm reuses the embed library when features and profile match. It still links its own executable. |
| perf-release | 38.65 | Four gallery files plus one mixed file, two workers. A change to the root site or gallery invalidates the group. |
| build-hydration | 90.80 | Another gallery Wasm with `hydration-fixture`, plus native `ssr_render` with `ssr-render`. Only the Wasm client uses the requested profile. |
| smoke-hydration | ~7.4 | One parent with seven cases. Delayed Wasm, edits before hydration, node and ARIA identity, focus, drafts, saved views and zero idle callbacks. |
| build-pages | 10.60 | Two more dx invocations on the same target. Deployment-specific HTML, embed CSS order, shared fonts, fallback and independent provenance. |
| smoke-pages | ~26.3 | Same 39 scenarios as root against the prefixed site. |
| **Total** | **728.28** | **503.53 s builds (69.1%)**, about 224 s of tests and under a second of residual overhead. Unchanged resume took 0.95 s. |

Even free gallery and hydration builds leave **540.49 s**. Removing the entire second smoke would save at most another 26.3 s. A seven-minute target needs a different local workload or a faster docs build.

### Outside verify

* [Pre-commit](../justfile#L360) took 105.36 s on an edit. Generated CSS and tokens, conditional upstream inventory/icons, format, native Clippy, workspace tests and all-feature rustdoc, plus Wasm Clippy in a separate target. `just doc` repeats the rustdoc step.
* [Integration](../justfile#L50) adds 87.51 s for seven native and seven Wasm Clippy tiers, plus 71.45 s for five snippet configurations. The default full snippet run exercises the same examples as workspace tests with a narrower dependency graph. Minimum-feature checks exercise different contracts. Retain all three Rust gates, **264.32 s** in this model.
* [Consumer sizes](../tools/wasm-budget.mjs#L134) add 207.55 s. Every invocation creates a new temporary target, shared by three separate dx builds within the invocation. Button/Input and LoginBlock both use primitives but link different code. The core example uses Table. Keep independent feature selection, raw and gzip sizes and any required optimization. This is a size report with no automatic byte ceiling. CI only dry-runs the plan. The benchmark's `--profile` changes verify alone.
* The sum is **1,200.15 s**. `--fresh` reruns stages and still permits verified package reuse. A fresh stage run, an empty target and a shared-source edit measure different things.

## Coverage and overlap

[Suite discovery](../tools/verify-run.mjs#L24) partitions 22 runnable files exactly once. The other two modules are shared fixtures. The 176 expected Node results below include the hydration parent. The two smoke matrices add 45 checks each. That gives **266 expected results**, compared with 258 in the earlier run. These counts come from source inspection and the focused runs below.

| Stage | [Files under tools/perf/test](../tools/perf/test) and cases | Contract |
| --- | --- | --- |
| test-docs | build_provenance 47, mirror_preflight 4, verify_resume 11 | Synthetic input, cache, command and recovery checks. No browser needed. |
| test-docs | feedback 7, releases 6, resources 12, reference_workflows 7 | Composed workflows, draft preservation, forms, data changes, keyboard, touch, accessibility and reduced motion. |
| test-docs | surfaces_density 4, theme_scope_hydration 4 | Geometry, direction, appearance persistence, isolation, ARIA, focus and live host/iframe updates. Theme preference restoration differs from server hydration. |
| perf-docs | preview-lifecycle 3, route-switch 3 | Synthetic tests of the guard functions. They never execute the underlying browser workloads. |
| perf-docs | composition_smoothness 3 | CDP layout count ≤15, layout time <50 ms, peak frame callback <35 ms, canvas batching, idle and input. Preserve serial timing. |
| perf-docs | overlay_regressions 11 | Two idle trace tests, nine interaction or DOM checks including both Composition clipping sizes, touch, focus, hover and CSS. Some use time limits. |
| perf-docs | embed_startup 5 | Packaging, stylesheet order, live DOM, startup width shrink ≤2 px, continuous actionability, fonts, keyboard and motion. |
| perf-docs | surfaces_priority 5, trading_streaming 3 | Mostly behavior. Also WebGL pause/resume, bounded rows, idle traces, morph invalidation and geometry reads under churn. |
| perf-release | bulk_selection 7, feedback 5, releases 5, views 5 (all .gallery.mjs) | Isolated controls, controlled state, reset, disabled behavior, form submission and focus. No docs dependency. |
| perf-release | phase92_corrections 11 | Four gallery cases and seven docs cases. Includes a docs layout-shift ceiling of 0.05 for both session CLS and accumulated shifts. |
| smoke-hydration | ssr_hydration 8 | Server document and interactive client, including a 250 ms idle probe. |

* **Identical scenarios, different deployments.** [Root and Pages](../tools/docs-smoke.mjs#L74) execute the same [scenario definitions](../tools/smoke/scenarios.mjs) across 20 desktop, 11 mobile, four 320 px and four reduced-motion cases. They check different package paths. The runner validates each manifest separately. Wasm equality across paths is not required. The [static server](../tools/browser.mjs#L109) falls back to index.html with HTTP 200. CI checks that 404.html exists. Neither proves that a 404 document boots at a deep URL.
* **Similar subjects, different failures.** The Menubar smoke saves a file. Phase 9.2 reopens a menu through a closing overlay. The catalog smoke removes an inline filter. Resources tests its effect on application state, the gallery tests keyboard behavior on the control, and hydration tests pre-Wasm edits. Retain these distinctions.
* **Optional commands can repeat work.** [Focused smoke](../tools/smoke-run.mjs#L45) expands `all` into the matrix and 11 sequential suites. `just docs-smoke` runs the matrix alone. `perf-test-release` repeats all 21 non-SSR files with two workers. `perf-test` globs the 18 .test files, omits the four gallery files and permits discovery and skips. Neither is an extra stage of verify. `just parity` compares a separate debug gallery with pinned React and remains independent.

## Build mechanics that change the decision

The [profiles](../Cargo.toml#L34) select z/fat LTO/1 unit for release, s/thin/16 for release-fast, and 0/off/128 with incremental compilation for dev-web. [Verify](../tools/verify-run.mjs#L134) chooses one profile for the entire run. `--fast` keeps all ten stages. At the audited revision only release enabled the builder's runtime asset-root override. The two dev sites produced different Wasm hashes, with a 12-byte host and 16-byte embed size difference. The [current development workflow](DEVELOPER_WORKFLOW.md#2-shorten-the-component-loop-alongside-10d) also uses the runtime override for `dev-web` docs.

**There is an optimization pass inside dx.** Both development profiles inherit release. The [0.7.12 profile resolver](https://github.com/DioxusLabs/dioxus/blob/v0.7.12/packages/cli/src/workspace.rs#L172-L201) and [0.7.10 resolver](https://github.com/DioxusLabs/dioxus/blob/v0.7.10/packages/cli/src/workspace.rs#L146-L175) follow that inheritance. The [CLI web builder](https://github.com/DioxusLabs/dioxus/blob/v0.7.10/packages/cli/src/build/web.rs#L249-L275) optimizes release builds and bundles the Wasm as an asset. The [project builder](../tools/docs-build.mjs#L77) can then run another optimizer. Its raw measurement is dx output. Its flag only attests to the second pass. The same distinction applies to the size report.

* Compare the dx output with CI's second pass on the same pinned inputs before proposing any change. Require both deployed binaries, gzip sizes, emitted paths, startup, provenance and hosted checks. Keep the explicit CI pass. A change of profile inheritance alone also changes the HTML and asset layout expected by [verification](../tools/build-provenance.mjs#L475) and [specimens](../tools/dev-specimen.mjs#L83).
* The [host](../apps/docs/Cargo.toml) and [embed](../apps/docs-embed/Cargo.toml) have different feature closures. Combining Cargo builds can pull full styles, chart and WebGL code into the host. Current [app reuse](../tools/docs-build.mjs#L175) already isolates host-only and embed-only edits. Keep the shared config and routing inputs. Preserve release size settings and the existing embed/gallery library reuse.
* [CSS](../crates/ariadyne-ui/src/styles.rs#L7) has compile-time hashed URLs, static-head full or primitives CSS, ordered runtime tiers and [shared font paths](../tools/order_embed_css.py#L72). Editing those inputs can change the Wasm. A future stylesheet preview could serve replacement CSS from a disposable development server. Never write it into a verified bundle. Retain generated checks, a real rebuild, first-paint and cache-invalidation tests for acceptance. Budget **0 s** of release savings for that idea.

## Local tiers and estimated savings

1. **Editing.** Use `just quick <area>` for minimum-tier native tests and Wasm check. Use `just dev <selection> --smoke` for registered specimens and `just smoke --dev <selectors>` for affected docs and workflow cases. Run hydration separately for SSR, focus, ID, form or hydration-sensitive changes. A selector scopes the tests and still builds the docs site when necessary.
2. **Local integration before a PR.** Keep `just check`, `just check-features` and `just check-snippets`. Run the local recipe once, appending affected selectors when needed. Unclear impact warrants full verification. The smoke portion is shown below.
3. **Release candidate and hosted CI.** Retain both optimized deployment smokes in CI, gallery, SSR, all regressions and zero skips. Keep the existing local release command and measure all three minimal consumers for release and size-sensitive changes. A developer pass cannot satisfy a release stage.

```sh
just mirror just smoke --dev desktop mobile reduced-motion select
```

On this worktree the command took **133 s** after building the prefixed dev site. Both root apps rebuilt with a warm target. Host and embed took 47.60 and 50.64 s, packaging took 0.31 s, and smoke took 33.28 s. Chromium passed 45/45 matrix checks and 4/4 named Select cases with zero skips, including Composition clipping at 1280×578 and 390×620. The first prefixed site build took 193.84 s on an empty target. This run measured a base-path change. An [earlier shared Button edit](PHASE_10.md#completed-on-main) took 86.51 s for dev-web and 147.94 s for release-fast.

**Estimate for a warm local checkpoint** is 264.32 + 133 = **397.32 s (6m37s)**, leaving 22.68 s before seven minutes. This mixes measured samples. Cold starts and additional affected suites cost extra. The recorded 36.99 s bulk-action smoke alone could push it above seven minutes. Keep those checks when relevant.

| Change from the benchmark workload | Time avoided in that iteration | Trade-off |
| --- | ---: | --- |
| Use the measured development checkpoint in place of release root build + smoke | ~197.24 s (330.24 − 133) | Different build, plus four targeted cases. No release size or performance evidence. |
| Reserve the two full docs regression stages for the candidate, running affected checks earlier | Up to 126.51 s | Deduct any focused work. Unselected cross-component or timing failures may surface later. |
| Avoid full gallery build and mixed suite in an unaffected iteration | Up to 135.64 s | Includes docs regressions in the mixed file. Keep all on release. |
| Avoid hydration build and smoke in an unaffected iteration | Up to 98.20 s | Changes to shared controls can require it. A cold dev build can cost more than a warm release build. |
| Leave the second deployment to the release pass | Up to 36.90 s | Run it earlier for path or packaging changes. |
| Keep the separate size measurement out of routine iterations | 207.55 s | The CI dry run cannot replace actual measurements. |

The modeled difference is **802.83 s** including rounding and runner overhead. The release pass still incurs deferred work.

### Changes that need a decision

* **Pages shortcut.** Five prefixed scenarios (`desktop-home desktop-button desktop-menubar mobile-home mobile-320-tabs`) passed 8/8 in 3.84 s. A separate local Chromium probe used the generated 404.html as an HTTP 404 at `/ariadyne-ui/docs/menubar`. It checked equality with index.html, .nojekyll, private metadata exclusion, 17 request paths, both Wasm files, scripts, CSS, fonts and working controls in 3.47 s. This simulated the fallback on dev-web. For a paired release run, budget 4–6 s for a permanent route check including a client-side link and reload, saving **20.3–22.3 s** versus full Pages smoke. Require equal host and embed hashes, equivalent assets, matching profile and optimizer, valid per-path metadata and a successful full root smoke. Fall back to full coverage on uncertainty. Keep full smoke in CI and manual Pages builds. This estimate is an alternative to deferring the second deployment.
* **Harness profiles.** Functional checks do not require fat LTO by design. The [standalone release command](../justfile) still requires a matching gallery and docs profile. A separate profile can lose the embed library reuse. Hydration's server already uses native dev. Compare dev-web and release-fast with the same gallery and hydration inputs, cold and warm, before changing any gate. Net build savings are **187.79 s minus both replacement builds**, with no positive lower bound.
* **Hidden optimizer cost.** During the 133 s run, one-second process sampling saw dx's bundled `wasm-opt -Oz` reach 17 s on the host and 18 s on the embed. Both manifests reported `wasmOptApplied: false`. Investigate a development-only build without that work. Only credit the observed 35 s after measuring replacement packaging and browser costs. Keep release settings, static assets and the existing validation contract.

## CI and rollout

[CI](../.github/workflows/ci.yml) runs on push and PR. The lint/static job checks generated files, syntax, workflow YAML, mirror eviction, three tooling files, the budget plan and both Clippy targets. Test/doc runs the workspace and rustdoc. The native tier gate requires both all-target Clippy across seven tiers and five snippet configurations, including the final all-features run with morph-metrics. These run on separate machines. The Wasm job checks all seven tiers. These differ from local targeting.

Host, embed and gallery builds have separate runners and cache keys. Both docs compilers require Binaryen. Root and Pages assembly report per-app sizes. Their consumers smoke independently. At the audit baseline the root job ran all docs files at concurrency two and the gallery job waited for root and gallery. The current schedule is described above. Hydration builds separately. [Deployment](../.github/workflows/pages.yml#L29) already reuses a validated same-repository main push for the canonical path. Manual and other-path builds need their own checks.

* The original duplicate of 62 tooling tests cost about one second locally. If approved, keep them in static CI and exclude just those three files from the root job. Avoid adding workers around thresholds. Two idle trace cases took 19.84 s in Batch 4 and exercised different pointer conditions.
* Before adoption compare repeated cold and warm host-only, shared Rust, CSS and gallery edits. Record first failure, full duration, suite membership, skips, optimized hashes and gzip bytes. Recheck stale inputs, mismatched profiles, corrupted fallback, interrupted resume and unchanged reuse. Never accept development evidence as a release success.

**Changes made here.** Lazy Playwright loading fixes the clean static job's missing-module failure. The three tooling files passed 62/62 and both helper files passed 6/6 without installed npm dependencies on Node 22.23.4 and 26.15.1. Docs smoke list/help now bypass preflight and compilation. Listing returned all 39 entries in an empty mirror, with no target or node_modules created. The smoke and routing runs used Node 26.15.1, Chromium 159.0.8154.58 and dx 0.7.12, which warned about the 0.7.10 workspace. These were the initial focused checks before the release work above.
