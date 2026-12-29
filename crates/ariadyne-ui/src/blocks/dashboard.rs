//! Composable dashboard shell, metric card, toolbar, switchable chart/table slot, and shared
//! deterministic interval series helpers.

use crate::{
    Controlled,
    attributes::merge,
    theme::ChartRole,
    ui::{ButtonGroup, ButtonGroupItem, Card, CardTitle, Input},
};
use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, use_controlled};

/// One interval sample shared by chart visualizations and their accessible table alternative.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntervalMetric {
    /// Human-readable time window label (e.g. `"−25 min"` or `"Now"`).
    pub window: &'static str,
    /// Requests per interval in thousands.
    pub requests_k: u32,
    /// 95th-percentile latency in milliseconds.
    pub p95_ms: u32,
    /// Remaining error budget percentage.
    pub budget_pct: u32,
}

/// Builds a deterministic six-window series keyed by `scope_key` and `tick`.
#[must_use]
pub fn build_interval_series(scope_key: &str, tick: u32) -> Vec<IntervalMetric> {
    let offset = match scope_key {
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

/// Legend swatch descriptor referencing a semantic [`ChartRole`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DashboardLegendItem {
    /// Semantic chart role mapped to a CSS custom property.
    pub role: ChartRole,
    /// Human-readable legend label.
    pub label: &'static str,
}

/// Active view mode inside [`SwitchableMetricsPanel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MetricsViewMode {
    /// Display the caller-supplied chart slot.
    #[default]
    Chart,
    /// Display the accessible table alternative.
    Table,
}

impl MetricsViewMode {
    /// Stable string value for button-group switchers and attributes.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Chart => "chart",
            Self::Table => "table",
        }
    }

    /// Parses a [`MetricsViewMode`] from its string value.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "chart" => Some(Self::Chart),
            "table" => Some(Self::Table),
            _ => None,
        }
    }
}

/// Responsive layout shell for dashboard headers, summary metrics, and main workspace panels.
#[component]
pub fn DashboardShell(
    /// Optional top toolbar or domain tab switcher slot.
    #[props(default)]
    header: Option<Element>,
    /// Optional grid of [`MetricCard`] summary tiles.
    #[props(default)]
    metrics: Option<Element>,
    /// Optional DOM `id` placed on the tabpanel/body container.
    #[props(default, into)]
    panel_id: Option<String>,
    /// Optional accessible label for the tabpanel/body container.
    #[props(default, into)]
    panel_aria_label: Option<String>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-block-stack"
    });
    let panel = panel_id.is_some() || panel_aria_label.is_some();
    rsx! {
        div { ..merge(vec![base, attributes]),
            {header}
            div { class: "v-block-stack", id: panel_id, role: panel.then_some("tabpanel"), aria_label: panel_aria_label,
                {metrics}
                {children}
            }
        }
    }
}

/// Compact summary KPI tile styled with design-system tokens.
#[component]
pub fn MetricCard(
    /// Descriptive metric label.
    #[props(into)]
    label: String,
    /// Formatted primary metric value.
    #[props(into)]
    value: String,
    /// Optional secondary context line.
    #[props(default, into)]
    detail: Option<String>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(div {
        class: "v-block-card"
    });
    rsx! {
        Card { attributes: merge(vec![base, attributes]),
            p { class: "v-block-metric-label", "{label}" }
            p { class: "v-block-metric-value", "{value}" }
            if let Some(detail) = detail {
                p { class: "v-block-status-line", "{detail}" }
            }
        }
    }
}

/// Filter/search toolbar with replaceable leading and trailing slots.
#[component]
pub fn DashboardToolbar(
    /// Controlled search query value.
    #[props(default)]
    search_value: ReadSignal<Option<String>>,
    /// Called when the search input value changes.
    #[props(default)]
    on_search_change: Option<Callback<String>>,
    /// Optional DOM `id` for the search input.
    #[props(default, into)]
    search_id: Option<String>,
    /// Optional `data-testid` for the search input.
    #[props(default, into)]
    search_test_id: Option<String>,
    /// Accessible label for the search input.
    #[props(default = "Filter items".to_string(), into)]
    search_aria_label: String,
    /// Placeholder text for the search input.
    #[props(default = "Search...".to_string(), into)]
    search_placeholder: String,
    /// Optional slot rendered before the search field.
    #[props(default)]
    leading: Option<Element>,
    /// Optional slot rendered after the search field.
    #[props(default)]
    trailing: Option<Element>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(div {
        class: "v-block-toolbar"
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            {leading}
            Input {
                class: "v-block-search", id: search_id, "data-testid": search_test_id,
                aria_label: search_aria_label, placeholder: search_placeholder,
                value: search_value().map_or(Controlled::Uncontrolled, Controlled::Value),
                oninput: move |event: FormEvent| {
                    if let Some(change) = on_search_change {
                        change.call(event.value());
                    }
                },
            }
            {trailing}
        }
    }
}

