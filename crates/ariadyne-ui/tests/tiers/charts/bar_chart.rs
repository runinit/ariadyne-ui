//! Server-rendered bar geometry and accessible chart frame contracts.

use crate::common;

use ariadyne_ui::ui::*;
use common::{assert_has, assert_lacks};
use dioxus::prelude::*;

fn points() -> Vec<ChartPoint> {
    vec![
        ChartPoint::new("Mon", [("notes", Some(18.0)), ("ideas", Some(10.0))]),
        ChartPoint::new("Tue", [("notes", Some(0.0)), ("ideas", None)]),
    ]
}

fn series() -> Vec<ChartSeries> {
    vec![
        ChartSeries::new("notes", "Notes"),
        ChartSeries::new("ideas", "Ideas"),
    ]
}

#[test]
fn grouped_by_default_keeps_zero_and_skips_missing_marks() {
    let html = common::render(|| {
        rsx! {
            BarChart { data: points(), series: series(), class: "weekly", id: "collection" }
        }
    });
    assert_has(
        &html,
        &[
            "<figure",
            "v-chart-frame",
            "weekly",
            r#"id="collection""#,
            "aria-labelledby",
            r#"aria-label="Bar chart visible data""#,
            r#"role="group""#,
            r#"tabindex="0""#,
            "Bar chart. Use arrow keys",
            r#"aria-expanded="false""#,
            "Tue · Ideas",
            "Not observed",
            r#"height="0px""#,
            "translateX(",
            "translateY(",
        ],
    );
    assert_eq!(html.matches(r#"data-slot="chart-mark""#).count(), 3);
    assert_eq!(html.matches(r#"rx="5""#).count(), 3);
}

#[test]
fn stacked_bars_use_custom_caption_and_expanded_table() {
    let html = common::render(|| {
        rsx! {
            BarChart {
                data: points(), series: series(), variant: BarChartVariant::Stacked,
                caption: "Collection", description: "By day", table_visible: true,
            }
        }
    });
    assert_eq!(html.matches(r#"rx="2""#).count(), 3);
    assert_has(
        &html,
        &[
            "Collection visible data",
            "aria-describedby",
            "By day",
            r#"aria-expanded="true""#,
            r#"data-table-visible="true""#,
        ],
    );
    assert_lacks(&html, &["Bar chart visible data"]);
}

#[test]
fn horizontal_bars_label_rows_and_put_numeric_ticks_below_the_grid() {
    let html = common::render(|| {
        rsx! {
            BarChart {
                data: points(), series: series(), variant: BarChartVariant::Horizontal, show_table: false,
            }
        }
    });
    let Some((grid, axis)) = html.split_once("v-chart-axis") else {
        panic!("missing chart axis in {html}")
    };
    assert_has(
        grid,
        &[
            "v-chart-grid",
            r#"y1="24""#,
            r#"y2="258""#,
            r#"y="282""#,
            r#"text-anchor="middle""#,
        ],
    );
    assert_has(
        axis,
        &[
            r#"x="90""#,
            r#"text-anchor="end""#,
            ">Mon</text>",
            ">Tue</text>",
        ],
    );
    assert_lacks(&html, &["chart-data-table", "Show data"]);
}
