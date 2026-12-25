# Coding standards

`just check` enforces formatting, lints, tests and generated files. This page covers what it cannot. `src/ui/separator.rs`, `styles/separator.base.css` and `tests/separator.rs` are the worked example.

## Component API

- **Same names as upstream.** `accordion.tsx` becomes `src/ui/accordion.rs` and exports the same component names. The inventory lists them.
- **One way to say a thing.** Where upstream has two props for one choice (`variant="v"` and `orientation="vertical"`), keep the clearer one. List dropped or renamed props in the module doc comment.
- **Variants are enums** with a `#[default]`, named `<Component><Axis>`. Match to upstream's modifier class (`-sm`, `-accent`). Never build a class name from a string.
- **Forward everything.** Take `#[props(extends = GlobalAttributes, extends = <tag>)] attributes: Vec<Attribute>` and spread `merge_attributes(vec![base, attributes])` on the root. It joins `class` and lets the caller's value win for the rest.
- **State is controlled or uncontrolled** through `dioxus_primitives::use_controlled`: `value`, `default_value`, `on_value_change`.
- **Props that change over time are `ReadSignal<T>`**, so a change does not re-render the parent. Fixed configuration is a plain value.
- **Every public item has a doc comment** that says what it is for, not what its type is.

## Markup

- Keep upstream's `data-slot`, `data-part`, `data-state` and class names exactly. The copied CSS selects on them.
- Boolean `data-*` attributes take a Rust `bool`. Dioxus writes `data-disabled="false"` where React omits it, so the CSS bundle rewrites bare `[data-disabled]` to `[data-disabled="true"]`. If you need another such attribute, add it to `BOOLEAN` in `tools/css.py`.
- Attributes that must disappear take an `Option`: `aria_orientation: (!decorative).then_some("vertical")`.
- Check what primitives emit before relying on it. Its `data-state` values and element structure do not always match Radix.

## CSS

- **Copy the sidecar unchanged.** `cp upstream/registry/cojeev/styles/x.css crates/cojeev-ui/styles/`. If it must differ, start it with `/* deviates: <reason> */`.
- **Write the Tailwind classes as `x.base.css`.** `just tw x` prints the CSS behind them. Put shared declarations on `.v-x`, and each variant's on `.v-x.-variant` after it. A later class wins upstream, so its declaration replaces the earlier one.
- Use the tokens in `styles/tokens.css`. No raw colours, font sizes or weights.
- Run `just css` after any change and commit the bundle with it.

## Reactivity

- Call hooks unconditionally, before any early return.
- Read a signal in the smallest scope that needs it. Use `peek()` in event handlers that only need the current value.
- Derive with `use_memo`. An effect that only sets another signal is a memo in disguise.
- Never hold a `read()` or `write()` guard across an `.await`.
- Create callbacks with `use_callback`, not inside the render body.

## Motion and browser code

- **Pure first.** Maths lives in functions that take numbers and return numbers. They compile natively and carry the tests.
- **Browser code is `#[cfg(target_arch = "wasm32")]`** in `src/motion`, behind a hook that does nothing elsewhere. Server rendering then shows the resting state.
- **Own what you start.** Listeners, observers, timers and frames are held by a guard that releases them on drop. No `Closure::forget`.
- **One frame loop.** Register with it and stop when settled. Animated values go straight to the DOM; writing a signal every frame re-renders every frame.
- **Reduced motion, Motion Off and hidden tabs** end in the final state at once. Nothing loops offscreen.
- Keep upstream's constants and order of floating-point operations, so its test values still hold.
- `document::eval` is for one-off calls only.

## Accessibility

- Every interactive component works by keyboard, following the matching [ARIA pattern](https://www.w3.org/WAI/ARIA/apg/patterns/). Overlays return focus to their trigger.
- Decorative SVG is `aria-hidden` and takes no pointer events.
- Keep upstream's 44px minimum target and its focus ring.

## Rust

- No `unwrap` or `expect` outside tests. A missing browser feature degrades to the still state.
- No `unsafe`.
- Take `&str` and `&[T]` in helpers. Clone at the boundary, not inside loops.
- Keep generics out of large components. Each instantiation adds wasm.
- Add a dependency only when it replaces substantial code, and say why in the commit.
- Comments explain why. Do not restate the code or mention the React version.

## Tests

| What | Where |
| --- | --- |
| Pure logic | `#[cfg(test)]` in its module, ported from `upstream/tests/*.test.ts` where one exists |
| Markup contract: roles, ARIA, state, caller overrides | `tests/<name>.rs` with `dioxus_ssr::render_element` |
| Look, in both themes | `just parity <name>` |
| Pointer, keyboard, focus, motion | A real browser against the gallery |

Test behaviour a user or caller would notice. Skip tests of derived traits, constants or the exact full HTML string. When you port an upstream test, keep its expected values; a failing value means the port is wrong.
