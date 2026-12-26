use ariadyne_ui::ui::*;
use dioxus::prelude::*;
use std::collections::BTreeMap;

fn d(year: i32, month: u8, day: u8) -> CalendarDate {
    CalendarDate::new(year, month, day).unwrap_or(CalendarDate { year, month, day })
}

#[component]
pub fn Specimen() -> Element {
    let mut active_mode = use_signal(|| CalendarMode::Single);
    let mut single = use_signal(|| Some(d(2026, 9, 12)));
    let mut range = use_signal(|| {
        Some(DateRange::new(
            Some(d(2026, 9, 22)),
            Some(d(2026, 9, 25)),
        ))
    });
    let mut multiple = use_signal(|| vec![d(2026, 9, 8), d(2026, 9, 15), d(2026, 9, 24)]);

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
                                mode: CalendarMode::Single,
                                default_month: month,
                                today,
                                selected: Some(single.into()),
                                on_select: move |next| single.set(next),
                                disabled: unavailable.clone(),
                                marks: marks.clone(),
                                show_week_number: true,
                            }
                        },
                        CalendarMode::Range => rsx! {
                            Calendar {
                                key: "{mode_key}",
                                id: "cal-main",
                                mode: CalendarMode::Range,
                                default_month: month,
                                today,
                                selected_range: Some(range.into()),
                                on_select_range: move |next| range.set(next),
                                disabled: unavailable.clone(),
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
                                mode: CalendarMode::Multiple,
                                default_month: month,
                                today,
                                selected_dates: Some(multiple.into()),
                                on_select_dates: move |next| multiple.set(next),
                                disabled: unavailable.clone(),
                                max: 5,
                                show_week_number: true,
                            }
                        },
                    }
                }
                Calendar {
                    id: "cal-range",
                    mode: CalendarMode::Range,
                    default_month: month,
                    today,
                    default_selected_range: DateRange::new(Some(d(2026, 9, 22)), Some(d(2026, 9, 25))),
                    disabled: unavailable,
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
