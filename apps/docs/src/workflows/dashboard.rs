//! Standard dashboard with local service data and an optional chart iframe.

use std::collections::BTreeSet;

use ariadyne_ui::{Slot, theme::ChartRole, ui::*};
use dioxus::prelude::*;

/// Service ownership used by the dashboard tabs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ServiceDomain {
    Checkout,
    Data,
    Auth,
}

impl ServiceDomain {
    /// Stable tab and embed value.
    fn as_str(self) -> &'static str {
        match self {
            Self::Checkout => "checkout",
            Self::Data => "data",
            Self::Auth => "auth",
        }
    }

    /// Display name for tabs and rows.
    fn label(self) -> &'static str {
        match self {
            Self::Checkout => "Checkout",
            Self::Data => "Data",
            Self::Auth => "Auth",
        }
    }
}

/// Health of the latest sample.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ServiceStatus {
    Healthy,
    Degraded,
    Alert,
}

impl ServiceStatus {
    /// Stable status filter value.
    fn as_str(self) -> &'static str {
        match self {
            Self::Healthy => "healthy",
            Self::Degraded => "degraded",
            Self::Alert => "alert",
        }
    }

    /// Display name for filters and badges.
    fn label(self) -> &'static str {
        match self {
            Self::Healthy => "Healthy",
            Self::Degraded => "Degraded",
            Self::Alert => "Alert",
        }
    }
}

/// A service's identity and operator choices survive metric refreshes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ServiceRow {
    id: &'static str,
    name: &'static str,
    domain: ServiceDomain,
    region: &'static str,
    status: ServiceStatus,
    latency_ms: u32,
    rpm: u32,
    error_bps: u32,
    pinned: bool,
    flagged: bool,
    archived: bool,
}

/// Seed the same six services on every visit.
fn initial_rows() -> Vec<ServiceRow> {
    use ServiceDomain::{Auth, Checkout, Data};
    let mut rows = [
        ("svc-checkout", "Checkout", Checkout, "us-east-1"),
        ("svc-ledger", "Ledger", Checkout, "eu-west-1"),
        ("svc-auth", "Auth", Auth, "us-west-2"),
        ("svc-search", "Search", Data, "us-east-1"),
        ("svc-ingest", "Ingest", Data, "eu-west-1"),
        ("svc-notify", "Notifications", Auth, "ap-south-1"),
    ]
    .into_iter()
    .map(|(id, name, domain, region)| ServiceRow {
        id,
        name,
        domain,
        region,
        status: ServiceStatus::Healthy,
        latency_ms: 0,
        rpm: 0,
        error_bps: 0,
        pinned: false,
        flagged: false,
        archived: false,
    })
    .collect::<Vec<_>>();
    apply_live_batch_tick(&mut rows, 0);
    rows
}

/// Rotate through bounded samples without replacing rows or changing operator state.
fn apply_live_batch_tick(rows: &mut [ServiceRow], tick: u32) {
    for (index, row) in rows.iter_mut().enumerate() {
        let phase = (tick % 12 + (index % 12) as u32 * 5) % 12;
        row.latency_ms = 45 + phase * 12;
        row.rpm = 1200 + phase * 150;
        row.error_bps = 2 + phase * 4;
        row.status = match phase {
            0..=5 => ServiceStatus::Healthy,
            6..=8 => ServiceStatus::Degraded,
            _ => ServiceStatus::Alert,
        };
    }
}

/// Return source indices so filtering cannot change row identity or selection.
fn filter_rows(
    rows: &[ServiceRow],
    domain_tab: &str,
    status_filter: &str,
    query: &str,
) -> Vec<usize> {
    let query = query.trim().to_ascii_lowercase();
    rows.iter()
        .enumerate()
        .filter(|(_, row)| {
            (domain_tab == "all" || row.domain.as_str() == domain_tab)
                && (status_filter == "all" || row.status.as_str() == status_filter)
                && (query.is_empty()
                    || [row.name, row.id, row.region]
                        .iter()
                        .any(|s| s.to_ascii_lowercase().contains(&query)))
        })
        .map(|(index, _)| index)
        .collect()
}

