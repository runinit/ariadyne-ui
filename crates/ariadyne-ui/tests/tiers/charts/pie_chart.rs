//! Server-rendered markup contract for PieChart.

use crate::common;

use ariadyne_ui::ui::*;
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

#[test]
fn pie_renders_default_caption_slices_and_forwards_attributes() {
    let html = render(|| {
        let data = vec![
            ChartSlice {
                label: "Making".into(),
                value: Some(38.0),
                role: Some(ChartRole::Series1),
            },
            ChartSlice {
                label: "Reading".into(),
                value: Some(27.0),
                role: Some(ChartRole::Series2),
            },
        ];
        rsx! {
            PieChart {
                data,
                description: "Share of work",
                class: "caller-pie",
                id: "my-pie",
            }
        }
    });
    assert_has(
        &html,
        &[
            "<figure",
            "v-chart-frame",
            "caller-pie",
            r#"id="my-pie""#,
            "Pie chart",
            "Share of work",
            "aria-labelledby",
            "aria-describedby",
            "Pie chart visible data",
            "Making",
            "Reading",
            r#"data-slot="chart-mark""#,
            r#"fill="var(--chart-1)""#,
            r#"fill="var(--chart-2)""#,
            "chart-data-table",
        ],
    );
    assert_lacks(&html, &["v-chart-center", "No positive values", "Total"]);
}

#[test]
fn donut_renders_center_mask_and_formatted_total() {
    let html = render(|| {
        let data = vec![
            ChartSlice {
                label: "Making".into(),
                value: Some(38.0),
                role: Some(ChartRole::Series1),
            },
            ChartSlice {
                label: "Reading".into(),
                value: Some(27.0),
                role: Some(ChartRole::Series2),
            },
        ];
        rsx! {
            PieChart {
                data,
                variant: PieChartVariant::Donut,
                caption: "Room for different kinds of work",
                value_formatter: |value: f64| format!("{value:.0} h"),
            }
        }
    });
    assert_has(
        &html,
        &[
            "Room for different kinds of work",
            "v-chart-center",
            "v-chart-center__label",
            r#"fill="var(--card)""#,
            "Total",
            "65 h",
            r#"data-slot="chart-mark""#,
            r#"aria-hidden="true""#,
        ],
    );
    assert_lacks(&html, &["No positive values"]);
}

#[test]
fn zero_and_negative_only_slices_show_no_positive_values_center() {
    let html = render(|| {
        let data = vec![
            ChartSlice {
                label: "Zero".into(),
                value: Some(0.0),
                role: Some(ChartRole::Series1),
            },
            ChartSlice {
                label: "Negative".into(),
                value: Some(-5.0),
                role: Some(ChartRole::Series2),
            },
        ];
        rsx! {
            PieChart {
                data,
                caption: "Empty shares",
                show_table: false,
            }
        }
    });
    assert_has(
        &html,
        &["Empty shares", "v-chart-center", "—", "No positive values"],
    );
    assert_lacks(
        &html,
        &[r#"data-slot="chart-mark""#, "Total", "chart-data-table"],
    );
}

#[test]
fn plain_pie_without_table_does_not_call_value_formatter() {
    use std::cell::Cell;
    thread_local! {
        static CALLS: Cell<usize> = const { Cell::new(0) };
    }
    CALLS.set(0);
    let _html = render(|| {
        let data = vec![
            ChartSlice {
                label: "Making".into(),
                value: Some(38.0),
                role: Some(ChartRole::Series1),
            },
            ChartSlice {
                label: "Reading".into(),
                value: Some(27.0),
                role: Some(ChartRole::Series2),
            },
        ];
        rsx! {
            PieChart {
                data,
                variant: PieChartVariant::Pie,
                show_table: false,
                value_formatter: |value: f64| {
                    CALLS.with(|c| c.set(c.get() + 1));
                    format!("{value:.0} h")
                },
            }
        }
    });
    assert_eq!(CALLS.get(), 0);
}
