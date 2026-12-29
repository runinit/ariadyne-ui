//! Weekly notes and ideas with selectable geometry and sample observations.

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

/// Compare the three area geometries on the same dataset.
#[component]
pub fn Specimen() -> Element {
    let mut variant = use_signal(AreaChartVariant::default);
    let mut mode = use_signal(|| "current".to_string());
    let dataset = mode();
    let options = [
        ("current", "This week"),
        ("updated", "Next week"),
        ("zero", "All zero"),
        ("missing", "Missing observations"),
        ("empty", "Empty dataset"),
    ]
    .into_iter()
    .map(|(value, label)| ChartDatasetOption { value: value.into(), label: label.into() })
    .collect::<Vec<_>>();
    let status = match dataset.as_str() {
        "updated" => "Next week loaded",
        "zero" => "Zero values loaded",
        "missing" => "Missing observations loaded",
        "empty" => "No data loaded",
        _ => "Sample data loaded",
    };
    let data = sample_points(&dataset);
    let notes = data.iter().filter_map(|point| point.finite("notes"));
    let count = notes.clone().count();
    let total = if count == 0 { "—".to_string() } else { notes.sum::<f64>().to_string() };
    let summary = ChartSummary {
        label: "Notes gathered this week".into(),
        value: rsx! { "{total}" },
        detail: Some(format!("{count} of {} source observations. Missing values are not counted.", data.len())),
    };
    let series = vec![
        ChartSeries::new("notes", "Notes").with_role(ChartRole::Series1),
        ChartSeries::new("ideas", "Ideas").with_role(ChartRole::Series2),
    ];
    let geometry = variant().as_str();
    rsx! {
        div { style: "display:grid;gap:12px;max-width:760px;min-width:0;max-height:820px;overflow:auto;grid-template-columns:minmax(0,1fr)",
            NativeSelect {
                id: "area-mode", aria_label: "Chart mode", value: geometry,
                onchange: move |event: FormEvent| variant.set(match event.value().as_str() {
                    "step" => AreaChartVariant::Step,
                    "stacked" => AreaChartVariant::Stacked,
                    _ => AreaChartVariant::Linear,
                }),
                NativeSelectOption { value: "linear", selected: geometry == "linear", "Linear" }
                NativeSelectOption { value: "step", selected: geometry == "step", "Step" }
                NativeSelectOption { value: "stacked", selected: geometry == "stacked", "Stacked" }
            }
            div { class: "v-chart-example", "data-chart-mode": geometry,
                div { class: "v-chart-example__tools",
                    ChartDatasetSelect { value: dataset, options, on_value_change: move |value| mode.set(value) }
                    span { role: "status",
                        "Local demonstration ·"
                        " "
                        "{status}"
                    }
                }
                AreaChart {
                    data, series, variant: variant(), appearance: ChartAppearance::Analysis, summary,
                    caption: "A week of useful ideas",
                    description: "Explore the trend, lead with a weekly total, or compare the plot with its exact values.",
                }
            }
        }
    }
}
