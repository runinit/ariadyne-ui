# Port plan

Rewrite [cojeev-ui](https://github.com/luv-jeri/cojeev-ui) (React 19, Tailwind 4, Radix, Motion) as a Rust library for Dioxus. The pinned source is commit `81f1bc0`, cloned to `upstream/` by `just upstream`.

**Done means** all 172 upstream components work in a Dioxus web app with the same look, motion, keyboard behaviour and accessibility, without React, Tailwind or a JavaScript build in the consuming app.

Live progress is in [INVENTORY.md](INVENTORY.md). How to write the code is in [CODING_STANDARDS.md](CODING_STANDARDS.md).

## What we are porting

| Upstream | Size | Becomes |
| --- | --: | --- |
| `registry/cojeev/ui` | 172 files, 23,335 lines | `src/ui`, one module per file |
| `registry/cojeev/lib`, `motion` | 75 files, 7,897 lines | `src/motion`, plus helpers beside their component |
| `registry/cojeev/styles` | 154 files | `styles/`, copied unchanged |
| `icon-*` registry entries | 1,703 wrappers | generated constants for one `Icon` component |
| Docs site, landing page, analytics, reporting, workers, shadcn registry, triage and gate apps | | Not ported |

## Decisions

**D1. Dioxus 0.7.10 with `dioxus-primitives` pinned to its `v0.7` branch.** Primitives `main` needs unreleased Dioxus 0.8 builds. The cost is that primitives is a git dependency (crates.io only has a 0.0.0 placeholder), so our crate cannot be published to crates.io until that changes. Revisit when 0.8 is stable.

**D2. One library crate.** `cojeev-ui` holds components, motion, icons, styles and fonts. The linker drops unused components. Split it only if build times prove the need.

**D3. Plain CSS, no Tailwind.** Upstream splits each component's style between Tailwind classes in the TSX and a CSS sidecar. We copy the sidecar unchanged and rewrite the classes as `<name>.base.css`. This removes the Tailwind build for consumers and the need for a Rust `tailwind-merge`. Upstream's components are drawn on Tailwind's reset, so the bundle carries it as `preflight.css`.

**D4. One stylesheet, in upstream's order.** Upstream's look depends on cascade layers and on the order of files within a layer. Per-component stylesheets would load in mount order and break it silently, so `just css` builds a single bundle. `asset!` only accepts files inside the crate, which is why the bundle is committed.

**D5. Behaviour comes from `dioxus-primitives` where a module exists.** We wrap it and never fork it. The inventory's Primitive column lists the match for each component. Anything without one is ported by hand.

**D6. We own overlay positioning.** Primitives place overlays with static CSS: no collision handling, and the portal module is private. Upstream depends on both, including variables such as `--radix-popover-content-available-height`. Plan: a `position` module with pure, tested placement maths that sets those same variables, and the browser top layer (`popover="manual"`) instead of a portal. Prove this on Popover, the first overlay, before building others on it.

**D7. The motion engine is Rust.** Pure maths (springs, contours, clock, settings) compiles everywhere and is tested natively. A thin browser driver uses `web-sys` on wasm only, with one shared `requestAnimationFrame` loop. No `document::eval` in per-frame work.

**D8. 3D is decided at Phase 7.** Six components touch WebGL directly. Those with their own shaders port to WebGL2 through `web-sys`. Glass, flow, particle and shape scenes use three.js physical materials (transmission, dispersion, environment maps), which has no small Rust equivalent. Compare a hand-written shader, the `three-d` crate and an optional three.js asset on one component, then record the choice here.

**D9. The web is the parity target.** Server rendering must produce complete, still markup. Desktop and mobile webviews should render and work without the motion engine, but are not verified. Blitz native is out of scope.

## React to Dioxus

| Upstream | Here |
| --- | --- |
| `cva` variants | An enum per axis, mapped to the existing modifier class |
| `cn(...)`, `className`, `{...props}` | `merge_attributes(vec![base, attributes])` |
| `asChild` / Radix `Slot`, `as` | `r#as: Option<Callback<Vec<Attribute>, Element>>`, as in primitives |
| `value` / `defaultValue` / `onValueChange` | `use_controlled` from primitives |
| `ref` callbacks and layout effects | `onmounted`, then an effect with cleanup |
| React context | `use_context_provider` with a small `Copy` struct of signals |
| Radix packages | `dioxus_primitives::*` (D5) |
| Motion springs, `useScroll`, `animate` | `motion` module (D7) |
| `AnimatePresence` | `Presence`: keep the child mounted until its exit ends |
| `layoutId`, `LayoutGroup` | Measure before and after, then animate the difference |
| `cmdk`, `input-otp`, `react-resizable-panels` | Hand ports; each is used by one component |
| `react-day-picker` | `primitives::calendar` |
| Prism | A small tokenizer for the five languages upstream ships |

## Phases

A component's phase follows from its kind, then dependencies are pulled forward to their first user. `tools/inventory.py` computes it. Within a phase, work in wave order: wave 0 depends on nothing.

| Phase | Scope | Components | Exit criteria |
| --- | --- | --: | --- |
| 0 Foundation | Workspace, CSS pipeline, inventory, standards, `Separator` as the worked example | | `just check` passes; the gallery renders in light and dark. **Done.** |
| 1 Engine | Motion core, icon generator, parity harness, then presence, spinner, icon, shape, button | 5 | The harness passes for all five; upstream's spring, clock, settings and choreography tests pass as Rust tests |
| 2 Core controls | Forms, actions, navigation, feedback, and the first overlay | 36 | D6 confirmed on Popover; every control works by keyboard |
| 3 Overlays and selection | Dialogs, menus, select, combobox, calendar, tabs, toast | 18 | Focus is trapped and returned; nested overlays close one at a time |
| 4 Content | Layout, data display, conversation, composition | 40 | Reflows at 390px; the table and tree handle long data |
| 5 Charts, type and tools | Charts, animated text, appearance panel, code block | 30 | Chart maths matches upstream's tests |
| 6 Effects | Backgrounds, cursors, galleries, canvas 2D | 32 | Nothing animates offscreen or with reduced motion |
| 7 WebGL and 3D | Sculptures and shader fields | 11 | D8 recorded; every scene has a still fallback and frees its context |
| 8 Release | API review, docs, wasm size, accessibility audit | | Publishing decided |

### Phase 1 in order

1. **Parity harness.** `just parity <name>` renders the same specimen upstream and here, then compares boxes, computed styles and screenshots in light and dark at 390px and 1280px. It must finish in about a minute for one component. Run it on `Separator` first, then mark `Separator` done.
2. **Pure motion.** `geometry`, `clock`, `settings`, `shapes`, `body`, `choreography`, each with its upstream tests.
3. **Browser driver.** Frame loop, observers, pointer, visibility and reduced motion, with cleanup on unmount.
4. **Icons.** Generate constants from `upstream/registry/cojeev/lib/lucide-icon-data.ts`, keeping the Lucide and Feather notices.
5. **Hooks and components.** `use_morph`, `use_flow_press`, `use_flow_group`, presence; then the five components.

## Risks

| Risk | Response |
| --- | --- |
| The morph engine inserts SVG nodes and edits classes on elements Dioxus also updates | Settle it on Button in Phase 1. Prefer rendering the SVG through `rsx!`; if nodes must be inserted, insert only as the first child, and restore engine classes after a re-render |
| Primitives behave differently from Radix (focus, dismissal, attribute values) | The parity harness and a keyboard pass per component; report upstream rather than fork |
| Motion feels wrong although numbers match | Freeze the shared clock at fixed times and compare frames, as upstream's own gate does |
| wasm size grows with 172 components | Record the release gallery size at the end of each phase in the log below |
| Upstream moves on | Stay on the pin. Updating it is its own task: change `upstream_rev`, run `just css` and `just inventory`, review the diff |

## Open questions for Chris

1. Is web-first (D9) right, or does a desktop app need this library soon?
2. Will this be public? If so, the crate name and use of the Cojeev name should be agreed with the upstream author. The MIT licence covers the code, not the brand.

## Log

One line per finished phase: date, components done, release wasm size, anything the next phase must know.

- 2026-12-25, Phase 0: 0 done, `Separator` awaiting parity.