/// Card panel switching cleanly between an optional chart slot and an accessible table slot.
#[component]
pub fn SwitchableMetricsPanel(
    /// Heading displayed at the top of the panel.
    #[props(default = "Metrics".to_string(), into)]
    title: String,
    /// Controlled view mode (`Chart` or `Table`).
    #[props(default)]
    view_mode: ReadSignal<Option<MetricsViewMode>>,
    /// Initial view mode when uncontrolled.
    #[props(default)]
    default_view_mode: MetricsViewMode,
    /// Called when the user switches view modes.
    #[props(default)]
    on_view_mode_change: Option<Callback<MetricsViewMode>>,
    /// Semantic chart role legend items rendered above the visualization.
    #[props(default)]
    legend: Vec<DashboardLegendItem>,
    /// Optional chart visualization slot; when `None`, renders `table_slot` without a switcher.
    #[props(default)]
    chart_slot: Option<Element>,
    /// Accessible tabular alternative rendered when `view_mode` is `Table` or `chart_slot` is `None`.
    table_slot: Element,
    /// Label for the chart toggle button.
    #[props(default = "Chart".to_string(), into)]
    chart_label: String,
    /// Label for the table toggle button.
    #[props(default = "Accessible table".to_string(), into)]
    table_label: String,
    /// Accessible label for the view switcher group.
    #[props(default = "Metrics view".to_string(), into)]
    switcher_aria_label: String,
    /// Optional `data-testid` for the chart view toggle button.
    #[props(default, into)]
    chart_toggle_test_id: Option<String>,
    /// Optional `data-testid` for the table view toggle button.
    #[props(default, into)]
    table_toggle_test_id: Option<String>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let (mode, set_mode) = use_controlled(
        view_mode,
        default_view_mode,
        on_view_mode_change.unwrap_or_default(),
    );
    let base = attributes!(div {
        class: "v-block-card"
    });
    rsx! {
        Card { attributes: merge(vec![base, attributes]),
            div { class: "v-block-row-between",
                CardTitle { "{title}" }
                if chart_slot.is_some() {
                    ButtonGroup {
                        aria_label: switcher_aria_label, value: Some(mode().as_str().to_owned()),
                        on_value_change: move |raw: Option<String>| {
                            if let Some(next) = raw.as_deref().and_then(MetricsViewMode::parse) {
                                set_mode.call(next);
                            }
                        },
                        ButtonGroupItem { value: MetricsViewMode::Chart.as_str(), "data-testid": chart_toggle_test_id, "{chart_label}" }
                        ButtonGroupItem { value: MetricsViewMode::Table.as_str(), "data-testid": table_toggle_test_id, "{table_label}" }
                    }
                }
            }
            if !legend.is_empty() {
                div { class: "v-block-legend",
                    for item in legend {
                        span { key: "{item.label}", class: "v-block-legend-item",
                            span { class: "v-block-swatch", style: "background:{item.role.css_var()}" }
                            "{item.label}"
                        }
                    }
                }
            }
            if let Some(chart) = chart_slot.filter(|_| mode() == MetricsViewMode::Chart) {
                div { class: "v-block-chart-shell", {chart} }
            } else {
                {table_slot}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intervals_repeat_with_domain_offsets_even_at_tick_limit() {
        for (scope, offset) in [
            ("all", 0),
            ("unknown", 0),
            ("checkout", 3),
            ("data", 6),
            ("auth", 9),
        ] {
            for tick in [0, 1, 12, 13, u32::MAX] {
                let series = build_interval_series(scope, tick);
                assert_eq!(series, build_interval_series("all", tick % 13 + offset));
                assert_eq!(series.len(), 6);
                assert_eq!(series[0].window, "−25 min");
                assert_eq!(series[5].window, "Now");
                assert_eq!(
                    series[5].requests_k,
                    36 + ((tick % 13 + offset + 20) % 13) * 5
                );
            }
        }
    }

    #[test]
    fn modes_round_trip_only_known_toggle_values() {
        for mode in [MetricsViewMode::Chart, MetricsViewMode::Table] {
            assert_eq!(MetricsViewMode::parse(mode.as_str()), Some(mode));
        }
        assert_eq!(MetricsViewMode::parse("Chart"), None);
        assert_eq!(MetricsViewMode::parse(""), None);
    }

    #[test]
    fn shell_forwards_attributes_and_toolbar_exposes_search() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                DashboardShell { class: "custom", panel_id: "panel", panel_aria_label: "Domain",
                    header: rsx! { "Header" },
                    metrics: rsx! { MetricCard { label: "RPM", value: "10", detail: "Active" } },
                    DashboardToolbar { search_id: "filter", search_test_id: "search", search_value: Some("query".to_string()) }
                }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        for part in [
            "custom",
            "v-block-stack",
            "Header",
            "Active",
            "role=\"tabpanel\"",
            "id=\"panel\"",
            "aria-label=\"Domain\"",
            "id=\"filter\"",
            "data-testid=\"search\"",
            "value=\"query\"",
        ] {
            assert!(html.contains(part), "missing {part} in {html}");
        }
    }

    #[test]
    fn toolbar_leaves_omitted_search_uncontrolled_but_forwards_empty_text() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                DashboardToolbar {}
                DashboardToolbar { search_value: Some(String::new()) }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert_eq!(html.matches(r#" value="""#).count(), 1, "{html}");
    }

    #[test]
    fn only_active_metrics_slot_is_mounted() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                SwitchableMetricsPanel {
                    chart_slot: rsx! { "active chart" },
                    table_slot: rsx! { "inactive table" },
                    chart_toggle_test_id: "chart-choice", table_toggle_test_id: "table-choice",
                }
                SwitchableMetricsPanel {
                    view_mode: Some(MetricsViewMode::Table),
                    chart_slot: rsx! { "inactive chart" },
                    table_slot: rsx! { "active table" },
                }
                SwitchableMetricsPanel { table_slot: rsx! { "fallback table" }, chart_toggle_test_id: "unused" }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        for part in [
            "active chart",
            "active table",
            "fallback table",
            "data-testid=\"chart-choice\"",
            "data-testid=\"table-choice\"",
        ] {
            assert!(html.contains(part), "missing {part} in {html}");
        }
        for part in ["inactive chart", "inactive table", "unused"] {
            assert!(!html.contains(part), "unexpected {part} in {html}");
        }
    }
}
