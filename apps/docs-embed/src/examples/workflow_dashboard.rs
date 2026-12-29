//! Chart-only half of the standard dashboard. The host owns the table alternative.

use ariadyne_ui::blocks::dashboard::{IntervalMetric, build_interval_series};
use ariadyne_ui::ui::{BarChart, BarChartVariant, ChartPoint, ChartRole, ChartSeries};
use dioxus::prelude::*;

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
        .map(|sample: IntervalMetric| {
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
