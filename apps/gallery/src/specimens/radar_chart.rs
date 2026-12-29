//! Interactive radar profiles with a shared maximum.

use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn observations(mode: &str) -> Vec<ChartPoint> {
    if mode == "empty" {
        return Vec::new();
    }
    [
        ("Focus", 72.0, 56.0),
        ("Learning", 82.0, 64.0),
        ("Making", 60.0, 84.0),
        ("Rest", 58.0, 72.0),
        ("Connection", 76.0, 66.0),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (label, notes, ideas))| {
        let sample = |value: f64| match mode {
            "zero" => Some(0.0),
            "missing" if i % 3 == 1 => None,
            "updated" => Some((value * if i % 2 == 1 { 1.25 } else { 0.78 }).round().min(100.0)),
            _ => Some(value),
        };
        ChartPoint::new(label, [("notes", sample(notes)), ("ideas", sample(ideas))])
    })
    .collect()
}

fn options(items: &[(&str, &str)]) -> Vec<ChartDatasetOption> {
    items.iter().map(|&(value, label)| ChartDatasetOption {
        value: value.into(), label: label.into(),
    }).collect()
}

/// Switch geometry independently of the sample observations.
#[component]
pub fn Specimen() -> Element {
    let mut geometry = use_signal(|| "polygon".to_string());
    let mut mode = use_signal(|| "current".to_string());
    let variant = match geometry().as_str() {
        "rounded" => RadarChartVariant::Rounded,
        "grid" => RadarChartVariant::Grid,
        _ => RadarChartVariant::Polygon,
    };
    let modes = options(&[("polygon", "Polygon"), ("rounded", "Rounded"), ("grid", "Grid")]);
    let datasets = options(&[
        ("current", "This week"), ("updated", "Next week"), ("zero", "All zero"),
        ("missing", "Missing observations"), ("empty", "Empty dataset"),
    ]);
    let series = vec![
        ChartSeries::new("notes", "This month").with_role(ChartRole::Series1),
        ChartSeries::new("ideas", "Last month").with_role(ChartRole::Series3),
    ];
    rsx! {
        div { class: "v-chart-example", "data-chart-mode": geometry(),
            style: "gap:12px;max-width:760px;max-height:820px;overflow:auto;grid-template-columns:minmax(0,1fr)",
            div { class: "v-chart-example__tools",
                ChartDatasetSelect { label: "Chart mode", options: modes, value: geometry(), on_value_change: move |v| geometry.set(v) }
                ChartDatasetSelect { options: datasets, value: mode(), on_value_change: move |v| mode.set(v) }
            }
            RadarChart {
                data: observations(&mode()), series, max: 100.0, variant, appearance: ChartAppearance::Analysis,
                caption: "A little more balance",
                description: "Five measures on a shared scale of one hundred. Inspect the table when an observation is missing.",
            }
        }
    }
}
