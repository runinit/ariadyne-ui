use ariadyne_ui::ui::*;
use dioxus::prelude::*;
use std::collections::BTreeMap;

fn d(year: i32, month: u8, day: u8) -> CalendarDate {
    CalendarDate::new(year, month, day).unwrap_or(CalendarDate { year, month, day })
}

#[component]
pub fn Specimen() -> Element {
    let mut active_mode = use_signal(|| CalendarMode::Single);
    let mut single = use_signal(|| CalendarSelection::from(d(2026, 9, 12)));
    let initial_range = DateRange::new(Some(d(2026, 9, 22)), Some(d(2026, 9, 25)));
    let mut range = use_signal(|| CalendarSelection::from(initial_range));
    let mut multiple = use_signal(|| {
        CalendarSelection::Multiple(vec![d(2026, 9, 8), d(2026, 9, 15), d(2026, 9, 24)])
    });

    let mut marks = BTreeMap::new();
    marks.insert("2026-09-08".to_string(), CalendarMark::Pink);
    marks.insert("2026-09-14".to_string(), CalendarMark::Yellow);
    marks.insert("2026-09-18".to_string(), CalendarMark::Olive);
    marks.insert("2026-09-24".to_string(), CalendarMark::Blue);
    marks.insert("2026-09-28".to_string(), CalendarMark::Ink);

    let unavailable = vec![DateMatcher::Date(d(2026, 9, 20))];
    let month = d(2026, 9, 1);
    let today = d(2026, 9, 10);

    rsx! {
        div { style: "display:grid;gap:14px",
            div { style: "display:flex;flex-wrap:wrap;gap:8px;align-items:center",
                Button {
                    id: "mode-single",
                    size: ButtonSize::Sm,
                    variant: if active_mode() == CalendarMode::Single {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Outline
                    },
                    onclick: move |_| active_mode.set(CalendarMode::Single),
                    "Single"
                }
                Button {
                    id: "mode-range",
                    size: ButtonSize::Sm,
                    variant: if active_mode() == CalendarMode::Range {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Outline
                    },
                    onclick: move |_| active_mode.set(CalendarMode::Range),
                    "Range"
                }
                Button {
                    id: "mode-multiple",
                    size: ButtonSize::Sm,
                    variant: if active_mode() == CalendarMode::Multiple {
                        ButtonVariant::Default
                    } else {
                        ButtonVariant::Outline
                    },
                    onclick: move |_| active_mode.set(CalendarMode::Multiple),
                    "Multiple"
                }
            }
            div { style: "display:flex;flex-wrap:wrap;gap:24px;align-items:flex-start",
                {
                    let mode = active_mode();
                    let mode_key = mode.as_str();
                    match mode {
                        CalendarMode::Single => rsx! {
                            Calendar {
                                key: "{mode_key}",
                                id: "cal-main",
                                default_month: month,
                                today,
                                selection: single,
                                on_selection_change: move |next| single.set(next),
                                disabled_dates: unavailable.clone(),
                                marks: marks.clone(),
                                show_week_number: true,
                            }
                        },
                        CalendarMode::Range => rsx! {
                            Calendar {
                                key: "{mode_key}",
                                id: "cal-main",
                                default_month: month,
                                today,
                                selection: range,
                                on_selection_change: move |next| range.set(next),
                                disabled_dates: unavailable.clone(),
                                min: 1,
                                max: 14,
                                exclude_disabled: true,
                                reset_on_select: true,
                                show_week_number: true,
                            }
                        },
                        CalendarMode::Multiple => rsx! {
                            Calendar {
                                key: "{mode_key}",
                                id: "cal-main",
                                default_month: month,
                                today,
                                selection: multiple,
                                on_selection_change: move |next| multiple.set(next),
                                disabled_dates: unavailable.clone(),
                                max: 5,
                                show_week_number: true,
                            }
                        },
                    }
                }
                Calendar {
                    id: "cal-range",
                    default_month: month,
                    today,
                    default_selection: CalendarSelection::from(initial_range),
                    disabled_dates: unavailable,
                    min: 1,
                    max: 14,
                    exclude_disabled: true,
                    reset_on_select: true,
                    show_week_number: false,
                }
            }
        }
    }
}
