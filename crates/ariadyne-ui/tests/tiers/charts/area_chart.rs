//! Area chart geometry, accessibility and figure attribute forwarding.

use crate::common;

use ariadyne_ui::ui::*;
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

fn data() -> Vec<ChartPoint> {
    vec![
        ChartPoint::new("Mon", [("notes", Some(1.0)), ("ideas", Some(2.0))]),
        ChartPoint::new("Tue", [("notes", Some(2.0)), ("ideas", Some(1.0))]),
    ]
}

fn series() -> Vec<ChartSeries> {
    vec![
        ChartSeries::new("notes", "Notes"),
        ChartSeries::new("ideas", "Ideas"),
    ]
}

#[test]
fn default_linear_areas_have_clipped_gradients_and_an_accessible_inspector() {
    let html = render(|| rsx! { AreaChart { data: data(), series: series() } });
    assert_has(
        &html,
        &[
            "<figure",
            "aria-labelledby",
            r#"aria-label="Area chart visible data""#,
            r#"role="group""#,
            r#"tabindex="0""#,
            "Area chart. Use arrow keys",
            "chart-data-table",
            r#"aria-expanded="false""#,
            "<clipPath",
            r#"clip-path="url(#"#,
            "-plot-clip)",
            "<linearGradient",
            r#"fill="url(#"#,
            "-fill-0)",
            "-fill-1)",
            "M42,149.667L622,41.333L622,258L42,258Z",
        ],
    );
}

#[test]
fn step_holds_the_previous_value_and_forwards_figure_and_table_options() {
    let html = render(|| {
        rsx! {
            AreaChart {
                data: data(), series: series(), variant: AreaChartVariant::Step,
                caption: "Weekly counts", description: "By day", table_visible: true,
                id: "weekly", class: "caller", aria_labelledby: "external-title",
            }
        }
    });
    assert_has(
        &html,
        &[
            "M42,149.667H622V41.333",
            "Weekly counts visible data",
            "By day",
            r#"id="weekly""#,
            "v-chart-frame",
            "caller",
            r#"aria-labelledby="external-title""#,
            "aria-describedby",
            r#"data-table-visible="true""#,
        ],
    );
    assert_lacks(&html, &["Area chart"]);
}

#[test]
fn stacked_upper_band_returns_along_the_lower_series() {
    let html = render(|| {
        rsx! {
            AreaChart { data: data(), series: series(), variant: AreaChartVariant::Stacked, show_table: false }
        }
    });
    // Both days total three, with different contributions from Notes.
    assert_has(&html, &["M42,41.333L622,41.333L622,113.556L42,185.778Z"]);
    assert_lacks(&html, &["chart-data-table"]);
}

#[test]
fn missing_observation_breaks_both_fill_and_stroke() {
    let html = render(|| {
        let mut points = data();
        points.insert(1, ChartPoint::new("Gap", [("notes", None)]));
        rsx! {
            AreaChart {
                data: points, series: vec![ChartSeries::new("notes", "Notes")],
                variant: AreaChartVariant::Linear,
            }
        }
    });
    assert_has(
        &html,
        &[
            "M42,149.667L42,258ZM622,41.333L622,258Z",
            "M42,149.667M622,41.333",
            "Not observed",
        ],
    );
    assert_lacks(&html, &["NaN", "Infinity"]);
}
