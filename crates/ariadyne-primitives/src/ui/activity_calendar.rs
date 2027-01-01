//! A read-only heatmap of consecutive daily counts.

use super::CalendarDate;
use crate::attributes::merge;
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Shows Monday-first weeks with numeric counts and shading relative to the busiest day.
/// Invalid dates and ranges longer than 366 days show an error instead of truncating data.
#[component]
pub fn ActivityCalendar(
    /// Visible caption and default accessible name of the scroll region.
    #[props(into)]
    label: String,
    /// Date corresponding to the first count.
    start: ReadSignal<CalendarDate>,
    /// One entry per day, including zeros for inactive days.
    counts: ReadSignal<Vec<u32>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let start = start();
    let counts = counts.read();
    let label = if label.trim().is_empty() {
        "Activity"
    } else {
        label.trim()
    };
    let (state, content) = if CalendarDate::new(start.year, start.month, start.day).is_none() {
        ("invalid", rsx! { "Invalid start date" })
    } else if counts.is_empty() {
        ("empty", rsx! { "No activity data" })
    } else if counts.len() > 366 {
        ("invalid", rsx! { "Choose a range of up to 366 days" })
    } else {
        let end = start.add_days(counts.len() as i64 - 1);
        if end < start {
            (
                "invalid",
                rsx! { "Date range exceeds the supported calendar" },
            )
        } else {
            ("ready", calendar_table(label, start, end, &counts))
        }
    };
    let base = attributes!(div {
        class: "v-activity-calendar",
        "data-slot": "activity-calendar",
        "data-state": state,
        role: "region",
        aria_label: label.to_owned(),
        tabindex: (state == "ready").then_some("0"),
    });
    rsx! { div { ..merge(vec![base, attributes]), {content} } }
}

fn calendar_table(label: &str, start: CalendarDate, end: CalendarDate, counts: &[u32]) -> Element {
    let leading = usize::from(start.weekday_from_monday());
    let weeks = (leading + counts.len()).div_ceil(7);
    let total: u64 = counts.iter().copied().map(u64::from).sum();
    let peak = u64::from(counts.iter().copied().max().unwrap_or_default()).max(1);
    rsx! {
        table {
            caption {
                strong { "{label} · {total} total" }
                span { "{start} – {end}" }
            }
            thead {
                tr {
                    th { scope: "col", "Day" }
                    for week in 0..weeks {
                        {
                            let first = start.add_days((week * 7).saturating_sub(leading) as i64);
                            let month = &first.month_name()[..3];
                            rsx! { th { scope: "col", "{month} {first.day}" } }
                        }
                    }
                }
            }
            tbody {
                for (row, name) in ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].into_iter().enumerate() {
                    tr {
                        th { scope: "row", "{name}" }
                        for week in 0..weeks {
                            {
                                let index = (week * 7 + row).checked_sub(leading);
                                if let Some(i) = index.filter(|&i| i < counts.len()) {
                                    let date = start.add_days(i as i64);
                                    let count = counts[i];
                                    let level = (u64::from(count) * 4).div_ceil(peak);
                                    rsx! {
                                        td {
                                            "data-date": "{date}",
                                            "data-count": "{count}",
                                            "data-level": "{level}",
                                            aria_label: "{date}, {count}",
                                            title: "{date}, {count}",
                                            "{count}"
                                        }
                                    }
                                } else {
                                    rsx! { td { "data-part": "gap" } }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
