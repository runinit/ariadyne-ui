//! Choose one day, a range, or multiple dates from a labelled trigger and calendar popover.
//!
//! Exports [`DatePicker`], [`DatePickerContent`], and [`DatePickerTrigger`], plus
//! [`DatePickerCalendarProps`] and [`format_date_default`]. Selection types ([`CalendarMode`],
//! [`CalendarDate`], [`DateRange`], [`DateMatcher`], [`CalendarMark`]) are shared with
//! [`Calendar`].
//!
//! [`CalendarSelection`] replaces the separate mode, date, range and dates props.
//! [`DatePicker`] composes [`Popover`] and [`Calendar`] for a trigger and calendar popover.

use super::{
    Align, Button, ButtonSize, ButtonVariant, Calendar, CalendarDate, CalendarMark, CalendarMode,
    CalendarSelection, ControlRadius, DateMatcher, DateRange, FieldAppearance, Icon, Padding,
    Popover, PopoverContent, PopoverTrigger, ScrollAreaList, Side, Sticky, icons,
};
use crate::{
    Controlled,
    attributes::{AsChild, merge},
    controlled::{use_controlled_resettable, use_controlled_state},
    motion::{MorphCategory, use_behaviour, use_flow_press, use_morph},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::collections::BTreeMap;

const DEFAULT_PLACEHOLDER: &str = "Pick a date";
const DEFAULT_CLEAR_LABEL: &str = "Clear dates";
const DEFAULT_DONE_LABEL: &str = "Done";
const SCROLL_MAX_HEIGHT: &str =
    "max(160px, calc(var(--radix-popover-content-available-height, 80dvh) - 112px))";

/// Chromium `en-GB` short month abbreviations (`September` is `"Sept"`).
const MONTH_SHORT_EN_GB: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sept", "Oct", "Nov", "Dec",
];

/// Formats a [`CalendarDate`] using `en-GB` short month style (`12 Sept 2026`).
pub fn format_date_default(date: CalendarDate) -> String {
    format!(
        "{} {} {}",
        date.day,
        MONTH_SHORT_EN_GB[(date.month.saturating_sub(1) as usize) % 12],
        date.year
    )
}

/// Formats the trigger summary for single-date mode.
pub(crate) fn format_summary_single(
    date: Option<CalendarDate>,
    placeholder: &str,
    format: impl Fn(CalendarDate) -> String,
) -> String {
    match date {
        Some(d) => format(d),
        None => placeholder.to_string(),
    }
}

/// Formats the trigger summary for range mode using an en-dash separator.
pub(crate) fn format_summary_range(
    range: Option<DateRange>,
    placeholder: &str,
    format: impl Fn(CalendarDate) -> String,
) -> String {
    match range.and_then(|r| r.from.map(|from| (from, r.to))) {
        Some((from, Some(to))) => format!("{} – {}", format(from), format(to)),
        Some((from, None)) => format!("{} – Choose end", format(from)),
        None => placeholder.to_string(),
    }
}

/// Formats the trigger summary for multiple-date mode.
pub(crate) fn format_summary_multiple(dates: &[CalendarDate], placeholder: &str) -> String {
    match dates.len() {
        0 => placeholder.to_string(),
        1 => "1 day selected".to_string(),
        n => format!("{n} days selected"),
    }
}

/// Returns whether the footer Clear button should be disabled.
pub(crate) fn is_clear_disabled(
    has_value: bool,
    required: bool,
    mode: CalendarMode,
    min: Option<usize>,
) -> bool {
    !has_value || required || (mode == CalendarMode::Multiple && min.unwrap_or(0) > 0)
}

