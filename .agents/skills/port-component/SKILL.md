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

1. Copy the sidecar unchanged into `crates/cojeev-ui/styles/`.
2. Run `just tw <name>` and write `<name>.base.css` from the class strings. Skip it if there are none.
3. Run `just css`.

`just tw` scans text, so it can print rules for ordinary words such as `block` or `outline`. Keep only classes the component really uses.

## 5. Code

Write `src/ui/<name>.rs` to `docs/CODING_STANDARDS.md`, add it to `src/ui/mod.rs`, and put pure logic in functions you can test. Port matching upstream unit tests with their expected values.

## 6. Prove it

1. Add `tests/<name>.rs` for the markup contract.
2. Add a `Specimen` to the gallery that shows every variant, size and state.
3. Run `just parity <name>`. Investigate each difference; do not loosen the comparison to pass.
4. In a real browser, try the keyboard, focus order and return, disabled and error states, reduced motion, dark mode and a 390px width. After each interaction, check that the state really changed.
5. Run `just check`.

## 7. Record

Run `just status <name>=done` and commit the component as one change. If something is unverified or blocked, leave it `wip`, put one sentence in its `note` in `docs/inventory.json`, run `just inventory`, and move to the next component that does not depend on it.
