# Coding standards

`just check` enforces formatting, lints, tests and generated files. This page covers what it cannot. `crates/ariadyne-primitives/src/ui/separator.rs`, `crates/ariadyne-ui/styles/separator.base.css` and `crates/ariadyne-ui/tests/tiers/primitives/separator.rs` (registered in `tests/tier_primitives.rs`) are the worked example.

## Component API

- **Same names as upstream.** `accordion.tsx` becomes `src/ui/accordion.rs` and exports the same component names. The inventory lists them.
- **One way to say a thing.** Where upstream has two props for one choice (`variant="v"` and `orientation="vertical"`), keep the clearer one. List dropped or renamed props in the module doc comment.
- **Variants are enums** with a `#[default]`, named `<Component><Axis>`. Match to upstream's modifier class (`-sm`, `-accent`). Never build a class name from a string.
- **Forward everything.** Take `#[props(extends = GlobalAttributes, extends = <tag>)] attributes: Vec<Attribute>`, build base attributes with `crate::attributes::attributes!`, and spread `crate::attributes::merge(vec![base, attributes])` on the root. It joins `class`, runs both listeners and lets the caller's value win for the rest. Set single CSS properties with `attributes::style`.
- **Identify the state owner.** For APIs that support both modes, use [`Controlled<T>`](../crates/ariadyne-foundation/src/controlled.rs). Omitting the prop selects local state. An explicit `None` for `Controlled<Option<T>>` is a caller-owned value. Document the default, change callback and reset behavior. Check the [consumer contract](PHASE_11.md#component-checklist) when adding or revising a control.
- **Props that change over time are `ReadSignal<T>`**, so a change does not re-render the parent. Fixed configuration is a plain value.
- **Every public item has a doc comment** that says what it is for, not what its type is.
- **Extra handlers on `r#as` components.** Components exposing `r#as: Option<AsChild>` (such as `Button` and `BreadcrumbLink`) do not forward arbitrary DOM event handlers (`onmounted`, `onpointerdown`, `onclick`) on `PropsBuilder`; attach them via `r#as: move |slot: Slot| ...` (without shadowing `Button`'s internal `onmounted`) or on a wrapper element.

## Markup

- Keep upstream's `data-slot`, `data-part`, `data-state` and class names exactly. The copied CSS selects on them.
- Boolean `data-*` attributes take a Rust `bool`. `dioxus-ssr 0.7.10` serializes them unquoted (`data-disabled=false` / `data-disabled=true`, which HTML5 parses identically for CSS `[data-disabled="true"]`) where React omits false ones, so the CSS bundle rewrites bare `[data-disabled]` to `[data-disabled="true"]`; in SSR tests either assert `data-foo=true` or emit `"true"`/`"false"` strings when quoted output is expected. If you need another such attribute, add it to `BOOLEAN` in `tools/css.py`. In SSR text assertions, note that `askama_escape` escapes `"` as `&#34;` (not `&quot;`).
- Attributes that must disappear take an `Option`: `aria_orientation: (!decorative).then_some("vertical")`.
- Check what primitives emit before relying on it. Its `data-state` values and element structure do not always match Radix.
- Quote SVG `in` attributes (`"in": "SourceGraphic"`, never `_in:`, which Dioxus emits literally). For SVG `<text xml:space="preserve">` measured via `getComputedTextLength()`, set the XML-namespaced attribute with `set_attribute_ns(Some("http://www.w3.org/XML/1998/namespace"), "xml:space", "preserve")` before measurement.
- Keep trailing spaces after inline words in separate text nodes (`"{word}" if more { " " }`) so Chromium text-advance rounding matches JSX.
- Start every grouped tier root (`tests/tier_<tier>.rs`), component test module (`tests/tiers/<tier>/<name>.rs`), and standalone guard/snippet test (`tests/hook_order.rs`, `tests/event_downcast.rs`, `tests/doc_snippets.rs`) with a `//!` doc comment (`missing_docs` is denied under Clippy). Keep component markup tests inside the 6 feature-tier binaries rather than adding standalone `[[test]]` targets.

## CSS

- **Author plain CSS split across two layers.** Put base layout, geometry, and variant classes in `crates/ariadyne-ui/styles/<name>.base.css` (emitted into `@layer ariadyne-base`, below host `@layer utilities`), and interactive state, theme, and transition rules in `crates/ariadyne-ui/styles/<name>.css` (emitted into `@layer cojeev-states`, above `@layer utilities`). Register `<name>` in `styles/order.txt` and `TIER_STEMS` in `tools/css.py`.
- Use the tokens in `styles/tokens.css`. No raw colours, font sizes or weights.
- **Layer overrides without `!important`:** `<name>.base.css` loads in `@layer ariadyne-base`, which comes *before* host `@layer utilities` and `<name>.css` in `@layer cojeev-states`. Put interactive state overrides in `<name>.css` with normal specificity rather than adding `!important` in `.base.css`, so unlayered application CSS retains top precedence.
- **Flow layer precedence:** normal declarations in `@layer cojeev-flow` override `@layer cojeev-states` regardless of selector specificity. Prefer existing flow custom properties (`--glide-bg`, `--glide-fg`, `--glide-hover-bg`, `--rail-*`) and preserve persistent selection paint (such as `[data-state="checked"]`) when styling `[data-glide-active]` items.
- **Morph layer paint handover:** `@layer cojeev-morph` loads after `@layer cojeev-states` and `@layer cojeev-flow`. `morph.rs` sets `data-morph-painted="true"` on hosts whose mounted `svg.v-morph` owns painted fill (honoring `preserves_css_paint` and clearing it during `suspend_morph` / `prepare_repaint`), so `styles/morph.css` clears host `background` and `box-shadow` in one place instead of per-component `:has(> svg.v-morph)` specificity hacks.
- **D6 overlay foreground inheritance:** top-layer `[popover="manual"]` content keeps its DOM ancestry, so surfaces painted with `--popover` must explicitly set `color: var(--popover-foreground)` (or the surface's matching foreground token) rather than inheriting muted ancestor text colors.
- **App-owned shells vs. component `appearance` presets:** when an application stylesheet owns a chrome container's surface (such as the docs shell's `#docs-navigation`), pass `data-morph="none"` and omit component `appearance` presets (like `SidebarAppearance::Folio`) so preset SVG frames, pseudo-element washes, and hover/active rules do not collide with the app CSS.
- **Feature-tier CSS exclusion:** `AriadyneStyles` emits only the stylesheets for enabled crate features (for example `apps/docs` omits `webgl` and therefore `ariadyne-webgl.css`). Do not rely on higher-tier component classes unless their token-driven rules are mirrored in the app stylesheet or promoted to an enabled tier.
- **Desktop table-header density vs. touch targets:** interactive controls inside `[data-slot="table-head"]` must keep desktop headers at `--table-head` (`44px` Standard, `36px` Compact) while expanding to `>= 44×44` under `@media (pointer: coarse)` (for example, Batch 5's `BulkSelectAllCheckbox` uses `min-block-size: 32px; padding-block: 0; vertical-align: middle` on fine pointers and `var(--hit-min, 44px)` on coarse pointers).
- **Container queries inside flex stages:** components or showcase roots that declare `container-type: inline-size` inside a flex parent (such as `.docs-preview-stage`) have zero intrinsic inline size and collapse narrow unless they also declare `width: 100%`. `tools/css.py --check` (`check_inline_size_containers()`) mechanically checks inline-size container rules (including inside `@scope` and group at-rules) for explicit `width`/`inline-size`/`flex`/`flex-basis` declarations, with `CONTAINER_INLINE_SIZE_EXEMPT` reserved for intentional grid/positioned children.
- Run `just css` after any change and commit the bundle with it.

## Reactivity

- Call hooks unconditionally, before any early return (enforced by `tests/hook_order.rs`).
- Read a signal in the smallest scope that needs it. Use `peek()` in event handlers that only need the current value.
- Derive with `use_memo`. An effect that only sets another signal is a memo in disguise.
- Never hold a `read()` or `write()` guard across an `.await`.
- Create callbacks with `use_callback`, not inside the render body.
- In Dioxus 0.7 `rsx!`, do not place `let` bindings directly inside `if` branches (hoist them above `rsx!`). Inside `Fn` closures such as `use_loop`, copy a `CopyValue` handle into a local `let mut slot = val;` before mutating it. Placing `key:` on a non-first sibling inside a `for` loop triggers `-D deprecated`; wrap sibling nodes in `div { key: ..., style: "display:contents" }`.
- Keep hidden helper spans inside `display: contents` children of flex containers positioned out of flow (`VISUALLY_HIDDEN_STYLE` / `position: absolute`) so they do not shift siblings by the flex `gap`. Write animated viewport `ResizeObserver` dimensions directly to DOM CSS custom properties instead of a reactive `Signal`, and track exiting panels synchronously (`CopyValue` + tick) to avoid destroy-then-remount thrash.
- Gate opt-in Cargo feature stylesheets in `AriadyneStyles` (and minimal-consumer `rsx!`) with compile-time `#[cfg(...)]` arms rather than runtime `if cfg!(feature = ...)` inside `rsx!`, so disabled opt-in features do not emit dynamic slot overhead in minimal Wasm bundles.

## Motion and browser code

- **Pure first.** Maths lives in functions that take numbers and return numbers. They compile natively and carry the tests.
- **Browser code lives in `src/motion/browser`**, behind a hook that does nothing elsewhere. `web-sys` compiles natively but panics when called, so check `BROWSER` in the hook. Server rendering then shows the resting state.
- **Start from the element.** `use_behaviour(|el| ..)` gives an `onmounted` handler and keeps what the closure returns until the component is gone.
- **Call back into Dioxus through a `Callback`.** A listener or timer of our own runs outside the runtime, where signals cannot be written.
- **Read pointer positions with `dom::position`.** `web-sys` cuts `clientX` to an integer and browsers do not.
- **Attach drag listeners synchronously in `onpointerdown`.** Pointer-drag and range-selection controls (such as `EditableDataGrid` and `WorkflowEditor`) must register window `pointermove`/`pointerup`/`pointercancel` `dom::listen` guards synchronously inside `onpointerdown` (keeping cleanup in `use_effect` and `use_drop`) so fast clicks never race async `use_effect` setup, and must guard `pointerenter` drag extensions with `(pe.buttons() & 1) != 0` against synthetic events triggered by layout shifts.
- **Own what you start.** Listeners, observers, timers and frames are held by a guard that releases them on drop. No `Closure::forget`. For `document.fonts.ready`, use `dom::on_fonts_ready` or `dom::on_fonts_ready_guard` instead of per-mount `Closure`s.
- **One frame loop.** Register with it and stop when settled. Animated values go straight to the DOM; writing a signal every frame re-renders every frame.
- **Reduced motion, Motion Off and hidden tabs** end in the final state at once. Nothing loops offscreen.
- Keep upstream's constants and order of floating-point operations, so its test values still hold.
- **Canvas 2D parity:** hoisting invariant `set_stroke_style_str` / `set_fill_style_str` calls out of loops is 0-pixel safe, but do not batch overlapping semi-transparent strokes (`global_alpha < 1`) or overlapping filled arcs into a single `begin_path()`/`stroke()`/`fill()` call — Canvas 2D composites a single path once instead of accumulating per-primitive overlap and anti-aliasing pixels.
- **Concrete `web_sys::*Event` downcasts:** in Dioxus 0.7.10 (`dioxus-web/src/events/mod.rs`), `Event::data().downcast::<T>()` requires the exact concrete `web_sys` subtype (enforced by `tests/event_downcast.rs`). Only `CancelEvent`, `ClipboardEvent`, `FormEvent`, `ImageEvent`, `MediaEvent`, `ScrollEvent`, `SelectionEvent`, and `ToggleEvent` wrap `web_sys::Event`; typed events such as `MouseEvent`, `KeyboardEvent`, `PointerEvent`, `FocusEvent`, and `CompositionEvent` (and their `Event<*Data>` forms) must downcast to their matching concrete `web_sys` type or `downcast` always returns `None`.
- **Re-entrant `.click()` guard:** when programmatically calling `.click()` on a hidden input inside a Dioxus `onclick` handler, attach a native `dom::listen(el, "click", |ev: web_sys::Event| ev.stop_propagation())` guard (stored in a drop-safe `CopyValue<Option<dom::Listener>>`) so the synthetic click does not bubble back into the Dioxus handler and trigger a re-entrant `RefCell` borrow panic in Dioxus 0.7.10.
- **No runtime `<style>` tags in components:** never render `<style>` elements inside Dioxus components (even small Radix-parity rules like scrollbar hiding). Inserting or removing a `<style>` node invalidates all stylesheets across the document (~6,600+ rules) and triggers ~85–250ms synchronous style recalculations on the next `getComputedStyle`; put static rules in `styles/*.css` or `styles/*.base.css`.
- **Pool document-level observers and listeners:** never register per-component ancestor `MutationObserver` chains, per-component `IntersectionObserver`s, per-component `matchMedia` listeners, or idle `window` listeners on controls that can mount hundreds of times (cards, icons, nav items, menu rows). Use the shared hubs (`dom::Visibility`, `dom::AncestorWatch`, `use_preferences`, and `morph`'s `Environment`) and read root duration CSS tokens through `store::root_token_ms`.
- **Morph paint sampling and CSS Color 4:** before calling `getComputedStyle(el)` to sample morph fill/stroke colors (`attach`, `flush_rebuilds`, `prepare_repaint`), freeze `transition-property: none !important` (skipping layout-animated rails such as sidebars) so mid-transition colors are never captured, and treat CSS Color 4 zero-alpha serializations (`oklab(... / 0)`, `oklch(... / 0)`, `color(... / 0)`) as transparent via the shared `crate::motion::parse_css_alpha` helper reused by `theme_transition.rs` and `morph.rs::clear()`.
- `document::eval` is for one-off calls only.

## Accessibility

- Every interactive component works by keyboard, following the matching [ARIA pattern](https://www.w3.org/WAI/ARIA/apg/patterns/). Overlays return focus to their trigger.
- Decorative SVG is `aria-hidden` and takes no pointer events.
- Keep upstream's 44px minimum target and its focus ring.

## Rust

- No `unwrap` or `expect` outside tests. A missing browser feature degrades to the still state. Note that `clippy.toml` (`allow-unwrap-in-tests = true`, `allow-expect-in-tests = true`) exempts `#[test]` functions and `#[cfg(test)]` modules, not non-`#[test]` helper functions in `tests/tiers/**/*.rs`; avoid `.unwrap()`/`.expect()` in integration-test helpers so `just check` passes `-D clippy::unwrap-used`.
- No `unsafe`.
- Take `&str` and `&[T]` in helpers. Clone at the boundary, not inside loops.
- Keep generics out of large components. Each instantiation adds wasm.
- Add a dependency only when it replaces substantial code, and say why in the commit.
- Comments explain why. Do not restate the code or mention the React version.
- Helpers in `core` called only from `#[cfg(target_arch = "wasm32")]` paths (such as `dom::on_fonts_ready_guard`) need `#[cfg_attr(not(any(target_arch = "wasm32", feature = "effects")), allow(dead_code))]` so both native and `wasm32` `--no-default-features --features core` builds pass `-D warnings`.

## Tests

| What | Where |
| --- | --- |
| Pure logic | `#[cfg(test)]` in its module |
| Markup contract: roles, ARIA, state, caller overrides | `tests/tiers/<tier>/<name>.rs` registered in `tests/tier_<tier>.rs` with `use crate::common::*;` (`common::render`). Keep `tests/hook_order.rs`, `tests/event_downcast.rs`, `tests/public_api_surface.rs`, and `tests/doc_snippets.rs` standalone |
| Look & computed styles, in both themes | `just inspect <route> --mode=dark` / `just dev <name>` / `just smoke <selector...>` |
| Pointer, keyboard, focus, motion, hydration | Focused smoke scenarios in `tools/smoke/scenarios.mjs`, Playwright suites in `tools/perf/test/`, and `just dev <name> --smoke` |

Test behaviour a user or caller would notice. Skip tests of derived traits, constants or the exact full HTML string. When you port an upstream test, keep its expected values; a failing value means the port is wrong. For browser motion regressions, verify CSS transition creation, midpoint interpolation, and final geometry with `getAnimations()` pause/seek rather than frame-count polling, and await observable settlement before checking idle stillness.

## Authoring New Components & Docs Pages (Dogfooding Checklist)

Use this checklist whenever creating or refreshing a library component, block, opt-in crate, or docs/studio page so new surfaces stay cohesive with Ariadyne's warm editorial craft:

- **Visual identity & surface hierarchy:** Build figure-ground separation with `--v-canvas` for recessed grounds (pages, demo stages, studio canvases), `--v-paper` for elevated foreground surfaces (cards, inputs, popovers, tables, graph nodes), and `--v-beige` / `--v-beige-2` for recessed wells and subtle fills. Never sit `--v-paper` examples on near-`--v-paper` backgrounds; pair recessed `--v-canvas` mats with a subtle `PatternBackground` (`Dots`, `Contours`, `Grid`, `Pebbles`) so controls pop in both Light and Dark modes. Prefer pigment washes (`--v-pink-soft`, `--v-blue-soft`, `--v-yellow-soft`, `--v-olive-soft`) and `SignatureShape` / `ShapeArtwork` over generic gray boxes. Use tokens from `styles/tokens.css` exclusively (no raw hex/rgba colors or arbitrary font/radius literals).
- **Dogfood Ariadyne components:** Never render raw `<button>`, `<input>`, `<select>`, `<textarea>`, hand-rolled `<svg>` icons, or Unicode UI glyphs (`×`, `▾`, `→`, `▲`) where Ariadyne primitives fit (`Button`, `IconButton`, `HoldButton`, `Toolbar`, `ButtonGroup`, `ToggleGroup`, `Input`, `Textarea`, `Select`, `NativeSelect`, `Slider`, `Switch`, `Checkbox`, `RadioGroup`, `ColorField`, `ColorSwatchPicker`, `Card`, `Tabs`, `Sidebar`, `ActionDock`, `Breadcrumb`, `ReadingTrail`, `CodeBlock`, `CopyButton`, `Alert`, `Badge`, `EmptyState`, `AnimatedIcon`, `Icon`). Only root primitives emit native form controls, wiring attribute forwarding and motion contracts.
- **Motion, morph & choreography:** Attach `use_morph(MorphCategory::*)` on interactive elements and register their `.v-*` class selectors in `crates/ariadyne-foundation/src/motion/browser/category.rs` (`members`, `FILLED`, `STROKED`) while respecting ancestor `[data-morph="none"]`. Use `use_flow_group` on grouped switchers/nav/tabs/toolbars, `use_flow_press` on tactile controls and draggable nodes, and `MotionPresence` / `use_flow_presence` / `use_disclosure_height` on conditional panels. Check `use_choreography().quiet` in JS motion, guard CSS animations/transitions with `@media (prefers-reduced-motion: reduce)` and `[data-motion="off"]` / `[data-flow="off"]`, and pause infinite decorative animations under `:root.-doc-hidden` and offscreen `dom::Visibility`.
- **CSS & Dioxus performance hygiene:** Use `.v-<component>` class prefixes (never bespoke prefixes like `.wf-ed-*`), split `<stem>.base.css` (`@layer ariadyne-base`) and `<stem>.css` (`@layer cojeev-states`), register stems in `styles/order.txt` and `TIER_STEMS` in `tools/css.py`, and run `just css` (never hand-edit generated bundles). Prefer composited properties over `transition: all` or layout-reflow transitions; avoid document-wide `*`, root `:has()`, and `:not(... *)`. Avoid render-body `Signal` mutations; use `set_if_changed` / `try_set_if_changed`, pooled observers (`dom::Resizes`, `dom::Visibility`, `dom::ThemeObserver`, `dom::AncestorWatch`), `use_memo` for expensive derivations, and stable IDs as `key:` in dynamic loops.
- **Docs layout, sidebar IA & visual sign-off:** Keep every guide, workspace, studio, and reference route inside `#[layout(DocsLayout)]` (only `/` Landing stays standalone). Use `data-docs-width="wide"` on studio/workspace routes (`/workflows`, `/workflow-editor`, `/theme-studio`, `/recipes`) and reading measure + `ReadingTrail` on prose guides (`/getting-started`, `/hooks`, `/docs/:name`). Keep the sidebar organized into **Guide**, **Studios & Workspaces**, and **Library** (with collapsible categories), update `apps/docs/src/inventory.rs` / `tests.rs` and `public_api_surface.rs` when adding exports, and visually inspect rendered screenshots in **both Light and Dark modes** via `just inspect` or `tools/browser.mjs` before finishing.
