//! Choose one day, a range, or multiple dates from a labelled trigger and calendar popover.
//!
//! Exports [`DatePicker`], [`DatePickerContent`], and [`DatePickerTrigger`], plus
//! [`DatePickerCalendarProps`] and [`format_date_default`]. Selection types ([`CalendarMode`],
//! [`CalendarDate`], [`DateRange`], [`DateMatcher`], [`CalendarMark`]) are shared with
//! [`Calendar`].
//!
//! This module composes our ported [`Popover`], [`Calendar`], [`ScrollAreaList`], [`Button`],
//! [`Icon`], [`ControlRadius`], [`FieldAppearance`], [`use_morph`], and [`use_flow_press`] with
//! `dioxus_primitives::use_controlled` rather than wrapping `dioxus_primitives::date_picker`.
//! The primitive depends on `time` (not a dependency of `ariadyne-ui`) and renders a segmented
//! spinbutton input instead of upstream's trigger and calendar popover.
//!
//! Single, range, and multiple selection props (`date` / `range` / `dates` with matching
//! `default_*` and `on_*_change`) mirror [`Calendar`]'s `selected` / `selected_range` /
//! `selected_dates` convention so `Some(signal)` unambiguously distinguishes a controlled empty
//! selection from uncontrolled state.

use super::{
    Align, Button, ButtonSize, ButtonVariant, Calendar, CalendarDate, CalendarMark, CalendarMode,
    ControlRadius, DateMatcher, DateRange, FieldAppearance, Icon, Padding, Popover, PopoverContent,
    PopoverTrigger, ScrollAreaList, Side, Sticky, icons,
};
use crate::{
    attributes::{AsChild, merge},
    motion::{MorphCategory, use_flow_press, use_morph},
};
use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, use_controlled};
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
    pub month: Option<ReadSignal<Option<CalendarDate>>>,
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
    pub disabled: Vec<DateMatcher>,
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
            month: None,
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
            disabled: Vec::new(),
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
fn use_picker_selection<T: Clone + PartialEq + 'static>(
    disabled: ReadSignal<bool>,
    controlled: Option<ReadSignal<T>>,
    default: T,
    on_change: Callback<T>,
) -> (Memo<T>, Callback<T>) {
    let mut internal = use_signal(move || default);
    let current = use_memo(move || match controlled {
        Some(value) => value(),
        None => internal(),
    });
    let change = use_callback(move |next: T| {
        if *disabled.peek() {
            return;
        }
        if controlled.is_none() {
            internal.set(next.clone());
        }
        on_change.call(next);
    });
    (current, change)
}

