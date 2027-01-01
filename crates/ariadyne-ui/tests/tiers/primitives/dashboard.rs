//! Server-rendered markup and helper tests for the `dashboard` workflow block.

use crate::common::{assert_has, assert_lacks, render};
use ariadyne_ui::blocks::dashboard::{
    DashboardLegendItem, DashboardShell, DashboardToolbar, MetricCard, MetricsViewMode,
    SwitchableMetricsPanel, build_interval_series,
};
use ariadyne_ui::theme::ChartRole;
use dioxus::prelude::*;

#[test]
fn dashboard_shell_metrics_and_toolbar_render_semantic_slots() {
    let html = render(|| {
        rsx! {
            DashboardShell {
                class: "custom-shell",
                panel_id: "overview-panel",
                panel_aria_label: "Overview metrics",
                header: rsx! { div { "Dashboard header" } },
                metrics: rsx! {
                    MetricCard { label: "Requests", value: "142k", detail: "+4% vs prior window" }
                    MetricCard { label: "Error budget", value: "98%" }
                },
                DashboardToolbar {
                    search_id: "svc-filter",
                    search_test_id: "service-search",
                    search_aria_label: "Filter services",
                    search_placeholder: "Find a service",
                    search_value: "checkout",
                    leading: rsx! { span { "Leading slot" } },
                    trailing: rsx! { span { "Trailing slot" } },
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            "v-block-stack custom-shell",
            "Dashboard header",
            r#"id="overview-panel""#,
            r#"role="tabpanel""#,
            r#"aria-label="Overview metrics""#,
            "v-block-metric-label",
            "Requests",
            "v-block-metric-value",
            "142k",
            "v-block-status-line",
            "+4% vs prior window",
            "Error budget",
            "98%",
            "v-block-toolbar",
            "Leading slot",
            "Trailing slot",
            r#"id="svc-filter""#,
            r#"data-testid="service-search""#,
            r#"aria-label="Filter services""#,
            r#"placeholder="Find a service""#,
            r#"value="checkout""#,
        ],
    );
}

#[test]
fn switchable_metrics_panel_renders_chart_table_and_fallback() {
    let html = render(|| {
        rsx! {
            SwitchableMetricsPanel {
                title: "Latency",
                legend: vec![DashboardLegendItem { role: ChartRole::Series1, label: "p95 ms" }],
                chart_slot: rsx! { div { "Chart view active" } },
                table_slot: rsx! { div { "Hidden table view" } },
                chart_label: "Plot",
                table_label: "Grid",
                switcher_aria_label: "Latency view",
                chart_toggle_test_id: "view-chart",
                table_toggle_test_id: "view-table",
            }
            SwitchableMetricsPanel {
                title: "Throughput",
                view_mode: Some(MetricsViewMode::Table),
                chart_slot: rsx! { div { "Hidden chart view" } },
                table_slot: rsx! { div { "Table view active" } },
            }
            SwitchableMetricsPanel {
                title: "Fallback",
                table_slot: rsx! { div { "Fallback table only" } },
                chart_toggle_test_id: "unused-toggle",
            }
        }
    });
    assert_has(
        &html,
        &[
            "Latency",
            "v-block-legend",
            "p95 ms",
            "background:var(--chart-1)",
            "v-block-chart-shell",
            "Chart view active",
            r#"aria-label="Latency view""#,
            r#"data-testid="view-chart""#,
            r#"data-testid="view-table""#,
            "Plot",
            "Grid",
            "Throughput",
            "Table view active",
            "Fallback",
            "Fallback table only",
        ],
    );
    assert_lacks(
        &html,
        &["Hidden table view", "Hidden chart view", "unused-toggle"],
    );
}

#[test]
fn interval_series_and_view_mode_helpers_are_deterministic() {
    let checkout = build_interval_series("checkout", 5);
    assert_eq!(checkout.len(), 6);
    assert_eq!(checkout, build_interval_series("checkout", 18));
    assert_ne!(checkout, build_interval_series("auth", 5));
    assert_eq!(
        MetricsViewMode::parse("chart"),
        Some(MetricsViewMode::Chart)
    );
    assert_eq!(
        MetricsViewMode::parse("table"),
        Some(MetricsViewMode::Table)
    );
    assert_eq!(MetricsViewMode::parse("grid"), None);
    assert_eq!(MetricsViewMode::Chart.as_str(), "chart");
    assert_eq!(MetricsViewMode::Table.as_str(), "table");
}
