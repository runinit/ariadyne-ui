# ARIADYNE UI API Migration Guide

This guide records intentional breaking Rust/Dioxus API improvements made under [Decision D17](PLAN.md#decisions) across Phase 9 (Slices 2A, 2B, and 3B) and Phase 10 (Wave 10B-2+), Phase 11 Wave 2 (11E) and Phase 11F Wave 1 additive APIs, along with the [D1](PLAN.md#decisions) publishing status and release checklist.

## Phase 11F Wave 1 API additions

All Phase 11F Wave 1 additions (Priorities 4, 5, and 7) are backward-compatible and require zero breaking migrations:

- **Portable theme preset codec & Theme Studio (zero extra Cargo feature, `ariadyne_ui::theme` / `prelude`):** Manual `serde_json::Value` codec (no `serde` derive proc-macros) exporting `PORTABLE_THEME_VERSION`, `PortableThemeError`, `PortableThemePreset` (`from_theme_spec`, `to_json`, `from_json`, `to_theme_spec`, `to_presentation_preset`), and deterministic `export_theme_css(spec, contrast)`. Interactive `/theme-studio` page in `apps/docs`.
- **Non-macro form state & validation (zero extra Cargo feature, `ariadyne_ui::form_state` / `prelude`):** `FormFieldSpec`, `FieldState`, `FormSubmitOutcome`, `FormState`, `FormHandle`, `use_form_state`, and SSR-safe `focus_first_invalid`. Preserves raw text verbatim (`"00123"`), distinguishes empty optional values (`None`), skips disabled fields, guards duplicate submit, keeps edits intact on rejected server saves, and pairs cleanly with `FormWizardShell`.
- **Practical controls (`primitives` feature, `ariadyne_ui::ui` / `prelude`):**
  - `Toolbar`, `ToolbarOrientation`, `ToolbarGroup`, `ToolbarButton`, `ToolbarToggle`, `ToolbarSeparator`
  - `BottomNav`, `BottomNavItem` (`env(safe-area-inset-bottom)`, `44×44` min touch targets)
  - `HoldButton` (reuses `hooks::use_press_hold`, optional non-timed `instant_label` confirm button, reduced-motion aware)
  - `InputPhone` remains intentionally deferred. Priorities 6 (opt-in `grid` crate/feature) and 8 (opt-in workflow editor prototype) are reserved for Wave 2.

## Phase 11 Wave 2 (11E) API additions

All Phase 11E additions are backward-compatible and require no breaking migrations:

- **Layout primitives (`primitives` feature, `ariadyne_ui::ui` / `prelude`):** Pure-Rust, zero-JS, SSR-safe `Stack`, `Inline`, `Grid`, and `Container` with `Space`, `LayoutAlign` (distinct from `ariadyne_foundation::position::Align`), `LayoutJustify`, `ContainerSize`, `GridStackBelow`, and `clamp_grid_columns`. Supports `r#as: Option<AsChild>` for semantic landmarks, baked-in `min-width: 0`, intrinsic `auto-fit` CSS Grid (`minmax(min(100%, ...), 1fr)`), and `layout.base.css` in `@layer ariadyne-base` (`+534 B` CSS gz9, `±0 B` minimal raw Wasm). Explicit non-goals: no generic `<Box>` and no `sm_*`/`md_*`/`lg_*` prop DSL.
- **Public utility hooks (zero extra Cargo feature, `ariadyne_ui::hooks` / `prelude`):** `use_media_query` (also refactored into `Tabs`), `use_clipboard` (`ClipboardStatus`, `ClipboardHandle`), and `use_press_hold` (`PressHoldState`, `PressHoldCore`, `PressHoldHandle`), all SSR-safe with drop cleanup and reduced-motion awareness.
- **Docs, source explorer, recipes & test coverage:** Added `/docs/<slug>` install card and lazy on-demand fetched `sources/` source explorer with stamped-SHA GitHub links (zero `include_str!`), 25 search aliases, task-oriented 23-hook index at `/hooks`, 12 curated docs-only editable RSX responsive block recipes at `/recipes` (Login, Sidenav, Headers, Footers, FAQ, Integrations — not compiled into `ariadyne_ui::blocks`), and closed all 5 missing block tier tests (`196/196` catalog coverage, `0` missing in `tools/api-ledger.mjs`).

## Phase 10 Wave 10D API migration

### Choose who owns the state

[`Controlled<T>`](../crates/ariadyne-foundation/src/controlled.rs) is available from `ariadyne_ui` and its prelude. **Remove explicit `None` props that used to mean uncontrolled.** For example, to start a `Select` at “daily” and let the user change it, set `default_value: "daily"` and omit `value`.

| Ownership | What to pass in RSX |
| --- | --- |
| Component | Omit the prop or pass `Controlled::Uncontrolled`. The corresponding `default_*` prop seeds local state. |
| Caller, reactive | Pass a signal, memo or read signal directly, or use `Controlled::Signal(read_signal)`. Replace `open: Some(open())` with `open: open` for a boolean signal. |
| Caller, current render | Pass the value directly or use `Controlled::Value(value)`. An explicit `value: None::<String>` keeps a `Select` empty even with a default. Likewise, `false`, `""` and empty vectors are controlled values. |

For caller-owned state, apply requested changes in the callback. With a mutable `Signal<Option<String>>` named `choice`, use `value: choice, on_value_change: move |next| choice.set(next)`. Handle `None` as a cleared selection.

### Primitives, organisms and Sidebar

Remove the outer `Some(...)` that previously indicated caller ownership. Keep the inner option where clearing a selection or number has meaning. The [compiling examples](../crates/ariadyne-ui/tests/doc_snippets.rs) exercise these cases at each feature tier.

| Prop | New type | How to update it |
| --- | --- | --- |
| `Input`, `InputControl`, `InputGroupInput`, `InputGroupTextarea`, `Textarea` · `value` | `Controlled<String>` | Use `oninput` and `event.value()`. Omit `value` for native editing, or pass `""` to hold the field empty. |
| `InputOTP`, `Tabs`, `Dock` · `value` | `Controlled<String>` | Use `on_value_change` with a string. |
| `NumberInput`, `Progress` · `value` | `Controlled<Option<f64>>` | Handle an empty number in `NumberInput.on_value_change`. `Progress` displays an unavailable reading for `None`. |
| `Accordion` and `ToggleGroup` in single mode, `RadioGroup`, `ButtonGroup`, `AgentChatOptions`, `QuestionnaireOptions` · `value` | `Controlled<Option<String>>` | Accept both selection and clearing in `on_value_change: Callback<Option<String>>`. |
| `Accordion.values`, `ToggleGroup.values` in multiple mode, `Swapy.order` | `Controlled<Vec<String>>` | Use `on_values_change` for selected IDs and `on_order_change` for reordered IDs. |
| `Checkbox.checked` | `Controlled<CheckboxState>` | Use `on_checked_change` with `Checked`, `Unchecked` or `Indeterminate`. |
| `Switch.checked`, `Toggle.pressed`, `Collapsible.open`, `SidebarProvider.open`, `Sidebar.open` | `Controlled<bool>` | Use `on_checked_change`, `on_pressed_change` or `on_open_change` respectively. |
| `Pagination.page`, `DataTable.page`, `DataTablePagination.page` | `Controlled<usize>` | Use `on_page_change` with a one-based page. |
| `OrganismAssembly.value` | `Controlled<OrganismKind>` | Handle the selected kind in `on_value_change`. |

To share one rail state, put `open` and `on_open_change` on `SidebarProvider` and omit both on nested `Sidebar` components. Giving a rail its own controlled `open` or callback creates a separate provider. Set `default_open` on the owning provider for an initially collapsed rail.

| Earlier spelling | Replacement |
| --- | --- |
| `InputOTP.on_change`, `BentoBuilder.on_change` | `on_value_change`, carrying a string or `BentoBuilderValue` respectively |
| `ResizableHandle.on_keydown`, `on_focus`, `on_blur`, `on_double_click` | `onkeydown`, `onfocus`, `onblur`, `ondoubleclick` |
| Internal `Pagination` jump control's `on_change` | `on_page_change`, matching the public pagination callback |
| `RadioGroupDirection`, `TabsDir`, `ToggleGroupDirection`, `ScrollDirection` | `Direction`. Omit `dir: Option<Direction>` on `RadioGroup`, `Tabs`, `ToggleGroup`, `Accordion`, `ScrollArea` or `ScrollAreaList` to inherit the reading direction. |

Pass a boolean, signal or memo directly to interactive controls' `disabled: ReadSignal<bool>`. This includes `Textarea`, `NativeSelect`, `InputGroupTextarea`, `SidebarTrigger`, `Swapy`, `DataTableFilterButton`, `QuestionnaireOption` and `AgentChatOptions`. Pass the signal itself to keep the control subscribed. On `Textarea` and `NativeSelect`, native `disabled` also sets `data-disabled="true"` and `data-state="disabled"` for styling. Enabling the control removes `data-disabled` and restores `data-state="rest"`.

Supply `name`, `value`, `form` and `required` on `Checkbox` for native submission. `Switch` and `InputOTP` also accept an external `form` ID. Use `onclick` and `onkeydown` on `Checkbox`, `onclick` on `CollapsibleTrigger` and `onmousedown` on `RadioGroupItem`. Call `event.prevent_default()` synchronously to veto the corresponding component action.

The 30 instance-ID hooks migrated in the primitives and organisms pass share the [per-`VirtualDom` sequence](../crates/ariadyne-foundation/src/id.rs). Mount the same controls in the same initial order on both sides of hydration. Use explicit IDs for references that must survive a different tree order.

### Overlays, menus and selection

| Components | Props |
| --- | --- |
| `AlertDialog`, `Combobox`, `CommandDialog`, `ContextMenu`, `ContextMenuSub`, `DatePicker`, `Dialog`, `Drawer`, `DropdownMenu`, `DropdownMenuSub`, `HoverCard`, `LinearModal`, `MenubarSub`, `MotionDrawer`, `Popover`, `Select`, `Sheet`, `Toast`, `Tooltip` | `open: Controlled<bool>`, `default_open: bool`, `on_open_change: Callback<bool>` |
| `Select`, `Combobox`, `DropdownMenuRadioGroup`, `ContextMenuRadioGroup`, `MenubarRadioGroup`, `Menubar`, `NavigationMenu`, `Command`, `MotionDrawer` (stack panel) | `value: Controlled<Option<String>>`, `default_value: Option<String>`, `on_value_change: Callback<Option<String>>` |
| `MultiSelect` | `value: Controlled<Vec<String>>`, `default_value: Vec<String>`, `on_value_change: Callback<Vec<String>>` |
| `CommandInput` (search text) | `value: Controlled<String>`, `on_value_change: Callback<String>` |
| `ContextMenuCheckboxItem`, `DropdownMenuCheckboxItem`, `MenubarCheckboxItem` | `checked: Controlled<CheckboxState>`, `default_checked: CheckboxState`, `on_checked_change: Callback<CheckboxState>`. Replace the separate `indeterminate` prop with `CheckboxState::Indeterminate`. |

Use native spellings such as `onkeydown` in place of `on_key_down`. On enabled controls your handler runs first. Call `event.prevent_default()` to cancel the component action for that event.

| Component | Native handlers |
| --- | --- |
| `SelectTrigger` | `onpointerdown`, `onkeydown`, `onclick` |
| `SelectContent` | `onkeydown`, `onpointermove` |
| `SelectItem` | `onpointermove`, `onpointerup`, `onclick` |
| `ContextMenuTrigger` | `oncontextmenu`, `onkeydown` |

Rename `PreviewBackgroundPicker::on_change` to `on_value_change`. Pass a signal or a literal boolean to `disabled: ReadSignal<bool>` on `Combobox`, `ComboboxItem`, `CommandItem`, `ContextMenuTrigger`, `ContextMenuItem`, `ContextMenuCheckboxItem`, `ContextMenuRadioItem`, `ContextMenuSubTrigger`, `NavigationMenuTrigger`, `ChartDatasetSelect`, `PreviewBackgroundPicker` and `SculptureOrbit`.

### Direction, sliders, dates and toasts

- Replace `TextDirection` and component-specific direction enums with `Direction::Ltr` or `Direction::Rtl`. The [`Direction`](../crates/ariadyne-primitives/src/ui/direction.rs) component takes `DirectionProps` and defaults to RTL. `DirectionProvider` supplies context without adding a DOM node. On `DropdownMenu`, `ContextMenu`, `Menubar`, `NavigationMenu`, `Select` and `DialogBody`, omit `dir: Option<Direction>` to inherit the nearest provider (LTR outside a provider), or override with `dir: Direction::Rtl`.
- On `Slider`, combine `min`, `max` and `step` into `range: SliderRange::new(0.0, 10.0).with_step(0.5)`. For unit steps, use `range: 0.0..=10.0`. Thumb values use `value: Controlled<Vec<f64>>`.
- On `Calendar` and `DatePicker`, replace `mode` and the per-mode props with `selection: Controlled<CalendarSelection>`, `default_selection: CalendarSelection` and `on_selection_change: Callback<CalendarSelection>`. The variant retains the mode even when empty. Use `Single(None)`, `Range(None)` or `Multiple(vec![])`, e.g. `default_selection: CalendarSelection::Range(None)` for an initially empty, editable range. Control the displayed month with `month: Controlled<CalendarDate>` on `Calendar` or `DatePickerCalendarProps`.
- Move date restrictions to `disabled_dates: Vec<DateMatcher>` on `Calendar` or `DatePickerCalendarProps`, e.g. `vec![DateMatcher::DaysOfWeek(vec![0, 6])]` for weekends. Use `disabled: ReadSignal<bool>` on the component to disable the whole control.
- Replace `durable: true` with `lifetime: ToastLifetime::Persistent` and numeric `duration` with `ToastLifetime::from_millis(2500)` or `ToastLifetime::AutoDismiss(std::time::Duration::from_secs(3))`. Zero schedules immediate dismissal. Omit `Toast::lifetime` to inherit the `ToastProvider` lifetime, which defaults to five seconds.

### Forms, hydration and styles

- [`form.rs`](../crates/ariadyne-foundation/src/form.rs) associates resettable controls with the nearest form unless an explicit `form` ID is supplied. An unresolved ID has no fallback. After an uncancelled reset, uncontrolled values return to their initial defaults and notify the change callback. Callers reset their own controlled values.
- Set `DatePicker`'s `name` to submit hidden ISO dates (`YYYY-MM-DD`). For `name: "stay"`, single mode submits `stay`, range submits `stay-from` and `stay-to`, and multiple repeats `stay` once per date in selection order. Missing single dates and range endpoints submit empty strings. Disabled or unnamed pickers submit nothing.
- [`id.rs`](../crates/ariadyne-foundation/src/id.rs) allocates stable mount IDs in render order starting at zero per `VirtualDom`. Keep the initial server and client trees in the same order. Avoid relying on generated suffixes across roots.
- During hydration, [`LoginBlock`](../crates/ariadyne-primitives/src/blocks/login.rs) adopts nonempty DOM values for the identifier and its `PasswordField` while their signals are empty. Give each login its own `identifier_id`, `password_id` and `error_summary_id`. Omit a standalone `PasswordField`'s `value: Controlled<String>` to leave the browser in control.
- For library styles, assign each `styles/order.txt` entry to exactly one `TIER_STEMS` tier in [`tools/css.py`](../tools/css.py). Match the module's Cargo feature. Replace `:dir(rtl)` with `[dir="rtl"]` selectors on the element or ancestor, respecting local `[dir="ltr"]` overrides.

### Expansion additions and DashboardToolbar

- `DashboardToolbar.search_value` now uses `Controlled<String>` instead of `ReadSignal<Option<String>>`. Omit it for uncontrolled editing, pass `""` to hold the field empty, or pass a signal/memo directly.
- Newly integrated `primitives`-only expansion exports:
  - UI components and helpers: `Meter`, `SearchHighlight`, `matches_search`, `ColorSwatch`, `ColorContrast`, `ColorSwatchPicker` (`SwatchOption`, `value: Controlled<Option<Rgb>>`, `on_value_change: Callback<Option<Rgb>>`), `ColorField` (`value: Controlled<String>`), `Rating` (`value: Controlled<u8>`, where `0` represents unrated/controlled-empty), `AnnotatedText` (`AnnotatedTextVariant`), `ActivityCalendar`, `CodeComparison`, `BorderBeam`, and `CircuitBoard`.
  - Blocks and theme helpers: `RecordsWorkspace`, `RecordSummary`, `CapacityInspector`, `use_persisted_preset`, and `PresetSelection`.

## Phase 10 Wave 10C API additions & behavioural updates

- **Role-based `SurfaceStyle` inheritance:** Added `SurfaceRole` (`Action`, `Field`, `Badge`, `Panel`, `Overlay`) and `resolve_surface(explicit, scope, role)` in `ariadyne_ui::surface` (re-exported in `prelude`). Expanded `surface: Option<SurfaceStyle>` (inheriting from `ThemeScope` by role) across `Button`, `ButtonGroup`, `ButtonGroupItem`, `Card`, `CardAction`, `Badge`, `Input`, `Textarea`, `DialogContent`, `PopoverContent`, `DropdownMenuContent`, `DropdownMenuSubContent`, and `Tabs`.
- **Financial typography & semantic market roles:** Added `MarketRole`, `ExecutionTone`, `NumericText`, `NumericAlign`, `NumericTone`, `ChangeIndicator`, `ChangeDirection`, and `format_change_value` (`primitives`), backed by 20 WCAG-validated `--v-market-*` / `--v-exec-*` tokens distinct from form validation `--v-danger-ink`.
- **Presentation precedence, nested scopes & table density:** `ThemeScope` now restores saved `density` and `motion` from `ThemePreferences` using the same precedence as `AppearanceProvider` (`explicit prop -> preset -> preferences -> parent -> defaults`); portaled `Toast` inherits effective `density`/`motion`/`surface`; nested light-in-dark / dark-in-light scopes are isolated via bounded `@scope` blocks; `Table` honours `--table-row` and `--table-head` while preserving `44×44` coarse-pointer touch targets.
- **Foreground WebGL2 priority yield:** Added `acquire_foreground_yield`, `ForegroundYieldGuard`, `decorative_yielded`, `on_decorative_resume`, and `DecorativeResumeGuard` (`ariadyne_ui::motion` / `prelude`), automatically acquired by modal overlays so decorative WebGL2 scenes pause without losing GL contexts.

## Phase 10 Wave 10B-2 API changes

### 1. Attempt-token `SubmitGuard` (`ariadyne_ui::blocks::order`)

`SubmitGuard` now encapsulates its state behind private fields and requires an active `SubmitAttempt` token returned by `begin()` so `commit()` cannot succeed before a submission starts, after an `abort()`, or from a stale retry:

- Use read-only accessors `idempotency_key()`, `is_in_flight()`, `committed_receipt()`, `submit_count()`, and `blocked_duplicates()`.
- `Clone` was removed from `SubmitGuard` so active attempt tokens cannot be duplicated across guards.
- `try_begin()` / `abort_in_flight()` were replaced with `begin() -> Result<SubmitAttempt, SubmitOutcome>`, `commit(attempt, receipt) -> SubmitOutcome`, and `abort(attempt) -> bool` (plus `SubmitOutcome::RejectedStaleAttempt`).

```rust
// Before
if guard.try_begin() == SubmitOutcome::Accepted {
    guard.commit("rcpt-1");
}

// After
if let Ok(attempt) = guard.begin() {
    guard.commit(attempt, "rcpt-1");
}
```

### 2. Reactive `disabled: ReadSignal<bool>` on `DatePicker`

`DatePicker::disabled` now accepts `ReadSignal<bool>` (existing `bool` literal callers remain source-compatible). Disabling an open picker immediately closes its popover and guards selection/clear callbacks.

---

## Slice 3B API changes (D17)

### 1. Typed `ButtonType` replacing `r#type: &'static str`

Action components now accept the `ButtonType` enum (`ButtonType::Button`, `ButtonType::Submit`, `ButtonType::Reset`) instead of raw string literals:

- `Button`
- `CardAction`
- `ButtonGroupItem`
- `InputGroupButton`
- `BubbleReaction`
- `HeroButton`
- `MessageScrollerJump`

```rust
// Before
Button { r#type: "submit", "Save" }

// After
Button { r#type: ButtonType::Submit, "Save" }
```

### 2. Reactive `disabled: ReadSignal<bool>` on `Button`, `Input`, and `InputControl`

`disabled` on `Button`, `Input`, and `InputControl` is now `ReadSignal<bool>`:

- Literal booleans (`disabled: true` / `disabled: false` or omitted) continue to compile unchanged via Dioxus `ReadSignal::from`.
- `Signal<bool>` and `Memo<bool>` can now be passed directly without cloning or forcing parent components to re-render when disabled state changes.

### 3. `#[props(into)]` and `#[props(default)]` ergonomics

String props on commonly composed controls now use `#[props(into)]` so callers can pass `&'static str` literals without `.to_string()`:

- `Tabs` (`default_value: Option<String>`)
- `TabsTrigger` and `TabsContent` (`value: String`)
- `Select` (`default_value: Option<String>`)
- Chart components: `BarChart` (`caption`, `description`, `empty_message`), `Chart` (`caption`), `ChartLine` (`caption`), `ChartRing` (`caption`, `unit`), `ChartDataTable` (`caption`), and `ChartDatasetSelect` (`label`)

Slice 3B allowed callers to omit these optional signals for local state. Wave 10D preserves omission through `Controlled<T>`.

- `Tabs::value`
- `Select::value`
- `Select::open`

```rust
// Before
Select {
    value: None,
    open: None,
    default_value: Some("daily".to_string()),
    // ...
}

// After
Select {
    default_value: "daily",
    // ...
}
```

### 4. `ThemeScope` `preset` prop and theme builder helpers

`ThemeScope` now accepts `preset: ReadSignal<Option<PresentationPreset>>` with per-axis inheritance:

1. Explicit `density`, `motion`, or `surface` prop on `ThemeScope`
2. `preset` axis override (`PresentationPreset::with_density`, `with_motion`, `with_surface`)
3. Parent `ThemeScope` value
4. Default (`Density::Standard`, `MotionPolicy::Inherit`, `None`)

Theme construction and inspection ergonomics added in Slice 3B:

- `ThemeContext` implements `std::fmt::Debug`
- `ThemeId` implements `AsRef<str>` and `From<ThemeId> for String`
- `ThemeSurfaces::new(canvas, paper, inset)`
- `ThemeAccents::new(pink, olive, blue, yellow)`
- `ThemeVariant::new(id, name, mode, surfaces, foreground_seed, accents)` plus fluent `with_ink_pole`, `with_semantics`, `with_charts`, `with_structure`, `with_scrim`, and `with_overrides` builders
- `ThemeSpec::new(id, name, description, light, dark)` plus `with_attribution` and `with_extra_variant`

### 5. `#[must_use]` annotations and `Hash` derives

Pure constructors, builders, resolvers, and money/theme helpers across `surface`, `theme`, `chart`, and `blocks` are annotated with `#[must_use]` so dropped results warn at compile time.

Core enum types now derive `Hash` alongside `Clone`, `Copy`, `Debug`, `PartialEq`, and `Eq`, including:

- Controls: `ButtonVariant`, `ButtonSize`, `ButtonShape`, `ButtonType`, `InputVariant`, `InputSize`, `InputWrapperAs`, `TabsVariant`, `TabsOrientation`, `TabsActivationMode`, `TabsDir`, `SelectPosition`
- Surfaces & themes: `ControlRadius`, `SurfaceTreatment`, `Density`, `MotionPolicy`, `ChartRole`, `ThemeRole`, `ContrastBackground`
- Charts & blocks: `ChartBarVariant`, `ChartLinePathVariant`, `ChartRingRole`, `ChartCurve`, `BarChartVariant`, `MetricsViewMode`, `MoneyParseError`, `QuantityParseError`

### 6. Chart builder constructors and `ChartRingRole` conversion

- `ChartDatasetOption::new(value, label)`
- `ChartDatum::with_note(note)` and `ChartDatum::with_variant(variant)`
- `ChartSlice::new(label, value)` and `ChartSlice::with_role(role)`
- `ChartRingSegment::new(label, value, role)`
- `ChartSummary::new(label, value)` and `ChartSummary::with_detail(detail)`
- `From<ChartRole> for ChartRingRole` (e.g. `ChartRingRole::from(ChartRole::Positive)`)

### 7. Enriched `ariadyne_ui::prelude` and new `ariadyne_ui::blocks`

`ariadyne_ui::prelude` now re-exports:

- `blocks` (under `#[cfg(feature = "primitives")]`)
- Theme builders and scope types: `Rgb`, `Rgba`, `ColorParseError`, `ThemeId`, `ThemeSurfaces`, `ThemeAccents`, `RoleOverrides`, `ThemeSpec`, `ThemeVariant`, `ThemePreferences`, `ThemeStorage`, `ThemeContext`, `ThemeScope`, `ThemeScopePresentation`, `ThemeError`, `ThemeMode`, `ChartRole`, `Density`, `MotionPolicy`, `PresentationPreset`, `ResolvedPresentation`, `ResolvedTheme`, `use_theme`, `use_theme_scope_presentation`
- Surface geometry types (`Corner`, `CornerSpec`, `SurfaceStyle`, `SurfaceTreatment`, `ControlRadius`, `ContentClearance`, `PhysicalCorners`, `PhysicalCuts`) and positioning helpers (`Align`, `Padding`, `Side`, `Sticky`)

The new `ariadyne_ui::blocks` module provides reusable workflow presets (`login`, `form_wizard`, `order`, `dashboard`) strictly under `--no-default-features --features primitives`:

- `login`: `LoginBlock`, `PasswordField`, `LoginCredentials` (with redacted `Debug`), `LoginAuthState`, `LoginValidation`, `validate_login_credentials`
- `form_wizard`: `FormWizardShell`, `StepIndicator`, `FormErrorSummary`, `ReviewSummaryList`, `WizardStep`, `FormFieldError`, `ReviewRow`, `wizard_step_progress`, `field_error_for`
- `order`: `OrderLayoutShell`, `OrderTotalsCard`, `OrderReviewCard`, `MoneyCents`, `DraftMoneyInput`, `SubmitGuard`, `SubmitOutcome`, `OrderTotals`, `parse_money_cents`, `format_money_cents`, `compute_bps_tax`, `compute_order_totals`, `parse_quantity_in_range`
- `dashboard`: `DashboardShell`, `MetricCard`, `DashboardToolbar`, `SwitchableMetricsPanel`, `DashboardLegendItem`, `IntervalMetric`, `MetricsViewMode`, `build_interval_series`

---

## Earlier Slice 2A & 2B migrations

| Earlier API | Replacement | Slice |
| --- | --- | --- |
| `ui::appearance_tokens` | `ariadyne_ui::theme` (`ThemeSpec`, `ThemeVariant`, `resolve_theme`, `resolve_variant`) | 2A |
| `AppearanceSettings`, `PaletteName` | `ThemePreferences`, `ThemeSpec` / `theme_id` (`"paper"`, `"tide"`, `"grove"`, `"clay"`, `"orchid"`, `"graphite"`, `"rose-pine"`, `"rose-pine-moon"`, custom) | 2A |
| `ChartRingColor` | `ChartRingRole` (semantic `--chart-*` tokens + `Track`) | 2A |
| Flat radius-only control styling | `CornerSpec` / `SurfaceStyle` (supports square, soft, round, pill, diagonal/uniform cuts, and asymmetric corners) | 2B |
| Combined appearance state | Independent `Density`, `MotionPolicy`, and `PresentationPreset` axes via `ThemeScope` | 2B |
| Legacy React JSX code exporters in `bento_grid` & `shape_artwork` | Rust/Dioxus 0.7 RSX exporters (`export_bento`, `shape_artwork_code`) | 2B |

---

## Decision D1: Publishing & Release Checklist

### D1 Publishing Status

Following [ADR-003](adr/ADR-003-drop-dioxus-primitives-and-upstream-parity-tooling.md), `ariadyne-ui` has **zero external Git dependencies**: `dioxus-primitives` has been dropped completely and replaced with internal workspace primitives (`ariadyne-attributes`, `attributes::merge`, `controlled::use_controlled`, and a native `CheckboxState`).

- **`CheckboxState` compatibility:** `ariadyne_ui::ui::CheckboxState` keeps the exact same path, variants (`Checked`, `Indeterminate`, `Unchecked`), `From<CheckboxState> for bool`, and `Not` implementations, plus additive `Default`, `Eq`, and `Hash` derives. Both `primitives` and `overlays` re-export the same nominal type.
- **Crates.io readiness:** `publish = false` remains set intentionally in [the workspace manifest](../Cargo.toml) pending the explicit crates.io release decision (which will publish all **11** workspace crates under [ADR-002](adr/ADR-002-internal-tier-subcrates.md) + [ADR-003](adr/ADR-003-drop-dioxus-primitives-and-upstream-parity-tooling.md) + opt-in `ariadyne-grid` + opt-in `ariadyne-workflow-editor` in topological order: `ariadyne-attributes` → `ariadyne-foundation` → `ariadyne-primitives` → `ariadyne-organisms` → `ariadyne-overlays` → `ariadyne-effects` → `ariadyne-charts` → `ariadyne-webgl` → `ariadyne-grid` → `ariadyne-workflow-editor` → `ariadyne-ui`, with explicit versions on internal workspace dependencies). Consumers can pin the `v0.2.0` Git tag or a commit revision.

### Phase 11D Compatibility & Distribution Matrix

Verified on `f5e59089` (`main`, post-[ADR-003](adr/ADR-003-drop-dioxus-primitives-and-upstream-parity-tooling.md) 9-crate workspace, zero Git dependencies):

| Dimension | Verified value / policy |
| --- | --- |
| Rust & edition | `rustc 1.98.0`, Edition `2024` (`rust-version = "1.98"`) |
| Dioxus pin policy | Exact pins `dioxus = "=0.7.10"`, `dioxus-ssr = "=0.7.10"`, `dioxus-rsx = "=0.7.10"`. Empirical probe against `dioxus = "0.7.12"` failed resolution because crates.io's `0.7.x` line for `dioxus`, `dioxus-rsx`, `dioxus-web`, and `dioxus-ssr` tops out at `0.7.10` (next published versions are `0.8.0-alpha.*`; only `dioxus-asset-resolver` and `dx` CLI shipped `0.7.12`). |
| Dioxus CLI | Tested with `dx 0.7.12` (emits a version mismatch warning against `dioxus 0.7.10` but builds cleanly). |
| Targets | `wasm32-unknown-unknown` (web SPA) and native SSR (`dioxus-ssr = "=0.7.10"`). |
| Cargo features | `primitives`, `organisms`, `core`, `overlays`, `charts`, `effects`, `webgl`, `full` (default), opt-in `grid` (`crates/ariadyne-grid`) and `workflow-editor` (`crates/ariadyne-workflow-editor`) excluded from `primitives`/`core`/`full`, opt-in `embedded-styles`, `morph-metrics`. |
| Clean Git installs | Verified outside workspace without path patches for `primitives`, `overlays`, `embedded-styles` (`consumer_11a.test.mjs`, `4/4` non-embedded + `4/4` embedded, `0` skips), and default-features `full` without a copied `Cargo.lock` (`173/173` crates compiled, fonts + `ariadyne.css` copied, `0` `focus-trap.js`). |
| `manganis` path length | Longest asset path under `~/.cargo/git/checkouts/ariadyne-ui-*/f5e5908/crates/ariadyne-ui/assets/` is **136 bytes** (`bricolage-grotesque-variable.woff2`), well below the 256-byte `ConstStr` limit. |
| Missing-feature diagnostic | Importing `ariadyne_ui::ui::Dialog` with `--no-default-features --features primitives` yields `error[E0432]: unresolved import ariadyne_ui::ui::Dialog`. |
| Verified upgrade path | Pinned consumer upgraded `1b2f5f60 → f5e59089` via `rev` bump + `cargo update`: removed `dioxus-primitives`, `dioxus-attributes`, `dioxus-sdk-time`, `palette*`, `phf*`, `tracing-*`, and related transitive crates from `Cargo.lock`, resolved `ariadyne-attributes v0.1.0`, rebuilt with `0` `focus-trap.js`, and passed Playwright tab ID / `force_mount` draft / `ThemeScope` / nested overlay Escape & focus-restore checks. |
| Publishing / tag status | `publish = false` retained; Git tag `v0.2.0` supersedes the legacy `v0.1.0` tag (`6cf8ec5`) across the 11-crate workspace. Crates.io publication and Tier 2 manual a11y sign-off remain deferred past `v0.2.0`. |

### Release Checklist

- [x] `just check` passes (formatting, native & wasm32 Clippy with `-D warnings`, unit & integration tests, rustdoc, generated CSS/token checks)
- [x] `just check-features` passes across all 9 Cargo feature tiers (including opt-in `grid` and `workflow-editor`) on native and `wasm32-unknown-unknown`
- [x] `just doc` builds with zero warnings across `--all-features`
- [x] `just check-snippets` passes (`doc_snippets` across `primitives`, `core`, `overlays`, `charts`, `grid`, `workflow-editor`, `full`, plus displayed Code tab snippets)
- [x] Minimal-consumer Wasm payload (`primitives` / `core`) verified free of unconditional theme/icon tables and `dioxus-primitives` (`just wasm-budget --json`)
- [x] External Dioxus consumer clean Git install (`primitives`, `overlays`, `embedded-styles`, `full`) and `1b2f5f60 → f5e59089` upgrade verified
- [x] Attribution and license notices verified in [LICENSE](../LICENSE), [NOTICES.txt](../NOTICES.txt), and bundled font OFL files
- [x] `just verify` passed locally (10/10 stages, 0 skips: `-Oz` release docs, gallery, hydration, and Pages-path smoke with `wasm-opt version 134`)
- [ ] `publish = true` crates.io decision and Tier 2 manual screen-reader sign-off (11 workspace crates in topological order; Git `v0.2.0` tagged with `publish = false`)
