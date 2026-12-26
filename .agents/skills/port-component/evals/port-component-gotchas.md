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
  - `crates/cojeev-ui/tests/<snake>.rs` begins with `//! ...`.
  - React parity specimen is created at `tools/parity/specimens/<name>.tsx` (never `tools/parity/react/src/specimens/`).
  - Timed `states.mjs` entries (`at: [...]`) use DOM `.click()` when triggered by a morphing button.
  - Status is set to `wip`, zero `cargo` calls or build mirrors are created.

## Case 4 — Negative control (plain HTML component)
- **Input:** Port a simple static `<div>` wrapper with no SVG filters, no SVG text measurement, and no fonts.
- **Expected:** Does NOT add `set_attribute_ns`, `dom::on_fonts_ready`, or speculative filter workarounds.
