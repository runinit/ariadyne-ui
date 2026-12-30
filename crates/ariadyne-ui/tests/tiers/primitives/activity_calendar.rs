//! Server-rendered daily counts, calendar alignment and range validation.

use crate::common;

use ariadyne_ui::ui::{ActivityCalendar, CalendarDate};
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

const START: CalendarDate = CalendarDate {
    year: 2024,
    month: 2,
    day: 28,
};

#[test]
fn sparse_leap_week_distinguishes_zero_from_gaps_and_accepts_overrides() {
    let html = render(|| {
        rsx! {
            ActivityCalendar {
                label: "Reviews", start: START, counts: vec![u32::MAX, 0, u32::MAX, 0, 0, 1],
                id: "daily", class: "custom", aria_label: "Review log",
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"id="daily""#,
            r#"class="v-activity-calendar custom""#,
            r#"data-slot="activity-calendar""#,
            r#"data-state="ready""#,
            r#"role="region""#,
            r#"aria-label="Review log""#,
            r#"tabindex="0""#,
            "<caption",
            "Reviews · 8589934591 total",
            "2024-02-28 – 2024-03-04",
            r#"scope="col""#,
            r#"scope="row""#,
            "Feb 28",
            "Mar 4",
            r#"data-level="4""#,
            r#"data-level="1""#,
            r#"data-count="4294967295""#,
        ],
    );
    assert_lacks(
        &html,
        &[r#"aria-label="Reviews""#, "2024-02-27", "2024-03-05"],
    );
    assert_eq!(html.matches("tabindex=").count(), 1);
    assert_eq!(html.matches("data-date=").count(), 6);
    assert_eq!(html.matches(r#"data-part="gap""#).count(), 8);
    let thursday = html.split("</tr>").find(|row| row.contains("Thu")).unwrap();
    assert_has(
        thursday,
        &[
            r#"data-date="2024-02-29""#,
            r#"data-count="0""#,
            r#"data-level="0""#,
            r#"aria-label="2024-02-29, 0""#,
            ">0</td>",
        ],
    );
}

#[test]
fn empty_and_invalid_ranges_have_no_grid_or_tab_stop() {
    let html = render(|| {
        rsx! {
            ActivityCalendar { label: "None", start: START, counts: Vec::<u32>::new() }
            ActivityCalendar { label: "Invalid", start: CalendarDate { day: 30, ..START }, counts: vec![1u32] }
            ActivityCalendar { label: "Too long", start: START, counts: vec![0u32; 367] }
            ActivityCalendar { label: "Overflow", start: CalendarDate { year: i32::MAX, month: 12, day: 31 }, counts: vec![0u32; 2] }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-state="empty""#,
            "No activity data",
            "Invalid start date",
            "366 days",
            "exceeds the supported calendar",
        ],
    );
    assert_eq!(html.matches(r#"data-state="invalid""#).count(), 3);
    assert_lacks(&html, &["<table", "tabindex"]);
}

#[test]
fn zeroes_are_data_even_across_new_year() {
    let html = render(|| {
        rsx! {
            ActivityCalendar { label: "Runs", start: CalendarDate { year: 2023, month: 12, day: 31 }, counts: vec![0u32; 2] }
        }
    });
    assert_has(
        &html,
        &[
            r#"aria-label="Runs""#,
            "0 total",
            "2023-12-31",
            "2024-01-01",
        ],
    );
    assert_eq!(html.matches(r#"data-level="0""#).count(), 2);
}
