# Phase 9 · Responsive foundations and application blocks

**Status** — [9.2C](#92c--interaction-reliability-and-morph-scaling) is active on the local correction checkpoint `5c61ff0`. All 359 touch assertions and 23 paired idle checks passed. Desktop Assembly failed to reassemble once. A rejected dropdown interaction under CPU stress leaves a gap in the passing assertion count. Keep 9.2D and 9.3 on hold.

ARIADYNE is an independent Rust and Dioxus design system. Cojeev gives us a visual and behavioural baseline while we find better Rust APIs. Preserve attribution, familiar defaults and the motion people came for. The first test of success is opening a dropdown on a busy composition page without a perceptible stall.

[Decisions D17–D19](PLAN.md#decisions) set the direction. This document tracks the work after the 172-entry port. Keep the generated [inventory](INVENTORY.md) focused on upstream.

## Execution order

| Wave | Work and dependency | Exit evidence | Status |
| --- | --- | --- | --- |
| 9.1 lab | Reproduce the published composition and menu stalls. | Runner and tests at `cce4a3e`, results at `d8d0a46`. Desktop GPU, software rendering, CPU stress, touch emulation and local release. | Baseline captured with [known measurement limits](PERFORMANCE.md#baseline-review-and-next-experiment) |
| 9.1 validation | Reproduce the original setup and collect device evidence against the unchanged baseline and the candidate. | Actual user browser and network, lower-end physical phone, second browser engine and presented-frame evidence. Keep toolchain differences explicit. | Open, required for sign-off |
| 9.2A–B | Deferred gallery, D14 startup, overlay and menu changes through `7d84ae3`. | [Candidate results](PERFORMANCE.md#review-of-7d84ae3) include six failed mobile selections. | Implemented, acceptance open |
| 9.2 corrections | Restore keyboard visibility and focus, fix mobile Select, release gesture listeners and stabilize gallery heights. Validate idle evidence independently. | [Paired results and verification](PERFORMANCE.md#phase-92-corrections--2026-12-28) across `d95559f..3eb92e7` (`just check`, 7/7 tiers, `docs-smoke` 40/40, `perf-test-release` 49/49, `touch` 359/359, `hwgpu` 189/190 with pre-existing `scatter-assemble-toggle`, `cpu4x` 139/139 with 1 `sort-notes` timeout, `23/23` paired idle 0 rAF). | Reviewed at `5c61ff0`. Carry failures and unmet budgets into 9.2C |
| 9.2C | Isolate the two interaction failures, measure morph scaling and reduce measured costs on busy menus. | [9.2C review checks](#92c--interaction-reliability-and-morph-scaling) and matched release runs. | Active |
| 9.2D | Attribute offscreen, Assembly, Composition particle and graphics costs. | [Graphics experiments](PERFORMANCE.md#d-reduce-assembly-and-graphics-costs-where-measured) and device evidence. | Awaiting 9.2C review |
| 9.3 | Establish a small dashboard with a populated table, a login form, a partially completed order and a multi-step form using existing controls. | Repeatable state and focus checks. Record performance and bundle sizes before changing APIs. | Gated on 9.1 validation and 9.2 review |
| 9.4 | Resolve theme roles and scoped presentation. Exercise Paper, Tide, Rosé Pine and a complete application theme in 9.3. | Default parity, accessible final colours, deterministic SSR and real browser hydration, local updates across overlays and embeds. | Planned |
| 9.5 | Prove surface ownership, independent density and motion using Button, ButtonGroup, Tabs and Bento. | Consistent hit, focus, selection and geometry through live changes, including narrow touch layouts. | Planned |
| 9.6 | Extract reusable blocks from the four 9.3 examples. Finish docs, generation checks and migration notes. | Copyable compiling Rust examples, scoped switching during edits, minimum-feature consumers, performance and accessibility evidence. | Planned |

The lab evidence permits reversible 9.2 experiments while 9.1 validation remains open. Preserve the unchanged baseline for paired runs. Do not declare the reported issue fixed or advance to 9.3 until both gates are reviewed. Each change should be independently reversible. Keep measurement tooling separate from runtime fixes. Update this table with a revision, the conditions tested and outstanding gaps when a wave is reviewed. A synthetic run alone cannot close a device-specific report.

## 9.2C · Interaction reliability and morph scaling

Use the [correction measurements](PERFORMANCE.md#phase-92-corrections--2026-12-28) as leads. Preserve the `post2` release and raw runs. Compare the same harness on unchanged and candidate releases. Record Git revisions, host and embed digests, input, viewport, seed, visit counts, throttle, toolchain and failed or missing samples. Run timings serially on an idle machine.

### C1 · Reproduce failures and verify the tests

- **Measurement owner** — Start with P3 full-page visit 2 under 4× CPU slowdown. The four-second Sort Notes timeout rejected a run before later assertions could execute. Capture the exact step, hit target, focus, visible frame bounds, open state and event sequence. Check every open and close in the 20-cycle test. Report rejected runs separately and fail incomplete interactions even if all recorded assertions pass.
- Trace P1 main-only visit 1 from replay through both transport clicks, phase transitions and the final assembled state. It failed on both releases. Distinguish a missed input, a product state error and a test observing the wrong transition. Retain the original failure even if replay succeeds. Avoid longer sleeps, forced clicks and retries that hide failures.
- Cover real neutral and synthetic outside idle separately in standalone tests. Check menu usability through both child and host hit tests, including a clipped or covered item as a negative control. Separate desktop budgets from touch emulation and CPU stress. Neither emulation establishes physical phone performance.
- **Product owner** — Reproduce each confirmed defect against the unchanged build, fix it separately, then rerun the same regression. If inconclusive, record the missing evidence and keep that case open. C2 measurement may proceed in parallel.

### C2 · Find the cost of one active control

1. Use a deterministic opt-in Rust fixture outside normal docs and consumer builds. Mount 10, 100 and 500 identical controls. Hold one active, then hold 500 mounted and vary active count (0, 1, 10, 100). Verify actual active counts and separate visible from offscreen controls. Fix geometry, pointer path, viewport, warm-up and time window. Include a busy Composition menu as a real-world control.
2. Count live visits, geometry reads, body steps, changed SVG paths and writes per frame. Record allocations where observable, main-thread p50/p95, stalls, idle callbacks and footprint after 20 mount cycles. Separate diagnostic builds from uninstrumented release timings. Report missing presentation data explicitly. A callback count cannot establish displayed frames.
3. [Morph tick](../crates/ariadyne-ui/src/motion/browser/morph.rs) batches dirty repaints but still visits live hosts. Test one [small optimization](PERFORMANCE.md#c-make-morph-work-proportional-to-active-surfaces) at a time. Check actual reads and writes before changing traversal. Test Select style invalidation separately from scheduling. Treat selector cost as a hypothesis until a controlled comparison isolates it.

### Review and rollback

The measurement owner supplies independent controls and tests. The integration owner reviews them, runs the combined release checks and records results in [PERFORMANCE.md](PERFORMANCE.md). Keep tooling, product fixes and each optimization independently reversible.

- Repeat standard desktop GPU, touch (390 and 320 px) and 4× CPU runs. Require complete interactions, zero rejected runs and both idle modes clean. Compare desktop Select warm Event Timing p95 against 64 ms and the 50 ms target. Report usable menu latency separately. Investigate every response at or above 200 ms. Follow the [existing budgets](PERFORMANCE.md#provisional-acceptance-criteria).
- Keep a change only when repeated runs show the predicted work or resource reduction beyond baseline variation without a responsiveness or fidelity regression. Otherwise revert that experiment and retain the measurements. Check focus, collision, scroll, visibility re-entry, live theme changes, reduced motion, ordinary animation and final paths. Require release tests with matching digests and zero skips, smoke, affected parity and [workspace checks](#generation-and-release-checks).
- Record raw and gzip Wasm and CSS separately, with optimization status. Carry the [delivery plan](PERFORMANCE.md#unmet-budgets-delivery-size-reduction-plan--next-gate) forward. Review unresolved budgets before 9.2D. Keep physical lower-end hardware, a second engine, presented frames and the original published-site conditions open until verified.

## How the parts fit

| Owner | Input → output | Lifetime |
| --- | --- | --- |
| Application | Chosen theme, density, motion, business records, drafts and selection → values and callbacks | Application decides what survives navigation and reload |
| Pure Rust resolution | Validated colours and contrast preference → role pairs, independent chart marks, achieved contrast and diagnostics | Once per changed input set, reused within the scope |
| Dioxus scope | Resolved roles and independent presentation defaults → inherited CSS properties and aliases, narrow change notifications | Server markup and mounted subtree |
| Component | Semantic intent, explicit props, layout and state → accessible DOM, paint and focus requirements | Stable component identity |
| Browser driver | Dirty paint, geometry or motion → affected CSS, SVG, canvas or WebGL output | Mounted resources, disposed on detach |
| Developer tools | Authored definitions → verified CSS bundles, icon constants, docs indexes and compiled example checks | Development and CI only |

Keep one crate, plain layered CSS, Rust geometry, the pinned primitives where they fit and Rust-owned browser rendering. No React, Tailwind or JS build for consuming apps. Keep external tooling in development. Split crates or add feature tiers only after measuring a cost a split can remove.

### Rust and Dioxus API policy

- Break an API when a clearer Rust representation removes ambiguity, duplicate state, invalid combinations or a demonstrable runtime cost. Avoid maintaining two APIs purely to preserve upstream spelling. Keep the current appearance as the visual reference.
- Use enums for closed choices, checked constructors for values with invariants, explicit error types for invalid imports, and composition for open-ended content. Application themes are data. Adding a family should require no library enum edit.
- Follow [coding standards](CODING_STANDARDS.md) for attribute merging, slots, controlled state, unconditional hooks and narrow reactive reads. Use plain fixed values where possible. Verify the pinned Dioxus and primitives APIs before implementation.
- For each break, list old and new usage, feature requirements, CSS hooks, saved data impact and version boundary. Update the gallery, tests, docs, snippets and direct consumers together. Document export changes in the module. Preserve old saved preferences through a tested read migration or an explicit reset policy. A Rust API break should not erase a draft.
- Use a second example to challenge new shared APIs before stabilizing them. Prefer private helpers and a worked example while the design is changing.

## 9.3 and 9.6 · Preset blocks

Start with working examples and deterministic local fixtures. A **block** combines controls, slots and callbacks into a reusable workflow. A **style preset** chooses presentation defaults. Either can be used independently.

| Block | Initial workflow | Ownership and acceptance |
| --- | --- | --- |
| Standard dashboard | Responsive navigation, summary cards, chart with table alternative, filterable rows and per-row action menus | Use stable record IDs. Refresh a subset while a menu is open. Selection, anchor, focus and scroll survive. Test 1, 10 and 50 closed menu triggers with one active menu. |
| Login | Labelled identifier and password, reveal control, validation, pending, error and retry | Native form submission, autocomplete, Enter, focus on error and accessible pending status. A supplied callback handles authentication. Never log or persist passwords in the demo. |
| Order | Product or service selection, quantity, unit price, totals, review, edit and submit | Default example is a general order form. Keep raw input separate from the committed exact amount. Check scale, overflow, increments and rounding with the application. Prevent duplicate submits. Preserve partial input across presentation changes. |
| Form completion | Multi-step contact and address fields, selects, dates, optional fields, review and error summary | Draft lives above transient panels. Back, validation failure, keyboard navigation, autofill and narrow touch layouts preserve progress. Application chooses persistence and submission. |

Use semantic Table before growing [DataTable](../crates/ariadyne-ui/src/ui/data_table.rs). Feed changes into the affected records and keep ordering separate. Compare sort, filter and clone work before adding virtualization. The present [NumberInput](../crates/ariadyne-ui/src/ui/number_input.rs) uses floating point. Evaluate a small exact editor only if multiple workflows need it. Start with application-owned scaled amounts and explicit parse/commit rules.

Use the smallest existing feature set for each example. Keep login and ordinary forms independent of charts and WebGL. Give the dashboard a chart-free example. Provide Rust source and an explanation of the data and event contract. Defer brokerage state, market feeds, payment services and dedicated financial component tiers.

## 9.4 · Colour, generation and scope

### First exercise

Put a Paper outer shell around a Tide inner panel containing an editable field, a button group, an open popover and a bar chart. Change inner mode, contrast and palette while typing. Repeat with outer dark and inner light, an inline guide, its variants and a real embedded example. Retain the same DOM nodes, caret, open overlay, selected tab, hidden chart series and inspected observation. Check the first paint, mid-transition and settled state.

### Authored and derived values

1. Author a complete source per variant. Separate surfaces, foreground seed, accents and deliberate role overrides. Supply checked RGB input and allow explicit values for every supported colour role. Keep mode selection separate from the family picker. Test Rosé Pine Dawn for light and main or Moon for dark. Pin [source colours](https://rosepinetheme.com/palette/) and check notices before redistribution.
2. Keep colour mathematics below the picker and overlays. Resolve surfaces, readable text, action face/foreground pairs, edges, focus, statuses, chart marks and positive/negative/neutral roles. The application defines the meaning of a change. Preserve signs, labels and non-colour cues.
3. Establish legacy fixtures from [appearance_tokens.rs](../crates/ariadyne-ui/src/ui/appearance_tokens.rs) and [tokens.css](../crates/ariadyne-ui/styles/tokens.css). Verify the 79 existing Paper properties in both modes at 60. Exercise six palettes × two modes × 21 slider stops plus fractional, invalid and boundary inputs. Generate default colour declarations from the resolver only after independent comparison. Keep typography, spacing, cascade and component treatments authored.
4. Distinguish an unreachable preferred contrast from failure to meet a required minimum. The current 12.2 target at 60 exceeds white on Grove inset (about 11.53). Return achieved contrast and saturation diagnostics. Reject an unsafe explicit override with the affected role and background. Never silently replace malformed channels with zero.
5. Test the final composite. For example, Dawn rose `#D7827E` with `#14171B` scores about 6.32 opaque and about 4.44 at the current 78% Bento hint opacity under sRGB compositing. These are calculations. Verify the browser, including hover, pressed, selected and disabled treatments, focus and forced colours. Apply [WCAG 2.2](https://www.w3.org/TR/WCAG22/) to the actual use, including 4.5:1 ordinary text and 3:1 required graphical boundaries where applicable.
6. Migrate all mark consumers together. [Chart geometry](../crates/ariadyne-ui/src/ui/chart_geometry.rs) currently reads decorative accents directly, with a different cycle from CSS chart aliases. Verify the existing Reading/Writing bar demo, inactive 48% opacity, legend, tooltip, gradients, rings, radar, table and keyboard inspection. Preserve series identity through filtering. Document any changed public helper or CSS variable semantics.

### Runtime and persistence

- Resolve each scope from explicit local choices plus inherited defaults. Rebind dependent aliases at the scope where their inputs change. Replace root-dependent dark selectors incrementally. Reserve documented consumer overrides independent of provider inline styles. Verify unlayered application CSS and partial bundles.
- Prefer live inherited paint. For sampled SVG fills and GPU uniforms, notify affected hosts once after the values change. Keep view-transition snapshot ordering. Invalidate measurements for density and font changes, geometry for corners and motion for policy changes. Avoid global updates for local changes and per-frame Dioxus renders.
- Top-layer content normally retains its DOM ancestry. Test both trigger and content scope placement, submenu hosts, true relocation and nested dialogs. Bridge the effective presentation explicitly when rendering elsewhere.
- Use deterministic server and first-client inputs. Restore browser-only choices through a documented bootstrap or subsequent update. Hydrate actual server markup in a browser with saved preferences and check IDs, ARIA references, chart geometry, focus, flash and retained edits. The [SSR suite](../crates/ariadyne-ui/tests/ssr_hydration.rs) remains useful for structural determinism.
- Store versioned choices such as variant IDs by mode, contrast and explicit preferences. Import `cojeev-appearance` and account for the separate docs mode preference. Preserve unknown IDs on fallback. Allow application-owned storage or none. Never store generated paths or resolved token maps as preferences.
- Share a typed presentation message across [host](../apps/docs/src/examples/frame.rs) and [embed](../apps/docs-embed/src/main.rs). Validate origin, source, version, sequence and bounded values. Send known IDs or validated theme data. Replay latest on ready. Keep presentation outside demo reset keys and debug-formatted configuration. Test delayed readiness, rapid changes, stale messages and zero frame reloads.

**Rollback** — Keep the default visual fixtures and revert individual role migrations when a parity, payload or state-retention gate fails. Avoid a permanent duplicate resolver.

## 9.5 · Surfaces, density and motion

Use one resolved surface per painted part. A component may deliberately give a selection indicator a different treatment, such as an underline. Keep three sets of constraints separate.

| Kind | Source of truth | Derived work and tests |
| --- | --- | --- |
| Decorative | Authored equation or canonical path plus supported capabilities | Reuse [shape paths](../crates/ariadyne-ui/src/motion/shapes.rs). Check mask-only Arc, the 12 compatible signature contours, interruption, export and validated extrusion subsets separately. |
| Interactive | Native control, semantic state, logical corners and treatment | Resolve the face, content clearance, hit bounds and focus together. Recalculate on size, direction or shape change. Keep press feedback independent. |
| Layout | Validated Bento rectangles, tile identity, adjacency and seed | Derive shared reversed seams, bounds and paths. Persist the layout. Recompute geometry when relevant inputs change. |

**First regression** — Change a selected ButtonGroup item from soft to square with identical dimensions and no selection change. Exercise [zero radius handling and placement comparison](../crates/ariadyne-ui/src/motion/browser/flow_group.rs), [pill CSS](../crates/ariadyne-ui/styles/flow-press.css) and [morph measurement](../crates/ariadyne-ui/src/motion/browser/morph.rs). Check indicator, hover, focus and resting face through keyboard and pointer use. Retain the distinct Notebook and Underline tab treatments.

**First extension** — Give a button 8px top-end and bottom-start cuts. Start with a rigid, non-interactive polygon face, a stable rectangular native control, a visible unclipped focus ring and conservative padding. Clamp cuts on small sizes and mirror them in RTL. Explicitly handle stable-hit press when no morph SVG exists. Check long labels, icons, loading, disabled, forced colours, reduced motion and 44px targets. Preserve sharp corner anchors if a later measured need warrants animated SVG. Revert to ordinary controls if the new face cannot meet these constraints.

**Bento** — The current [builder CSS](../crates/ariadyne-ui/styles/bento-builder.css) already reserves curved-seam clearance and recent fixes support tap selection. Preserve those changes. Validate the layout before [geometry allocation](../crates/ariadyne-ui/src/ui/bento_grid.rs) with unconditional hook order. Check invalid extents, shared edges, interrupted seed changes, label bounds, resizing and both axes at 320/390px. Keep editing fields outside the selection button. Retain keyboard and single-pointer alternatives to drag. Use a straight seam in precision editing if painted boundaries and hit regions cannot agree.

**Presets** — Compose theme, density, geometry, typography and motion independently. Try standard and compact settings with both light and dark colours. Keep user motion preferences authoritative and preserve focus and touch targets at either density. Changing presentation must not generate history entries, replay an entrance or rebuild an application subtree.

## Generation and release checks

- Keep authored CSS and deterministic [bundle assembly](../tools/css.py). Check explicit tier ownership, duplicates, missing styles and cross-tier cascade using computed styles under full and partial features. Check that later stylesheet loads invalidate sampled paint.
- Continue [icon extraction](../tools/icons.mjs) from the pinned upstream with notices. Test alias collisions and missing geometry. Check a minimal binary for accidental whole-catalogue references. Keep icon extraction tools out of consumer builds.
- Join the generated upstream inventory, Rust exports, feature gates, docs routes and available examples in CI. Keep separate expectations for ARIADYNE additions. Share example data or label simplified snippets. Compile displayed RSX under the stated features. Prefer Rust output for Bento and artwork copy actions using the same normalized model as the preview. Remove legacy React exporters where justified and record the change.
- Keep behaviour, keyboard and accessibility contracts, workflow logic and expected regression results independently authored. Avoid precomputing all combinations, an all-purpose registry or a shared compiler for unrelated inputs.
- Run focused native tests and genuine browser interactions, light/dark parity on changed upstream components, `just check-features`, `just docs-smoke` on optimized bundles and `just check` before commits. Use the short mirror when paths require it. Keep hosted CI, physical-device verification and local measurements distinct.
- Compare minimal Button/Input, scoped primitives, core, charts, dashboard, docs host and embed separately. Record raw and compressed CSS/Wasm, feature graph, first useful render and steady-state costs. Do not hide payload regressions in an aggregate docs total.

**Defer** — Large palette packs, named visual collections, a universal path engine, new 3D dependencies, a component schema compiler and expanded Cargo tiers. Reopen each with a working consumer, measured constraint and migration cost.
