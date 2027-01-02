//! Standard dashboard with local service data and an inline bar chart.

use ariadyne_ui::blocks::dashboard::{
    DashboardLegendItem, DashboardShell, DashboardToolbar, IntervalMetric, MetricCard,
    MetricsViewMode, SwitchableMetricsPanel, build_interval_series,
};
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

/// Render domain-scoped metrics and a filterable operations table.
#[component]
pub(crate) fn DashboardWorkflow(cut_primary: ReadSignal<bool>) -> Element {
    let mut rows = use_signal(initial_rows);
    let mut tick = use_signal(|| 0u32);
    let mut domain_tab = use_signal(|| "all".to_owned());
    let mut status_filter = use_signal(|| "all".to_owned());
    let mut query = use_signal(String::new);
    let mut selected = use_signal(BulkSelection::empty);
    let mut action_status = use_signal(String::new);
    let filter_changed =
        use_callback(move |()| selected.with_mut(|s| *s = s.on_filter_change(true)));

    let domain = domain_tab();
    let services = rows.read();
    let visible = use_memo(move || {
        filter_rows(
            &rows.read(),
            &domain_tab.read(),
            &status_filter.read(),
            &query.read(),
        )
    });
    let scoped = use_memo(move || {
        let domain = domain_tab.read();
        rows.read()
            .iter()
            .copied()
            .filter(|row| *domain == "all" || row.domain.as_str() == *domain)
            .collect::<Vec<_>>()
    });
    let summary = use_memo(move || compute_summary(&scoped.read()));
    let summary_val = summary();
    let visible_items = use_memo(move || {
        let services = rows.read();
        visible
            .read()
            .iter()
            .map(|&i| BulkSelectableItem::new(services[i].id))
            .collect::<Vec<_>>()
    });
    let selection_summary = selected.read().summarize(&visible_items.read(), None);
    let selected_count = selection_summary.selected_count;
    let toggle_page = use_callback(move |()| {
        selected.with_mut(|s| *s = s.toggle_visible(&visible_items.peek(), None))
    });
    let bulk_action = use_callback(move |request: BulkActionRequest| {
        let matching = visible_items.peek();
        let mut services = rows.write();
        let catalog: Vec<_> = services
            .iter()
            .map(|row| BulkSelectableItem::new(row.id))
            .collect();
        let ids = request.selection.resolve_ids(&catalog, &matching);
        for row in services
            .iter_mut()
            .filter(|row| ids.iter().any(|id| id == row.id))
        {
            match request.action_id.as_str() {
                "flag" => row.flagged = true,
                "archive" => row.archived = true,
                _ => return,
            }
        }
        let verb = if request.action_id == "flag" {
            "Flagged"
        } else {
            "Archived"
        };
        action_status.set(format!("{verb} {} selected", ids.len()));
        selected.set(BulkSelection::empty());
    });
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
        DashboardShell {
            panel_id: "wf-domain-panel",
            panel_aria_label: format!("Service metrics for {domain}"),
            header: rsx! {
                div { class: "v-block-toolbar",
                    Tabs {
                        value: domain_tab, variant: TabsVariant::Lenses,
                        on_value_change: move |value| { filter_changed.call(()); domain_tab.set(value); },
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
                    div { class: "v-block-row",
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
            },
            metrics: rsx! {
                div { class: "v-block-metrics-grid", "data-testid": "dashboard-summary-cards",
                    for (label, value) in [
                        ("Active services", summary_val.active_services.to_string()),
                        ("Throughput", format!("{} RPM", summary_val.total_rpm)),
                        ("Mean p95 latency", format!("{} ms", summary_val.mean_latency_ms)),
                        ("Error budget", format!("{}%", summary_val.error_budget_pct)),
                    ] {
                        MetricCard { key: "{label}", label, value }
                    }
                }
            },
            MetricsPanel { domain_tab: domain_tab(), tick: tick() }
            Card { class: "v-block-card",
                CardTitle { "Service operations" }
                DashboardToolbar {
                    search_id: "wf-dashboard-search",
                    search_test_id: "dashboard-search",
                    search_aria_label: "Filter services",
                    search_placeholder: "Search service, ID, or region...",
                    search_value: query,
                    on_search_change: move |value| { filter_changed.call(()); query.set(value); },
                    leading: rsx! {
                        ButtonGroup {
                            aria_label: "Service status", value: Some(status_filter()),
                            on_value_change: move |value: Option<String>| {
                                filter_changed.call(());
                                status_filter.set(value.unwrap_or_else(|| "all".to_owned()));
                            },
                            ButtonGroupItem { value: "all", "All" }
                            for status in statuses {
                                ButtonGroupItem {
                                    key: "{status.as_str()}", value: status.as_str(), "{status.label()}"
                                }
                            }
                        }
                    },
                    trailing: rsx! {
                        Badge { "data-testid": "dashboard-selected-count", "{selected_count} selected" }
                    },
                }
                p { class: "v-block-status-line", role: "status", aria_live: "polite",
                    "data-testid": "dashboard-action-status", "{action_status}"
                }
                BulkActionBar {
                    id: "wf-dashboard-bulk-bar", label: "Service actions",
                    item_singular: "service", item_plural: "services", return_focus_id: "wf-dashboard-search",
                    visible_items, selection: selected, on_selection_change: move |next| selected.set(next),
                    actions: vec![BulkAction::new("flag", "Flag"), BulkAction::destructive("archive", "Archive")],
                    on_action: bulk_action,
                }
                TableContainer {
                    Table { appearance: Some(TableAppearance::Ledger), "data-testid": "dashboard-rows-table",
                        TableCaption { "Services in the selected domain and status" }
                        TableHeader {
                            TableRow {
                                TableHead {
                                    BulkSelectAllCheckbox {
                                        "data-testid": "dashboard-select-visible",
                                        label: "Select all visible services", summary: selection_summary,
                                        on_toggle: toggle_page,
                                    }
                                }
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
                            if visible.read().is_empty() {
                                TableRow { TableCell { colspan: "9", "No services match these filters." } }
                            }
                            for row in visible.read().iter().map(|&index| services[index]) {
                                ServiceTableRow { key: "{row.id}", row, rows, selected, action_status }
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
    let mut view_mode = use_signal(|| MetricsViewMode::Chart);
    let legend = use_hook(|| {
        [
            (ChartRole::Series1, "Requests"),
            (ChartRole::Series2, "P95 ms"),
            (ChartRole::Positive, "Budget"),
            (ChartRole::Negative, "Alert threshold"),
        ]
        .into_iter()
        .map(|(role, label)| DashboardLegendItem { role, label })
        .collect::<Vec<_>>()
    });
    let series = use_hook(|| {
        vec![
            ChartSeries::new("requests", "Requests (k)").with_role(ChartRole::Series1),
            ChartSeries::new("latency", "P95 ms").with_role(ChartRole::Series2),
            ChartSeries::new("budget", "Budget %").with_role(ChartRole::Positive),
        ]
    });
    let intervals = use_memo(use_reactive((&domain_tab, &tick), move |(cat, t)| {
        build_interval_series(&cat, t)
    }));
    let chart_data = use_memo(move || {
        intervals
            .read()
            .iter()
            .copied()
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
            .collect::<Vec<_>>()
    });
    let active_mode = view_mode();
    rsx! {
        SwitchableMetricsPanel {
            title: "Last 30 minutes",
            view_mode: Some(active_mode),
            on_view_mode_change: move |next: MetricsViewMode| view_mode.set(next),
            legend,
            chart_toggle_test_id: "dashboard-view-chart",
            table_toggle_test_id: "dashboard-view-table",
            chart_slot: rsx! {
                if active_mode == MetricsViewMode::Chart {
                    BarChart {
                        data: chart_data(),
                        series,
                        variant: BarChartVariant::Grouped,
                        caption: "Service metrics · {domain_tab} · Tick {tick}",
                        description: "Requests in thousands, p95 latency in milliseconds and remaining error budget in percent at five-minute intervals.",
                        show_table: false,
                    }
                }
            },
            table_slot: rsx! {
                if active_mode == MetricsViewMode::Table {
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
                                for metric in intervals.read().iter().copied() {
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
            },
        }
    }
}

/// Keep the trigger and checkbox mounted when the sample changes.
#[component]
fn ServiceTableRow(
    row: ServiceRow,
    rows: Signal<Vec<ServiceRow>>,
    mut selected: Signal<BulkSelection>,
    action_status: Signal<String>,
) -> Element {
    let is_selected = selected.read().contains(row.id, false);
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
                    checked: if is_selected { CheckboxState::Checked } else { CheckboxState::Unchecked },
                    on_checked_change: move |_| selected.with_mut(|s| *s = s.toggle_item(row.id, false, None)),
                }
            }
            TableCell {
                strong { "{row.name}" }
                div { class: "v-block-metric-label", "{row.id}" }
                if row.pinned { Badge { "Pinned" } }
                if row.flagged { Badge { variant: BadgeVariant::Yellow, "Flagged" } }
                if row.archived { Badge { "Archived" } }
            }
            TableCell { "{row.domain.label()}" }
            TableCell { "{row.region}" }
            TableCell { Badge { variant: tone, "{row.status.label()}" } }
            TableCell { numeric: true, class: "v-block-tabular", "{row.latency_ms} ms" }
            TableCell { numeric: true, class: "v-block-tabular", "{row.rpm}" }
            TableCell { numeric: true, class: "v-block-tabular", "{error}" }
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
    use ariadyne_ui::blocks::dashboard::IntervalMetric;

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
        let selected = BulkSelection::items(["svc-auth", "svc-ingest"]).on_filter_change(true);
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
                .all(|id| !selected.contains(id, false))
        );
        let restored = ids("all", "all", "")
            .into_iter()
            .filter(|id| selected.contains(id, false))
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