/// Calendar options forwarded by [`DatePicker`] to its inner [`Calendar`].
#[derive(Clone, PartialEq)]
pub struct DatePickerCalendarProps {
    /// Controlled displayed month.
    pub month: Controlled<CalendarDate>,
    /// Initial displayed month when uncontrolled (overrides selected date's month).
    pub default_month: Option<CalendarDate>,
    /// Called when the displayed month changes.
    pub on_month_change: Callback<CalendarDate>,
    /// Date highlighted as today. Defaults to the local date in browsers.
    pub today: Option<CalendarDate>,
    /// Earliest navigable month (inclusive).
    pub start_month: Option<CalendarDate>,
    /// Latest navigable month (inclusive).
    pub end_month: Option<CalendarDate>,
    /// Number of consecutive months shown side by side.
    pub number_of_months: usize,
    /// Show ISO week numbers in the leading column.
    pub show_week_number: bool,
    /// Show clickable days from adjacent months.
    pub show_outside_days: bool,
    /// First day of the week (`0` = Sunday, `1` = Monday).
    pub week_starts_on: u8,
    /// Require at least one day to remain selected.
    pub required: bool,
    /// Minimum days for `multiple` or nights for `range` mode (range defaults to `1`).
    pub min: Option<usize>,
    /// Maximum days for `multiple` or nights for `range` mode.
    pub max: Option<usize>,
    /// Prevent a range from spanning any disabled date.
    pub exclude_disabled: bool,
    /// Clicking a day when a full range is selected starts a fresh range.
    pub reset_on_select: bool,
    /// Matchers for dates that cannot be selected.
    pub disabled_dates: Vec<DateMatcher>,
    /// Colour dot marks keyed by ISO date (`YYYY-MM-DD`).
    pub marks: BTreeMap<String, CalendarMark>,
    /// Animate selection contour morphing and month transitions when motion is allowed.
    pub animate: bool,
    /// Additional attributes forwarded onto the inner [`Calendar`] root element.
    pub attributes: Vec<Attribute>,
}