/// Interactive trigger + popover calendar field supporting `single`, `range`, and `multiple`
/// date selection.
#[component]
pub fn DatePicker(
    /// Selection mode (`single`, `range`, or `multiple`).
    #[props(default)]
    mode: CalendarMode,
    /// Controlled selected date for `single` mode.
    /// Passing `Some(signal)` puts single selection under caller control even when `*signal == None`.
    #[props(default)]
    date: Option<ReadSignal<Option<CalendarDate>>>,
    /// Initial selected date for uncontrolled `single` mode.
    #[props(default)]
    default_date: Option<CalendarDate>,
    /// Called when the single selection changes.
    #[props(default)]
    on_date_change: Callback<Option<CalendarDate>>,
    /// Controlled selected range for `range` mode.
    #[props(default)]
    range: Option<ReadSignal<Option<DateRange>>>,
    /// Initial selected range for uncontrolled `range` mode.
    #[props(default)]
    default_range: Option<DateRange>,
    /// Called when the range selection changes.
    #[props(default)]
    on_range_change: Callback<Option<DateRange>>,
    /// Controlled selected dates for `multiple` mode.
    #[props(default)]
    dates: Option<ReadSignal<Vec<CalendarDate>>>,
    /// Initial selected dates for uncontrolled `multiple` mode.
    #[props(default)]
    default_dates: Option<Vec<CalendarDate>>,
    /// Called when the multiple selection changes.
    #[props(default)]
    on_dates_change: Callback<Vec<CalendarDate>>,
    /// Controlled open state of the popover.
    open: ReadSignal<Option<bool>>,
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
    let (open_state, set_open_state) = use_controlled(open, default_open, on_open_change);
    let popover_open = use_memo(move || Some(!disabled() && open_state()));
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

    let (current_single, change_single) =
        use_picker_selection(disabled, date, default_date, on_date_change);
    let (current_range, change_range) =
        use_picker_selection(disabled, range, default_range, on_range_change);
    let (current_dates, change_dates) = use_picker_selection(
        disabled,
        dates,
        default_dates.unwrap_or_default(),
        on_dates_change,
    );

    let placeholder_text = placeholder.unwrap_or_else(|| DEFAULT_PLACEHOLDER.to_string());
    let clear_text = clear_label.unwrap_or_else(|| DEFAULT_CLEAR_LABEL.to_string());
    let done_text = done_label.unwrap_or_else(|| DEFAULT_DONE_LABEL.to_string());
    let fmt = move |d: CalendarDate| match format_date {
        Some(cb) => cb.call(d),
        None => format_date_default(d),
    };

    let (summary, has_value, initial_month) = match mode {
        CalendarMode::Range => {
            let r = current_range();
            let s = format_summary_range(r, &placeholder_text, fmt);
            let hv = r.is_some_and(|v| v.from.is_some());
            (s, hv, r.and_then(|v| v.from))
        }
        CalendarMode::Multiple => {
            let ds = current_dates();
            let s = format_summary_multiple(&ds, &placeholder_text);
            let hv = !ds.is_empty();
            (s, hv, ds.first().copied())
        }
        CalendarMode::Single => {
            let d = current_single();
            let s = format_summary_single(d, &placeholder_text, fmt);
            let hv = d.is_some();
            (s, hv, d)
        }
    };

    let clear_disabled =
        is_clear_disabled(has_value, calendar_props.required, mode, calendar_props.min);
    let resolved_default_month = calendar_props.default_month.or(initial_month);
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
    let default_month_sig = use_signal(|| None);
    let controlled_month = calendar_props
        .month
        .unwrap_or_else(|| default_month_sig.into());

    let mut root_base = attributes!(div {
        class: "v-menuhost",
        "data-slot": "date-picker",
        "data-selection-mode": mode.as_str(),
        "data-appearance": appearance.map(FieldAppearance::name),
        "data-part": "root",
        "data-datepicker": "",
    });
    root_base.extend(radius.map(ControlRadius::style));
    let root_attrs = merge(vec![root_base, attributes]);

    rsx! {
        Popover {
            open: popover_open,
            on_open_change: move |next| set_open.call(next),
            div { ..root_attrs,
                DatePickerTrigger {
                    appearance,
                    disabled: disabled(),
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
                            mode,
                            selected: (mode == CalendarMode::Single).then_some(current_single.into()),
                            on_select: move |next| {
                                change_single.call(next);
                                set_open.call(false);
                            },
                            selected_range: (mode == CalendarMode::Range).then_some(current_range.into()),
                            on_select_range: move |next| {
                                change_range.call(next);
                                if next.is_some_and(|r| r.from.is_some() && r.to.is_some()) {
                                    set_open.call(false);
                                }
                            },
                            selected_dates: (mode == CalendarMode::Multiple).then_some(current_dates.into()),
                            on_select_dates: change_dates,
                            month: controlled_month,
                            default_month: resolved_default_month,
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
                            disabled: calendar_props.disabled,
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
                                match mode {
                                    CalendarMode::Single => change_single.call(None),
                                    CalendarMode::Range => change_range.call(None),
                                    CalendarMode::Multiple => change_dates.call(Vec::new()),
                                }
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
    disabled: bool,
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
        "data-appearance": appearance.map(FieldAppearance::name),
        "data-part": "trigger",
        disabled,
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
        type Controls = (Signal<bool>, Callback<Option<CalendarDate>>, Signal<usize>);
        let mut dom = VirtualDom::new(|| {
            let disabled = use_signal(|| false);
            let mut calls = use_signal(|| 0usize);
            let on_change = use_callback(move |_| calls += 1);
            let (current, change) =
                use_picker_selection(disabled.into(), None, Some(d(2026, 9, 12)), on_change);
            provide_context((disabled, change, calls));
            let summary = format_summary_single(current(), "Empty", format_date_default);
            rsx! { "{summary}" }
        });
        dom.rebuild_in_place();
        let (mut disabled, change, calls) = dom.in_scope(ScopeId::APP, consume_context::<Controls>);
        dom.in_runtime(|| {
            disabled.set(true);
            change.call(Some(d(2026, 9, 13)));
            change.call(None);
            assert_eq!(*calls.peek(), 0);
        });
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert!(dioxus_ssr::render(&dom).contains("12 Sept 2026"));
        dom.in_runtime(|| {
            disabled.set(false);
            change.call(Some(d(2026, 9, 13)));
            assert_eq!(*calls.peek(), 1);
        });
        dom.render_immediate(&mut dioxus::core::NoOpMutations);
        assert!(dioxus_ssr::render(&dom).contains("13 Sept 2026"));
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
