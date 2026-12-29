//! Weekly collections with selectable bar geometry, presentation and sample data.

use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn sample_points(mode: &str) -> Vec<ChartPoint> {
    if mode == "empty" {
        return Vec::new();
    }
    [
        ("Mon", 18.0, 10.0),
        ("Tue", 26.0, 14.0),
        ("Wed", 22.0, 18.0),
        ("Thu", 38.0, 16.0),
        ("Fri", 32.0, 24.0),
        ("Sat", 46.0, 28.0),
        ("Sun", 42.0, 22.0),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (day, notes, ideas))| {
        let sample = |value: f64| match mode {
            "zero" => Some(0.0),
            "missing" if index % 3 == 1 => None,
            "updated" => Some((value * if index % 2 == 1 { 1.25 } else { 0.78 }).round()),
            _ => Some(value),
        };
        ChartPoint::new(day, [("notes", sample(notes)), ("ideas", sample(ideas))])
    })
    .collect()
}

fn ideas_summary(data: &[ChartPoint]) -> ChartSummary {
    let ideas = data.iter().filter_map(|point| point.finite("ideas"));
    let count = ideas.clone().count();
    let value = if count == 0 {
        "—".to_string()
    } else {
        ideas.sum::<f64>().to_string()
    };
    ChartSummary {
        label: "Ideas in the collection".into(),
        value: rsx! { "{value}" },
        detail: Some(format!(
            "{count} of {} source observations. Missing values are not counted.",
            data.len()
        )),
    }
}

fn options(items: &[(&str, &str)]) -> Vec<ChartDatasetOption> {
    items
        .iter()
        .map(|&(value, label)| ChartDatasetOption {
            value: value.into(),
            label: label.into(),
        })
        .collect()
}

/// Compare grouped, stacked and horizontal bars across the same weekly observations.
#[component]
pub fn Specimen() -> Element {
    let mut geometry = use_signal(|| "grouped".to_string());
    let mut presentation = use_signal(|| "analysis".to_string());
    let mut mode = use_signal(|| "current".to_string());
    let variant = match geometry().as_str() {
        "stacked" => BarChartVariant::Stacked,
        "horizontal" => BarChartVariant::Horizontal,
        _ => BarChartVariant::Grouped,
    };
    let appearance = match presentation().as_str() {
        "brief" => ChartAppearance::Brief,
        "ledger" => ChartAppearance::Ledger,
        _ => ChartAppearance::Analysis,
    };
    let status = match mode().as_str() {
        "updated" => "Next week loaded",
        "empty" => "No data loaded",
        "missing" => "Missing observations loaded",
        "zero" => "Zero values loaded",
        _ => "Sample data loaded",
    };
    let data = sample_points(&mode());
    let summary = ideas_summary(&data);
    let series = vec![
        ChartSeries::new("notes", "Notes").with_role(ChartRole::Series1),
        ChartSeries::new("ideas", "Ideas").with_role(ChartRole::Series2),
    ];
    rsx! {
        div { style: "display:grid;gap:12px;max-width:760px;min-width:0;max-height:820px;overflow:auto;grid-template-columns:minmax(0,1fr)",
            div { style: "display:grid;gap:12px;grid-template-columns:repeat(2,minmax(0,1fr))",
                ChartDatasetSelect {
                    label: "Chart mode", value: geometry(), on_value_change: move |next| geometry.set(next),
                    options: options(&[("grouped", "Grouped"), ("stacked", "Stacked"), ("horizontal", "Horizontal")]),
                }
                ChartDatasetSelect {
                    label: "Appearance", value: presentation(), on_value_change: move |next| presentation.set(next),
                    options: options(&[("analysis", "Analysis"), ("brief", "Brief"), ("ledger", "Ledger")]),
                }
            }
            div { class: "v-chart-example", "data-chart-mode": variant.as_str(),
                div { class: "v-chart-example__tools",
                    ChartDatasetSelect {
                        value: mode(), on_value_change: move |next| mode.set(next),
                        options: options(&[
                            ("current", "This week"), ("updated", "Next week"), ("zero", "All zero"),
                            ("missing", "Missing observations"), ("empty", "Empty dataset"),
                        ]),
                    }
                    span { role: "status",
                        "Local demonstration ·"
                        " "
                        "{status}"
                    }
                }
                BarChart {
                    data, series, variant, appearance, summary,
                    caption: "Small things, kept",
                    description: "Compare collections with grouped bars, stacked contributions or a horizontal reading.",
                }
            }
        }
    }
}
