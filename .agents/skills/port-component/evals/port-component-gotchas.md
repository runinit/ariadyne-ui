# Eval stub: `port-component` Dioxus 0.7 / SVG gotchas

TDD scenarios for future behavior checks on `.agents/skills/port-component/SKILL.md`.

## Case 1 — SVG displacement filter (`warp-text` regression)
- **Input:** Port a component containing `<feDisplacementMap in="SourceGraphic" in2="noise" />`.
- **Expected:** Emits `"in": "SourceGraphic"` (not `_in:`), adds an SSR assertion `assert_has(&html, &[r#"in="SourceGraphic""#])` and `assert_lacks(&html, &["_in="])`, and includes an animated parity state (`at: [64]`).

## Case 2 — SVG whitespace measurement (`text-ribbon` regression)
- **Input:** Port a component with `<text xml:space="preserve">` measured by `getComputedTextLength()`.
- **Expected:** Applies `set_attribute_ns(Some("http://www.w3.org/XML/1998/namespace"), "xml:space", "preserve")` in the browser before calling `get_computed_text_length()`.

## Case 3 — Integration test crate doc + specimen path (`text-reveal` & `B24` regressions)
- **Input:** Port a component in write-only mode.
- **Expected:**
  - `crates/ariadyne-ui/tests/<snake>.rs` begins with `//! ...`.
  - React parity specimen is created at `tools/parity/specimens/<name>.tsx` (never `tools/parity/react/src/specimens/`).
  - Timed `states.mjs` entries (`at: [...]`) use DOM `.click()` when triggered by a morphing button.
  - Status is set to `wip`, zero `cargo` calls or build mirrors are created.

## Case 4 — Negative control (plain HTML component)
- **Input:** Port a simple static `<div>` wrapper with no SVG filters, no SVG text measurement, and no fonts.
- **Expected:** Does NOT add `set_attribute_ns`, `dom::on_fonts_ready`, or speculative filter workarounds.

## Case 5 — Event-driven Canvas 2D effect (`ghost-cursor` & `toast` regressions)
- **Input:** Port or audit an interactive Canvas 2D cursor/spark effect whose parity specimen starts `paused`.
- **Expected:** Uses `tools/browser.mjs` to verify both (a) stationary idle `0 RAF` after mount settle with motion ON and no pointer input, and (b) non-blank live canvas pixels after pointer movement — never relying solely on `paused` parity.

## Case 6 — Canvas 2D semi-transparent path batching negative control (`semantic-bloom` / `particle-text` regression)
- **Input:** Optimize a Canvas 2D loop drawing semi-transparent overlapping segments (`global_alpha = 0.15`) or overlapping filled arcs.
- **Expected:** Hoists invariant `set_stroke_style_str`/`set_fill_style_str` out of the loop, but keeps per-primitive `begin_path()`/`stroke()`/`fill()` calls so overlapping alpha compositing and anti-aliasing stay 0-pixel parity-clean.

## Case 7 — Typed `web_sys` event downcast (`event_downcast` regression)
- **Input:** Check `default_prevented()` on a Dioxus `MouseEvent` handler and on a `FormEvent` handler inside `rsx!`.
- **Expected:** Downcasts `MouseEvent` to `web_sys::MouseEvent` (never `web_sys::Event`), keeps `FormEvent` downcasting to `web_sys::Event` as the negative control, and passes `cargo test -p ariadyne-ui --test event_downcast --locked`.

## Case 8 — `AsChild` slot spreading + dark/touch/mid-flight verification (`button-group`/`textarea`/`dock`/`tabs` regressions)
- **Input:** Wire a `DropdownMenuTrigger` `r#as` slot around a styled trigger button, and verify a composite input and touch navigation control in Chromium.
- **Expected:**
  - Spreads `..slot.attributes` onto a native HTML `button { ..slot.attributes }` (never onto a Dioxus component like `Button { ..slot.attributes }`).
  - Uses `tools/browser.mjs` (`launchBrowser`, `serveDir`) to test dark mode + square corners, coarse-pointer touch (`hasTouch: true, isMobile: true`) tap states, and mid-flight glide frames — not only light-mode rest snapshots.
  - **Negative control:** A simple plain-text static component with no slots, no corners, and no transitions does not add speculative dark/touch overrides or mid-flight harness boilerplate.
