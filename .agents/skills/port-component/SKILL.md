---
name: port-component
description: Port one component from the pinned cojeev-ui React source to Dioxus in this repository. Use whenever asked to port, add, finish or fix a component listed in docs/INVENTORY.md, or to continue the port.
---

# Port a component

Work on one component at a time, from reading to commit.

## 1. Choose

Take the lowest-wave `todo` in the current phase of `docs/INVENTORY.md`. Everything in its "Depends on" column must be `done`. Run `just status <name>=wip`.

## 2. Read upstream

In `upstream/`:

- `registry/cojeev/ui/<name>.tsx` and `registry/cojeev/styles/<name>.css`
- each file under `support` for this component in `docs/inventory.json`
- its entry in `data/component-guides.json`: usage and accessibility promises
- its example in `components/examples/` (find it through `manifest.ts`)
- tests that mention it: `grep -l <name> tests/*`

Write down for yourself: the exports, the props with defaults, the variants, the states and what triggers them, the keyboard behaviour, and what moves.

## 3. Check the primitive

If the inventory names one, read it in `~/.cargo/git/checkouts/components-*/8db95e8/primitives/src/`. Compare its elements, `data-*` values, keyboard handling and focus with what the upstream CSS and guide expect. Wrap it and add what is missing.

## 4. Styles

1. Copy the sidecar unchanged into `crates/ariadyne-ui/styles/`.
2. Run `just tw <name>` and write `<name>.base.css` from the class strings. Skip it if there are none.
3. Run `just css`.

`just tw` scans text, so it can print rules for ordinary words such as `block` or `outline`. Keep only classes the component really uses.

## 5. Code

Write `src/ui/<name>.rs` to `docs/CODING_STANDARDS.md`, add it to `src/ui/mod.rs`, and put pure logic in functions you can test. Port matching upstream unit tests with their expected values.

## 6. Prove it

1. Add `tests/<name>.rs` with a crate-level `//!` doc comment for the markup contract.
2. Add a gallery specimen at `apps/gallery/src/specimens/<snake>.rs` (and register it in `apps/gallery/src/specimens/mod.rs`) showing every variant, size and state.
3. Add a React parity specimen at `tools/parity/specimens/<name>.tsx` (auto-discovered; there is no `tools/parity/react/` directory) and states in `tools/parity/states.mjs`.
   - For timed states (`at: [...]`), trigger via `page.evaluate(() => document.querySelector("#id").click())` when a button click would otherwise mix button-morph frames into the component sample.
4. Run `just parity <name>` (or batch `just parity <a b c...>` to build once). Investigate each difference; do not loosen the comparison to pass.
5. In a real browser (for ad-hoc Playwright scripts, import `launchBrowser` and `serveDir` from `tools/browser.mjs`), try keyboard, focus order and return, disabled and error states, reduced motion, dark mode (including square-corner overrides on composite inputs), 390px coarse-pointer touch (`hasTouch: true, isMobile: true`, checking tapped/engaged label alignment), **mid-flight transition frames** (catching opaque z-index occlusion or premature contrast flips), **stationary idle `0 RAF`** after mount settle (motion ON, no user input) for event-driven overlays/effects, and **non-blank live canvas pixels** (not only `paused` parity) for Canvas 2D / WebGL components.
6. Run `just check`.

### Dioxus 0.7 & SVG checklist

- Quote SVG `in` attributes (`"in": "SourceGraphic"`, never `_in:`, which Dioxus emits literally).
- Set SVG `xml:space="preserve"` with the XML namespace (`set_attribute_ns(Some("http://www.w3.org/XML/1998/namespace"), "xml:space", "preserve")`) before measuring SVG text lengths; keep `"xml:space": "preserve"` in RSX only if SSR asserts it.
- Keep trailing spaces after inline words in separate text nodes (`"{word}" if more { " " }`) so Chromium advance rounding matches JSX.
- Start `tests/<name>.rs` with `//! ...` so native Clippy `missing_docs` passes.
- Sync plain component props into signals when read inside `use_effect` / `use_memo` so prop changes re-run effects.
- Use `dom::on_fonts_ready` / `dom::on_fonts_ready_guard` instead of per-mount `document.fonts.ready` closures.
- Downcast typed Dioxus events (`MouseEvent`, `KeyboardEvent`, `PointerEvent`, `FocusEvent`, `CompositionEvent`, etc., and their `Event<*Data>` forms) to their exact concrete `web_sys` subtype — never `web_sys::Event` (enforced by `tests/event_downcast.rs`; only `Cancel`/`Clipboard`/`Form`/`Image`/`Media`/`Scroll`/`Selection`/`Toggle` wrap `web_sys::Event`).
- Spread `..slot.attributes` only on native HTML elements (`button { ..slot.attributes }`), never on Dioxus components (`Button { ..slot.attributes }` fails with `E0609`, and custom `"data-*"` attributes cannot be mixed into a component spread). Use `attributes::merge` so optional `class: Option<&str>` = `None` never erases a component's base class.

### Write-only + batched QA mode

When running parallel component authors on a wave, authors write code, CSS, tests and specimens, run only non-compiling checks (`just status <name>=wip`, `python3 tools/css.py && python3 tools/css.py --check`, `python3 tools/inventory.py --check`, `node --check tools/parity/states.mjs`, `cargo fmt --check`), and skip `cargo` and Btrfs build mirrors. After `just integrate <sha>...`, the coordinator runs one warm compile/clippy/test sweep in a short Btrfs mirror, and one batched QA pass runs `just check`, `just parity <a b c...>`, and a shared Chromium script before promoting passing components to `done`.

## 7. Record

Run `just status <name>=done` and commit the component as one change. If something is unverified or blocked, leave it `wip`, put one sentence in its `note` in `docs/inventory.json`, run `just inventory`, and move to the next component that does not depend on it.
