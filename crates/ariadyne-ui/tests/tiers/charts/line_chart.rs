//! Server-rendered markup contract for [`LineChart`].

use crate::common;

use ariadyne_ui::ui::*;
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

fn sample_points() -> Vec<ChartPoint> {
    vec![
        ChartPoint::new("Mon", [("notes", Some(18.0)), ("ideas", Some(10.0))]),
        ChartPoint::new("Tue", [("notes", Some(26.0)), ("ideas", Some(14.0))]),
        ChartPoint::new("Wed", [("notes", Some(22.0)), ("ideas", Some(18.0))]),
    ]
}

fn sample_series() -> Vec<ChartSeries> {
    vec![
        ChartSeries::new("notes", "Notes").with_role(ChartRole::Series1),
        ChartSeries::new("ideas", "Ideas").with_role(ChartRole::Series2),
    ]
}

#[test]
fn linear_default_caption_aria_and_caller_attributes() {
    let html = render(|| {
        rsx! {
            LineChart {
                id: "lc-linear",
                class: "caller-line",
                style: "max-width:640px",
                data: sample_points(),
                series: sample_series(),
            }
        }
    });
    assert_has(
        &html,
        &[
            "<figure",
            r#"id="lc-linear""#,
            "v-chart-frame",
            "caller-line",
            "max-width:640px",
            "Line chart",
            r#"role="group""#,
            r#"aria-label="Line chart visible data""#,
            r#"aria-label="Line chart. Use arrow keys to inspect observations; Escape dismisses the tooltip.""#,
            r#"role="status""#,
            r#"data-slot="chart-mark""#,
            r#"fill="none""#,
            "stroke=\"var(--chart-1)\"",
            "stroke=\"var(--chart-2)\"",
        ],
    );
    assert_eq!(LineChartVariant::Linear.as_str(), "linear");
    assert_eq!(LineChartVariant::Smooth.as_str(), "smooth");
    assert_eq!(LineChartVariant::Step.as_str(), "step");
}

#[test]
fn smooth_and_step_emit_expected_svg_commands() {
    let smooth_html = render(|| {
        rsx! {
            LineChart {
                data: sample_points(),
                series: vec![ChartSeries::new("notes", "Notes").with_role(ChartRole::Series1)],
                variant: LineChartVariant::Smooth,
                caption: "Smooth trend",
            }
        }
    });
    assert_has(&smooth_html, &["Smooth trend", r#"data-slot="chart-mark""#]);
    let smooth_d = smooth_html
        .split(r#" d=""#)
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("smooth line path d attribute");
    assert!(smooth_d.contains('M'), "expected M in {smooth_d}");
    assert!(smooth_d.contains('C'), "expected C in {smooth_d}");

    let step_html = render(|| {
        rsx! {
            LineChart {
                data: sample_points(),
                series: vec![ChartSeries::new("notes", "Notes").with_role(ChartRole::Series1)],
                variant: LineChartVariant::Step,
                caption: "Step trend",
            }
        }
    });
    assert_has(&step_html, &["Step trend", r#"data-slot="chart-mark""#]);
    let step_d = step_html
        .split(r#" d=""#)
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("step line path d attribute");
    assert!(step_d.contains('M'), "expected M in {step_d}");
    assert!(step_d.contains('H'), "expected H in {step_d}");
    assert!(step_d.contains('V'), "expected V in {step_d}");
}

#[test]
fn missing_observation_splits_path_into_separate_moves() {
    let html = render(|| {
        let data = vec![
            ChartPoint::new("Mon", [("notes", Some(12.0))]),
            ChartPoint::new("Tue", [("notes", None)]),
            ChartPoint::new("Wed", [("notes", Some(24.0))]),
        ];
        rsx! {
            LineChart {
                data,
                series: vec![ChartSeries::new("notes", "Notes").with_role(ChartRole::Series1)],
                caption: "Gap check",
            }
        }
    });
    let d = html
        .split(r#" d=""#)
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("gap line path d attribute");
    assert_eq!(d.matches('M').count(), 2, "expected gap split in {d}");
    assert_lacks(&html, &["NaN", "Infinity"]);
}

#[test]
fn single_point_renders_circle_dot_and_forwards_metadata() {
    let html = render(|| {
        let data = vec![ChartPoint::new("Sun", [("notes", Some(42.0))])];
        rsx! {
            LineChart {
                data,
                series: vec![ChartSeries::new("notes", "Notes").with_role(ChartRole::Series1)],
                caption: "A rhythm taking shape",
                description: Some("Missing observations remain gaps.".to_string()),
                appearance: Some(ChartAppearance::Brief),
                summary: Some(ChartSummary {
                    label: "Notes on Sun".to_string(),
                    value: rsx! { "42" },
                    detail: Some("The final source observation.".to_string()),
                }),
            }
        }
    });
    assert_has(
        &html,
        &[
            "<circle",
            "A rhythm taking shape",
            "Missing observations remain gaps.",
            "Notes on Sun",
            "42",
            "The final source observation.",
        ],
    );
}
