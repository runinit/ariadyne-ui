//! Server-rendered markup contract for RadialChart.

use crate::common;

use ariadyne_ui::ui::*;
use common::{assert_has, assert_lacks, render};
use dioxus::prelude::*;

fn sample_goals() -> Vec<ChartSlice> {
    vec![
        ChartSlice {
            label: "Weekly review".into(),
            value: Some(82.0),
            role: Some(ChartRole::Series1),
        },
        ChartSlice {
            label: "Reading goal".into(),
            value: Some(64.0),
            role: Some(ChartRole::Series2),
        },
        ChartSlice {
            label: "Project notes".into(),
            value: Some(74.0),
            role: Some(ChartRole::Series3),
        },
    ]
}

#[test]
fn variant_tokens_match_upstream() {
    assert_eq!(RadialChartVariant::default(), RadialChartVariant::Full);
    assert_eq!(RadialChartVariant::Full.as_str(), "full");
    assert_eq!(RadialChartVariant::Semicircle.as_str(), "semicircle");
}

#[test]
fn full_variant_uses_default_caption_center_label_and_aria_contract() {
    let html = render(|| {
        rsx! {
            RadialChart { data: sample_goals() }
        }
    });
    assert_has(
        &html,
        &[
            "v-chart-frame",
            "Radial chart",
            "Radial chart visible data",
            "Radial chart. Use arrow keys to inspect observations; Escape dismisses the tooltip.",
            "aria-labelledby",
            r#"role="group""#,
            r#"tabindex="0""#,
            r#"role="status""#,
            r#"aria-live="polite""#,
            r#"data-slot="chart-svg""#,
            r#"data-slot="chart-mark""#,
            "v-chart-center",
            "v-chart-center__label",
            ">3<",
            "Measures",
            "Weekly review",
            "Reading goal",
            "Project notes",
            "Show data",
            r#"aria-pressed="true""#,
            "chart-data-table",
        ],
    );
    assert_eq!(html.matches(r#"data-slot="chart-mark""#).count(), 3);
    assert_lacks(&html, &["NaN", "Infinity", "v-chart-empty"]);
}

#[test]
fn semicircle_forwards_caption_description_summary_and_caller_attributes() {
    let html = render(|| {
        rsx! {
            RadialChart {
                data: sample_goals(),
                variant: RadialChartVariant::Semicircle,
                caption: "Progress with room to grow",
                description: "Three independent goals measured against one hundred.",
                appearance: ChartAppearance::Brief,
                summary: ChartSummary {
                    label: "Weekly review".into(),
                    value: rsx! { "82%" },
                    detail: Some("Own target of 100.".into()),
                },
                class: "caller-radial",
                style: "max-width:600px",
                id: "my-radial",
            }
        }
    });
    assert_has(
        &html,
        &[
            "caller-radial",
            "max-width:600px",
            r#"id="my-radial""#,
            r#"data-appearance="brief""#,
            "Progress with room to grow",
            "aria-describedby",
            "Three independent goals measured against one hundred.",
            "82%",
            "Own target of 100.",
            "Measures",
            r#"y="204""#,
            r#"y="227""#,
        ],
    );
    assert_lacks(&html, &["NaN", "Infinity"]);
}

#[test]
fn custom_max_scales_arcs_and_invalid_max_falls_back_to_hundred() {
    let base = render(|| {
        rsx! {
            RadialChart {
                data: vec![ChartSlice {
                    label: "Goal".into(),
                    value: Some(50.0),
                    role: Some(ChartRole::Series2),
                }],
                max: 100.0,
            }
        }
    });
    let scaled = render(|| {
        rsx! {
            RadialChart {
                data: vec![ChartSlice {
                    label: "Goal".into(),
                    value: Some(50.0),
                    role: Some(ChartRole::Series2),
                }],
                max: 200.0,
            }
        }
    });
    let zero_max = render(|| {
        rsx! {
            RadialChart {
                data: vec![ChartSlice {
                    label: "Goal".into(),
                    value: Some(50.0),
                    role: Some(ChartRole::Series2),
                }],
                max: 0.0,
            }
        }
    });
    let neg_max = render(|| {
        rsx! {
            RadialChart {
                data: vec![ChartSlice {
                    label: "Goal".into(),
                    value: Some(50.0),
                    role: Some(ChartRole::Series2),
                }],
                max: -50.0,
            }
        }
    });
    let nan_max = render(|| {
        rsx! {
            RadialChart {
                data: vec![ChartSlice {
                    label: "Goal".into(),
                    value: Some(50.0),
                    role: Some(ChartRole::Series2),
                }],
                max: f64::NAN,
            }
        }
    });
    let inf_max = render(|| {
        rsx! {
            RadialChart {
                data: vec![ChartSlice {
                    label: "Goal".into(),
                    value: Some(50.0),
                    role: Some(ChartRole::Series2),
                }],
                max: f64::INFINITY,
            }
        }
    });

    fn mark_path(html: &str) -> &str {
        let start = html
            .find(r#"data-slot="chart-mark""#)
            .expect("chart-mark present");
        let after = &html[start..];
        let d_start = after.find(r#"d=""#).expect("d attribute present") + 3;
        let d_end = after[d_start..].find('"').expect("closing quote");
        &after[d_start..d_start + d_end]
    }

    let base_d = mark_path(&base);
    assert_ne!(base_d, mark_path(&scaled));
    assert_eq!(base_d, mark_path(&zero_max));
    assert_eq!(base_d, mark_path(&neg_max));
    assert_eq!(base_d, mark_path(&nan_max));
    assert_eq!(base_d, mark_path(&inf_max));
    assert_lacks(&nan_max, &["NaN"]);
    assert_lacks(&inf_max, &["Infinity"]);
}

#[test]
fn empty_and_hidden_table_options_are_honored() {
    let html = render(|| {
        rsx! {
            RadialChart {
                data: Vec::new(),
                show_table: false,
                empty_message: "No goals yet.",
            }
        }
    });
    assert_has(&html, &["v-chart-empty", "No goals yet."]);
    assert_lacks(
        &html,
        &["chart-svg", "chart-data-table", "Show data", "Hide data"],
    );
}

#[test]
fn radial_chart_without_table_does_not_call_value_formatter() {
    use std::cell::Cell;
    thread_local! {
        static CALLS: Cell<usize> = const { Cell::new(0) };
    }
    CALLS.set(0);
    let _html = render(|| {
        rsx! {
            RadialChart {
                data: sample_goals(),
                show_table: false,
                value_formatter: |value: f64| {
                    CALLS.with(|c| c.set(c.get() + 1));
                    format!("{value:.0}%")
                },
            }
        }
    });
    assert_eq!(CALLS.get(), 0);
}
