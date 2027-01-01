//! SSR markup contract tests for `Calendar`.

use crate::common;

use ariadyne_ui::ui::*;
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;
use std::collections::BTreeMap;

fn d(year: i32, month: u8, day: u8) -> CalendarDate {
    CalendarDate { year, month, day }
}

#[test]
fn adjacent_months_share_a_single_tab_stop_for_a_repeated_date() {
    let html = render(|| {
        rsx! {
            Calendar {
                default_month: d(2026, 9, 1),
                default_selection: CalendarSelection::from(d(2026, 10, 1)),
                number_of_months: 2,
                show_outside_days: true,
            }
        }
    });
    let copies: Vec<_> = html
        .split("<button")
        .filter_map(|part| part.split_once('>'))
        .map(|(attrs, _)| attrs)
        .filter(|attrs| attrs.contains(r#"data-date="2026-10-01""#))
        .collect();
    assert_eq!(copies.len(), 2);
    assert_has(copies[0], &[r#"data-outside="true""#, r#"tabindex="-1""#]);
    assert_has(copies[1], &[r#"tabindex="0""#]);
}

#[test]
fn single_calendar_renders_roles_aria_marks_week_numbers_and_disabled() {
    let html = render(|| {
        let mut marks = BTreeMap::new();
        marks.insert("2026-09-18".into(), CalendarMark::Olive);
        marks.insert("2026-09-24".into(), CalendarMark::Blue);
        rsx! {
            Calendar {
                id: "cal",
                "aria-label": "Appointment calendar",
                default_month: d(2026, 9, 1),
                today: d(2026, 9, 10),
                default_selection: CalendarSelection::from(d(2026, 9, 12)),
                disabled_dates: vec![DateMatcher::Date(d(2026, 9, 20))],
                marks,
                show_week_number: true,
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"id="cal""#,
            r#"aria-label="Appointment calendar""#,
            r#"data-slot="calendar""#,
            r#"data-selection-mode="single""#,
            r#"data-mode="single""#,
            r#"data-required="false""#,
            r#"data-week-numbers="true""#,
            r#"role="grid""#,
            r#"aria-multiselectable="false""#,
            r#"aria-label="September 2026""#,
            r#"data-slot="calendar-week-number-header""#,
            ">WK<",
            r#"data-slot="calendar-week-number""#,
            r#"aria-label="Week 37""#,
            r#"class="v-cal__wk -on""#,
            r#"data-slot="calendar-previous""#,
            r#"aria-label="Previous month""#,
            r#"data-slot="calendar-next""#,
            r#"aria-label="Next month""#,
            r#"data-date="2026-09-10""#,
            r#"data-today="true""#,
            r#"Today, Thursday, September 10, 2026"#,
            r#"data-date="2026-09-12""#,
            r#"data-state="active""#,
            r#"aria-pressed="true""#,
            r#"data-slot="calendar-selection""#,
            r#"Saturday, September 12, 2026, selected"#,
            r#"data-date="2026-09-18""#,
            r#"v-cal__mark -olive"#,
            r#"v-cal__mark -blue"#,
            r#"data-day="2026-09-20""#,
            r#"data-disabled="true""#,
            r#"aria-hidden="true""#,
            ">MO<",
            ">SU<",
        ],
    );
    assert_lacks(
        &html,
        &[
            r#"data-today="false""#,
            r#"data-outside="false""#,
            r#"data-range-start="false""#,
            r#"data-range-middle="false""#,
            r#"data-range-end="false""#,
            r#"data-disabled="false""#,
            r#"data-required="true""#,
        ],
    );
}

#[test]
fn range_calendar_emits_range_attributes_and_omits_week_numbers() {
    let html = render(|| {
        let range = DateRange::new(Some(d(2026, 9, 22)), Some(d(2026, 9, 25)));
        rsx! {
            Calendar {
                default_month: d(2026, 9, 1),
                today: d(2026, 9, 10),
                default_selection: CalendarSelection::from(range),
                show_week_number: false,
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-selection-mode="range""#,
            r#"aria-multiselectable="true""#,
            r#"data-range-start="true""#,
            r#"data-range-middle="true""#,
            r#"data-range-end="true""#,
        ],
    );
    assert_lacks(
        &html,
        &[
            r#"data-week-numbers="true""#,
            r#"data-slot="calendar-week-number""#,
            r#"data-slot="calendar-week-number-header""#,
        ],
    );
}

#[test]
fn multiple_calendar_marks_selected_days_and_required_attribute() {
    let html = render(|| {
        rsx! {
            Calendar {
                required: true,
                show_outside_days: true,
                default_month: d(2026, 9, 1),
                today: d(2026, 9, 10),
                default_selection: CalendarSelection::multiple(vec![d(2026, 9, 8), d(2026, 9, 15)]),
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-selection-mode="multiple""#,
            r#"data-required="true""#,
            r#"aria-multiselectable="true""#,
            r#"data-date="2026-08-31""#,
            r#"data-outside="true""#,
            r#"data-month="2026-08""#,
            r#"data-date="2026-09-08""#,
            r#"data-date="2026-09-15""#,
        ],
    );
    assert_eq!(html.matches(r#"aria-selected="true""#).count(), 2, "{html}");
}

#[test]
fn caller_class_and_style_override_merge_on_root() {
    let html = render(|| {
        rsx! {
            Calendar {
                class: "custom-cal",
                style: "max-width:320px",
                month: d(2026, 9, 1),
                today: d(2026, 10, 10),
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"class="v-cal custom-cal""#,
            r#"aria-label="September 2026""#,
            "max-width:320px",
            "--v-calendar-duration:",
            "--v-calendar-ease:",
        ],
    );
}

#[test]
fn stylesheet_contains_narrow_viewport_calendar_and_date_picker_guards() {
    let css = include_str!("../../../assets/ariadyne.css");
    assert!(
        css.contains(
            r#"[data-slot="calendar-grid"] td { display:grid; grid-template-columns:minmax(0,1fr);"#
        ),
        "calendar grid cells must constrain track width with minmax(0,1fr)"
    );
    let scope = r#"@scope (:root, [data-slot="theme-scope"], [data-slot="toast"])"#;
    assert!(
        css.contains(&format!(
            "@media (max-width: 360px) {{{scope} {{\n[data-slot=\"calendar-grid\"] {{ column-gap: 0; }}\n  [data-slot=\"calendar-grid\"]:has(.v-cal__wk) {{ grid-template-columns: 20px repeat(7, minmax(0, 1fr)); }}\n  [data-slot=\"calendar-week-number\"] {{ width: 18px; }}\n  [data-slot=\"calendar-day\"] {{ width: 100%; max-width: 36px; min-width: 0; height: 38px; font-size: var(--fs-small); }}\n}}\n\n}}"
        )),
        "calendar stylesheet must include <=360px cell containment rules"
    );
    assert!(
        css.contains(&format!(
            "@media (max-width: 360px) {{{scope} {{\n[data-slot=\"date-picker-content\"] {{ padding: var(--s-3); }}\n}}\n\n}}"
        )),
        "date-picker stylesheet must tighten popup padding at <=360px"
    );
    assert!(
        css.contains(&format!(
            "@media (max-width: 290px) {{{scope} {{\n[data-slot=\"date-picker-content\"] {{ width: calc(100vw - 8px); max-width: calc(100vw - 8px); padding: 6px; }}\n}}\n\n}}"
        )),
        "date-picker stylesheet must expand popup width within viewport at <=290px"
    );
}
