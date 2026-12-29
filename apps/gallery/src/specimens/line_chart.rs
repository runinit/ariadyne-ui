//! Interactive line chart specimen ported from `LineChartExample` in
//! `upstream/components/examples/charts.tsx`.

use ariadyne_ui::ui::*;
use dioxus::prelude::*;

const WEEK: [(&str, f64, f64); 7] = [
    ("Mon", 18.0, 10.0),
    ("Tue", 26.0, 14.0),
    ("Wed", 22.0, 18.0),
    ("Thu", 38.0, 16.0),
    ("Fri", 32.0, 24.0),
    ("Sat", 46.0, 28.0),
    ("Sun", 42.0, 22.0),
];

fn sample_points(mode: &str) -> Vec<ChartPoint> {
    if mode == "empty" {
        return Vec::new();
    }
    WEEK.iter()
        .enumerate()
        .map(|(index, &(label, notes, ideas))| {
            let map_value = |value: f64| match mode {
                "zero" => Some(0.0),
                "missing" if index % 3 == 1 => None,
                "updated" => {
                    let factor = if index % 2 == 1 { 1.25 } else { 0.78 };
                    Some((value * factor).round())
                }
                _ => Some(value),
            };
            ChartPoint::new(
                label,
                [("notes", map_value(notes)), ("ideas", map_value(ideas))],
            )
        })
        .collect()
}

fn status_text(mode: &str) -> &'static str {
    match mode {
        "updated" => "Next week loaded",
        "empty" => "No data loaded",
        "missing" => "Missing observations loaded",
        "zero" => "Zero values loaded",
        _ => "Sample data loaded",
    }
}

/// Switches between linear, smooth, and step interpolation and five sample datasets.
#[component]
pub fn Specimen() -> Element {
    let mut mode = use_signal(|| "current".to_string());
    let mut variant = use_signal(|| LineChartVariant::Linear);

    let options = [
        ("current", "This week"),
        ("updated", "Next week"),
        ("zero", "All zero"),
        ("missing", "Missing observations"),
        ("empty", "Empty dataset"),
    ]
    .into_iter()
    .map(|(value, label)| ChartDatasetOption {
        value: value.into(),
        label: label.into(),
    })
    .collect::<Vec<_>>();

    let data = sample_points(&mode());
    let series = vec![
        ChartSeries::new("notes", "Notes").with_role(ChartRole::Series1),
        ChartSeries::new("ideas", "Ideas").with_role(ChartRole::Series2),
    ];
    let latest = data.last();
    let summary_label = latest
        .map(|point| format!("Notes on {}", point.label))
        .unwrap_or_else(|| "Latest observation".to_string());
    let summary_value = latest
        .and_then(|point| point.finite("notes"))
        .map(|value| format!("{value}"))
        .unwrap_or_else(|| "—".to_string());

    let current_variant = variant();
    let status = status_text(&mode());

    rsx! {
        div {
            class: "v-chart-example",
            "data-chart-mode": current_variant.as_str(),
            style: "max-width:760px;min-width:0;max-height:820px;overflow:auto;grid-template-columns:minmax(0,1fr)",
            div { class: "v-chart-example__tools",
                ChartDatasetSelect {
                    options,
                    value: mode(),
                    on_value_change: move |next| mode.set(next),
                }
                div {
                    role: "group",
                    "aria-label": "Line style",
                    style: "display:flex;gap:6px;flex-wrap:wrap",
                    for (item, label) in [
                        (LineChartVariant::Linear, "Linear"),
                        (LineChartVariant::Smooth, "Smooth"),
                        (LineChartVariant::Step, "Step"),
                    ] {
                        Button {
                            key: "{item.as_str()}",
                            id: "lc-mode-{item.as_str()}",
                            size: ButtonSize::Sm,
                            variant: if current_variant == item {
                                ButtonVariant::Secondary
                            } else {
                                ButtonVariant::Ghost
                            },
                            "aria-pressed": if current_variant == item { "true" } else { "false" },
                            onclick: move |_| variant.set(item),
                            "{label}"
                        }
                    }
                }
                span { role: "status", "Local demonstration · {status}" }
            }
            LineChart {
                data,
                series,
                variant: current_variant,
                appearance: ChartAppearance::Analysis,
                summary: ChartSummary {
                    label: summary_label,
                    value: rsx! { "{summary_value}" },
                    detail: Some("The final source observation, not a smoothed estimate.".to_string()),
                },
                caption: "A rhythm taking shape",
                description: "Missing observations remain gaps. Use the ledger to compare exact values with the line.",
            }
        }
    }
}