impl Default for DatePickerCalendarProps {
    fn default() -> Self {
        Self {
            month: Controlled::Uncontrolled,
            default_month: None,
            on_month_change: Callback::default(),
            today: None,
            start_month: None,
            end_month: None,
            number_of_months: 1,
            show_week_number: true,
            show_outside_days: false,
            week_starts_on: 1,
            required: false,
            min: None,
            max: None,
            exclude_disabled: false,
            reset_on_select: false,
            disabled_dates: Vec::new(),
            marks: BTreeMap::new(),
            animate: true,
            attributes: Vec::new(),
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn focus_calendar_day(calendar_el: &web_sys::Element) {
    use wasm_bindgen::JsCast;
    if let Ok(Some(node)) =
        calendar_el.query_selector(r#"[data-slot="calendar-day"][tabindex="0"]"#)
        && let Ok(day) = node.dyn_into::<web_sys::HtmlElement>()
        && !day.hidden()
        && day.get_attribute("disabled").is_none()
    {
        let _ = day.focus();
    }
}

/// Moves focus to the calendar's roving day target after `PopoverContent` opens in the top layer.
#[component]
fn CalendarAutoFocus(mut calendar_el: Signal<Option<web_sys::Element>>) -> Element {
    let mut done = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(el) = calendar_el()
                && !*done.peek()
            {
                done.set(true);
                focus_calendar_day(&el);
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (calendar_el, &mut done);
        }
    });
    use_drop(move || {
        let _ = calendar_el.try_write().map(|mut s| *s = None);
    });
    rsx! {}
}

// Calendar events can still arrive while a disabled popover is exiting.
fn use_picker_selection(
    disabled: ReadSignal<bool>,
    selection: Controlled<CalendarSelection>,
    default: CalendarSelection,
    on_change: Callback<CalendarSelection>,
) -> (
    Memo<CalendarSelection>,
    Callback<CalendarSelection>,
    Callback<()>,
) {
    let (current, set, reset) = use_controlled_resettable(selection, default, on_change);
    let change = use_callback(move |next| {
        if !*disabled.peek() {
            set.call(next);
        }
    });
    (current, change, reset)
}

/// Interactive trigger + popover calendar field supporting `single`, `range`, and `multiple`
/// date selection.
///
/// With `name`, hidden inputs submit ISO dates (`YYYY-MM-DD`). A single selection uses
/// `name`, a range uses `{name}-from` and `{name}-to`, and missing endpoints submit an
/// empty string. Multiple selection repeats `name` once per day in selection order.
/// A form reset restores the initial uncontrolled selection.
#[component]
pub fn DatePicker(
    /// Caller-owned selection. Its variant determines the selection mode, even when empty.
    #[props(default, into)]
    selection: Controlled<CalendarSelection>,
    /// Initial selection and mode when uncontrolled.
    #[props(default)]
    default_selection: CalendarSelection,
    /// Receives changes in the current selection mode.
    #[props(default)]
    on_selection_change: Callback<CalendarSelection>,
    /// Controlled open state of the popover.
    #[props(default, into)]
    open: Controlled<bool>,
    /// Name used for the hidden form fields. Omit to skip form submission.
    #[props(default, into)]
    name: Option<String>,
    /// ID of an external form to associate with submission and reset.
    #[props(default, into)]
    form: Option<String>,
    /// Initial open state when uncontrolled.
    #[props(default)]
    default_open: bool,
    /// Called whenever the popover opens or closes.
    #[props(default)]
    on_open_change: Callback<bool>,
    /// Placeholder text shown when no date is selected.
    #[props(default)]
    placeholder: Option<String>,
    /// Closes the popover and prevents opening or changing the selection while disabled.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Custom formatter used for each day in the trigger summary.
    #[props(default)]
    format_date: Option<Callback<CalendarDate, String>>,
    /// Additional attributes forwarded onto [`DatePickerTrigger`].
    #[props(default)]
    trigger_attributes: Vec<Attribute>,
    /// Label for the footer clear action.
    #[props(default)]
    clear_label: Option<String>,
    /// Label for the footer confirm action in `multiple` mode.
    #[props(default)]
    done_label: Option<String>,
    /// Configuration forwarded to the inner [`Calendar`].
    #[props(default)]
    calendar_props: DatePickerCalendarProps,
    /// Surface treatment shared across form controls.
    appearance: Option<FieldAppearance>,
    /// Corner radius override applied to the root control.
    radius: Option<ControlRadius>,
    /// Forwarded attributes merged onto the root wrapper element.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    let (open_state, set_open_state) = use_controlled_state(open, default_open, on_open_change);
    let popover_open = use_memo(move || !disabled() && open_state());
    use_effect(move || {
        if disabled() && *open_state.peek() {
            set_open_state.call(false);
        }
    });
    let set_open = use_callback(move |next: bool| {
        if *disabled.peek() {
            return;
        }
        set_open_state.call(next);
    });

    let (current, change, reset) =
        use_picker_selection(disabled, selection, default_selection, on_selection_change);
    let calendar_selection = use_hook(|| ReadSignal::from(current));
    let mut host = use_signal(|| None);
    let mount = use_behaviour(move |element| host.set(Some(element)));
    let reset_host = use_hook(|| ReadSignal::from(host));
    crate::form::use_form_reset(reset_host, form.clone(), reset);

    let placeholder_text = placeholder.unwrap_or_else(|| DEFAULT_PLACEHOLDER.to_string());
    let clear_text = clear_label.unwrap_or_else(|| DEFAULT_CLEAR_LABEL.to_string());
    let done_text = done_label.unwrap_or_else(|| DEFAULT_DONE_LABEL.to_string());
    let fmt = move |d: CalendarDate| match format_date {
        Some(cb) => cb.call(d),
        None => format_date_default(d),
    };

    let selected = current.read();
    let mode = selected.mode();
    let summary = match &*selected {
        CalendarSelection::Single(date) => format_summary_single(*date, &placeholder_text, fmt),
        CalendarSelection::Range(range) => format_summary_range(*range, &placeholder_text, fmt),
        CalendarSelection::Multiple(dates) => format_summary_multiple(dates, &placeholder_text),
    };
    let clear_disabled = is_clear_disabled(
        !selected.is_empty(),
        calendar_props.required,
        mode,
        calendar_props.min,
    );
    let fields = match (name, &*selected) {
        (None, _) => Vec::new(),
        (Some(name), CalendarSelection::Single(date)) => {
            vec![(name, date.map(CalendarDate::to_iso).unwrap_or_default())]
        }
        (Some(name), CalendarSelection::Range(range)) => {
            let range = range.unwrap_or_default();
            vec![
                (
                    format!("{name}-from"),
                    range.from.map(CalendarDate::to_iso).unwrap_or_default(),
                ),
                (
                    format!("{name}-to"),
                    range.to.map(CalendarDate::to_iso).unwrap_or_default(),
                ),
            ]
        }
        (Some(name), CalendarSelection::Multiple(dates)) => dates
            .iter()
            .map(|date| (name.clone(), date.to_iso()))
            .collect(),
    };
    let resolved_min = match mode {
        CalendarMode::Range => Some(calendar_props.min.unwrap_or(1)),
        CalendarMode::Single | CalendarMode::Multiple => calendar_props.min,
    };

    #[cfg_attr(
        not(target_arch = "wasm32"),
        expect(unused_mut, reason = "written inside wasm onmounted handler")
    )]
    let mut calendar_el = use_signal(|| None::<web_sys::Element>);
    let calendar_auto_focus = attributes!(div {
        onmounted: move |_event: MountedEvent| {
            #[cfg(target_arch = "wasm32")]
            calendar_el.set(_event.data().downcast::<web_sys::Element>().cloned());
        }
    });
    let merged_calendar_attrs = merge(vec![calendar_auto_focus, calendar_props.attributes.clone()]);

