# ARIADYNE expansion

Use [Phase 11](PHASE_11.md) for delivery order and acceptance criteria. The [Rust/UI coverage proposal](RUST_UI_COMPARISON.md) lists candidate components, hooks and block layouts.

The first slice helps an administrator find a team, inspect its allocation and change a limit without losing a draft. Open **Resources** on `/workflows` in the docs app. Search for `ops`, open **Platform Ops** and edit the limit. Try another team, a different palette and **Compact ledger**. The editor retains a draft for each team. Reloading restores the layout only. The four teams are sample data. **Apply limit** changes state in this tab.

This work starts at `006f316a`. The [inventory](INVENTORY.md) covers the 172 TSX files under [Cojeev UI at 81f1bc03](https://github.com/luv-jeri/cojeev-ui/tree/81f1bc0331189b3d9729ed63609752332074228c/registry/cojeev/ui). The extensions here stay separate. The base [blocks](../crates/ariadyne-ui/src/blocks/mod.rs) cover login, orders, a form wizard, dashboard and virtual watchlist. The [theme resolver](../crates/ariadyne-ui/src/theme/scope.rs) already handles nested scopes, checked palettes, saved preferences and presentation axes. [Market roles](../crates/ariadyne-ui/src/theme/spec.rs) and [role-specific surfaces](../crates/ariadyne-ui/src/surface.rs) remain intact. All expansion components and three blocks use Dioxus 0.7.10 and need only the `primitives` feature. The three workflows add no network client, animation loop, dependency or global default.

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

## Fourth slice · Saved views and applied filters

In [Resources](../apps/docs/src/workflows/resources.rs), choose **Operations at capacity**. The workspace shows Platform Ops. Removing **Search: Ops** keeps the capacity filter. Type `Plat` and choose **Save as My view**. Select **All teams**, change the layout, then choose **My view** to restore both criteria. Editing them offers **Replace My view**. **Forget My view** drops only the saved combination. The active filters, selected team and drafts stay put. This example keeps one custom view in memory until reload. Only the layout ID goes into the preset store.

| Addition and gallery selector | Contract |
| --- | --- |
| [`ui::AppliedFilters` and `AppliedFilter`](../crates/ariadyne-ui/src/ui/applied_filters.rs) · `?only=applied-filters` | A named list of removal buttons for a short set of criteria. The caller updates the list by key and can decline a request. Enter, Space, Delete and Backspace remove one criterion. Modified Delete and Backspace events leave the list intact. Holding Enter, Delete or Backspace never removes a second filter. Locked items stay visible. With two or more removable items, an optional **Clear all** callback lets the caller clear the removable set. After removal, focus proceeds to the next enabled item, the preceding one or the supplied search field. Deferred approval respects focus moved elsewhere. |
| [`blocks::SavedViewPicker`](../crates/ariadyne-ui/src/blocks/saved_view_picker.rs) · `?only=saved-view-picker` | Pair a visible label with a controlled `NativeSelect` and optional caller actions. Pass a short `RecordSummary` catalog and `selected_id`. Missing, invalid or duplicate keys resolve to **Custom**. The caller maps a valid selection to application data. A native choice made before hydration is offered to the caller on mount. A declined change and a native form reset preserve the controlled choice. The select contributes no form field. |

The [pinned TagGroup](https://github.com/DioxusLabs/components/blob/8db95e8d6e024f3181547100ba74724db0793780/primitives/src/tag_group.rs#L196-L302) tracks removed items internally. Removing an unselected tag can leave its selection callback silent. Filters need a single key and caller consent, so each criterion uses the existing `Button` with native focus and activation. `MultiSelect` remains available for choosing options.

[`RecordsWorkspace`](../crates/ariadyne-ui/src/blocks/resources.rs) accepts an optional `has_active_filters` flag for criteria applied before text search. When the last team leaves **At capacity**, the workspace announces **No matching records** and keeps its inspector. Unfiltered empty collections still announce **No records yet**. Only committed limits affect results. See the [compiling example](../crates/ariadyne-ui/tests/doc_snippets.rs) and [hydration fixture](../apps/gallery/src/hydration_app.rs).

## Fifth slice · Bulk selection and scoped actions

In [Resources](../apps/docs/src/workflows/resources.rs), select the visible page under **Bulk team allocations**, promote to **Select all 5 matching**, move to page 2 and exclude **Research** while **Audit Vault** stays locked. Confirm **+10 GB** to update committed limits across pages without disturbing an unsaved draft in the inspector. In [Standard dashboard](../apps/docs/src/workflows/dashboard.rs), filter services while a row is selected to see the outside-current-view disclosure and confirm scoped **Flag** or destructive **Archive** actions.

| Addition and gallery selector | Contract |
| --- | --- |
| [`ui::BulkActionBar`](../crates/ariadyne-ui/src/ui/bulk_action_bar.rs) · `?only=bulk-action-bar` | Uses `Controlled<BulkSelection>` (including controlled-empty `BulkSelection::empty()`), `ReadSignal<bool>` for `disabled`, deterministic `id.rs` IDs, `attributes::merge`, inherited `Direction` / `dir` override, and caller-first `onkeydown` veto. Separates explicit `BulkSelection::Items` (surfacing counts outside the current view) from query-wide `BulkSelection::AllMatching { excluded }` across pagination. Excludes locked/disabled records from counts and resolution. Inline confirmation requires explicit scope consent for destructive actions (`BulkActionConfirm::Always`) and expanded/all-matching scope (`BulkActionConfirm::ExpandedScope`), auto-invalidates on any selection or page-count change, focuses **Cancel** first, and guards auto-repeating `Enter`/`Escape`. `Escape` cancels confirmation first (restoring focus to the action), then clears selection (restoring focus to `return_focus_id` unless the caller declined or focus moved elsewhere). Execution and state remain with the caller. |
| [`ui::BulkSelectAllCheckbox`](../crates/ariadyne-ui/src/ui/bulk_action_bar.rs) · `?only=bulk-action-bar` | Tri-state header checkbox wrapping `Checkbox` (`Unchecked` / `Indeterminate` / `Checked` from `BulkSelectionSummary`), disabled when no eligible items are visible. Preserves desktop table header density (`44px` standard, `36px` compact) inside `[data-slot="table-head"]` while enforcing `44×44` targets under `@media (pointer: coarse)` and outside table headers. |

Pure helpers on `BulkSelection` (`toggle_item`, `toggle_visible`, `select_visible_only`, `on_filter_change`, `summarize`, `resolve_ids`) keep selection reconciliation testable natively and ensure `on_filter_change` revokes `AllMatching` consent synchronously when filter criteria change while optionally retaining explicit picks.

## Research and provenance

Three separate investigations covered missing UI, composed workflows and presentation. These are behavioural references for original Rust, CSS and example data. Links to immutable repository licenses identify the codebases checked on 2026-12-29. Documentation pages are live. Their text, demo data, images, icons, styles and source files were excluded from this implementation.

| Primary reference | What informed the extensions | Repository license checked |
| --- | --- | --- |
| [React Aria TagGroup](https://react-aria.adobe.com/TagGroup) | Separate removing an item from selecting one. ARIADYNE uses ordinary buttons in a short list. | [Apache-2.0, 5b5b089](https://github.com/adobe/react-spectrum/blob/5b5b089cd856dbf76a2b893fb75a588fb381838c/LICENSE) |
| [PatternFly Toolbar](https://www.patternfly.org/components/toolbar/) | Keep active criteria visible above the results and offer a way to clear them together. | [MIT, © 2019 Red Hat, Inc., e0fedb7](https://github.com/patternfly/patternfly-react/blob/e0fedb748b45c72799a8806150657a383f43cf0a/LICENSE) |
| [React-admin saved queries](https://marmelab.com/react-admin/FilteringTutorial.html#saved-queries-let-users-save-filter-and-sort) | Name a reusable combination of filters. The application decides which values to keep and for how long. | [MIT, © 2016–present Francois Zaninotto, Marmelab, c197790](https://github.com/marmelab/react-admin/blob/c197790410ba36ca98335babdf8faf436c66b67a/LICENSE.md) |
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
just mirror just quick applied-filters
just mirror just quick saved-view-picker
just mirror just quick resources
just mirror just smoke --fast applied-filters saved-view-picker
just mirror just dev hydration --profile=release-fast --smoke
just mirror just check
just mirror just check-features
just mirror just check-snippets
just mirror just verify --profile=release
just mirror just wasm-budget --json
```

* [View scenarios](../tools/perf/test/views.gallery.mjs) exercise controlled refusal, native reset, locked and stale keys, and focus after removals. Both new smoke selectors share the Resources suite. Test custom views through live theme changes, tab changes and reload. Verify that wrapping a 90-character label stays inside the button at 320px. The [hydration check](../tools/perf/test/ssr_hydration.test.mjs) must retain the original picker, filter list and focused search draft and apply a pre-Wasm view change. When both change before hydration, preserve the pending text and its selection. Investigate growth over 1 KiB gzip per stylesheet from `872558e`.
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

### Radio group regressions on the original branch

On `006f316a`, forward Tab after pointer use stopped at the group root. Resetting a controlled rating or palette also lost the checked value in `FormData`. Wave 10D corrected the mousedown target check and added `initial_checked` in `f20a768`. The integrated [Feedback gallery tests](../tools/perf/test/feedback.gallery.mjs) exercise all three cases.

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

## Fourth slice integration and measurements

This slice builds on `872558e` after the Wave 10D integration. The 172-entry Cojeev inventory, Cargo dependencies and existing theme defaults are unchanged. Both controls compile with only `primitives`. Their server tests share [the primitives test binary](../crates/ariadyne-ui/tests/tier_primitives.rs). The [CSS tier map](../tools/css.py) assigns `applied-filters` to that tier. The picker uses the existing blocks stylesheet.

The full gallery exposes `?only=applied-filters` and `?only=saved-view-picker`. Both [smoke aliases](../tools/smoke-run.mjs) run Resources once. The local release runner discovers [views.gallery.mjs](../tools/perf/test/views.gallery.mjs) alongside Feedback and Releases. The hosted job at `e3cd555` lists only those two older suites. The integration owner should include `tools/perf/test/*.gallery.mjs` there.

Local release measurements used Rust 1.98.0, Dioxus 0.7.10, `dx` 0.7.12, Node 26.15.1 and Chromium 159.0.8154.58. The CLI flagged the version mismatch. The builds completed without `wasm-opt`. Root docs, embed and gallery Wasm measured 1,937,589, 2,295,230 and 3,055,439 bytes respectively at gzip level 9.

| Stylesheet | Base raw / gzip | Fourth slice raw / gzip | Change |
| --- | ---: | ---: | ---: |
| Full | 917,960 / 141,415 | 918,746 / 141,616 | +786 / +201 |
| Primitives | 552,283 / 86,635 | 553,069 / 86,822 | +786 / +187 |

Bytes above use Python gzip level 9 with zlib-ng 1.3.1 for both `872558e` and this slice. GNU gzip 1.15 with `gzip -9` on stdin gave +200 and +177 bytes respectively. Both methods put each stylesheet below the 1 KiB growth budget.

The three `just wasm-budget --json` release examples omit both new controls. These are whole-app sizes in bytes without `wasm-opt`. The last column compares gzip level 9 with the Wave 10D integration measurements above.

| Consumer | Wasm raw / gzip | CSS raw / gzip | Gzip change, Wasm / CSS |
| --- | ---: | ---: | ---: |
| `primitives-minimal` | 749,363 / 322,439 | 467,349 / 67,433 | -3 / +113 |
| `core-minimal` | 742,634 / 320,490 | 565,483 / 83,073 | +52 / +113 |
| `primitives-blocks-login` | 900,598 / 379,859 | 467,349 / 67,433 | -16 / +113 |

In **Resources**, alternate **Operations at capacity** and **All teams** on four teams. Time the native change event to the first animation frame with the expected view key, query, filter count, result count and original limit input. After two warmups, 20 changes per viewport gave median / p95 of **12.9 / 15.8 ms** at 1280px and **12.0 / 14.1 ms** at 390px with touch and reduced motion. This local measurement covers DOM readiness. Physical-device latency and final screen paint can differ.

The saved-view example kept a 120 GB draft while the committed allocation stayed at 80 GB. Light and dark geometry checks at 1280, 390 and 320px found no horizontal page overflow. The mobile controls met 44px in both dimensions. Axe found no violations in the restored desktop and mobile views across 24 passing rules each.

| Gate | Result |
| --- | --- |
| `just check-features` | Seven native and seven Wasm configurations passed in 288.94 s. |
| `cargo test -p ariadyne-ui --locked --no-default-features --features primitives --lib --tests` | 631 passed in 31.51 s, none ignored. |
| `just check-snippets` | 96 passed in 213.05 s across primitives (15), core (17), overlays (19), charts (21) and all features (24). |
| `just verify --profile=release` | All eight stages passed after resume. Root smoke 42/42, hydration 8/8, release regression 149/149 and Pages smoke 42/42. No skips. |
| Focused browser coverage inside the release suite | Resources 10/10 and the isolated views gallery 5/5. Both existing Feedback and Releases galleries passed all five cases each. |

The initial release regression run timed out once while waiting for ArrowRight to scroll the archive in the existing ActivityCalendar specimen. The unchanged check passed in five isolated runs and the sequence succeeded on 40 fresh pages. `just verify --profile=release --resume` verified the earlier six stages, reran the full regression suite in 205.23 s and completed Pages smoke. The timeout's cause remains unconfirmed.

## Fifth slice integration and measurements

This slice builds on `e8b3b2e` (`track-expansion-bulk-selection`) with zero new Cargo dependencies, no upstream edits, and no breaking changes to existing public APIs. Both controls compile strictly under `--no-default-features --features primitives`. Their server markup tests share [the primitives test binary](../crates/ariadyne-ui/tests/tier_primitives.rs), and [the CSS tier map](../tools/css.py) assigns `bulk-action-bar` (`bulk-action-bar.base.css` + `bulk-action-bar.css`, `[dir="rtl"]`-safe with zero `:dir(`) to `primitives`.

The full gallery exposes `?only=bulk-action-bar`, tested by [bulk_selection.gallery.mjs](../tools/perf/test/bulk_selection.gallery.mjs) (`7/7`, auto-discovered by `just perf-test-release`, `just verify`, and CI `perf-gallery`). [tools/smoke-run.mjs](../tools/smoke-run.mjs) maps `bulk-action-bar` to the `resources` suite. [hydration_app.rs](../apps/gallery/src/hydration_app.rs) and [ssr_hydration.test.mjs](../tools/perf/test/ssr_hydration.test.mjs) verify SSR node retention, zero duplicate/unresolved IDs, zero idle `rAF` frames, and post-hydration selection, scope promotion, confirmation, and `Escape` focus restoration.

Local release measurements used Rust 1.98.0, Dioxus 0.7.10, `dx` 0.7.12, Node 26.15.1 and Chromium 159.0.8154.58 without `wasm-opt` (`wasmOptApplied: false`). Root docs, embed and gallery release Wasm measured 1,973,700, 2,295,289 and 3,089,080 bytes respectively at gzip level 9.

| Stylesheet (vs `e8b3b2e`) | Base raw / gzip | Fifth slice raw / gzip | Change |
| --- | ---: | ---: | ---: |
| `ariadyne.css` | 918,746 / 141,616 | 920,590 / 142,044 | +1,844 / +428 |
| `ariadyne-primitives.css` | 553,069 / 86,822 | 554,913 / 87,187 | +1,844 / +365 |

Bytes above use Python gzip level 9 (`zlib-ng`) for both `e8b3b2e` and this slice. GNU `gzip -9` on stdin gave `+419` and `+359` bytes respectively. Both stylesheets remain well below the 1 KiB gzip growth budget.

| `just wasm-budget --json` (`wasmOptApplied: false`) | Wasm raw / gzip | CSS raw / gzip | Gzip change vs Batch 4 (Wasm / CSS) |
| --- | ---: | ---: | ---: |
| `primitives-minimal` | 749,369 / 322,435 | 468,840 / 67,720 | -4 / +287 |
| `core-minimal` | 742,642 / 320,494 | 566,974 / 83,360 | +4 / +287 |
| `primitives-blocks-login` | 900,617 / 379,935 | 468,840 / 67,720 | +76 / +287 |

| Gate | Result |
| --- | --- |
| `just check` | `1,398` passed, `1` ignored (existing `Field` doctest), 0 warnings (fmt, CSS/tokens/inventory/icons, native + `wasm32` Clippy `-D warnings`, rustdoc `-D warnings`). |
| `just check-features` | All 7 native and 7 `wasm32` feature tiers passed (`-D warnings`). |
| `just check-snippets` | `101` passed across `primitives` (`16`), `core` (`18`), `overlays` (`20`), `charts` (`22`), and `--all-features` (`25`). |
| `just verify --profile=release` | All 8 stages passed with **0 skips**: `smoke-root` `42/42` (`48.58 s`), `smoke-hydration` `8/8` (`7.77 s`, 0 idle `rAF`), `perf-release` `159/159` (`224.54 s`), `smoke-pages` `42/42` (`48.12 s`). |
| Focused suites inside `perf-release` | `bulk_selection.gallery.mjs` `7/7`, `resources.test.mjs` `12/12` (incl. 320px/390px touch targets, zero overflow, and axe), `reference_workflows.test.mjs` `7/7`, `surfaces_priority.test.mjs` `5/5` (compact & touch table density). |

## Prioritized follow-up

These four priorities cover follow-ups to the shipped expansion batches. Preset import and preview form the first step of the [visual theme studio](PHASE_11.md#4-visual-theme-studio). Use the [eight Phase 11 priorities](PHASE_11.md#expansion-after-the-first-consumer) for the wider catalog and apply the [component checklist](PHASE_11.md#component-checklist) to each new control.

| Priority | Next addition and value | Dependency, risk and acceptance |
| --- | --- | --- |
| 1 | Preset import and preview for branded admin workspaces | First verify hydration, nested modes, portal inheritance and role contrast with a second app. Validate IDs and use typed theme inputs. Reject unsupported data without replacing a good choice. Benchmark startup before introducing any catalog. |
| 2 | Capacity trend and threshold review block | Reuse the optional chart tier and bound sample count. Keep a text summary under `primitives`. Require keyboard inspection, equivalent tabular data, no live-region spam and zero idle frames after updates settle. |
| 3 | Branded survey preset for customer-support and fulfillment teams | Extract a public block only after a second workflow needs the same survey structure. Test localized score labels, keyboard review and response edits without storing customer data. |
| 4 | Continuous color editing for design tools | Require a use case beyond short palettes. Evaluate the pinned HSV area, lossless conversion, non-drag alternatives, gamut limits, keyboard parity and incremental Wasm cost before taking another dependency. |
