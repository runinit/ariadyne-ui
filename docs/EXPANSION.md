# ARIADYNE expansion

The first slice helps an administrator find a team, inspect its allocation and change a limit without losing a draft. Open **Resources** on `/workflows` in the docs app. Search for `ops`, open **Platform Ops** and edit the limit. Try another team, a different palette and **Compact ledger**. The editor retains a draft for each team. Reloading restores the layout only. The four teams are sample data. **Apply limit** changes state in this tab.

This work starts at `006f316a`. The [inventory](INVENTORY.md) covers the 172 TSX files under [Cojeev UI at 81f1bc03](https://github.com/luv-jeri/cojeev-ui/tree/81f1bc0331189b3d9729ed63609752332074228c/registry/cojeev/ui). The extensions here stay separate. The base [blocks](../crates/ariadyne-ui/src/blocks/mod.rs) cover login, orders, a form wizard, dashboard and virtual watchlist. The [theme resolver](../crates/ariadyne-ui/src/theme/scope.rs) already handles nested scopes, checked palettes, saved preferences and presentation axes. [Market roles](../crates/ariadyne-ui/src/theme/spec.rs) and [role-specific surfaces](../crates/ariadyne-ui/src/surface.rs) remain intact. All twelve components and both blocks use Dioxus 0.7.10 and need only the `primitives` feature. The three workflows add no network client, animation loop, dependency or global default.

## First slice

| Gap and value | Public API and example | Contract and limits |
| --- | --- | --- |
| Users need to see which text matched. `Marker` separates events and the code highlighter tokenizes source. | [`ui::SearchHighlight` and `matches_search`](../crates/ariadyne-ui/src/ui/search_highlight.rs) · gallery `?only=search-highlight` | Literal matching with ASCII case folding, exact non-ASCII characters, original text and non-overlapping `mark` elements. An empty query matches everything and marks nothing. No regex or HTML injection. |
| A storage allocation measures current usage. `Progress` models a task moving toward completion. | [`ui::Meter`](../crates/ariadyne-ui/src/ui/meter.rs) · gallery `?only=meter` | Native meter, visible label, readable value with optional units, caller attributes on the meter. Finite values clamp to the range. Invalid ranges fall back to 0–100, non-finite values to the minimum. |
| A small list needs search, an explicit current record and a stable inspector. `DataTable` covers tabular sort and pagination. `VirtualTableShell` covers large streams. | [`blocks::RecordsWorkspace` and `RecordSummary`](../crates/ariadyne-ui/src/blocks/resources.rs) | Reuses `DashboardToolbar`, `Button` and the same matcher for filtering and marking. Pass unique stable keys, a unique search ID, query and selection signals, and callbacks. The detail slot stays mounted through empty results. Clear returns focus to the search input. One tab stop per result limits this to short collections. |
| A detail panel must explain current use, remaining units, a full allocation and overage. | [`blocks::CapacityInspector`](../crates/ariadyne-ui/src/blocks/resources.rs) | Composes `Card`, `ReviewSummaryList`, `Meter` and optional editor children. Whole units only. Zero capacity has no ratio. The displayed overage retains the actual usage even though the gauge saturates. The caller owns validation and submission. |
| Applications need to remember a workspace layout while inheriting live parent changes. Existing v1 preferences persist palette, contrast, mode, density and motion. They carry no named combination with surface geometry. | [`theme::use_persisted_preset` and `PresetSelection`](../crates/ariadyne-ui/src/theme/preset_selection.rs) · [working example](../apps/docs/src/workflows/resources.rs) | Stores only a validated ID. The application resolves it to a typed `PresentationPreset` at mount. No saved CSS, raw corner geometry, query, records or drafts. Existing `ThemePreferences` literals and v1 JSON keep their shape. |

### Remembering layout

Supply a stable per-workspace name and a pure resolver. Bind `choice.preset` to `ThemeScope`, read `(choice.id)()` for the selected setting, and call `choice.select.call(Some("ledger".into()))` to persist it. Pass `None` to clear the key. The [Resources example](../apps/docs/src/workflows/resources.rs) uses `ariadyne-preset:resources` in browser local storage.

* **Inherit** clears the choice. **Compact ledger** sets compact density and square surfaces. **Quiet view** sets reduced motion and soft surfaces. All three follow the surrounding mode and palette.
* The existing order remains explicit scope prop, preset axis, local preferences, parent, default. A direct component surface override wins on that component. Unset preset axes keep following their source. A preset is local to its scope.
* SSR and the first client render inherit. After mount, unknown or malformed IDs leave inheritance in place. A stored ID must pass the theme ID grammar and the application's resolver. A rejected selection leaves the last valid choice unchanged. Blocked storage permits in-memory changes. Keys are read once per mount, with no cross-tab synchronization. Changing the resolver for an existing ID updates its meaning on the next mount.
* Use public, non-sensitive IDs. Keep the resolver and key stable for the lifetime of a mounted picker. Use different keys for independent choices. The existing `ThemeStorage` policy continues to control palette preferences independently.

## Second slice · Survey controls and brand colors

In **Feedback** on `/workflows`, pick **Saffron** or enter `#fff`. Compare the white-text check with the black lettering in the preview. Start an incomplete edit such as `#f2`, choose a rating, then change the theme or visit **Resources** and come back. The [example](../apps/docs/src/workflows/feedback.rs) keeps the text, the last valid banner color and the score independently. **Restore color** returns to a complete hex value. **Preview receipt** switches the response to read-only. Nothing is sent or saved across a reload.

This batch starts at `15ce67c7`. The existing theme engine already [parses strict sRGB hex and measures contrast](../crates/ariadyne-ui/src/theme/color.rs). It has no user-facing color editor. The [pinned color picker](https://github.com/DioxusLabs/components/blob/8db95e8d6e024f3181547100ba74724db0793780/primitives/src/color_picker.rs) uses an HSV area and channel inputs. Here a short palette and ordinary text field cover both precise and non-drag input. For star ratings and palettes, the [existing radio group](../crates/ariadyne-ui/src/ui/radio_group.rs) supplies the keyboard, focus and named form behavior. The original ARIADYNE extensions all ship at `primitives` and share the Cojeev theme tokens. No additional dependency or new app-wide theme state is needed.

| Gap | Extension and gallery selection | Contract on this base |
| --- | --- | --- |
| A reusable sample for form labels and legends | [`ColorSwatch`](../crates/ariadyne-ui/src/ui/color_swatch.rs) · `?only=color-swatch` | Pass an opaque `Rgb` and a useful name. The canonical hex is the fallback. Use `aria_hidden: "true"` next to equivalent text. |
| One choice from a small named palette | [`ColorSwatchPicker` and `SwatchOption`](../crates/ariadyne-ui/src/ui/color_swatch_picker.rs) · `?only=color-swatch-picker` | Use `SwatchOption::new(label, color)`. The first entry for a color wins. Unlisted colors leave the palette unchecked. Visible names work on touchscreens. A border marks the selection, an outline marks focus, and a line through the name marks disabled choices. An enabled selected option submits lowercase hex when named. |
| Editable color codes with an honest draft | [`ColorField`](../crates/ariadyne-ui/src/ui/color_field.rs) · `?only=color-field` | Uses `value: Controlled<String>`. Echo every string in controlled mode, including `""` (`Controlled::Value(String::new())`). Omit `value` for uncontrolled use with `default_value`. Native input attributes include `name`, `id`, `readonly` and `aria_describedby`. Only `#RGB` and `#RRGGBB` paint the preview. Empty is valid when optional. Invalid paste and partial edits remain intact on blur. |
| Explain whether a specific color pair works for text | [`ColorContrast`](../crates/ariadyne-ui/src/ui/color_contrast.rs) · `?only=color-contrast` | Measures the two supplied opaque colors. The full ratio determines `data-level` of `normal`, `large-only` or `below`. The display truncates to two decimals. Against white, `#70787c` displays 4.50 and passes for normal text. `#70787d` displays 4.49 and passes only for large text. Composite transparent layers first. |
| Quick single-question feedback and a read-only result | [`Rating`](../crates/ariadyne-ui/src/ui/rating.rs) · `?only=rating` | Whole stars 1–5. Zero is unrated. Higher values clamp to five. Uses `value: Controlled<u8>`. Omit `value` for local state or pass `0` to clear a controlled score. Read-only renders a text summary without controls. Only an enabled editable selection submits a named value. |

Both radio controls take their initial reading direction from `Direction` or `DirectionProvider`. Use Tab to enter and leave, arrows to move and select, Space to select, and Home or End for the first or last enabled choice. The controls retain the underlying `radio-group` and `radio-group-item` slots. Keep palette names distinct, meaningful and localized in application data. Star labels are in English in this batch.

The [WCAG AA text guidance](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html) requires at least 4.5 for ordinary text and 3 for large text, measured before rounding. The designer checks white against the selected background. Its visible banner switches to black whenever white falls short for ordinary text. The readout covers one pair of opaque colors. Text over images, gradients, opacity, disabled states and overall site accessibility need their own review.

## Third slice · Release review

The catalog review on 2026-12-29 compared 79 unique [Magic UI component links](https://magicui.design/docs/components) and 56 [Componentry component links](https://componentry.dev/docs/components) with the gallery and the inventory. Five gaps fit the same review task. In **Releases** on `/workflows`, review a candidate configuration, filter unchanged lines, inspect the recent build history and trace which destinations receive the release. The [example](../apps/docs/src/workflows/releases.rs) uses local fixtures. No deployment, repository connection or authentication is involved.

| Addition and gallery selector | Design precedent | Gap and scope |
| --- | --- | --- |
| [`CodeComparison`](../crates/ariadyne-ui/src/ui/code_comparison.rs) · `?only=code-comparison` | [Magic UI Code Comparison](https://magicui.design/docs/components/code-comparison) | `CodeBlock` displays a single source. Here reviewers get before and after line numbers, insertion and deletion signs, and **Changes only**. Plain text stays escaped. Matching uses up to 1 MiB for the line table, with a replacement of the changed middle for larger inputs. Counts may then exceed a minimal diff. Use short snippets. |
| [`ActivityCalendar`](../crates/ariadyne-ui/src/ui/activity_calendar.rs) · `?only=activity-calendar` | [Componentry GitHub Calendar](https://componentry.dev/docs/components/github-calendar) | The date picker handles selection. This read-only table shows up to 366 consecutive days from a `CalendarDate`, Monday first. Each count remains readable without color. Zero and a missing day are different. |
| [`CircuitBoard`](../crates/ariadyne-ui/src/ui/circuit_board.rs) · `?only=circuit-board` | [Componentry Circuit Board](https://componentry.dev/docs/components/circuit-board) and [Magic UI Animated Beam](https://magicui.design/docs/components/animated-beam) | A linear milestone path cannot express several inputs converging and branching. The diagram names the sources, hub and destinations in reading order. It supports one hop on either side of the hub. |
| [`BorderBeam`](../crates/ariadyne-ui/src/ui/border_beam.rs) · `?only=border-beam` | [Magic UI Border Beam](https://magicui.design/docs/components/border-beam) | Draw attention to an existing panel on request, once. The border leaves child state, keyboard focus and pointer input intact. |
| [`AnnotatedText`](../crates/ariadyne-ui/src/ui/annotated_text.rs) · `?only=annotated-text` | [Componentry Annotated Text](https://componentry.dev/docs/components/annotated-text) and [Magic UI Text Highlighter](https://magicui.design/docs/components/highlighter) | Author-selected inline emphasis with an underline, circle or brackets. The semantic text wraps and remains selectable. Keep `SearchHighlight` for query matches. |

For the diagram and border, change `replay_key` to a new positive integer to request one pass. A key already present at mount leaves the decoration still. Requests made while hidden, offscreen or suppressed by motion settings are consumed. The application supplies the meaningful status in text.

The shortlist excludes a second dock, terminal, marquee and circular chart. Existing components already cover those jobs. A magnifier needs a keyboard-accessible inspection task first. A dotted world map would need a vetted geographic dataset and an equivalent location list. A flight card belongs in an application until a second workflow needs the same contract.

## Research and provenance

Three separate investigations covered missing UI, composed workflows and presentation. These are behavioural references for original Rust, CSS and example data. Links to immutable repository licenses identify the codebases checked on 2026-12-29. Documentation pages are live. Their text, demo data, images, icons, styles and source files were excluded from this implementation.

| Primary reference | What informed the extensions | Repository license checked |
| --- | --- | --- |
| [Mantine Highlight](https://mantine.dev/core/highlight/) and [colour scheme storage](https://mantine.dev/theming/color-schemes/) | Mark matching text in place and give stored choices their own key. ARIADYNE limits matching to the literal rules above. | [MIT, © 2021 Vitaly Rtishchev, 9c1cdf6](https://github.com/mantinedev/mantine/blob/9c1cdf60622a27f69e591c21a511682977e32490/LICENSE) |
| [React Aria Meter](https://react-aria.adobe.com/Meter), [WAI meter pattern](https://www.w3.org/WAI/ARIA/apg/patterns/meter/) and [HTML meter](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meter) | Use a bounded scalar, accessible name and human-readable units. Prefer the browser's native semantics. | [Adobe React Spectrum, Apache-2.0, 5b5b089](https://github.com/adobe/react-spectrum/blob/5b5b089cd856dbf76a2b893fb75a588fb381838c/LICENSE) |
| [Carbon data table guidance](https://www.carbondesignsystem.com/building-blocks/core/components/data-table/guidelines) | Keep collection search visible and place actions for a selected record in context. | [Carbon, Apache-2.0, 0498705](https://github.com/carbon-design-system/carbon/blob/049870581654d0e38b3ad06c6c45bd99a9da8ede/LICENSE) |
| [shadcn/ui dashboard](https://ui.shadcn.com/blocks/dashboard) | Compose a complete workflow from smaller controls. Keep business data and callbacks in the application. | [MIT, © 2023 shadcn, 00d00f6](https://github.com/shadcn-ui/ui/blob/00d00f6a6c64c5854dcfa5be1351d9f00c57383c/LICENSE.md) |
| [Radix Themes radius](https://www.radix-ui.com/themes/docs/theme/radius) | Contextual rounding and per-component overrides support reusing ARIADYNE's surface resolver. | [MIT, © 2023 WorkOS, 1faff10](https://github.com/radix-ui/themes/blob/1faff10ac26ae17f09944d418c6949b93fc6b566/LICENSE) |
| [React Aria ColorSwatch](https://react-aria.adobe.com/ColorSwatch), [ColorSwatchPicker](https://react-aria.adobe.com/ColorSwatchPicker), [ColorField](https://react-aria.adobe.com/ColorField) and [accessible color descriptions](https://react-aria.adobe.com/blog/accessible-color-descriptions) | Separate display, selection and editing. Accept an application-supplied accessible name for a color. | [Adobe React Spectrum, Apache-2.0, 5b5b089](https://github.com/adobe/react-spectrum/blob/5b5b089cd856dbf76a2b893fb75a588fb381838c/LICENSE) |
| [Mantine ColorInput](https://mantine.dev/core/color-input/) and [Rating](https://mantine.dev/core/rating/) | Retain invalid drafts after blur. Provide read-only scores as well as editable scores. | [MIT, © 2021 Vitaly Rtishchev, 9c1cdf6](https://github.com/mantinedev/mantine/blob/9c1cdf60622a27f69e591c21a511682977e32490/LICENSE) |
| [Material UI Rating](https://mui.com/material-ui/react-rating/) and the [WAI rating radio example](https://www.w3.org/WAI/ARIA/apg/patterns/radio/examples/radio-rating/) | A short, discrete scale fits a named radio group with individual star labels and clear keyboard focus. | [Material UI, MIT, © 2014 Call-Em-All, 4d6ef82](https://github.com/mui/material-ui/blob/4d6ef82eb7c73542152e7453259b14b728e1ca1f/LICENSE) |
| [Chakra UI Rating](https://chakra-ui.com/docs/components/rating) and [Color Picker](https://chakra-ui.com/docs/components/color-picker) | Distinguish disabled input from a displayed result. Give simple presets and precise input separate controls. | [MIT, © 2019 Chakra Systems Inc., 189c419](https://github.com/chakra-ui/chakra-ui/blob/189c4191324df4536ab618e826e82f5453950de0/LICENSE) |
| [Radix Themes Radio Cards](https://www.radix-ui.com/themes/docs/components/radio-cards) | Keep a visual option's full target clickable with radio semantics. | [MIT, © 2023 WorkOS, 1faff10](https://github.com/radix-ui/themes/blob/1faff10ac26ae17f09944d418c6949b93fc6b566/LICENSE) |
| [Magic UI](https://magicui.design/docs/components) | Snippet comparisons, inline marks and finite decorative traces. | [MIT, © Magic UI, 511d13f](https://github.com/magicuidesign/magicui/blob/511d13f04d1993968c5937540c86bd3518dc41ab/LICENSE.md) |
| [Componentry](https://componentry.dev/docs/components) | Contribution heatmap, an input and output diagram, and emphasis marks. | [MIT, © 2026 Harsh Jadhav, cead26a](https://github.com/harshjdhv/componentry/blob/cead26ac70230d8be62ce1fb9177da17ebf25b35/LICENSE) |

The [pinned primitives](https://github.com/DioxusLabs/components/tree/8db95e8d6e024f3181547100ba74724db0793780/primitives/src) have no meter or literal highlighter. The [Cojeev MIT license](https://github.com/luv-jeri/cojeev-ui/blob/81f1bc0331189b3d9729ed63609752332074228c/LICENCE) credits Sanjay Kumar, 2026. The original notices remain in [NOTICES.txt](../NOTICES.txt) alongside the [project license](../LICENSE). Before adapting third-party code, pin the exact file revision, review its license, dependencies and assets separately and include every required notice. Repository licenses alone do not establish reuse rights for hosted examples.

## Verification and budgets

Run from this checkout after installing the locked tooling with `npm --prefix tools ci --ignore-scripts --no-audit --no-fund`. The short mirror avoids the asset path limit.

```sh
export ARIADYNE_MIRROR_ROOT="$HOME/.cache/cj-exp"
just mirror cargo test -p ariadyne-ui --locked --no-default-features --features primitives --lib --test meter --test search_highlight --test resources --test doc_snippets
just mirror cargo test -p ariadyne-ui --locked --no-default-features --features primitives --test color_swatch --test color_swatch_picker --test color_field --test color_contrast --test rating
just mirror cargo test -p ariadyne-ui --locked --no-default-features --features primitives --test activity_calendar --test code_comparison --test annotated_text --test border_beam --test circuit_board
just mirror just check
just mirror just docs-build-fast
DOCS_REQUIRED=1 DOCS_PUBLIC_DIR="$(tools/mirror.sh --path)/target/dx/docs/release/web/public" node --test tools/perf/test/{resources,feedback,releases}.test.mjs
just mirror dx build --package gallery --web --profile release-fast --debug-symbols false
GALLERY_PUBLIC_DIR="$(tools/mirror.sh --path)/target/dx/gallery/release/web/public" node --test tools/perf/test/{feedback,releases}.gallery.mjs
```

* [Native contracts](../crates/ariadyne-ui/tests/tiers/primitives/resources.rs) cover a second use case with licence seats, filtered and empty results, current key, overrides, zero, full and over-capacity readings, and inherited layout in server markup. The [docs route test](../apps/docs/src/tests.rs) exercises the composed workflow.
* [Chromium scenarios](../tools/perf/test/resources.test.mjs) exercise real filtering, keyboard selection, clearing, validation, applying a limit, independent drafts, reload, fallback, denied storage and live overrides. Require nonzero passes, no skips or page errors, preserved input node, value, focus and selection, no horizontal overflow at 390px and 320px, and 44px touch targets. Run axe on the visible workspace in light, dark and touch contexts. Automated checks alone cannot certify accessibility.
* [Feedback scenarios](../tools/perf/test/feedback.test.mjs) cover keyboard focus, swatch selection, native input validation, both sides of the 4.5 threshold, the form payload, controlled clear, receipt and edit, forced colors, live scope changes and 320px and 390px touch. [Isolated gallery scenarios](../tools/perf/test/feedback.gallery.mjs) exercise disabled choices, RTL navigation and native form resets. Keep the same geometry, axe and no-skip criteria for the new workflow. Check the seven components across both batches without adding idle work. Investigate any second-batch increase above 1 KiB gzip per stylesheet relative to `15ce67c7`.
* [Release review scenarios](../tools/perf/test/releases.test.mjs) check rollback diffs, keyboard filtering, heatmap counts, focus through live theme changes, touch, forced colors and axe. Require real CSS animations on demand, no decorative work at rest or after a tab change, and no replay under reduced motion or global motion off. [Gallery cases](../tools/perf/test/releases.gallery.mjs) cover an editable child during repeated traces, keyboard scrolling, wrapped marks and independent comparisons. Investigate growth above 3 KiB gzip in either stylesheet relative to the second slice.
* Keep the short-list path to one collection scan per edit and render only matching labels. No background work when idle. Investigate any increase above 1 KiB gzip in either generated stylesheet for this slice. Compare `gzip -9` on stdin against `006f316a`. Track release-fast bundle sizes separately from release or optimized Pages measurements. For larger collections use the existing virtual viewport and remeasure deep-scroll focus and row bounds before extending this API.
* These are original additions under [D17–D20](PLAN.md#decisions). Use gallery specimens and workflow assertions for them. The Cojeev parity suite has no matching source for these extensions. Server markup checks do not establish hydration.

### First slice measurements against `006f316a`

| Generated stylesheet | Base bytes | New bytes | Base gzip | New gzip | Change in gzip bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| `ariadyne.css` | 899,508 | 901,419 | 137,379 | 137,647 | +268 |
| `ariadyne-primitives.css` | 534,962 | 536,609 | 82,916 | 83,188 | +272 |

The short mirror on 2026-12-29 produced a release-fast docs host of 7,437,659 bytes (2,592,646 gzip) and embed of 9,345,427 bytes (3,217,103 gzip). These are absolute sizes for this checkout. The CLI reported a version difference between `dx` 0.7.12 and Dioxus 0.7.10. Both builds completed.

In headless Chromium 159, alternate `Ops` and `Café` in the search box. Time each input event until the first animation frame with the expected number of rows and highlights (two and one respectively). Discard the first pair and take 20 samples per viewport. The local 95th percentile was 12.9 ms at 1280×844 and 13.0 ms at 390×844 with touch emulation. These numbers measure DOM readiness for the four-team fixture. Display latency, real phone performance and larger collections need separate measurement.

The minimum-tier command passed 310 checks including 11 snippets. The workspace passed 1,303 tests with one existing ignored `Field` doctest. All seven feature tiers passed native and Wasm Clippy. The five snippet configurations passed 11, 12, 13, 14 and 16 checks. The six Resources scenarios took 12.41 s in isolation and also passed in the 59-test release regression suite with zero skips. Root docs smoke passed 40 checks. Both gallery specimens rendered at 1280, 390 and 320 CSS pixels in light and dark modes, with the expected text and readings and no horizontal overflow.

### Survey and release review measurements

These sizes use `gzip -9` on stdin. The survey at `90505295` is compared with the first slice at `15ce67c7`. Release review is compared with the survey. Increases are compressed bytes.

| Bundle | Survey bytes | Survey gzip | Survey increase | Release review bytes | Release review gzip | Release review increase |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ariadyne.css` | 905,381 | 138,280 | +633 | 916,605 | 140,596 | +2,316 |
| `ariadyne-primitives.css` | 540,571 | 83,934 | +746 | 551,143 | 85,939 | +2,005 |

With both workflows, the release-fast docs host measured 7,659,385 bytes (2,665,468 gzip) and the embed 9,338,926 bytes (3,207,159 gzip). Chromium 159 ran the six Resources, seven Feedback and six Releases cases separately in 12.51, 12.13 and 11.23 seconds. All 19 passed. Light and dark checks at 1280, 768, 390 and 320 CSS pixels found no horizontal page overflow. The 320px survey keeps all five 44px targets on one row. The release fixture fits its four weeks without scrolling. A six-month example in the gallery scrolls by keyboard. The ten new gallery specimens also fit a 320px page in both themes. The docs smoke run passed 40 checks in 65.71 seconds. The full release suite passed 72 tests in 102.44 seconds with no skips. This suite includes the 19 docs scenarios. The standalone gallery checks are separate.

The combined workspace passed 1,335 tests in 292.48 seconds, with one existing ignored `Field` doctest. The minimum-tier run passed 341 checks including 11 snippets in 44.85 seconds. All seven feature tiers passed native and Wasm Clippy in 254.24 seconds. The five snippet configurations passed 11, 12, 13, 14 and 16 checks in 199.77 seconds.

For in-page latency, alternate `#fff` and `#123456` and wait for the contrast class and preview ink to match. In Releases toggle **Changes only** and wait for three or eight rows. Measure from the input or click event to the first animation frame with the expected DOM. Discard two warm-ups, then take the 19th of 20 sorted values. The 95th percentiles on this machine were 13.4 ms and 13.1 ms for the survey at 1280×844 and 390×844 respectively, and 13.4 ms for both release views. The narrow run used Chromium touch emulation. These small local fixtures do not establish device latency or large-file throughput.

### Integration dependency for radio groups

On the expansion base, run the five [Feedback gallery tests](../tools/perf/test/feedback.gallery.mjs) separately. The field and basic palette tests pass. Three checks reproduce shared `RadioGroup` behavior.

* After a pointer selection in **Unselected**, focus **Reset defaults** and press Tab. Focus stops on the group root instead of the selected star.
* Resetting the rating form leaves the visible controlled score at four but drops `score=4` from `FormData`. The uncontrolled RTL score correctly returns to three.
* Resetting the palette form leaves Grove visibly checked but drops `accent=#367660` from `FormData`.

The required shared fixes are in `f20a768316d1ec48d304c23cabc5d01abe85bd83`. In `src/ui/radio_group.rs` the mousedown flag now compares target with current target, and Wasm sets `initial_checked` alongside `checked`. The normal gallery build uses the unchanged older implementation. A separate disposable build with only those two changes passed all five Feedback and all five [Releases gallery tests](../tools/perf/test/releases.gallery.mjs), with zero skips in 5.43 seconds. Keep both changes during integration and rerun the tests after migrating the actual APIs. No component-level workaround or skipped case was added.

## Integration with 10C-2 and 10D

The branch keeps the test layout and toolchain of `006f316a`. Shared changes are additive in `src/ui/mod.rs`, `src/blocks/mod.rs`, theme exports, gallery specimens, the workflow tab, `styles/order.txt` and the two generated bundles. Merge the source registrations and run `just css` again if a stylesheet conflicts. Apply `ColorSwatch` before the picker and field, and `BorderBeam` before `CircuitBoard`. Both trace components share the same private replay hook and visibility checks.

1. For 10C-2, remove the thirteen new standalone `[[test]]` entries in `crates/ariadyne-ui/Cargo.toml`. Move `tests/{search_highlight,meter,resources,color_swatch,color_swatch_picker,color_field,color_contrast,rating,activity_calendar,annotated_text,border_beam,circuit_board,code_comparison}.rs` under `tests/tiers/primitives/`, replace `mod common;` with `use crate::common;`, and register one `#[path = "tiers/primitives/<name>.rs"] mod <name>;` per file in `tests/tier_primitives.rs`. Confirm `just quick --list` finds all thirteen hyphenated names and library unit module `preset-selection`. Both block contracts run under `resources`. Keep `doc_snippets` standalone.
2. Add the following entries to the 10C-2 `suites` object in `tools/smoke-run.mjs`. Each matching docs suite runs once even when several aliases match.

   ```js
   resources: [[["resources", "search-highlight", "meter", "records-workspace", "capacity-inspector"]]],
   feedback: [[["feedback", "color-swatch", "color-swatch-picker", "color-field", "color-contrast", "rating"]]],
   releases: [[["releases", "activity-calendar", "annotated-text", "border-beam", "circuit-board", "code-comparison"]]],
   ```

   Run `node tools/smoke-run.mjs --validate-only resources search-highlight meter records-workspace capacity-inspector feedback color-swatch color-swatch-picker color-field color-contrast rating releases activity-calendar annotated-text border-beam circuit-board code-comparison`, then run the same selectors against a verified docs build with `just smoke`. Keep `DOCS_REQUIRED=1` and the TAP no-skip guard. The [shared fixture](../tools/perf/test/workflow-fixture.mjs) opens `/workflows` through `wf-tab-{resources,feedback,releases}` and targets the corresponding `data-testid` on the visible panel. Component selectors match their `data-slot`. Text inputs use `#resource-search`, `#resource-limit` and `#feedback-hex`. Run `feedback.gallery.mjs` and `releases.gallery.mjs` separately against the gallery. During 10D integration, list both explicitly in gallery verification. The docs-only registry, `verify-run.mjs` and `justfile` do not discover `*.gallery.mjs` and the existing `perf-gallery` CI invocation names only `phase92_corrections.test.mjs`.
3. In the 10D explicit CSS tier map, put `meter`, `search-highlight`, `color-contrast`, `color-field`, `color-swatch`, `color-swatch-picker`, `rating`, `annotated-text`, `activity-calendar`, `border-beam`, `circuit-board` and `code-comparison` alongside `blocks` in `primitives`. Preserve the picker and rating overrides in the same cascade layer as the base radio states. Rebuild via `just css`.
4. Keep all twelve gallery entries in the full list in `apps/gallery/src/specimens/mod.rs`. The focused list, a matching specimen feature in `apps/gallery/Cargo.toml`, and an exercised entry in `tools/dev-specimen.mjs` are all needed for isolated `just dev` support. This branch provides the full gallery.
5. On 10D at `43a031c9`, drop the `TextDirection` to `RadioGroupDirection` conversion. The shared group resolves `Direction` from context when `dir` is absent. Update the picker and rating to `RadioGroup.value: Controlled<Option<String>>` and `on_value_change: Callback<Option<String>>`. Treat a controlled empty value as no selection and reserve omission for local state. For the public rating, map zero to controlled empty and a cleared callback to zero. Keep an unlisted color unchecked. Recheck named payloads, disabled choices, and resets to both an empty rating and a nonzero default.
6. Port the hex draft, resource search and quota editor to `Input.value: Controlled<String>`. Preserve an explicit empty string. Use `controlled::use_controlled_resettable` and `form::use_form_reset` for composites. Verify reset and cancellation before removing local reset handling. Keep the records inspector controlled when its selection is empty. Exercise absent and saved layout IDs, focused drafts, read-only results and instance isolation in the real hydration fixture. Add the release calendar and diff to hydration checks, with resting traces on both renders. This branch only establishes server markup and client rendering separately.

## Integrated on Wave 10D (`track-expansion-integration`)

All 16 expansion commits (`006f316..e80c1d8`, Batches 1–3) are integrated onto Wave 10D (`43a031c`) with zero new Cargo dependencies and all 12 components, 2 blocks, and `use_persisted_preset` kept strictly `primitives`-only. Wave 10D's `RadioGroup` fixes (`f20a768`: `mousedown` target comparison and Wasm `initial_checked`) remain intact.

* **Wave 10D API migrations:** `DashboardToolbar.search_value` and `ColorField.value` use `Controlled<String>` (preserving explicit `""`); `ColorSwatchPicker.value` uses `Controlled<Option<Rgb>>` with `on_value_change: Callback<Option<Rgb>>` (keeping unlisted colors unchecked and `None::<Rgb>` controlled-empty); `Rating.value` uses `Controlled<u8>` (`0` maps to controlled-empty on `RadioGroup`, `>5` clamps to `5`); `TextDirection` → `RadioGroupDirection` conversions are removed in favor of inherited `Direction` context plus optional `dir: Option<Direction>`, `form: Option<String>`, and reactive `disabled: ReadSignal<bool>`. `ColorField` and `Rating` use `controlled::use_controlled_resettable` and `form::use_form_reset`; `ColorField` adopts pre-hydration native edits when uncontrolled.
* **Grouped tests & CSS tier map:** All 13 integration tests live under `crates/ariadyne-ui/tests/tiers/primitives/` registered in `tier_primitives.rs` (zero extra `[[test]]` entries in `Cargo.toml`); `node tools/quick.mjs --list` lists all 13 hyphenated names plus `preset-selection` (14 total). All 12 CSS stems are registered in `TIER_STEMS["primitives"]` in `tools/css.py` with `color-swatch-picker.css` and `rating.css` in `@layer cojeev-states` alongside `radio-group.css` and zero `:dir(` selectors.
* **Smoke, gallery gates & fail-closed provenance:** `tools/smoke-run.mjs` maps `resources`, `feedback`, and `releases` (17 selectors validated). `tools/verify-run.mjs`, `just perf-test-release`, and CI `perf-gallery` run `feedback.gallery.mjs` (5/5) and `releases.gallery.mjs` (5/5) alongside `phase92_corrections.test.mjs`, keeping docs-only jobs separate. `tools/perf/test/gallery-fixture.mjs` validates explicit `GALLERY_PUBLIC_DIR` through `resolveGalleryBundle()` before loading Playwright (4/4 negative checks rejected: unset, missing directory, wrong worktree, disallowed profile).
* **Real SSR→Chromium hydration:** `apps/gallery/src/hydration_app.rs` and `tools/perf/test/ssr_hydration.test.mjs` cover absent and saved `use_persisted_preset` scopes (`hydrate-a`/`hydrate-b`), focused `ColorField` and `RecordsWorkspace` drafts (with Wasm mount adoption preserving DOM identity, focus, value, and selection), read-only `Rating`, `ActivityCalendar` (14-day mobile-safe range), `CodeComparison`, and resting `BorderBeam`/`CircuitBoard` traces (`0` idle rAF loops with `Button` specimen loading spinners scrolled offscreen).
* **Mirror GC follow-up:** `tools/mirror.sh` probes one bounded nested-triple level (`target/<dir>/<triple>/<profile>/.cargo-{lock,build-lock}`), skipping heavy build output directories, verified with `m-wasmtriple` lock survival and post-unlock eviction in the isolated-cache test from `.github/workflows/ci.yml`.
* **Deferred scaffolding:** Optional `just new <component>` scaffolding (see [DEVELOPER_WORKFLOW.md](DEVELOPER_WORKFLOW.md)) is intentionally deferred to a standalone follow-up after merge.

### Wave 10D integration measurements (local, 2026-12-29)

Measured in short mirror `m-50358057` with Rust `1.98.0`, Dioxus `0.7.10` (`dx 0.7.12`), Node `v26.15.1`, and no local `wasm-opt` (`wasmOptApplied: false`).

| Gate | Result | Elapsed |
| --- | --- | ---: |
| `just check` | `1,378` passed, `1` ignored (existing `Field` doctest), 0 warnings (fmt, css/tokens/inventory/icons, native + wasm32 clippy `-D warnings`, rustdoc `-D warnings`) | 295.7 s |
| `just check-features` | All 7 tiers × native + `wasm32` passed | 285.5 s |
| `just check-snippets` | `14` (`primitives`) / `16` (`core`) / `18` (`overlays`) / `20` (`charts`) / `23` (`--all-features`) passed | 202.8 s |
| `just verify --profile=release` (initial + resume) | `smoke-root` `42/42` (`48.93 s`), `smoke-hydration` `6/6` (`5.27 s`, 0 idle rAF), `perf-release` `140/140` across 12 suites (`198.75 s`, incl. `19/19` docs expansion + `5/5` `feedback.gallery.mjs` + `5/5` `releases.gallery.mjs`), `smoke-pages` `42/42` (`48.81 s`), **0 skips** | 253.9 s (resume) |
| `just smoke --release --skip-build resources feedback releases` | `Resources` `6/6` (`12.64 s`), `Feedback` `7/7` (`12.30 s`), `Releases` `6/6` (`11.26 s`), **0 skips** | 36.38 s |
| `build_provenance` + `verify_resume` unit tests | `55/55` passed, `0` skips (incl. fail-closed `gallery-fixture.mjs` and `*.gallery.mjs` resume) | 0.76 s |

| Stylesheet (`gzip -9` vs `43a031c`) | Base raw / gz9 | Integrated raw / gz9 | Delta |
| --- | ---: | ---: | ---: |
| `ariadyne.css` | 900,863 / 138,204 | 917,960 / 141,415 | +17,097 / +3,211 |
| `ariadyne-primitives.css` | 536,102 / 83,615 | 552,283 / 86,635 | +16,181 / +3,020 |

| `just wasm-budget --json` (`wasmOptApplied: false`) | Wasm raw / gz9 (vs `43a031c` gz9) | CSS raw / gz9 |
| --- | ---: | ---: |
| `primitives-minimal` | 749,362 / 322,442 (`-25 B`) | 466,764 / 67,320 |
| `core-minimal` | 742,640 / 320,438 (`+12 B`) | 564,898 / 82,960 |
| `primitives-blocks-login` | 900,612 / 379,875 (`-19 B`) | 466,764 / 67,320 |

## Prioritized follow-up

| Priority | Next addition and value | Dependency, risk and acceptance |
| --- | --- | --- |
| 1 | Reusable applied filters and a saved-view picker for the same records workspace | Revisit [pinned TagGroup removal](https://github.com/DioxusLabs/components/blob/8db95e8d6e024f3181547100ba74724db0793780/primitives/src/tag_group.rs#L196-L302). Unselected removal can bypass selection changes. Require a reliable removal callback before wrapping. Test Delete, Backspace, focus after removal and stale saved view keys. |
| 2 | Bulk selection summary and action bar for records and tables | Wait for 10D controlled-empty conventions. Separate visible results from all matching records. Test filtering, pagination, disabled records, keyboard cancellation and explicit confirmation of scope. Keep execution with the caller. |
| 3 | Preset import and preview for branded admin workspaces | First verify hydration, nested modes, portal inheritance and role contrast with a second app. Validate IDs and use typed theme inputs. Reject unsupported data without replacing a good choice. Benchmark startup before introducing any catalog. |
| 4 | Capacity trend and threshold review block | Reuse the optional chart tier and bound sample count. Keep a text summary under `primitives`. Require keyboard inspection, equivalent tabular data, no live-region spam and zero idle frames after updates settle. |
| 5 | Branded survey preset for customer-support and fulfillment teams | Extract a public block only after a second workflow needs the same survey structure. Test localized score labels, keyboard review and response edits without storing customer data. |
| 6 | Continuous color editing for design tools | Require a use case beyond short palettes. Evaluate the pinned HSV area, lossless conversion, non-drag alternatives, gamut limits, keyboard parity and incremental Wasm cost before taking another dependency. |
