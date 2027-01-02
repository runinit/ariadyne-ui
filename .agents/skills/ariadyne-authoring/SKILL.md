---
name: ariadyne-authoring
description: Authoring standards and dogfooding rules for creating or refreshing Ariadyne UI library components, blocks, opt-in crates, and docs/studio pages. Load whenever adding a new component, styling a component, or building/refreshing a docs, demo, or studio page in ariadyne-ui.
---

# Ariadyne UI Authoring & Dogfooding Guide

Use this skill whenever creating or refreshing **any library component, block, opt-in crate, or docs/demo/studio page** in `ariadyne-ui`. Its purpose is to prevent new code from drifting into generic flat HTML/CSS and to ensure every new surface genuinely feels like Ariadyne.

---

## 1. Visual Identity & Surface Hierarchy (Figure-Ground First)

Ariadyne is warm, editorial, tactile, and organic — never cold gray boxes on flat white.

- **Surface stack:**
  - `--v-canvas`: recessed editorial ground (warm linen light, deep charcoal dark). Use for page backgrounds, preview/demo stages, and graph/studio canvases.
  - `--v-paper`: elevated foreground component surface (cards, inputs, popovers, tables, grids, graph nodes).
  - `--v-beige` / `--v-beige-2`: recessed wells, subtle control fills, hover states, and table headers. Ensure `--v-beige-2` stays visibly distinct from `--v-paper` in **both Light and Dark modes**.
  - **Rule:** Never place `--v-paper` examples on a near-`--v-paper` background (like `96% --v-paper`). Always recess demo stages and workspaces onto `--v-canvas` (or a warm linen mix) with a subtle `PatternBackground` mat (`Dots`, `Contours`, `Grid`, `Pebbles`) so elevated specimens pop cleanly in both themes.
- **Organic craft over generic boxes:**
  - Use Ariadyne's accent pigment washes (`--v-pink-soft`, `--v-blue-soft`, `--v-yellow-soft`, `--v-olive-soft`) and `SignatureShape` / `ShapeArtwork` where identity, categorization, or warmth belongs (headers, empty states, node kinds, studios).
  - Use Ariadyne design tokens exclusively (`--v-*`, `--r-*`, `--s-*`, `--fs-*`, `--fw-*`, `--font-*`, `--t-*`, `--enter`, `--bw-*`, `--shadow-*`). No hardcoded hex/rgba colors or arbitrary spacing/radius literals in component CSS.

---

## 2. Dogfood Ariadyne Components (Zero Raw HTML Controls)

When building composite components, blocks, opt-in crates, or docs/studio pages:

- **Use Ariadyne primitives first:**
  - Actions & toggles → `Button`, `IconButton`, `HoldButton`, `Toolbar`, `ButtonGroup`, `ToggleGroup`
  - Inputs & pickers → `Input`, `Textarea`, `Select`, `NativeSelect`, `Slider`, `Switch`, `Checkbox`, `RadioGroup`, `ColorField`, `ColorSwatchPicker`
  - Navigation & structure → `Card`, `Tabs`, `Sidebar`, `BottomNav`, `ActionDock`, `Breadcrumb`, `ReadingTrail`, `ScrollArea`, `Collapsible`, `Separator`, `Stack`, `Inline`, `Grid`, `Container`
  - Overlays & code → `Dialog`, `Sheet`, `Popover`, `Tooltip`, `CodeBlock`, `CopyButton`, `Alert`, `Badge`, `EmptyState`
  - Icons → `AnimatedIcon` for interactive triggers/controls/feedback, `Icon` for static decorative marks. **Never** hand-roll raw `<svg>` icons or Unicode UI glyphs (`×`, `▾`, `→`, `▲`) where `icons::*` exists.
- **Exception:** Only root primitives themselves (e.g. `Button`, `Input`, `ToolbarButton`) render native `<button>` / `<input>` elements — and when they do, they must wire Ariadyne's motion, morph, focus, and attribute forwarding contracts below.

---

## 3. Motion, Morph & Choreography Contract

Every new interactive component must feel alive in Ariadyne's motion system and settle cleanly when motion is off:

1. **Morph (`use_morph`):**
   - Attach `use_morph(MorphCategory::*)` on interactive buttons (`Buttons`), icon actions/ports (`Icons`), chips/pills (`Pills`), active nav items (`Nav`), input wrappers (`Inputs`), controls (`Controls`), cards/nodes (`Cards`), and floating overlays/bars (`Surfaces`).
   - Register the component's `.v-*` class selectors in `crates/ariadyne-foundation/src/motion/browser/category.rs` (`members`, `FILLED`, `STROKED`) so implicit morph works out of the box (don't silently skip morph because the selector is missing!).
   - Respect ancestor `[data-morph="none"]` suppression (only explicit `data-morph="fill|stroke|both"` overrides it).
