# Developer workflow

This is the standing delivery plan for [Phase 10](PHASE_10.md) and later work. The 10C-2 branch introduces the commands in the first table. The numbered changes below are follow-up work. Keep the full release checks while reducing the time from a source edit to useful feedback.

## Working on a feature

| When | Owner | Evidence |
| --- | --- | --- |
| Editing | Implementer | Run `just quick <name>` for the minimum-tier native tests and Wasm check. Use `--no-wasm` for a native-only iteration and record that limitation. |
| Feature ready | Implementer | Run `just smoke <selector...>` on verified inputs. Inspect `--list` first. Exercise affected consumers and batch upstream comparisons with `just parity <names...>`. Give original additions their own fixtures under [D17](PLAN.md#decisions). |
| Integration | Wave owner | Run `just check` before every commit. Run `just check-features` and `just check-snippets` on the integrated candidate. Include shared control, theme, CSS and application consumers when they change. |
| Release candidate | Wave owner and CI | Run `just verify` for root smoke, gallery-backed regressions and Pages-path smoke. Preserve both optimized site checks in CI, including the Composition menu clipping regression and zero unexpected skips. Record tool versions, optimization and bundle sizes. |

Use `just mirror just …` for long worktree paths. A smoke selector identifies checks to execute. It does not narrow the build by itself. `--skip-build` is valid only for verified inputs. Keep `dev-web` for iteration and `release-fast` for intermediate checks. Local `release` can lack `wasm-opt`. Only report optimized release evidence when the tested artifact actually received `-Oz`.

One owner schedules heavy builds, browser timings and integration checks on the workstation. During verification, prepare the next change's contracts, fixtures, review and independent source work. Give each workstream separate files and identify one integrator for shared exports, selectors, CSS generation and registries. Hand off the slot as soon as the run finishes. Do not idle it for an unready branch. Keep one writer per mirror and retain warm targets within the disk budget. Reclaim inactive caches under the mirror lock when needed.

## Delivery order and acceptance

### 1. Correct build reuse in 10C-2

Both docs binaries compile `apps/docs-embed/src/config.rs` and `routing.rs`. Changing either must invalidate both app manifests and the combined site, leaving the gallery valid. A host-only or embed-only edit must invalidate only that app and the assembled site. Keep the regression matrix in [the provenance tests](../tools/perf/test/build_provenance.test.mjs). Verify marker propagation into the expected Wasm files, then remove the marker and verify the clean outputs.

### 2. Shorten the component loop alongside 10D

The 10D fixture owner will reuse the [gallery specimens](../apps/gallery/src/specimens/mod.rs) for a proposed `just dev <name>` mode. Compile only the requested specimens and their minimum features. The existing `?only=` filter selects at runtime. Start with Button and Select. Confirm an unrelated chart or WebGL edit leaves that build reusable, while shared motion, CSS or control changes reach the rendered result.

Use the same interaction cases for 10D's real SSR-to-browser hydration fixture. Prove the original DOM nodes survive hydration and retain focus, selection and an edited value. Keep the real host, iframe and gallery tests for integration. Check desktop keyboard, touch, narrow width, reduced motion and console errors. Reject unknown or empty selections.

The build owner will compare normalized compiler dependency records with the existing input list before narrowing it. Preserve build scripts, inventory, assets, generated styles, feature choices and toolchain inputs. A missing record, changed configuration, new dependency or ambiguous mapping must cause a conservative rebuild. Test a shared Button change, embed-only BarChart and ShapeScene changes, the two shared host imports and a newly added module. Revert to broad hashing if any stale output survives.

### 3. Resume interrupted verification alongside 10D

The verification owner will extend the existing runner and provenance checks. Record each completed stage atomically outside the public bundle. Include the exact command and inputs, worktree, tool versions, profile, features, base path, test definitions, required environment settings and artifact hashes. Keep secrets out of logs and records. A resume must explain each reused and rerun stage.

Interrupt after root smoke, then resume. Reuse only verified successes for the same candidate. Mutate a test, asset, feature, tool version and base path separately. Each must rerun its dependants. Reject partial records, missing outputs, wrong worktrees and skipped or failed suites. Preserve the required pre-commit `just check` and the independent full CI run. A clean rerun remains available.

### 4. Make additions independently testable from the first expansion

Each new interactive component or block ships with minimum-tier tests, a reusable specimen, a named browser scenario and at least one assertion about user-visible behaviour. An original feature gets an explicit contract and examples. Keep the generated Cojeev inventory for pinned upstream entries. Add selectors to existing components as they change.

Use the first expansion to test the pattern. Then the tooling owner will add a proposed `just new <component>` command to create conventional source, test, specimen and scenario files and prepare registrations. Reject invalid names and collisions without overwriting work. Test the command in a temporary checkout. Leave behaviour and assertions to the author. Do not create passing placeholder tests, edit generated assets by hand or mark components done.

### 5. Remove duplicate CI and cache work

The CI owner will start root and Pages smoke as each verified artifact becomes available. Only suites needing gallery should wait for it. On trusted main builds, deploy the exact validated Pages artifact for the matching revision and base path. Keep custom dispatch paths, optimized checks, the SPA fallback, hidden files and private manifests outside the public site. Never deploy a pull request artifact. Compare job duration and total runner minutes, then verify the served revision and asset hashes before retiring the old path.

Measure retained disk, warm dependency reuse and clean-checkout cost across two successive waves. Keep caches bounded, isolate writers and never reuse another worktree's app bundle. Compare cold and warm runs before changing eviction defaults. Revert changes that cost more than they save or weaken validation.

## Measurements and handoff

The 10C-2 candidate based on `006f316` recorded a 239.64 s cold dev build, 0.38–0.41 s unchanged reuse, a 22.43 s host edit and an 86.51 s shared Button edit. Button smoke on a prepared bundle took 7.52 s. Grouped workspace tests fell from 78.67 s to 52.71 s, while isolated `quick button` rose from 14.00 s to 17.50 s. These local samples predate the host cache correction. The selector lists matched all 172 upstream names for `quick` and 28 for `smoke`. Names measure direct selection, not total coverage.

| Proposed feedback target | Measure from the edit through the result |
| --- | --- |
| Native checks in 5–10 s | Record native-only separately from the 5–15 s minimum-tier native plus Wasm goal. |
| Isolated live update in 2–10 s | Warm fixture, changed control visible and interactive. |
| Focused Chromium in under 15 s | One component, including any required rebuild. |
| Related checks in under 30 s | Multiple affected controls, including build and launch. |

For each wave record revision, hardware and load, toolchain, cold start, repeated serial warm edits, unchanged reuse, focused and full browser times, skipped tests, bytes, disk usage and any regressions. Report time to first failure separately from total verification. Treat these as targets until measured. A faster run with missing coverage or stale output fails acceptance.
