//! Interactive pie and donut chart specimen matching upstream `PieChartExample`.

use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn base_slices() -> Vec<ChartSlice> {
    vec![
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
        ChartSlice {
            label: "Reflecting".into(),
            value: Some(20.0),
            role: Some(ChartRole::Series3),
        },
        ChartSlice {
            label: "Exploring".into(),
            value: Some(15.0),
            role: Some(ChartRole::Series4),
        },
    ]
}

fn sample_slices(mode: &str) -> Vec<ChartSlice> {
    if mode == "empty" {
        return Vec::new();
    }
    base_slices()
        .into_iter()
        .enumerate()
        .map(|(index, slice)| ChartSlice {
            value: match mode {
                "zero" => Some(0.0),
                "missing" if index % 2 != 0 => None,
                "updated" => {
                    let factor = if index % 2 != 0 { 1.3 } else { 0.7 };
                    Some((slice.value.unwrap_or(0.0) * factor).round())
                }
                _ => slice.value,
            },
            ..slice
        })
        .collect()
}

fn observed_summary(data: &[ChartSlice]) -> ChartSummary {
    let observed: Vec<f64> = data
        .iter()
        .filter_map(|slice| slice.value.filter(|value| value.is_finite()))
        .collect();
    let total: f64 = observed.iter().sum();
    let value_text = if observed.is_empty() {
        "—".to_string()
    } else {
        format!("{}", total.round() as i64)
    };
    ChartSummary {
        label: "Observed activity total".into(),
        value: rsx! { "{value_text}" },
        detail: Some(format!(
            "{} of {} source observations. Missing values are not counted.",
            observed.len(),
            data.len()
        )),
    }
}

/// Switches between pie/donut geometry, datasets and reading layouts.
#[component]
pub fn Specimen() -> Element {
    let mut mode = use_signal(|| "current".to_string());
    let mut variant = use_signal(|| PieChartVariant::Pie);
    let mut appearance = use_signal(|| ChartAppearance::Analysis);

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

    let current_mode = mode();
    let status = match current_mode.as_str() {
        "updated" => "Next week loaded",
        "empty" => "No data loaded",
        "missing" => "Missing observations loaded",
        "zero" => "Zero values loaded",
        _ => "Sample data loaded",
    };
    let data = sample_slices(&current_mode);
    let summary = observed_summary(&data);
    let current_variant = variant();
    let current_appearance = appearance();

    rsx! {
        div {
            class: "v-chart-example",
            "data-chart-mode": current_variant.as_str(),
            style: "max-width:760px;min-width:0;max-height:820px;overflow:auto;grid-template-columns:minmax(0,1fr)",
            div { class: "v-chart-example__tools",
                ChartDatasetSelect {
                    options,
                    value: current_mode,
                    on_value_change: move |value| mode.set(value),
                }
                div { style: "display:flex;flex-wrap:wrap;gap:6px",
                    Button {
                        id: "pie-variant-pie",
                        variant: if current_variant == PieChartVariant::Pie { ButtonVariant::Default } else { ButtonVariant::Outline },
                        size: ButtonSize::Sm,
                        aria_pressed: if current_variant == PieChartVariant::Pie { "true" } else { "false" },
                        onclick: move |_| variant.set(PieChartVariant::Pie),
                        "Pie"
                    }
                    Button {
                        id: "pie-variant-donut",
                        variant: if current_variant == PieChartVariant::Donut { ButtonVariant::Default } else { ButtonVariant::Outline },
                        size: ButtonSize::Sm,
                        aria_pressed: if current_variant == PieChartVariant::Donut { "true" } else { "false" },
                        onclick: move |_| variant.set(PieChartVariant::Donut),
                        "Donut"
                    }
                    Button {
                        id: "pie-appearance-analysis",
                        variant: if current_appearance == ChartAppearance::Analysis { ButtonVariant::Default } else { ButtonVariant::Outline },
                        size: ButtonSize::Sm,
                        aria_pressed: if current_appearance == ChartAppearance::Analysis { "true" } else { "false" },
                        onclick: move |_| appearance.set(ChartAppearance::Analysis),
                        "Analysis"
                    }
                    Button {
                        id: "pie-appearance-brief",
                        variant: if current_appearance == ChartAppearance::Brief { ButtonVariant::Default } else { ButtonVariant::Outline },
                        size: ButtonSize::Sm,
                        aria_pressed: if current_appearance == ChartAppearance::Brief { "true" } else { "false" },
                        onclick: move |_| appearance.set(ChartAppearance::Brief),
                        "Brief"
                    }
                    Button {
                        id: "pie-appearance-ledger",
                        variant: if current_appearance == ChartAppearance::Ledger { ButtonVariant::Default } else { ButtonVariant::Outline },
                        size: ButtonSize::Sm,
                        aria_pressed: if current_appearance == ChartAppearance::Ledger { "true" } else { "false" },
                        onclick: move |_| appearance.set(ChartAppearance::Ledger),
                        "Ledger"
                    }
                }
                span { role: "status", "Local demonstration · {status}" }
            }
            PieChart {
                data,
                variant: current_variant,
                appearance: current_appearance,
                summary,
                caption: "Room for different kinds of work",
                description: "A whole and its contributions. Keep exact amounts beside the share chart in Ledger.",
            }
        }
    }
}