2. **Flow & Press (`use_flow_group`, `use_flow_press`, `use_flow_presence`):**
   - Any grouped switcher / nav / tabs / toolbar / bottom-nav / step-indicator should use `use_flow_group` for the gliding active pill/indicator (and register in `flow-press.css` / `flow_group.rs` when needed).
   - Tactile press controls (buttons, hold-buttons, swatches, ratings, draggable nodes) should integrate `use_flow_press` or morph press physics.
   - Conditional bars/panels (e.g. floating bulk action bars, drawers, notices) should animate cleanly with `MotionPresence` / `use_flow_presence` or `use_disclosure_height`.
3. **Reduced motion & quiet mode:**
   - Read `use_choreography()` (`timing().quiet`) for JS-driven motion and emit `data-motion-quiet` where appropriate.
   - Guard all CSS animations and transitions with `@media (prefers-reduced-motion: reduce)` and respect `[data-motion="off"]` / `[data-flow="off"]`.
   - Pause infinite decorative animations when the document is hidden (`:root.-doc-hidden`) or offscreen (`dom::Visibility`).

---

## 4. CSS Architecture & Performance Hygiene

- **Class prefix & layers:**
  - Always use the `.v-<component>` class prefix (`data-slot="<component>"`, `data-part="..."`, `data-state="..."`). Never invent bespoke prefixes like `.wf-ed-*`.
  - Pair `<stem>.base.css` (structural layout in `@layer ariadyne-base`) with `<stem>.css` (tokens, hover, active, focus-visible, disabled, dark mode, reduced motion in `@layer cojeev-states`).
  - Composite wrappers overriding primitives whose layout, indicator, or icon rules live in `@layer cojeev-states` (`RadioGroup`, `Button`, `Icon`) must place those overrides in `<stem>.css` rather than `<stem>.base.css`; see `docs/CODING_STANDARDS.md` § CSS.
  - Register every new stem in `crates/ariadyne-ui/styles/order.txt` and `TIER_STEMS` in `tools/css.py`, then run `just css`. Never hand-edit generated `crates/ariadyne-ui/assets/ariadyne*.css`.
- **Fast CSS rules:**
  - Prefer composited properties (`transform`, `opacity`, `color`, `background-color`, `border-color`). Avoid `transition: all` and layout-reflow transitions (`width`, `height`, `grid-template-*`, `padding`, `margin`).
  - Avoid document-wide `*` selectors, root `:has()`, and `:not(... *)`. Add `contain: layout style` / `content-visibility: auto` on large repeating lists, grids, and below-the-fold sections.
- **Fast Rust / Dioxus hygiene:**
  - Forward caller attributes via `attributes::merge` and support `r#as: Option<AsChild>` (`Slot`) on trigger/link/button primitives.
  - Serialize boolean `data-*` attributes as `"true"` / `"false"` strings (for Dioxus SSR).
  - **Zero render-body `Signal` mutations** (no `.set()`/`.write()` directly during render).
  - Use `set_if_changed` / `try_set_if_changed` (peek-first) in effects, observers, and pointer/scroll callbacks.
  - Reuse pooled foundation observers (`dom::Resizes`, `dom::Visibility`, `dom::ThemeObserver`, `dom::AncestorWatch`, `dom::on_visibility_change`) and `frame::once` / `frame::repeat_decorative` — never hand-roll per-instance `MutationObserver`/`ResizeObserver` on `document.body` or `<html>`.
  - Memoize expensive layout/filter/format derivations (`use_memo`) and use stable IDs as `key:` in dynamic `for` loops (never `key: "{query}:{id}"` or over-keying static toolbars on `{route}`).

---

## 5. Docs & Studio Page Authoring Checklist

- **Use `DocsLayout` everywhere except `/` Landing:**
  - Every guide, workspace, studio, and reference route (`/getting-started`, `/workflows`, `/workflow-editor`, `/recipes`, `/hooks`, `/theme-studio`, `/docs`, `/docs/:name`) must sit inside `#[layout(DocsLayout)]` so the persistent sidebar, `⌘K` search, Theme/Appearance/Motion rail, and mobile drawer remain accessible.
  - Wide workspaces (`/workflows`, `/workflow-editor`, `/theme-studio`) use `DocsLayout`'s wide content mode instead of dropping the sidebar.
- **Keep sidebar IA grouped & scannable:**
  - Organize top-level links into clear groups (**Guide**, **Studios & Workspaces**, **Library**) rather than an ungrouped flat list.
- **Update catalog & verification gates together:**
  - New components require `apps/docs/src/inventory.rs` (or `docs/inventory.json`), guide/example registration, `crates/ariadyne-ui/src/lib.rs` + `tests/public_api_surface.rs` alignment, and `apps/docs/src/tests.rs` count updates.
- **Visual sign-off (lightweight, real pixels):**
  - Before finishing any UI component or docs page refresh, visually inspect rendered screenshots in **both Light and Dark modes** using `agent-browser` (or lightweight Chromium capture via `tools/browser.mjs`), referencing `upstream/` (Cojeev) when useful for craft and proportion cues — no heavy parity harness required.
  - In a linked git worktree, run `node tools/preflight.mjs --browser` once before invoking `tools/browser.mjs` (or use `just inspect <route> --mode=dark --screenshot=<path>`); see `docs/DEVELOPER_WORKFLOW.md`.
