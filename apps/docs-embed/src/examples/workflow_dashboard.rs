//! Chart-only half of the standard dashboard. The host owns the table alternative.

use ariadyne_ui::ui::{BarChart, BarChartVariant, ChartPoint, ChartRole, ChartSeries};
use dioxus::prelude::*;

/// One interval in both the chart and its accessible table.
#[derive(Debug, PartialEq, Eq)]
struct IntervalMetric {
    window: &'static str,
    requests_k: u32,
    p95_ms: u32,
    budget_pct: u32,
}

/// Keep identical in docs/workflows/dashboard and docs-embed/examples/workflow_dashboard.
/// The separate binaries exchange only the domain and tick.
fn build_interval_series(domain_tab: &str, tick: u32) -> Vec<IntervalMetric> {
    let offset = match domain_tab {
        "checkout" => 3,
        "data" => 6,
        "auth" => 9,
        _ => 0,
    };
    ["−25 min", "−20 min", "−15 min", "−10 min", "−5 min", "Now"]
        .into_iter()
        .enumerate()
        .map(|(i, window)| {
            let phase = (tick % 13 + offset + i as u32 * 4) % 13;
            IntervalMetric {
                window,
                requests_k: 36 + phase * 5,
                p95_ms: 55 + (phase * 17) % 90,
                budget_pct: 99 - phase * 2,
            }
        })
        .collect()
}

/// Render the same six samples as the host for the requested domain and tick.
pub(super) fn render(config: &super::EmbedConfig) -> Element {
    let domain_tab = if config.variant.is_empty() {
        "all"
    } else {
        config.variant.as_str()
    };
    let tick = config.secondary.parse::<u32>().unwrap_or(0);
    let data = build_interval_series(domain_tab, tick)
        .into_iter()
        .map(|sample| {
            ChartPoint::new(
                sample.window,
                [
                    ("requests", Some(f64::from(sample.requests_k))),
                    ("latency", Some(f64::from(sample.p95_ms))),
                    ("budget", Some(f64::from(sample.budget_pct))),
                ],
            )
        })
        .collect::<Vec<_>>();
    let series = vec![
        ChartSeries::new("requests", "Requests (k)").with_role(ChartRole::Series1),
        ChartSeries::new("latency", "P95 ms").with_role(ChartRole::Series2),
        ChartSeries::new("budget", "Budget %").with_role(ChartRole::Positive),
    ];
    rsx! {
        div { class: "embed-demo embed-demo--wide", style: "width:100%;max-width:none",
            BarChart {
                data, series, variant: BarChartVariant::Grouped,
                caption: "Service metrics · {domain_tab} · Tick {tick}",
                description: "Requests in thousands, p95 latency in milliseconds and remaining error budget in percent at five-minute intervals.",
                show_table: false,
            }
        }
    }
}