/// Active fleet totals, independent of the operations search and status filter.
#[derive(Debug, PartialEq, Eq)]
struct DashboardSummary {
    active_services: usize,
    total_rpm: u32,
    mean_latency_ms: u32,
    error_budget_pct: u32,
}

/// Treat 100 basis points as the allowed error rate, weighted by request volume.
fn compute_summary(rows: &[ServiceRow]) -> DashboardSummary {
    let mut active_services = 0;
    let mut total_rpm = 0;
    let mut latency = 0u32;
    let mut errors = 0u32;
    for row in rows.iter().filter(|row| !row.archived) {
        active_services += 1;
        total_rpm += row.rpm;
        latency += row.latency_ms;
        errors += row.error_bps * row.rpm;
    }
    DashboardSummary {
        active_services,
        total_rpm,
        mean_latency_ms: latency
            .checked_div(active_services as u32)
            .unwrap_or_default(),
        error_budget_pct: 100u32.saturating_sub(errors.checked_div(total_rpm).unwrap_or(100)),
    }
}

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

/// Render domain-scoped metrics and a filterable operations table.
#[component]
pub(crate) fn DashboardWorkflow(cut_primary: ReadSignal<bool>) -> Element {
    let mut rows = use_signal(initial_rows);
    let mut tick = use_signal(|| 0u32);
    let mut domain_tab = use_signal(|| "all".to_owned());
    let mut status_filter = use_signal(|| "all".to_owned());
    let mut query = use_signal(String::new);
    let selected = use_signal(BTreeSet::<String>::new);
    let action_status = use_signal(String::new);

    let domain = domain_tab();
    let services = rows.read();
    let visible = filter_rows(&services, &domain, &status_filter.read(), &query.read());
    let scoped = services
        .iter()
        .copied()
        .filter(|row| domain == "all" || row.domain.as_str() == domain)
        .collect::<Vec<_>>();
    let summary = compute_summary(&scoped);
    let selected_count = selected.read().len();
    let domains = [
        ServiceDomain::Checkout,
        ServiceDomain::Data,
        ServiceDomain::Auth,
    ];
    let statuses = [
        ServiceStatus::Healthy,
        ServiceStatus::Degraded,
        ServiceStatus::Alert,
    ];

    rsx! {
        div { class: "wf-stack",
            div { class: "wf-toolbar",
                Tabs {
                    value: Some(domain_tab()), variant: TabsVariant::Lenses,
                    on_value_change: move |value| domain_tab.set(value),
                    TabsList { aria_label: "Service domain", style: "flex-wrap:wrap",
                        TabsTrigger { value: "all", aria_controls: "wf-domain-panel", "All services" }
                        for item in domains {
                            TabsTrigger {
                                key: "{item.as_str()}", value: item.as_str(),
                                aria_controls: "wf-domain-panel", "{item.label()}"
                            }
                        }
                    }
                }
                div { class: "wf-row",
                    Badge { "data-testid": "dashboard-tick-count", "Tick {tick}" }
                    Button {
                        "data-testid": "dashboard-live-tick",
                        variant: ButtonVariant::Accent, size: ButtonSize::Sm,
                        surface: cut_primary().then(|| SurfaceStyle::cut_diagonal(8.0)),
                        onclick: move |_| {
                            let next = tick().wrapping_add(1);
                            apply_live_batch_tick(&mut rows.write(), next);
                            tick.set(next);
                        },
                        "Simulate live tick"
                    }
                }
            }
            div { class: "wf-stack", id: "wf-domain-panel", role: "tabpanel", aria_label: "Service metrics for {domain}",
                div { class: "wf-metrics-grid", "data-testid": "dashboard-summary-cards",
                    for (label, value) in [
                        ("Active services", summary.active_services.to_string()),
                        ("Throughput", format!("{} RPM", summary.total_rpm)),
                        ("Mean p95 latency", format!("{} ms", summary.mean_latency_ms)),
                        ("Error budget", format!("{}%", summary.error_budget_pct)),
                    ] {
                        Card { key: "{label}", class: "wf-card",
                            p { class: "wf-metric-label", "{label}" }
                            p { class: "wf-metric-value", "{value}" }
                        }
                    }
                }
                MetricsPanel { domain_tab: domain_tab(), tick: tick() }
                Card { class: "wf-card",
                    CardTitle { "Service operations" }
                    div { class: "wf-toolbar",
                        ButtonGroup {
                            aria_label: "Service status", value: Some(status_filter()),
                            on_value_change: move |value| status_filter.set(value),
                            ButtonGroupItem { value: "all", "All" }
                            for status in statuses {
                                ButtonGroupItem {
                                    key: "{status.as_str()}", value: status.as_str(), "{status.label()}"
                                }
                            }
                        }
                        Input {
                            class: "wf-search", id: "wf-dashboard-search",
                            "data-testid": "dashboard-search", aria_label: "Filter services",
                            placeholder: "Search service, ID, or region...",
                            value: Some(query()), oninput: move |event: FormEvent| query.set(event.value()),
                        }
                        Badge { "data-testid": "dashboard-selected-count", "{selected_count} selected" }
                    }
                    p { class: "wf-status-line", role: "status", aria_live: "polite",
                        "data-testid": "dashboard-action-status", "{action_status}"
                    }
                    TableContainer {
                        Table { appearance: Some(TableAppearance::Ledger), "data-testid": "dashboard-rows-table",
                            TableCaption { "Services in the selected domain and status" }
                            TableHeader {
                                TableRow {
                                    TableHead { "Select" }
                                    TableHead { "Service" }
                                    TableHead { "Domain" }
                                    TableHead { "Region" }
                                    TableHead { "Status" }
                                    TableHead { numeric: true, "Latency" }
                                    TableHead { numeric: true, "RPM" }
                                    TableHead { numeric: true, "Error %" }
                                    TableHead { "Actions" }
                                }
                            }
                            TableBody {
                                if visible.is_empty() {
                                    TableRow { TableCell { colspan: "9", "No services match these filters." } }
                                }
                                for row in visible.iter().map(|&index| services[index]) {
                                    ServiceTableRow { key: "{row.id}", row, rows, selected, action_status }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Keep chart switching independent of selection and service actions.
#[component]
fn MetricsPanel(domain_tab: String, tick: u32) -> Element {
    let mut view_mode = use_signal(|| "chart".to_owned());
    let legend = [
        (ChartRole::Series1, "Requests"),
        (ChartRole::Series2, "P95 ms"),
        (ChartRole::Positive, "Budget"),
        (ChartRole::Negative, "Alert threshold"),
    ];
    rsx! {
        Card { class: "wf-card",
            div { class: "wf-row-between",
                CardTitle { "Last 30 minutes" }
                ButtonGroup {
                    aria_label: "Metrics view", value: Some(view_mode()),
                    on_value_change: move |value| view_mode.set(value),
                    ButtonGroupItem { value: "chart", "data-testid": "dashboard-view-chart", "Chart" }
                    ButtonGroupItem { value: "table", "data-testid": "dashboard-view-table", "Accessible table" }
                }
            }
            div { class: "wf-legend",
                for (role, label) in legend {
                    span { key: "{label}", class: "wf-legend-item",
                        span { class: "wf-swatch", style: "background:{role.css_var()}" }
                        "{label}"
                    }
                }
            }
            if view_mode() == "chart" {
                div { class: "wf-chart-shell",
                    crate::examples::DashboardChartEmbed { category: domain_tab.clone(), tick }
                }
            } else {
                TableContainer {
                    Table { "data-testid": "dashboard-chart-table",
                        TableCaption { "Five-minute intervals · {domain_tab} · Tick {tick}" }
                        TableHeader {
                            TableRow {
                                TableHead { "Window" }
                                TableHead { numeric: true, "Requests (k)" }
                                TableHead { numeric: true, "P95 ms" }
                                TableHead { numeric: true, "Budget %" }
                            }
                        }
                        TableBody {
                            for metric in build_interval_series(&domain_tab, tick) {
                                TableRow { key: "{metric.window}",
                                    TableCell { "{metric.window}" }
                                    TableCell { numeric: true, "{metric.requests_k}" }
                                    TableCell { numeric: true, "{metric.p95_ms}" }
                                    TableCell { numeric: true, "{metric.budget_pct}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Keep the trigger and checkbox mounted when the sample changes.
#[component]
fn ServiceTableRow(
    row: ServiceRow,
    rows: Signal<Vec<ServiceRow>>,
    mut selected: Signal<BTreeSet<String>>,
    action_status: Signal<String>,
) -> Element {
    let is_selected = selected.read().contains(row.id);
    let tone = match row.status {
        ServiceStatus::Healthy => BadgeVariant::Olive,
        ServiceStatus::Degraded => BadgeVariant::Yellow,
        ServiceStatus::Alert => BadgeVariant::Danger,
    };
    let error = format!("{}.{:02}%", row.error_bps / 100, row.error_bps % 100);
    let pin = if row.pinned { "Unpin" } else { "Pin" };
    let flag = if row.flagged {
        "Clear flag"
    } else {
        "Flag for review"
    };
    let archive = if row.archived { "Restore" } else { "Archive" };
    rsx! {
        TableRow {
            key: "{row.id}", "data-row-id": "{row.id}",
            "data-selected": if is_selected { "true" } else { "false" },
            TableCell {
                Checkbox {
                    "data-testid": format!("dashboard-select-{}", row.id),
                    aria_label: format!("Select {}", row.name),
                    checked: Some(if is_selected { CheckboxState::Checked } else { CheckboxState::Unchecked }),
                    on_checked_change: move |state| {
                        if state == CheckboxState::Checked {
                            selected.write().insert(row.id.to_owned());
                        } else {
                            selected.write().remove(row.id);
                        }
                    },
                }
            }
            TableCell {
                strong { "{row.name}" }
                div { class: "wf-metric-label", "{row.id}" }
                if row.pinned { Badge { "Pinned" } }
                if row.flagged { Badge { variant: BadgeVariant::Yellow, "Flagged" } }
                if row.archived { Badge { "Archived" } }
            }
            TableCell { "{row.domain.label()}" }
            TableCell { "{row.region}" }
            TableCell { Badge { variant: tone, "{row.status.label()}" } }
            TableCell { numeric: true, class: "wf-tabular", "{row.latency_ms} ms" }
            TableCell { numeric: true, class: "wf-tabular", "{row.rpm}" }
            TableCell { numeric: true, class: "wf-tabular", "{error}" }
            TableCell {
                DropdownMenu { modal: false,
                    DropdownMenuTrigger {
                        "data-testid": format!("dashboard-row-menu-{}", row.id),
                        aria_label: format!("Actions for {}", row.name),
                        r#as: move |slot: Slot| rsx! {
                            Button {
                                variant: ButtonVariant::Outline, size: ButtonSize::Sm,
                                attributes: slot.attributes, {slot.children}
                            }
                        },
                        chevron: true, "Actions"
                    }
                    DropdownMenuContent {
                        "data-testid": format!("dashboard-row-menu-content-{}", row.id),
                        align: Align::End,
                        DropdownMenuLabel { "{row.name}" }
                        DropdownMenuItem {
                            text_value: "Inspect", adornment_id: "inspect",
                            on_select: move |_| run_action(rows, row.id, Action::Inspect, action_status),
                            "Inspect"
                        }
                        DropdownMenuItem {
                            text_value: pin, adornment_id: "pin",
                            on_select: move |_| run_action(rows, row.id, Action::Pin, action_status),
                            "{pin}"
                        }
                        DropdownMenuItem {
                            text_value: flag, adornment_id: "flag",
                            on_select: move |_| run_action(rows, row.id, Action::Flag, action_status),
                            "{flag}"
                        }
                        DropdownMenuSeparator {}
                        DropdownMenuItem {
                            text_value: archive, adornment_id: "archive", variant: DropdownMenuItemVariant::Danger,
                            on_select: move |_| run_action(rows, row.id, Action::Archive, action_status),
                            "{archive}"
                        }
                    }
                }
            }
        }
    }
}

/// Operator commands apply to the latest sample, even if the menu predates it.
enum Action {
    Inspect,
    Pin,
    Flag,
    Archive,
}

/// Resolve by stable ID so filters cannot redirect a command to another row.
fn run_action(
    mut rows: Signal<Vec<ServiceRow>>,
    id: &str,
    action: Action,
    mut status: Signal<String>,
) {
    let mut services = rows.write();
    let Some(row) = services.iter_mut().find(|row| row.id == id) else {
        return;
    };
    let message = match action {
        Action::Inspect => {
            status.set(format!(
                "Inspecting {} ({}) · {} · {} ms · {} RPM",
                row.name,
                row.id,
                row.status.label(),
                row.latency_ms,
                row.rpm
            ));
            return;
        }
        Action::Pin => {
            row.pinned = !row.pinned;
            if row.pinned { "Pinned" } else { "Unpinned" }
        }
        Action::Flag => {
            row.flagged = !row.flagged;
            if row.flagged {
                "Flagged for review"
            } else {
                "Cleared flag"
            }
        }
        Action::Archive => {
            row.archived = !row.archived;
            if row.archived { "Archived" } else { "Restored" }
        }
    };
    status.set(format!("{} · {message}", row.name));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_batch_preserves_identity_and_operator_state() {
        let mut rows = initial_rows();
        rows[0].pinned = true;
        rows[1].flagged = true;
        rows[2].archived = true;
        let before = rows.clone();
        let address = rows.as_ptr();
        apply_live_batch_tick(&mut rows, 4);
        assert_eq!(rows.as_ptr(), address);
        for (old, new) in before.iter().zip(&rows) {
            assert_eq!(
                (old.id, old.pinned, old.flagged, old.archived),
                (new.id, new.pinned, new.flagged, new.archived)
            );
            assert_ne!(old.latency_ms, new.latency_ms);
            assert_ne!(old.rpm, new.rpm);
            assert_ne!(old.error_bps, new.error_bps);
        }
        assert_ne!(before[1].status, rows[1].status);
        let mut replay = before;
        apply_live_batch_tick(&mut replay, 1);
        apply_live_batch_tick(&mut replay, 4);
        assert_eq!(rows, replay);
    }

    #[test]
    fn filters_recover_selected_ids() {
        let rows = initial_rows();
        let selected = BTreeSet::from(["svc-auth".to_owned(), "svc-ingest".to_owned()]);
        let ids = |domain: &str, status: &str, query: &str| {
            filter_rows(&rows, domain, status, query)
                .into_iter()
                .map(|i| rows[i].id)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids("data", "all", ""), ["svc-search", "svc-ingest"]);
        assert_eq!(ids("data", "degraded", "EU-west"), ["svc-ingest"]);
        assert_eq!(ids("all", "alert", "SVC-AU"), ["svc-auth"]);
        assert_eq!(ids("auth", "healthy", "CATIONS"), ["svc-notify"]);
        assert!(
            ids("checkout", "all", "")
                .iter()
                .all(|id| !selected.contains(*id))
        );
        let restored = ids("all", "all", "")
            .into_iter()
            .filter(|id| selected.contains(*id))
            .collect::<Vec<_>>();
        assert_eq!(restored, ["svc-auth", "svc-ingest"]);
    }

    #[test]
    fn active_summary_and_interval_values_are_reproducible() {
        let mut rows = initial_rows();
        assert_eq!(
            compute_summary(&rows),
            DashboardSummary {
                active_services: 6,
                total_rpm: 11250,
                mean_latency_ms: 99,
                error_budget_pct: 76,
            }
        );
        rows[0].archived = true;
        assert_eq!(compute_summary(&rows).total_rpm, 10050);
        assert_eq!(compute_summary(&[]).error_budget_pct, 0);
        let series = build_interval_series("data", 2);
        assert_eq!(series.len(), 6);
        assert_eq!(
            series[0],
            IntervalMetric {
                window: "−25 min",
                requests_k: 76,
                p95_ms: 101,
                budget_pct: 83,
            }
        );
        assert_eq!(
            series[5],
            IntervalMetric {
                window: "Now",
                requests_k: 46,
                p95_ms: 89,
                budget_pct: 95,
            }
        );
        assert_ne!(series, build_interval_series("all", 2));
        assert_ne!(series, build_interval_series("data", 3));
    }
}