    let mut root_base = attributes!(div {
        class: "v-menuhost",
        "data-slot": "date-picker",
        "data-selection-mode": mode.as_str(),
        "data-appearance": appearance.map(ariadyne_primitives::__internal::field_appearance_name),
        "data-part": "root",
        "data-datepicker": "",
        onmounted: mount,
    });
    root_base.extend(radius.map(ControlRadius::style));
    let root_attrs = merge(vec![root_base, attributes]);

    rsx! {
        Popover {
            open: popover_open,
            on_open_change: move |next| set_open.call(next),
            div { ..root_attrs,
                for (index, (field, value)) in fields.into_iter().enumerate() {
                    input {
                        key: "{index}",
                        r#type: "hidden",
                        name: field,
                        form: form.clone(),
                        value,
                        disabled: disabled(),
                    }
                }
                DatePickerTrigger {
                    appearance,
                    disabled,
                    attributes: trigger_attributes,
                    Icon { icon: icons::CALENDAR }
                    span { "data-value": "", "{summary}" }
                    Icon { icon: icons::CHEVRON_DOWN }
                }
                DatePickerContent {
                    ScrollAreaList {
                        class: "v-datepicker__scroll",
                        max_height: SCROLL_MAX_HEIGHT.to_string(),
                        viewport_attributes: attributes!(div {
                            aria_label: "Choose dates",
                            tabindex: "-1",
                        }),
                        Calendar {
                            selection: calendar_selection,
                            on_selection_change: move |next: CalendarSelection| {
                                let close = match &next {
                                    CalendarSelection::Single(_) => true,
                                    CalendarSelection::Range(range) => range.is_some_and(|r| r.from.is_some() && r.to.is_some()),
                                    CalendarSelection::Multiple(_) => false,
                                };
                                change.call(next);
                                if close {
                                    set_open.call(false);
                                }
                            },
                            month: calendar_props.month,
                            default_month: calendar_props.default_month,
                            on_month_change: calendar_props.on_month_change,
                            today: calendar_props.today,
                            start_month: calendar_props.start_month,
                            end_month: calendar_props.end_month,
                            number_of_months: calendar_props.number_of_months,
                            show_week_number: calendar_props.show_week_number,
                            show_outside_days: calendar_props.show_outside_days,
                            week_starts_on: calendar_props.week_starts_on,
                            required: calendar_props.required,
                            min: resolved_min,
                            max: calendar_props.max,
                            exclude_disabled: calendar_props.exclude_disabled,
                            reset_on_select: calendar_props.reset_on_select,
                            disabled,
                            disabled_dates: calendar_props.disabled_dates,
                            marks: calendar_props.marks,
                            animate: calendar_props.animate,
                            attributes: merged_calendar_attrs,
                        }
                        CalendarAutoFocus { calendar_el }
                    }
                    div { class: "v-datepicker__footer",
                        Button {
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Ghost,
                            disabled: disabled() || clear_disabled,
                            onclick: move |_| {
                                if *disabled.peek() {
                                    return;
                                }
                                change.call(match mode {
                                    CalendarMode::Single => CalendarSelection::single(None),
                                    CalendarMode::Range => CalendarSelection::range(None),
                                    CalendarMode::Multiple => CalendarSelection::multiple(Vec::new()),
                                });
                                set_open.call(false);
                            },
                            "{clear_text}"
                        }
                        if mode == CalendarMode::Multiple {
                            Button {
                                size: ButtonSize::Sm,
                                disabled: disabled(),
                                onclick: move |_| set_open.call(false),
                                "{done_text}"
                            }
                        } else {
                            span { class: "v-datepicker__hint",
                                if mode == CalendarMode::Range {
                                    "Choose a start and end"
                                } else {
                                    "Choose one day"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Button that opens the [`DatePicker`] calendar popover, with morph outline and press motion.
#[component]
pub fn DatePickerTrigger(
    /// Surface treatment shared across form controls.
    appearance: Option<FieldAppearance>,
    /// Corner radius override applied directly to the trigger button.
    radius: Option<ControlRadius>,
    /// Disables the trigger button.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    /// Forwarded attributes merged onto the trigger button.
    #[props(extends = GlobalAttributes, extends = button)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Buttons);
    let press = use_flow_press();

    let mut base = attributes!(button {
        class: "v-select",
        "data-slot": "date-picker-trigger",
        "data-motion": (appearance == Some(FieldAppearance::Editorial)).then_some("off"),
        "data-appearance": appearance.map(ariadyne_primitives::__internal::field_appearance_name),
        "data-part": "trigger",
        disabled: disabled(),
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            press.call(event);
        },
    });
    base.extend(radius.map(ControlRadius::style));
    let merged = merge(vec![base, attributes]);

    rsx! {
        PopoverTrigger {
            r#as,
            attributes: merged,
            {children}
        }
    }
}

/// Floating popover panel housing the [`DatePicker`]'s scrollable calendar and footer actions.
#[component]
pub fn DatePickerContent(
    /// Preferred side relative to the trigger.
    #[props(default = Side::Bottom)]
    side: Side,
    /// Distance in pixels from the trigger along the main axis.
    #[props(default = 8.0)]
    side_offset: f64,
    /// Preferred alignment along the cross axis.
    #[props(default = Align::Start)]
    align: Align,
    /// Offset in pixels along the alignment axis.
    #[props(default = 0.0)]
    align_offset: f64,
    /// Flip and shift to stay within the viewport.
    #[props(default = true)]
    avoid_collisions: bool,
    /// Padding kept clear inside the viewport edge.
    #[props(default = Padding::all(12.0))]
    collision_padding: Padding,
    /// Whether collision shifting stops at the anchor edge (`Partial`) or always stays visible
    /// (`Always`).
    #[props(default = Sticky::Partial)]
    sticky: Sticky,
    /// Present the wrapper in the browser top layer (`popover="manual"`).
    #[props(default = true)]
    portal: bool,
    /// Hide the overlay when its anchor scrolls completely outside the viewport.
    #[props(default)]
    hide_when_detached: bool,
    /// Override `PopoverPortal`'s `force_mount` setting.
    force_mount: Option<bool>,
    /// Forwarded attributes merged onto the content dialog element.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        "data-slot": "date-picker-content",
        "data-part": "content",
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        PopoverContent {
            side,
            side_offset,
            align,
            align_offset,
            avoid_collisions,
            collision_padding,
            sticky,
            portal,
            hide_when_detached,
            force_mount,
            attributes: merged,
            {children}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(year: i32, month: u8, day: u8) -> CalendarDate {
        CalendarDate::new(year, month, day).unwrap_or(CalendarDate { year, month, day })
    }

    #[test]
    fn pending_selection_and_clear_callbacks_observe_disabled_before_rerender() {
        type Controls = (Signal<bool>, Callback<CalendarSelection>, Signal<usize>);
        let mut dom = VirtualDom::new(|| {
            let disabled = use_signal(|| false);
            let mut calls = use_signal(|| 0usize);
            let on_change = use_callback(move |_| calls += 1);
            let (current, change, _) = use_picker_selection(
                disabled.into(),
                Controlled::Uncontrolled,
                d(2026, 9, 12).into(),
                on_change,
            );
            provide_context((disabled, change, calls));
            let summary =
                format_summary_single(current().as_single(), "Empty", format_date_default);
            rsx! { "{summary}" }
        });
        dom.rebuild_in_place();
        let (mut disabled, change, calls) = dom.in_scope(ScopeId::APP, consume_context::<Controls>);
        dom.in_runtime(|| {
            disabled.set(true);
            change.call(d(2026, 9, 13).into());
            change.call(CalendarSelection::default());
            assert_eq!(*calls.peek(), 0);
        });
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert!(dioxus_ssr::render(&dom).contains("12 Sept 2026"));
        dom.in_runtime(|| {
            disabled.set(false);
            change.call(d(2026, 9, 13).into());
            assert_eq!(*calls.peek(), 1);
        });
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert!(dioxus_ssr::render(&dom).contains("13 Sept 2026"));
    }

    #[test]
    fn form_fields_use_iso_dates_and_preserve_empty_endpoints() {
        let mut dom = VirtualDom::new(|| {
            let start = d(2026, 9, 12);
            let end = d(2026, 10, 1);
            rsx! {
                DatePicker { name: "empty" }
                DatePicker { name: "day", selection: start, form: "booking" }
                DatePicker { name: "stay", default_selection: DateRange::new(Some(start), None).into() }
                DatePicker { name: "days", selection: vec![start, end], disabled: true }
                DatePicker { selection: start }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        let fields: Vec<_> = html
            .split("<input ")
            .skip(1)
            .map(|tag| tag.split('>').next().unwrap())
            .collect();
        assert_eq!(fields.len(), 6, "{fields:?}");
        for (field, (name, value)) in fields.iter().zip([
            ("empty", ""),
            ("day", "2026-09-12"),
            ("stay-from", "2026-09-12"),
            ("stay-to", ""),
            ("days", "2026-09-12"),
            ("days", "2026-10-01"),
        ]) {
            assert!(field.contains(r#"type="hidden""#), "{field}");
            assert!(field.contains(&format!(r#"name="{name}""#)), "{field}");
            assert!(field.contains(&format!(r#"value="{value}""#)), "{field}");
            assert_eq!(field.contains("disabled"), name == "days", "{field}");
        }
        assert!(fields[1].contains(r#"form="booking""#));
    }

    #[test]
    fn default_formatter_matches_en_gb_short_months() {
        assert_eq!(format_date_default(d(2026, 1, 5)), "5 Jan 2026");
        assert_eq!(format_date_default(d(2026, 9, 12)), "12 Sept 2026");
        assert_eq!(format_date_default(d(2026, 10, 3)), "3 Oct 2026");
    }

    #[test]
    fn summary_formatting_for_all_modes() {
        assert_eq!(
            format_summary_single(None, "Pick a date", format_date_default),
            "Pick a date"
        );
        assert_eq!(
            format_summary_single(Some(d(2026, 9, 12)), "Pick a date", format_date_default),
            "12 Sept 2026"
        );
        assert_eq!(
            format_summary_range(None, "Dates", format_date_default),
            "Dates"
        );
        assert_eq!(
            format_summary_range(
                Some(DateRange::new(Some(d(2026, 9, 29)), None)),
                "Dates",
                format_date_default
            ),
            "29 Sept 2026 – Choose end"
        );
        assert_eq!(
            format_summary_range(
                Some(DateRange::new(Some(d(2026, 9, 29)), Some(d(2026, 10, 3)))),
                "Dates",
                format_date_default
            ),
            "29 Sept 2026 – 3 Oct 2026"
        );
        assert_eq!(format_summary_multiple(&[], "Focus days"), "Focus days");
        assert_eq!(
            format_summary_multiple(&[d(2026, 9, 8)], "Focus days"),
            "1 day selected"
        );
        assert_eq!(
            format_summary_multiple(&[d(2026, 9, 8), d(2026, 9, 15)], "Focus days"),
            "2 days selected"
        );
    }

    #[test]
    fn clear_disabled_rules_match_upstream() {
        assert!(is_clear_disabled(false, false, CalendarMode::Single, None));
        assert!(!is_clear_disabled(true, false, CalendarMode::Single, None));
        assert!(is_clear_disabled(true, true, CalendarMode::Single, None));
        assert!(is_clear_disabled(
            true,
            false,
            CalendarMode::Multiple,
            Some(1)
        ));
        assert!(!is_clear_disabled(
            true,
            false,
            CalendarMode::Multiple,
            Some(0)
        ));
        assert!(!is_clear_disabled(
            true,
            false,
            CalendarMode::Range,
            Some(1)
        ));
    }
}
