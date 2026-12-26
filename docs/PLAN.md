# Port plan

Rewrite [cojeev-ui](https://github.com/luv-jeri/cojeev-ui) (React 19, Tailwind 4, Radix, Motion) as a Rust library for Dioxus. The pinned source is commit `81f1bc0`, cloned to `upstream/` by `just upstream`.

**Done means** all 172 upstream components work in a Dioxus web app with the same look, motion, keyboard behaviour and accessibility, without React, Tailwind or a JavaScript build in the consuming app.

Live progress is in [INVENTORY.md](INVENTORY.md). The wave-by-wave schedule and live docs site track are in [ROADMAP.md](ROADMAP.md). How to write the code is in [CODING_STANDARDS.md](CODING_STANDARDS.md).

## What we are porting

| Upstream | Size | Becomes |
| --- | --: | --- |
| `registry/cojeev/ui` | 172 files, 23,335 lines | `src/ui`, one module per file |
| `registry/cojeev/lib`, `motion` | 75 files, 7,897 lines | `src/motion`, plus helpers beside their component |
| `registry/cojeev/styles` | 154 files | `styles/`, copied unchanged |
| `icon-*` registry entries | 1,703 wrappers | generated constants for one `Icon` component |
| Docs site & landing page (shell, catalog, guides, interactive previews, search) | `app/`, `components/`, `data/` | `apps/docs` — pure Rust/Dioxus static SPA deployed via GitHub Pages (no Next.js, React, Tailwind or backend) |
| Analytics, reporting, Cloudflare workers, shadcn JSON registry, feedback-admin, requests, triage and gate apps | | Not ported |

## Decisions

**D1. Dioxus 0.7.10 with `dioxus-primitives` pinned to its `v0.7` branch.** Primitives `main` needs unreleased Dioxus 0.8 builds. The cost is that primitives is a git dependency (crates.io only has a 0.0.0 placeholder), so our crate cannot be published to crates.io until that changes. Revisit when 0.8 is stable.

**D2. One library crate.** `cojeev-ui` holds components, motion, icons, styles and fonts. The linker drops unused components. Split it only if build times prove the need.

**D3. Plain CSS, no Tailwind.** Upstream splits each component's style between Tailwind classes in the TSX and a CSS sidecar. We copy the sidecar unchanged and rewrite the classes as `<name>.base.css`. This removes the Tailwind build for consumers and the need for a Rust `tailwind-merge`. Upstream's components are drawn on Tailwind's reset, so the bundle carries it as `preflight.css`.

**D4. One stylesheet, in upstream's order.** Upstream's look depends on cascade layers and on the order of files within a layer. Per-component stylesheets would load in mount order and break it silently, so `just css` builds a single bundle. `asset!` only accepts files inside the crate, which is why the bundle is committed.

**D5. Behaviour comes from `dioxus-primitives` where a module exists.** We wrap it and never fork it. The inventory's Primitive column lists the match for each component. Anything without one is ported by hand.

**D6. We own overlay positioning.** Primitives place overlays with static CSS: no collision handling, and the portal module is private. Upstream depends on both, including variables such as `--radix-popover-content-available-height`. Plan: a `position` module with pure, tested placement maths that sets those same variables, and the browser top layer (`popover="manual"`) instead of a portal. Confirmed on Popover: `src/position.rs` + `motion/browser/position.rs` + `popover="manual"` top layer + `use_flow_appearance` match upstream with 0 px / 0 diff across light, dark, 390px and 1280px (including collision flipping, anchoring and motion). Chromium sets `overlay: auto` on open `[popover]` roots, which `compare.mjs` ignores on top-layer roots alongside `snapshot.mjs` skipping the `popover` attribute and capturing upstream's body-portaled `[data-slot="dialog-overlay"]`, `dialog-content`, `alert-dialog-overlay`, and `alert-dialog-content`. Top-layer modal dialogs (`Dialog`, `AlertDialog`) remain inside `#main` where Radix's `hideOthers` cannot hide `#main`, so they emit `aria-modal="true"` (allowed by a narrow D6 rule in `compare.mjs` scoped strictly to `overlay*` roots with `role="dialog"|"alertdialog"` where upstream omits it). `motion/browser/overlay.rs` owns the shared LIFO overlay stack, modal `Tab` trapping, ref-counted scroll lock (`overflow: hidden; position: relative`), and top-layer guard; `OverlayAnchor::Point` anchors context menus without per-frame `rAF` anchor polling. Because `dioxus_primitives::popover::PopoverRoot` injects an extra wrapper `<div>`, forces modal/`aria-labelledby`, and uses `document::eval`, Popover uses `use_controlled` directly while keeping exact Radix DOM.

**D7. The motion engine is Rust.** Pure maths (springs, contours, clock, settings) compiles everywhere and is tested natively. A thin browser driver uses `web-sys` on wasm only, with one shared `requestAnimationFrame` loop. No `document::eval` in per-frame work.

**D8. 3D is pure Rust + `web-sys` WebGL2 (decided 2026-12-25).** **NO three.js or optional JS renderer.** Prefer direct Rust + `web-sys` WebGL2 with authored shaders for the Phase 7 shader fields and sculptures. Only consider `three-d` or a similar Rust engine if a concrete need is demonstrated. Upstream `glyph-sculpture` uses Canvas 2D.

**D9. Web-first with mobile support (decided 2026-12-25).** Mobile browser layouts (`390px`) and touch interactions are in scope alongside desktop browsers. No native or mobile webview platform commitment. Server rendering must produce complete, still markup. Blitz native is out of scope.

**D10. The engine inserts its own nodes; Dioxus never learns of them.** Settled on Button. Dioxus addresses only nodes it created, by reference, so foreign nodes placed *before* its own children survive every update: outlines are the host's first child, and a group's travelling layers are its first three. Rendering the SVG through `rsx!` was rejected, because every component would have to carry it and rebuild it whenever a class or size changes. Two consequences:

- A changed `class` attribute drops the engine's marker classes. A mutation observer puts them back before the next paint, or rebuilds the outline if the element now looks different. The body, and with it the motion, is kept.
- Server-rendered markup has no outline. The stylesheet draws a plain background until the engine starts.

The parity states `button restyled` and `button restyled-moving` change class, children and state on a live host and compare the outline point by point with upstream.

**D11. `as` hands over a `Slot`.** `r#as: |slot: Slot| rsx! { a { href: "/", ..slot.attributes, {slot.children} } }`. A callback that only took attributes, as in primitives, could not place what a component adds inside, such as Button's spinner.

**D12. Our own `merge`, because `merge_attributes` keeps one listener.** Dioxus runs only the first of two same-named listeners on an element. `attributes::merge` chains them, the caller's first, so a caller's `onmounted` or `onclick` does not switch off the component's.

**D13. No frozen clock in the library.** Upstream ships an API that stops its motion clock for tests. We leave it out: `just parity` replaces the page's clock instead (`tools/parity/clock.mjs`), which also covers CSS transitions and works the same on both sides.

**D14. The stylesheet is linked from the page's head.** `dx` does this for assets with `with_static_head`. Loaded by the component, it would arrive after the first render: a flash for the user, and outlines that copy unstyled colours. The fonts keep their file names, so the stylesheet can name them.

**D15. Live Rust/Dioxus documentation site (`apps/docs`), separate from `apps/gallery`.** `apps/gallery` stays the stripped-down parity harness target (`/?only=<name>&mode=dark`) so `just parity` remains fast and isolated from site chrome. `apps/docs` is a workspace binary cloning the `cojeev-ui` docs site in pure Rust and Dioxus: landing page (`/`), getting-started guide (`/getting-started`), grouped catalog (`/docs`), per-component interactive preview & Rust/RSX source pages (`/docs/<component>`), `Sidebar` + `ScrollArea` shell, `ThemeToggle` with `apply_theme` view-transition reveal, `⌘K` search, and live motion/appearance controls. It ships early (Docs M1 after Phase 2 using the 42 completed components) and upgrades incrementally (Docs M2–M5) as Phases 3–7 land (`Select`, `Command`, `Dialog`, `Tabs`, `Tooltip`, `Switch`, `MotionDrawer`, `Typography`, `Table`, `CodeBlock`, `Appearance`, `Adjuster`, `Preview`, subtle backgrounds, 3D scenes).

**D16. GitHub Actions CI and GitHub Pages deployment.** `.github/workflows/ci.yml` runs formatting, stylesheet/generated checks, native + `wasm32-unknown-unknown` Clippy (`-D warnings`), workspace tests, and `dx build --package docs --web --release` (reporting raw + gzip wasm size) on every push and PR without requiring `upstream/`. `.github/workflows/pages.yml` builds `apps/docs` in release mode with `--base-path` support, runs `wasm-opt -Oz`, emits `.nojekyll` and a `404.html` SPA fallback for deep links like `/docs/button`, and deploys via `actions/upload-pages-artifact` + `actions/deploy-pages` (OIDC, no PATs). An optional manual/scheduled workflow can clone `upstream/` to run `inventory.py --check`, `icons.mjs --check`, and Playwright parity checks.

## React to Dioxus

| Upstream | Here |
| --- | --- |
| `cva` variants | An enum per axis, mapped to the existing modifier class |
| `cn(...)`, `className`, `{...props}` | `merge(vec![base, attributes])` (D12) |
| `asChild` / Radix `Slot`, `as` | `r#as: Option<AsChild>` (D11) |
| `value` / `defaultValue` / `onValueChange` | `use_controlled` from primitives |
| `ref` callbacks and layout effects | `onmounted`, then an effect with cleanup |
| React context | `use_context_provider` with a small `Copy` struct of signals |
| Radix packages | `dioxus_primitives::*` (D5) |
| Motion springs, `useScroll`, `animate` | `motion` module (D7) |
| `AnimatePresence` | `MotionPresence { present, .. }`: keeps its children mounted until the `MotionSurface`s among them have left |
| `layoutId`, `LayoutGroup` | Measure before and after, then animate the difference |
| `cmdk`, `input-otp`, `react-resizable-panels` | Hand ports; each is used by one component |
| `react-day-picker` | `primitives::calendar` |
| Prism | A small tokenizer for the five languages upstream ships |

## Phases

A component's phase follows from its kind, then dependencies are pulled forward to their first user. `tools/inventory.py` computes it. Within a phase, work in wave order: wave 0 depends on nothing.

| Phase | Scope | Components | Exit criteria |
| --- | --- | --: | --- |
| 0 Foundation | Workspace, CSS pipeline, inventory, standards, `Separator` as the worked example | | `just check` passes; the gallery renders in light and dark. **Done.** |
| 1 Engine | Motion core, icon generator, parity harness, then presence, spinner, icon, shape, button | 5 | The harness passes for all five; upstream's spring, clock, settings and choreography tests pass as Rust tests. **Done.** |
| 2 Core controls | Forms, actions, navigation, feedback, and the first overlay | 36 | D6 confirmed on Popover; every control works by keyboard. **Done.** |
| 3 Overlays and selection | Dialogs, menus, select, combobox, calendar, tabs, toast | 18 | Focus is trapped and returned; nested overlays close one at a time. **Done.** |
| 4 Content | Layout, data display, conversation, composition | 40 | Reflows at 390px; the table and tree handle long data. **Done.** |
| 5 Charts, type and tools | Charts, animated text, appearance panel, code block | 30 | Chart maths matches upstream's tests. **Done.** |
| 6 Effects | Backgrounds, cursors, galleries, canvas 2D | 32 | Nothing animates offscreen or with reduced motion. **Done.** |
| 7 WebGL and 3D | Sculptures and shader fields | 11 | D8 recorded; every scene has a still fallback and frees its context. **Done.** |
| 8 Release | API review, docs site (172/172 live pages), wasm size, accessibility audit | | `apps/docs` full-catalog parity on GitHub Pages, `wasm-opt` / bundle size budget, accessibility audit, and publishing decided |

See [ROADMAP.md](ROADMAP.md) for the wave-by-wave component schedule and the parallel `apps/docs` M1–M5 + GitHub CI/Pages track.

### Phase 1 in order

1. **Parity harness.** `just parity <name>` renders the same specimen upstream and here, then compares boxes, computed styles and screenshots in light and dark at 390px and 1280px. It must finish in about a minute for one component. Run it on `Separator` first, then mark `Separator` done.
2. **Pure motion.** `geometry`, `clock`, `settings`, `shapes`, `body`, `choreography`, each with its upstream tests.
3. **Browser driver.** Frame loop, observers, pointer, visibility and reduced motion, with cleanup on unmount.
4. **Icons.** Generate constants from `upstream/registry/cojeev/lib/lucide-icon-data.ts`, keeping the Lucide and Feather notices.
5. **Hooks and components.** `use_morph`, `use_flow_press`, `use_flow_group`, presence; then the five components.

## Risks

| Risk | Response |
| --- | --- |
| The morph engine inserts SVG nodes and edits classes on elements Dioxus also updates | Settled, see D10 |
| Primitives behave differently from Radix (focus, dismissal, attribute values) | The parity harness and a keyboard pass per component; report upstream rather than fork |
| Motion feels wrong although numbers match | `just parity` fakes the page's clock and compares frames at fixed times (D13) |
| wasm size grows with 172 components | Gallery release wasm measured `877 KiB` (P1) → `2,930 KiB` (P2) → `5,421 KiB` raw / `1,753 KiB` gzip (P3, 60 specimens) → `7,953 KiB` raw / `2,540 KiB` gzip (P4, unoptimized gallery with all 99 specimens) → `9,417 KiB` raw / `3,035 KiB` gzip (P5, unoptimized gallery with all 129 specimens) → `9,964 KiB` raw / `3,237 KiB` gzip (P6, unoptimized gallery with all 161 specimens) → `10,427 KiB` raw / `3,382 KiB` gzip (P7, unoptimized gallery with all 172 specimens). Stage 2B M1 docs measure 1,040,598 bytes gzip after Oz, below both the 1.5 MiB investigation threshold and the 2.0 MiB optimization-plan threshold. Recheck as docs expand beyond 42 components. Track gallery separately, avoid linking `icons::ALL` and compare compressed sizes before and after Oz. See [Phase 8 measurements](#phase-8-release-measurements). |
| GitHub Pages SPA deep links and base paths | Build with `dx build --base-path`, copy `index.html` to `404.html` as the SPA fallback, and emit `.nojekyll` |
| Upstream moves on | Stay on the pin. Updating it is its own task: change `upstream_rev`, run `just css` and `just inventory`, review the diff |

## Intentional divergences from upstream defects

Do not copy or reintroduce upstream library bugs to chase raw attribute equality. Keep `compare.mjs` strict, distinguish clean 0-diff/0-px parity passes from known upstream-defect diffs, and cover each divergence with explicit tests:

- **`cmdk 1.1.1` (`command`, `combobox`):** keep immediate `aria-activedescendant` on mount/filter (instead of omitting until Arrow key), avoid the frame-0 `[cmdk-empty]` flash that bumps `data-results-revision` by `+1`, emit live `aria-controls` resolving to the listbox (instead of `"missing"`), and omit empty `aria-labelledby` when `label` is absent so `aria-label` names the input.
- **Radix `Dialog` (`command` `CommandDialog`):** capture `document.activeElement` on open and return focus to the opener on `Escape` even without a `<DialogTrigger>` (Radix drops focus to `<body>`).
- **Radix menus (`context-menu`, `dropdown-menu`, `menubar`):** `Escape` dismisses strictly the innermost open overlay layer on the shared LIFO stack (`SubContent` first returning focus to `SubTrigger`, then parent menu returning focus to trigger).
- **Floating UI `autoUpdate` (`date-picker`, `select`):** `position.rs` intentionally omits per-frame `rAF` anchor polling during trigger press-spring rebound so popovers stay steady with zero idle layout thrashing.
- **Shared tick ordering (`toggle`, `alert-dialog`, `select`, `drawer`, `sheet`, `motion-drawer`, `tooltip`, `organism-composition`):** `frame.rs` runs `lane::tick` before `morph::tick`, causing a 1-frame phase offset when simultaneous press-scale + morph run on the same button; several `opening`/`scatter-moving` parity states use plain triggers or DOM clicks to isolate target component motion. Temporary `typography.css` overrides on `dialog`/`alert-dialog`/`card` were removed in `0c76d17` once `typography` landed.
- **`motion@13.2.0` (`swapy`):** upstream `useMotionVisibility` starts with `inView = false` on mount so `<motion.li>` never creates a `ProjectionNode` and snaps instantly; our port runs the authored 300ms `[0.22, 1, 0.36, 1]` FLIP animation via `LiveLane` (`40/48` 0/0; 8 `swapping @64ms/@160ms` diffs).
- **`use-morph` / `use-flow` race (`data-table` `clear-filters`):** when restoring `All 6` from `Empty 0`, upstream reads stale `background-color` before `data-glide-active` applies and bakes unreadable white-on-pink `--mfill: rgb(240, 164, 204)` into the SVG outline; our port keeps `--mfill: transparent` revealing the `--v-ink`/`--v-on-ink` active glide pill.
- **`use-morph` `50%` circle radius (`organism-composition` `focus`):** upstream parses `parseFloat("50%") === 50 < 200` and caches `r=20px` before Framer Motion writes inline `44×44` dimensions; our port renders the true `r=22px` circle (`focus` 4/4: 3 diffs / 9–13 px).
- **Radix/Floating UI (`appearance`):** `PopoverContent` is named with `aria-label="Colours and contrast"` (clearing axe `aria-dialog-name`, 1 intentional 0-px `aria-label` diff on open popover); synchronous D6 `position.rs` updates differ in `menu-opening @64ms` `scroll-area-thumb` timing from Floating UI's async Promise (matches 184 elements / 0 px at `@160ms`, `@400ms`, `menu-open`).
- **`chart` (`ChartBar`, `ChartFrame`):** `ChartBar` bars inside `Chart` emit `role="img"` (clearing axe `aria-prohibited-attr`, 0-px `role` diffs in `Compact`); `ChartFrame` sets `keyboard.set(true)` on handled navigation keys so pointer→keyboard inspection updates live status announcements.
- **`infinite-spiral`:** adds `role="group"` on `.v-infinite-spiral__choices` and WCAG 2.5.3-compliant `"{:02} — Show ..."` `aria-label`s on numbered choice buttons (clearing axe `label-content-name-mismatch`; 0 px parity with 7 intentional attribute diffs), plus independent `hovered`/`focused` signals.
- **`scroll-organism`:** keeps a non-scrollable page (`scrollHeight <= clientHeight`) still at its start pose (`progress = 0`, `translateY(-10vh) rotate(-18deg)`) rather than Motion's `progress = 1` jump, and drops scroll/resize listeners + `LiveLane` when offscreen (`!stage().in_view`).
- **`sculpture-orbit`:** ignores bubbled `lostpointercapture` from rendered descendants on pointer-capture transfer so horizontal touch swipes rotate smoothly (~88° vs upstream's 9° premature stop).
- **`marquee`:** expands the `INTERACTIVE` child selector to include `<details><summary>`, bare `[contenteditable]`, `<audio controls>`, and `<video controls>`, observes `"controls"` mutations, and repaints freshly mirrored copies + shares live `Layout` with the ticker when dimensions are unchanged (fixing upstream's stale cloned `ul2` depth styles on paused re-mirror).
- **`shape-scene`:** handles `webglcontextrestored` (retaining the canvas during context loss and rebuilding GL resources on restore) and retires the WebGL2 context via `WEBGL_lose_context` on permanent detach (`gl::retire_if_detached` checks synchronously and via microtask after Dioxus flushes DOM removal mutations).
- **`motion` (`body.rs`):** stops scheduling `requestAnimationFrame` once a focused morph outline's `hold` spring has snapped to `tier.inside * 0.6` (`x == to && v == 0`), keeping the focused outline visually identical with zero idle frames.
- **`preview` (`preview.css`):** marked `/* deviates: ... */` to restore `.v-btn` (`width: auto`, `font-size: var(--fs-control)`, `line-height: 1`) and `.v-btn[data-slot] .v-icon` (`18px`) inside `.v-preview-background-picker` because D6 keeps `[popover="manual"]` inside `.v-preview__actions` rather than portaling to `<body>`.

## Decisions & open questions (updated 2026-12-25)

- **Platform (D9):** Web-first with mobile browser and touch support; no native/webview commitment.
- **Public release & naming:** Project name **ARIADYNE** (inspired by Ariadne's thread through the labyrinth); public Cargo package name `ariadyne-ui`, Rust import `ariadyne_ui`. Retain upstream Cojeev MIT attribution. Keep the **D1** `dioxus-primitives` git pin for now; revisit crates.io once compatible primitives publish. No mass rename of active worktrees, repository move, Pages URL change, push, or publication requested yet.
- **Docs & Pages:** Keep public GitHub Pages live; Docs M1 already landed on `main`.
- **Execution cadence:** Auto-continue through Phases 4–7 in wave order on stacked phase branches (`phase-4-content`, etc.) with full checks and clean review/merge points without touching `main`, pausing only for real blockers, failed acceptance, or unresolved architecture.

## Log

One line per finished phase: date, components done, release wasm size, anything the next phase must know.

- 2026-12-25, Phase 0: 0 done, `Separator` awaiting parity.
- 2026-12-25, Phase 1: 6 done (`separator`, `presence`, `spinner`, `button`, `icon`, `shape`), gallery release wasm 877 KiB (363 KiB gzip). Shared frame loop and exact pixel parity with fake clock and `--disable-partial-raster`; D10–D14 settled.
- 2026-12-25, Phase 2: 36 done (all core controls across waves 0–3; 42/172 total), gallery release wasm 2,930 KiB (1,009 KiB gzip). D6 confirmed on Popover (`position` module + `popover="manual"` top layer + `use_flow_appearance`); added `Lane::follow`, `use_disclosure_height`, `use_depth`, `theme_transition`, `number_motion`, `reference_gallery`, `ease::OUT` for flow fades, unmount `try_write()` guards, `morph` `pending_state` signature guard, `[popover="manual"]` tap-highlight reset, and `dx`/`lightningcss` CSS/parity normalizations.
- 2026-12-25, Phase 3: 18 done (all overlays and selection across waves 0–4; 60/172 total, 0 wip), gallery release wasm 5,421 KiB raw (`5,551,377` bytes) / 1,753 KiB gzip (`1,795,131` bytes, unoptimized gallery with all 60 specimens). Added shared `motion/browser/overlay.rs` (LIFO stack routing single-layer `Escape`, modal `Tab` trapping, ref-counted scroll lock setting `overflow: hidden; position: relative`, top-layer guard, focus helpers), `OverlayAnchor::Point`, `item_adornment::menu_adornment`/`adorn_menu_item`, `morph.rs` idle `engine.previous` reset, zero-dependency `calendar` with `LiveLane` FLIP, `snapshot.mjs` dialog-overlay capture, and D6 `aria-modal="true"` comparator rule. Verified focus trap/return, two-step nested submenu `Escape`, and `390px` dark reduced-motion checks across all 12 overlay specimens in Chromium. Clean 0-diff/0-px parity on 16/18 components; `command` and `combobox` render 0 px across all states with documented `cmdk 1.1.1` upstream-defect diffs protected by regression tests. Recorded Chris's decisions on D8 (no three.js; pure Rust WebGL2), D9 (web-first + mobile support), wasm budget (`1.5 MiB` / `2 MiB` gzip for optimized docs), public independent crate name, and stacked Phases 4–7 continuation.
- 2026-12-26, Phase 4: 39 new done (40/40 total for Phase 4 including `separator`; 99/172 total, 0 wip), gallery release wasm 7,953 KiB raw (`8,143,768` bytes) / 2,540 KiB gzip (`2,600,497` bytes, unoptimized gallery with all 99 specimens; `cojeev.css` `588,600` bytes). Recorded **ARIADYNE** public crate naming (`ariadyne-ui` / `ariadyne_ui`). Removed temporary `typography.css` overrides (`0c76d17`, 180/180 regression parity). Added `preflight.css` `--default-mono-font-family`, `geometry.rs::push_fixed` exact binary64 half-tie rounding (`cf7e4c5`), `snapshot.mjs` Phase 4 overlay capture (`812f313`) + SVG `url(#id)` resolution (`b3c48ad`), `overlay.rs` non-`PointerEvent` `pointerdown` guard (`fb963de`), `scroll_area.rs` floating-point thumb sizing (`b06ecdb`), `flow_group.rs` reusable `fonts.ready` waiter queue (`830161e`), `progress.rs` `try_write()` unmount guard (`cec7bfb`), `button-group.base.css` `.v-seg` scoping (`fed0bf5`), `attachment`/`questionnaire` `AsChild` support (`fdb6657`), `web-sys` Canvas 2D + `HtmlHeadElement` features (`719c992`), and shared `milestone_travel.rs` (`531a253`). Exit script verified 32/32 (`390px` light/dark reflow across 12 key specimens, `table` keyboard scroll, `data-table` sort/filter/recover, `tree` native disclosure keyboard without `role="tree"`, and `drawer`/`sheet`/`motion-drawer`/`linear-modal` focus trap/return + `Escape`); `just check` green (273 lib unit tests + all integration tests + native/wasm32 Clippy `-D warnings`). Noted caveats: `bento-builder` Chromium 159 closed `<details>` SVG box flip (0 px), `agent-chat` generated radio `name` strings (0 px), `linear-modal` / `organism-assembly` FLIP/particle subpixel residuals, `swapy`/`data-table`/`organism-composition` verified upstream defects above, and `combobox.rs:409` needing `ScrollIntoViewOptions`/`ScrollLogicalPosition` for standalone `-p cojeev-ui --target wasm32-unknown-unknown` builds.
- 2026-12-26, Phase 5: 30 done (30/30 for Phase 5; 129/172 total, 0 wip), gallery release wasm 9,417 KiB raw (`9,643,165` bytes) / 3,035 KiB gzip (`3,108,060` bytes, unoptimized gallery with all 129 specimens; `cojeev.css` `766,043` bytes). Added `chart_geometry`, `chart_cartesian`, `chart_circular`, `chart_mark_motion` (`LiveLane` + template-safe SVG path morphing, exact JS `format_tick` away-from-zero half-tie rounding, UTF-16 `truncate_chart_label`), `highlight`, `appearance_tokens`, `motion/browser/ambient.rs`, `popover.rs`/`position.rs` reactive anchor-attr gating, `scroll_area.rs` two-stage Radix `rAF + 10ms` debounce, `slider.rs` border-box thumb measurement, and `chart_tooltip.rs` swatch key/background fix. Verified full `just check` (`844` passed: `363` lib + `481` integration across `132` test/doc entries, `1` existing ignored doctest, native/wasm32 Clippy `-D warnings`), Wave 5 + `chart-tooltip` parity `292/292` (0 diffs, 0 px), Wave 5 interactive Chromium checks `63/63` (22–23 frames normal motion, 2 reduced-motion, swatch color updates, heights `<= 820px`, zero overflow), and Phase 5 exit check `35/35` (`390px` light/dark zero overflow across 15 specimens, reduced-motion stillness, zero page/console errors). Noted caveats: `text-ribbon` `#ribbon-{id}` href-only (0 px), `adjuster` generated radio `name` (0 px), `appearance` `menu-opening @64ms` timing & `@390` 1px `v-morph` mount-order width (`0 px` at `@160ms`, `0 diffs` at `@400ms`), and `chart` `ChartBar` `role="img"` (0-px a11y fix).
- 2026-12-26, Phase 6: 32 done (32/32 for Phase 6; 161/172 total, 0 wip), gallery release wasm 9,964 KiB raw (`10,203,095` bytes) / 3,237 KiB gzip (`3,314,936` bytes, unoptimized gallery with all 161 specimens; `cojeev.css` `788,018` bytes). Added shared `reference_effect_geometry`, `reference_field`, `reference_gallery`, `use_guidance_motion`, `dom::mouse_position`, `dom::on_fonts_ready_guard`, `use_motion_visibility` ancestor `data-flow` observation (avoiding `data-motion="off"` self-deadlock), `highlight.rs` TSX attribute `{...}` grammar fix, and gallery `SubtleBackgroundDemo`. Verified full `just check` (`943` passed: `372` lib + `571` integration across `164` test/doc entries, `1` existing ignored doctest, native/wasm32 Clippy `-D warnings`). Checkpoint P6-A verified Wave 0 (20/21 parity at 0/0; `infinite-spiral` 0 px with 7 documented WCAG 2.5.3 diffs; `p6-w0-reverify.mjs` `46/46`); Checkpoint P6-B + fixes verified all 12 Wave 1–2 components (8 backgrounds `64/64`, `guided-pointer` `64/64`, `sculpture-orbit` `16/16`, `scroll-organism` `12/12`, `marquee` `28/28` all at 0 diffs/0 px; `p6-w12-reverify.mjs` `13/13`). Phase 6 exit script (`p6-exit-check.mjs`) passed `172/172` against release gallery wasm (`390px` light/dark zero overflow and `< 900px` height across all 32 specimens, reduced-motion `0 RAF` across all 32, offscreen `0 RAF` across 10 continuous/ambient/scroll specimens including `marquee` resumed prior to scroll, zero page/console errors).
- 2026-12-26, Phase 7: 11 done (11/11 for Phase 7; 172/172 total, 0 wip, 0 todo), gallery release wasm 10,427 KiB raw (`10,677,545` bytes) / 3,382 KiB gzip (`3,463,316` bytes, unoptimized gallery with all 172 specimens; `cojeev.css` `809,068` bytes). Pure-Rust WebGL2 and Canvas 2D with zero `three.js` (D8): added shared `living_shader` (including `gl::retire_if_detached`), `sculpture_core`, `svg_extrude` (hole-aware ear clipping + creased beveled extrusion for all 16 `ShapeScene` shapes), and `sculpture_renderer` (Glass, Flow, Particle pipelines + resource disposal), plus `shape-scene` `webglcontextrestored` recovery, `body.rs` settled focus-hold stillness, `preview.css` D6 popover picker typography isolation, `flow_sculpture`/`particle_sculpture` `MAX_SAFE_INTEGER` `pulse` clamping, and `tools/parity/build.mjs` `optional-three-stub` plugin. Verified full `just check` (`1,008` passed: `401` lib + `607` integration across `175` entries, `0` failed, `1` existing ignored doctest, native/wasm32 Clippy `-D warnings`). Checkpoint P7-Final verified `contour-field` `20/20`, `pigment-field` `20/20`, `portal-field` `24/24`, `glyph-sculpture` `24/24`, `dither-sculpture` `20/20`, `ink-sculpture` `16/16`, `glass-sculpture` `4/4` (invalid), and `flow-sculpture` `4/4` (invalid); post-fix parity verified `preview` `20/20` (0/0 including `picker-open`), `button` `84/84` (0/0), and `particle-sculpture invalid` `4/4` (0/0); `p7-reverify.mjs` passed `9/9`. Phase 7 exit script (`p7-exit-check.mjs`) passed `63/63` against release gallery wasm (`390px` light/dark zero overflow and `<= 640px < 900px` height across all 11 specimens, reduced-motion `0 RAF` across all 11, offscreen-focused `0 RAF` across all 10 rendering specimens, WebGL2 fallback `0 RAF` + static artwork across all 7 WebGL2 specimens, live rendering across all 7 WebGL2 + 3 Canvas 2D specimens, `shape-scene` context loss/restore recovery, `preview` Pigment→Plain detach & context retirement, zero console/page errors).
- 2026-12-26, Phase 8: Full 172-component correctness, performance, and API review (`d6f4ec1..adfdc64`), `menu_shared` deduplication across `dropdown_menu`/`context_menu`/`menubar` (`-597` lines), composable Cargo feature tiers (`core`, `overlays`, `charts`, `effects`, `webgl`, `full` default) with tiered CSS bundles (`ariadyne-core.css` `90.8 KiB` gzip vs `ariadyne.css` `125.0 KiB` gzip, `-27.4%`), and public crate rename `cojeev-ui` → `ariadyne-ui` (`ariadyne_ui`, `AriadyneStyles`, preserving upstream Cojeev attribution and `--v-*`/`@layer cojeev-*` CSS contract). Fixed 6 conditional Dioxus hook violations, `GhostCursor` uninitialized swarm, idle 60fps RAFs (`Toast`, `ClickSpark`, `ImageTrail`, `RippleDistortion`, `ElasticMesh`), theme/scroll/morph observer storms, `ChartFrame` pointer re-render isolation, and `Command` `O(N^2)` filter cloning, while preserving per-segment Canvas 2D alpha compositing in `semantic-bloom` and `particle-text`. Added `tools/mirror.sh`, `tools/browser.mjs`, `just check-features`, and `syn`-based `tests/hook_order.rs` AST guard.
- 2026-12-26, Phase 8, Stage 2B. Set `[profile.wasm-release]` to inherit release with `opt-level = "z"` (Stage 2A observed `"s"`). Erased motion guard types behind the existing hooks while dropping the old guard before replacement, moved ticker registration into `frame::repeat_rc`, and replaced two stable sorts in positioning with strict first-minimum scans. The measurements below cover the combined change. All seven partial tiers passed native and wasm32 Clippy. Workspace checks and 188 button, popover, progress and tooltip parity comparisons passed with zero attribute or pixel differences.

### Phase 8 release measurements

Bytes from `dx 0.7.12` release builds. Gzip uses `gzip -9` on stdin per file. Oz is a second pass with Binaryen 117 `wasm-opt -Oz --all-features`. CSS totals sum the emitted stylesheets, including the docs site stylesheet. The two minimal apps render the same Save button and Name input with `AriadyneStyles {}`. Stage 2A had no primitives-only tier, so its core app is the nearest baseline.

| Consumer | Stage | WASM raw | Gzip | Oz raw | Oz gzip | CSS raw | CSS gzip |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Docs M1 (42) | 2A | 3,499,707 | 1,243,159 | 3,360,095 | 1,239,260 | 714,097 | 107,730 |
| Docs M1 (42) | 2B | 2,771,461 | 1,036,535 | 2,679,788 | 1,040,598 | 714,097 | 107,730 |
| Gallery (172) | 2A | 10,707,017 | 3,481,580 | 10,144,704 | 3,462,067 | 679,339 | 101,023 |
| Gallery (172) | 2B | 8,266,522 | 2,850,593 | 7,867,192 | 2,853,363 | 679,339 | 101,023 |
| Core | 2A | 743,642 | 314,455 | 738,482 | 314,754 | 481,988 | 72,625 |
| Core | 2B | 669,657 | 292,148 | 664,126 | 292,962 | 482,294 | 73,707 |
| Primitives | 2B | 668,792 | 291,777 | 663,263 | 292,661 | 388,017 | 58,329 |

The new `primitives` and `organisms` tiers compose into the existing `core` API. Partial consumers using overlays, charts, effects or WebGL now need an explicit `organisms` or `core` for composed widgets. The default full stylesheet is unchanged. The emitted organisms file adds 94,277 bytes raw and 15,378 gzip to primitives. Splitting costs core 1,082 gzip bytes versus Stage 2A. The extra Oz pass reduced raw WASM but increased gzip on every Stage 2B app, including 4,063 bytes on docs.

- **Probe A (2A)** moved explicit devtools and logger features behind `dev`. Feature unification retained both and docs WASM was byte-identical. No savings.
- **Probe B (2A)** enabled Dioxus route splitting. Optimized gzip fell to 957,738 bytes on landing but reached 1,576,012 via catalog to Button. Cold `/docs/button` and `/docs/animated-icon` landed on `/docs` with eight SVG errors, before and after Oz. Reject for deep links.
- **Standalone probe (2B, mirror only)** used `wasm-splitter = "=0.7.10"` with one local resource for batch D, unchanged Dioxus features and no router suspension. The macro compiled under `forbid(unsafe_code)` without an exception. Optimized Chromium cold loads preserved `/`, `/docs/button`, and `/docs/progress`. Navigation through `/` → `/docs` → `/docs/progress` → `/docs/button` rendered the expected headings and demos with no errors. Only Progress fetched the module. The main WASM was 2,604,318 bytes (1,020,618 gzip), batch D was 133,055 (50,127 gzip), and the 380-byte shared chunk was never fetched. Initial gzip saved 19,980 bytes, but visiting Progress reached 1,070,745 bytes, 30,147 above unsplit. Keep M1 unsplit and reassess as coverage grows. Generated loaders used `/./assets/` at root and `/cojeev-dioxus/assets/` with the Pages base path. The latter was inspected statically. Both builds succeeded despite dx version and splitter profile warnings.
