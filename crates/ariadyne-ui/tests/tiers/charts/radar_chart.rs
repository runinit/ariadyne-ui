//! Server-rendered radar geometry, accessibility and figure attributes.

use crate::common;

use ariadyne_ui::ui::*;
use common::{assert_has, assert_lacks};
use dioxus::prelude::*;

fn data(second: Option<f64>) -> Vec<ChartPoint> {
    [
        ("Focus", Some(50.0)),
        ("Learning", second),
        ("Making", Some(25.0)),
        ("Rest", Some(0.0)),
        ("Connections!", Some(40.0)),
    ]
    .into_iter()
    .map(|(label, value)| ChartPoint::new(label, [("a", value)]))
    .collect()
}

fn series() -> Vec<ChartSeries> {
    vec![ChartSeries::new("a", "This month")]
}

fn mark(html: &str) -> &str {
    html.split('<')
        .filter_map(|tag| tag.split_once('>'))
        .map(|(tag, _)| tag)
        .find(|tag| tag.starts_with("path ") && tag.contains(r#"data-slot="chart-mark""#))
        .unwrap_or_else(|| panic!("missing radar path in {html}"))
}

#[test]
fn polygon_uses_explicit_scale_and_forwards_figure_attributes() {
    let html = common::render(|| {
        rsx! {
            RadarChart {
                data: data(Some(80.0)), series: series(), max: 100.0,
                id: "profile", class: "custom", aria_labelledby: "external-title",
                description: "Five measures",
            }
        }
    });
    let figure = html.split('>').next().unwrap_or_default();
    assert_has(
        figure,
        &[
            "<figure",
            "v-chart-frame",
            "custom",
            r#"id="profile""#,
            r#"aria-labelledby="external-title""#,
            "aria-describedby",
        ],
    );
    assert_has(
        &html,
        &[
            "Five measures",
            "Radar chart visible data",
            r#"aria-label="Radar chart. Use arrow keys"#,
            r#"role="group""#,
            r#"tabindex="0""#,
            r#"aria-live="polite""#,
            "chart-data-table",
            "Connection…",
            r#"text-anchor="middle""#,
            r#"text-anchor="start""#,
            r#"text-anchor="end""#,
        ],
    );
    assert_has(
        mark(&html),
        &[
            r#"d="M320,96L"#,
            "Z",
            r#"fill="var(--chart-1)""#,
            r#"fill-opacity=".18""#,
        ],
    );
    assert_eq!(html.matches(r#"data-slot="chart-point""#).count(), 5);
    assert_eq!(html.matches("<line ").count(), 5);
}

#[test]
fn rounded_profiles_curve_once_per_axis() {
    let html = common::render(|| {
        rsx! {
            RadarChart { data: data(Some(80.0)), series: series(), variant: RadarChartVariant::Rounded }
        }
    });
    assert_eq!(mark(&html).matches('Q').count(), 5);
    assert!(mark(&html).contains('Z'));
}

#[test]
fn circular_grid_keeps_straight_profiles_and_falls_back_to_auto_scale() {
    let html = common::render(|| {
        rsx! {
            RadarChart { data: data(Some(50.0)), series: series(), max: -1.0, variant: RadarChartVariant::Grid }
        }
    });
    let grid = html
        .split_once("v-chart-grid")
        .and_then(|(_, rest)| rest.split_once("</g>"))
        .map(|(grid, _)| grid)
        .unwrap_or_default();
    assert_eq!(grid.matches("<circle ").count(), 4);
    assert_lacks(grid, &["<path"]);
    assert_has(mark(&html), &[r#"d="M320,42L"#, "Z"]);
}

#[test]
fn missing_observations_leave_an_open_unfilled_run() {
    let html = common::render(|| {
        rsx! {
            RadarChart { data: data(None), series: series(), variant: RadarChartVariant::Rounded }
        }
    });
    let path = mark(&html);
    assert_has(path, &[r#"fill="none""#, r#"d="M"#, "L"]);
    assert!(!path.contains('Z'));
    assert_eq!(html.matches(r#"data-slot="chart-point""#).count(), 4);
    assert_has(&html, &["Not observed"]);
}

#[test]
fn too_few_categories_show_guidance_in_place_of_marks() {
    let html = common::render(|| {
        let mut rows = data(Some(80.0));
        rows.truncate(2);
        rsx! { RadarChart { data: rows, series: series(), show_table: false } }
    });
    assert_has(&html, &["v-chart-note", "Add at least three categories."]);
    assert_lacks(
        &html,
        &[
            "chart-mark",
            "chart-point",
            "v-chart-grid",
            "chart-data-table",
        ],
    );
}
