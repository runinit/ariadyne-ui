//! Interactive chart frame and compact chart compositions.

use ariadyne_ui::ui::*;
use dioxus::prelude::*;

fn marks(plot: ChartPlotState) -> Element {
    let step = (plot.right - plot.left) / plot.data.len() as f64;
    rsx! {
        for (i, row) in plot.data.iter().enumerate() {
            g { key: "{i}",
                if let Some(value) = row.finite("minutes") {
                    rect {
                        "data-slot": "chart-mark", x: "{plot.left + step * (i as f64 + 0.2)}",
                        y: "{plot.bottom - value * 5.0}", width: "{step * 0.6}", height: "{value * 5.0}",
                        rx: "3", fill: "var(--chart-2)",
                        opacity: if plot.active.is_none_or(|index| index == i) { "1" } else { "0.35" },
                    }
                }
                text { class: "v-chart-note", x: "{plot.left + step * (i as f64 + 0.5)}", y: "280",
                    text_anchor: "middle", "{row.label}"
                }
            }
        }
    }
}

#[component]
fn Compact() -> Element {
    let data = vec![
        ChartDatum::new("Mon", Some(18.0)),
        ChartDatum {
            variant: ChartBarVariant::Ink,
            ..ChartDatum::new("Tue", Some(30.0))
        },
        ChartDatum::new("Wed", None),
        ChartDatum {
            variant: ChartBarVariant::Pink,
            ..ChartDatum::new("Thu", Some(12.0))
        },
    ];
    let segments = vec![
        ChartRingSegment {
            label: "Work".into(),
            value: 30.0,
            role: ChartRingRole::Series1,
        },
        ChartRingSegment {
            label: "Rest".into(),
            value: 10.0,
            role: ChartRingRole::Series2,
        },
    ];
    rsx! {
        ChartContainer { style: "display:grid;gap:8px",
            Chart { data: data.clone(), caption: "Minutes" }
            ChartAxis { b { "Mon" } span { "Thu" } }
            ChartLine { data, caption: "Trend",
                ChartLinePath { d: "M10 70 L100 20" }
                ChartLinePath { variant: ChartLinePathVariant::Next, d: "M100 20 L290 60" }
                ChartLinePath { variant: ChartLinePathVariant::Cross, d: "M100 0 V100" }
            }
            ChartRing { segments, draw: true, unit: "min", style: "--sz:140px" }
            ChartRankedRow {
                ChartRankedLabel { b { "Work" } }
                ChartRankedValue { "30" span { class: "u", "min" } }
            }
        }
    }
}

/// Switches between frame layouts, empty data and the low-level primitives.
#[component]
pub fn Specimen() -> Element {
    let mut mode = use_signal(|| "analysis".to_string());
    let options = [
        ("analysis", "Analysis"),
        ("brief", "Brief"),
        ("ledger", "Ledger"),
        ("empty", "Empty"),
        ("compact", "Compact"),
    ]
    .into_iter()
    .map(|(value, label)| ChartDatasetOption {
        value: value.into(),
        label: label.into(),
    })
    .collect::<Vec<_>>();
    let appearance = match mode().as_str() {
        "brief" => ChartAppearance::Brief,
        "ledger" => ChartAppearance::Ledger,
        _ => ChartAppearance::Analysis,
    };
    let data = if mode() == "empty" {
        Vec::new()
    } else {
        [
            ("Mon", Some(18.0)),
            ("Tue", None),
            ("Wed", Some(0.0)),
            ("Thu", Some(36.0)),
        ]
        .into_iter()
        .map(|(day, value)| ChartPoint::new(day, [("minutes", value)]))
        .collect()
    };
    rsx! {
        div { style: "display:grid;gap:12px;max-width:760px;min-width:0;max-height:820px;overflow:auto;grid-template-columns:minmax(0,1fr)",
            ChartDatasetSelect { options, value: mode(), on_value_change: move |value| mode.set(value) }
            if mode() == "compact" {
                Compact {}
            } else {
                ChartFrame {
                    data, series: vec![ChartSeries::new("minutes","Focus").with_role(ChartRole::Series2)],
                    caption: "Focus minutes", appearance, interaction: ChartInteraction::Columns,
                    plot: marks,
                }
            }
        }
    }
}
