//! RadialChart specimen mirroring upstream `RadialChartExample`.

use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn sample_slices(mode: &str) -> Vec<ChartSlice> {
    if mode == "empty" {
        return Vec::new();
    }
    let base = [
        ("Weekly review", 82.0_f64, ChartRole::Series1),
        ("Reading goal", 64.0, ChartRole::Series2),
        ("Project notes", 74.0, ChartRole::Series3),
    ];
    base.into_iter()
        .enumerate()
        .map(|(index, (label, raw, role))| {
            let value = match mode {
                "zero" => Some(0.0),
                "missing" if index % 2 == 1 => None,
                "updated" => {
                    let factor = if index % 2 == 1 { 1.3 } else { 0.7 };
                    Some((raw * factor).round())
                }
                _ => Some(raw),
            };
            ChartSlice {
                label: label.into(),
                value,
                role: Some(role),
            }
        })
        .collect()
}

/// Switches between sample datasets and full/semicircle radial geometry.
#[component]
pub fn Specimen() -> Element {
    let mut mode = use_signal(|| "current".to_string());
    let mut variant = use_signal(|| RadialChartVariant::Full);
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
    let observed = sample_slices(&mode());
    let summary_value = match observed.first().and_then(|s| s.value) {
        Some(v) => format!("{v}%"),
        None => "—".to_string(),
    };
    let is_full = variant() == RadialChartVariant::Full;
    let geometry = variant().as_str();

    rsx! {
        div {
            class: "v-chart-example",
            "data-chart-mode": "{geometry}",
            style: "max-width:760px;min-width:0;max-height:820px;overflow:auto;grid-template-columns:minmax(0,1fr);gap:12px",
            div {
                class: "v-chart-example__tools",
                style: "align-items:end;gap:8px 16px",
                ChartDatasetSelect {
                    value: mode(),
                    options,
                    on_value_change: move |next| mode.set(next),
                }
                div {
                    role: "group",
                    "aria-label": "Arc geometry",
                    style: "display:flex;gap:6px;padding-bottom:2px",
                    Button {
                        id: "rc-variant-full",
                        variant: if is_full { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                        size: ButtonSize::Sm,
                        aria_pressed: if is_full { "true" } else { "false" },
                        onclick: move |_| variant.set(RadialChartVariant::Full),
                        "Full"
                    }
                    Button {
                        id: "rc-variant-semicircle",
                        variant: if is_full { ButtonVariant::Ghost } else { ButtonVariant::Secondary },
                        size: ButtonSize::Sm,
                        aria_pressed: if is_full { "false" } else { "true" },
                        onclick: move |_| variant.set(RadialChartVariant::Semicircle),
                        "Semicircle"
                    }
                }
            }
            RadialChart {
                data: observed,
                max: 100.0,
                variant: variant(),
                summary: ChartSummary {
                    label: "Weekly review".into(),
                    value: rsx! { "{summary_value}" },
                    detail: Some("This goal has its own target of 100. Other rings are independent goals.".into()),
                },
                caption: "Progress with room to grow".to_string(),
                description: "Three independent goals, each measured against one hundred; their percentages must not be added.".to_string(),
            }
        }
    }
}
