//! Live documentation guides, interactive inline examples, and dynamic Rust/RSX snippets
//! for all 8 reusable `ariadyne_ui::blocks` modules (all `primitives`-only).

use super::{ComponentGuide, ExtraControl};
use crate::preview::PreviewConfig;
use ariadyne_ui::{
    blocks::{
        CapacityInspector, DashboardShell, DashboardToolbar, FormWizardShell, LoginAuthState,
        LoginBlock, LoginCredentials, MetricCard, MoneyCents, OrderLayoutShell, OrderTotalsCard,
        RecordSummary, RecordsWorkspace, ReviewRow, SavedViewPicker, VirtualListViewport,
        VirtualTableCell, VirtualTableHeaderCell, VirtualTableRow, VirtualTableShell, WizardStep,
        compute_order_totals, compute_virtual_window,
    },
    ui::{
        Button, ButtonSize, ChangeDirection, ChangeIndicator, Input, Label, NumericText,
        NumericTone,
    },
};
use dioxus::prelude::*;

static CAPACITY_EXTRAS: [ExtraControl; 1] = [ExtraControl {
    key: "appearance",
    label: "Allocation",
    options: &["available", "full", "over"],
}];

static CAPACITY_INSPECTOR_GUIDE: ComponentGuide = ComponentGuide {
    name: "capacity-inspector",
    description: "Explains current usage, remaining units, full allocations, and overage alongside metadata rows and optional edit controls.",
    variants: &[],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &CAPACITY_EXTRAS,
    usage: &[
        "Compose CapacityInspector inside the detail pane of RecordsWorkspace; pass whole units for used and limit.",
        "When used exceeds limit, the gauge saturates cleanly while the status text preserves the exact overage amount.",
    ],
    accessibility: &[
        "Exposes a named <section> region combining ReviewSummaryList metadata and a native Meter.",
        "Leaves form validation and submission controls in caller-owned children.",
    ],
    related: &["records-workspace", "meter", "saved-view-picker"],
    rust_exports: &["CapacityInspector", "ReviewRow"],
    artwork_shape: "pill-wave",
};

static DASHBOARD_BLOCK_GUIDE: ComponentGuide = ComponentGuide {
    name: "dashboard-block",
    description: "Composes a responsive dashboard shell, filter toolbar, KPI MetricCards, and a chart/table switchable metrics panel.",
    variants: &[],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Compiles strictly with the primitives feature so apps without charts or WebGL stay lean.",
        "Pass controlled search_value via Wave 10D Controlled<String> into DashboardToolbar while keeping data filtering in your app.",
    ],
    accessibility: &[
        "Uses semantic landmarks, labeled filter inputs, and tabular MetricCard values that adapt cleanly to compact density.",
        "Preserves open menus, focus, and drafts across live data ticks.",
    ],
    related: &["virtual-table", "records-workspace", "numeric-text"],
    rust_exports: &[
        "DashboardShell",
        "DashboardToolbar",
        "MetricCard",
        "SwitchableMetricsPanel",
        "MetricsViewMode",
        "IntervalMetric",
    ],
    artwork_shape: "daisy-12",
};

static FORM_WIZARD_GUIDE: ComponentGuide = ComponentGuide {
    name: "form-wizard",
    description: "Provides an accessible multi-step wizard shell with step progress, jump-to-field error summary, and review summary list.",
    variants: &[],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Hold form drafts in signals above FormWizardShell so navigating Back/Next or switching themes never loses input.",
        "Pair FormErrorSummary with field DOM IDs so clicking an error jumps focus directly to the invalid control.",
    ],
    accessibility: &[
        "StepIndicator announces the active step and overall percentage progress via native nav and Progress semantics.",
        "Increment focus_summary_tick on failed validation to move keyboard focus to the error summary alert.",
    ],
    related: &["login-block", "order-block", "progress"],
    rust_exports: &[
        "FormWizardShell",
        "StepIndicator",
        "FormErrorSummary",
        "ReviewSummaryList",
        "WizardStep",
        "FormFieldError",
        "ReviewRow",
    ],
    artwork_shape: "clover-soft",
};

static LOGIN_BLOCK_GUIDE: ComponentGuide = ComponentGuide {
    name: "login-block",
    description: "A native POST sign-in card with password visibility toggle, inline and summary validation, and pending/retry states.",
    variants: &[],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Pass auth_state and on_submit; LoginCredentials redacts passwords in Debug output and never writes credentials to browser storage.",
        "Uses method=\"post\" and guards pre-hydration submission until Wasm is ready.",
    ],
    accessibility: &[
        "Moves focus to the error summary on invalid submission and links each error item directly to its input ID.",
        "Preserves typed values, focus, and caret selection across SSR-to-browser hydration.",
    ],
    related: &["form-wizard", "field", "input"],
    rust_exports: &[
        "LoginBlock",
        "PasswordField",
        "LoginAuthState",
        "LoginCredentials",
        "LoginValidation",
        "validate_login_credentials",
    ],
    artwork_shape: "oval-4",
};

static ORDER_BLOCK_GUIDE: ComponentGuide = ComponentGuide {
    name: "order-block",
    description: "Combines a responsive two-column order layout, exact integer minor-unit totals, review card, and double-submit guard.",
    variants: &[],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Use MoneyCents and compute_order_totals (checked i128 arithmetic with half-away-from-zero basis-point tax) to avoid float rounding drift.",
        "Pair DraftMoneyInput with SubmitGuard so raw user text stays intact while committed totals stay exact.",
    ],
    accessibility: &[
        "Renders structured totals lists with tabular numerals and clear subtotal, tax, and total semantics.",
        "Supports keyboard-accessible review and edit-back flows without dropping drafts.",
    ],
    related: &["form-wizard", "numeric-text", "dashboard-block"],
    rust_exports: &[
        "OrderLayoutShell",
        "OrderTotalsCard",
        "OrderReviewCard",
        "DraftMoneyInput",
        "MoneyCents",
        "OrderTotals",
        "SubmitGuard",
        "compute_order_totals",
    ],
    artwork_shape: "rounded-cross",
};

static RECORDS_WORKSPACE_GUIDE: ComponentGuide = ComponentGuide {
    name: "records-workspace",
    description: "Pairs a searchable short record list with synchronized literal highlighting and a persistent detail inspector slot.",
    variants: &[],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Best for short collections where one tab stop per item is appropriate; use VirtualTableShell for thousands of rows.",
        "Set has_active_filters when upstream filters narrow the collection so empty states announce \"No matching records\" while keeping the inspector mounted.",
    ],
    accessibility: &[
        "Marks the current item explicitly and returns focus to search_id when clearing the query.",
        "Uses SearchHighlight with the same literal matcher used to filter records.",
    ],
    related: &["capacity-inspector", "applied-filters", "saved-view-picker"],
    rust_exports: &["RecordsWorkspace", "RecordSummary"],
    artwork_shape: "flower-8",
};

static SAVED_VIEW_PICKER_GUIDE: ComponentGuide = ComponentGuide {
    name: "saved-view-picker",
    description: "Pairs a controlled NativeSelect of named views with custom action slots while adopting pre-hydration choices safely.",
    variants: &[],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Pass a short catalog of RecordSummary items and selected_id; unknown, invalid, or None IDs resolve cleanly to Custom.",
        "Keep saved filter definitions in application state and compose Save, Replace, or Forget buttons as children.",
    ],
    accessibility: &[
        "Uses a native <select> paired with a visible label for familiar keyboard and mobile picker ergonomics.",
        "Preserves controlled selection across declined changes, native form resets, and SSR hydration.",
    ],
    related: &["applied-filters", "records-workspace", "native-select"],
    rust_exports: &["SavedViewPicker", "RecordSummary"],
    artwork_shape: "scallop-8",
};

static VIRTUAL_TABLE_GUIDE: ComponentGuide = ComponentGuide {
    name: "virtual-table",
    description: "Renders a morph-isolated virtualized grid viewport capable of streaming 10,000+ rows while materializing only the visible slice.",
    variants: &[],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Compute the active slice with compute_virtual_window and render only visible VirtualTableRow items inside VirtualListViewport.",
        "Marked [data-morph-isolate] so row recycling never triggers document-wide morph layout invalidation.",
    ],
    accessibility: &[
        "Emits ARIA grid roles, aria-rowcount, and 1-based aria-rowindex for screen readers across virtualized slices.",
        "Supports keyboard row navigation and adapts row heights automatically to standard or compact density.",
    ],
    related: &["numeric-text", "change-indicator", "dashboard-block"],
    rust_exports: &[
        "VirtualTableShell",
        "VirtualListViewport",
        "VirtualTableRow",
        "VirtualTableHeaderCell",
        "VirtualTableCell",
        "VirtualWindow",
        "compute_virtual_window",
    ],
    artwork_shape: "sun-16",
};

/// Looks up guide metadata for any reusable `ariadyne_ui::blocks` module.
pub(crate) fn guide(name: &str) -> Option<&'static ComponentGuide> {
    match name {
        "capacity-inspector" => Some(&CAPACITY_INSPECTOR_GUIDE),
        "dashboard-block" => Some(&DASHBOARD_BLOCK_GUIDE),
        "form-wizard" => Some(&FORM_WIZARD_GUIDE),
        "login-block" => Some(&LOGIN_BLOCK_GUIDE),
        "order-block" => Some(&ORDER_BLOCK_GUIDE),
        "records-workspace" => Some(&RECORDS_WORKSPACE_GUIDE),
        "saved-view-picker" => Some(&SAVED_VIEW_PICKER_GUIDE),
        "virtual-table" => Some(&VIRTUAL_TABLE_GUIDE),
        _ => None,
    }
}

/// Renders the interactive inline preview for a reusable block.
pub(crate) fn render(name: &str, config: &PreviewConfig, compact: bool) -> Element {
    match name {
        "capacity-inspector" => rsx! { CapacityInspectorDemo { state: config.appearance.clone() } },
        "dashboard-block" => rsx! { DashboardBlockDemo { compact } },
        "form-wizard" => rsx! { FormWizardDemo { compact } },
        "login-block" => rsx! { LoginBlockDemo {} },
        "order-block" => rsx! { OrderBlockDemo {} },
        "records-workspace" => rsx! { RecordsWorkspaceDemo { compact } },
        "saved-view-picker" => rsx! { SavedViewPickerDemo { compact } },
        "virtual-table" => rsx! { VirtualTableDemo { compact } },
        _ => rsx! { p { "No live example registered for {name}." } },
    }
}

/// Returns copyable Rust/RSX source reflecting `config`.
pub(crate) fn code(name: &str, config: &PreviewConfig) -> String {
    match name {
        "capacity-inspector" => {
            let used = match config.appearance.as_str() {
                "full" => 80,
                "over" => 96,
                _ => 54,
            };
            format!(
                r#"use ariadyne_ui::blocks::{{CapacityInspector, ReviewRow}};
use dioxus::prelude::*;

rsx! {{
    CapacityInspector {{
        title: "Platform Ops",
        label: "Storage",
        unit: "GB",
        used: {used}_u32,
        limit: 80_u32,
        details: vec![
            ReviewRow::new("Region", "Europe"),
            ReviewRow::new("Owner", "M. Rivera"),
        ],
    }}
}}"#
            )
        }
        "dashboard-block" => r#"use ariadyne_ui::blocks::{DashboardShell, DashboardToolbar, MetricCard};
use dioxus::prelude::*;

let mut query = use_signal(String::new);

rsx! {
    DashboardShell {
        header: Some(rsx! {
            DashboardToolbar {
                search_value: query,
                on_search_change: move |next| query.set(next),
                search_placeholder: "Filter workspaces…",
            }
        }),
        metrics: Some(rsx! {
            div { class: "v-block-metrics-grid",
                MetricCard { label: "Active teams", value: "24", detail: Some("All healthy".into()) }
                MetricCard { label: "P95 latency", value: "12.9 ms", detail: Some("Within budget".into()) }
            }
        }),
        p { "Main workspace content stays mounted across live metric updates." }
    }
}"#
        .to_string(),
        "form-wizard" => r#"use ariadyne_ui::blocks::{FormWizardShell, WizardStep};
use dioxus::prelude::*;

let mut step = use_signal(|| 0_usize);
let steps = vec![
    WizardStep::new("Workspace"),
    WizardStep::new("Limits"),
    WizardStep::new("Review"),
];

rsx! {
    FormWizardShell {
        steps,
        current_step: step(),
        on_back: move |()| step.set(step().saturating_sub(1)),
        on_next: move |()| step.set((step() + 1).min(2)),
        on_submit: move |()| {},
        p { "Step content with caller-owned drafts." }
    }
}"#
        .to_string(),
        "login-block" => r#"use ariadyne_ui::blocks::{LoginAuthState, LoginBlock, LoginCredentials};
use dioxus::prelude::*;

let mut auth = use_signal(LoginAuthState::default);

rsx! {
    LoginBlock {
        auth_state: auth,
        on_submit: move |creds: LoginCredentials| {
            auth.set(LoginAuthState::Authenticated { identifier: creds.identifier });
        },
        on_sign_out: Some(Callback::new(move |()| auth.set(LoginAuthState::Idle))),
    }
}"#
        .to_string(),
        "order-block" => r#"use ariadyne_ui::blocks::{
    MoneyCents, OrderLayoutShell, OrderTotalsCard, compute_order_totals,
};
use dioxus::prelude::*;

let totals = compute_order_totals([(2, MoneyCents(4900)), (1, MoneyCents(1900))], 825)
    .expect("valid order totals");

rsx! {
    OrderLayoutShell {
        summary: Some(rsx! {
            OrderTotalsCard {
                title: "Order summary",
                totals,
            }
        }),
        p { "2 × Pro seat ($49.00), 1 × Storage pack ($19.00)" }
    }
}"#
        .to_string(),
        "records-workspace" => r#"use ariadyne_ui::blocks::{RecordSummary, RecordsWorkspace};
use dioxus::prelude::*;

let records = use_signal(|| vec![
    RecordSummary::new("ops", "Platform Ops"),
    RecordSummary::new("design", "Design Systems"),
    RecordSummary::new("cafe", "Café Ops"),
]);
let mut query = use_signal(String::new);
let mut selected = use_signal(|| Some("ops".to_string()));

rsx! {
    RecordsWorkspace {
        title: "Teams",
        search_id: "teams-search",
        records,
        query,
        on_query_change: move |next| query.set(next),
        selected_id: selected,
        on_select: move |id| selected.set(Some(id)),
        p { "Selected team: ", {selected().unwrap_or_else(|| "None".into())} }
    }
}"#
        .to_string(),
        "saved-view-picker" => r#"use ariadyne_ui::blocks::{RecordSummary, SavedViewPicker};
use dioxus::prelude::*;

let views = use_signal(|| vec![
    RecordSummary::new("all", "All teams"),
    RecordSummary::new("at-capacity", "Operations at capacity"),
]);
let mut current = use_signal(|| Some("all".to_string()));

rsx! {
    SavedViewPicker {
        select_id: "team-view-select",
        label: "Saved view",
        views,
        selected_id: current,
        on_select: move |id| current.set(Some(id)),
    }
}"#
        .to_string(),
        "virtual-table" => r#"use ariadyne_ui::blocks::{
    VirtualListViewport, VirtualTableCell, VirtualTableHeaderCell, VirtualTableRow,
    VirtualTableShell, compute_virtual_window,
};
use dioxus::prelude::*;

let total_rows = 10_000;
let mut scroll_top = use_signal(|| 0.0_f64);
let window = compute_virtual_window(total_rows, 44, scroll_top(), 240.0, 4);

rsx! {
    VirtualTableShell {
        VirtualListViewport {
            total_rows,
            window,
            viewport_height_px: 240,
            on_scroll_top_change: move |top| scroll_top.set(top),
            header: Some(rsx! {
                VirtualTableHeaderCell { "Instrument" }
                VirtualTableHeaderCell { numeric: true, "Last" }
            }),
            for idx in window.start..window.end {
                VirtualTableRow { key: "{idx}", row_index: idx,
                    VirtualTableCell { "SYM-{idx:04}" }
                    VirtualTableCell { numeric: true, "142.50" }
                }
            }
        }
    }
}"#
        .to_string(),
        _ => String::new(),
    }
}

#[component]
fn CapacityInspectorDemo(state: String) -> Element {
    let used = match state.as_str() {
        "full" => 80_u32,
        "over" => 96_u32,
        _ => 54_u32,
    };
    rsx! {
        div { style: "width:min(100%,26rem)",
            CapacityInspector {
                title: "Platform Ops",
                label: "Storage",
                unit: "GB",
                used,
                limit: 80_u32,
                details: vec![
                    ReviewRow::new("Region", "Europe"),
                    ReviewRow::new("Owner", "M. Rivera"),
                ],
            }
        }
    }
}

#[component]
fn DashboardBlockDemo(compact: bool) -> Element {
    let mut query = use_signal(String::new);
    rsx! {
        div { style: "width:min(100%,34rem)",
            DashboardShell {
                header: Some(rsx! {
                    DashboardToolbar {
                        search_value: query,
                        on_search_change: move |next| query.set(next),
                        search_placeholder: "Filter workspaces…",
                    }
                }),
                metrics: Some(rsx! {
                    div { class: "v-block-metrics-grid",
                        MetricCard { label: "Active teams", value: "24", detail: Some("All healthy".into()) }
                        MetricCard { label: "P95 latency", value: "12.9 ms", detail: Some("Within budget".into()) }
                    }
                }),
                if !compact {
                    p { style: "font-size:var(--fs-meta);color:var(--v-text-2)",
                        if query().is_empty() {
                            "Showing all 24 workspaces."
                        } else {
                            "Filtering workspaces by \"{query}\"."
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn FormWizardDemo(compact: bool) -> Element {
    let mut step = use_signal(|| 0_usize);
    let mut completed = use_signal(|| false);
    let mut workspace = use_signal(|| "Atlas Ops".to_string());
    let steps = vec![
        WizardStep::new("Workspace"),
        WizardStep::new("Quota"),
        WizardStep::new("Review"),
    ];
    rsx! {
        div { style: "width:min(100%,32rem)",
            FormWizardShell {
                steps,
                current_step: step(),
                completed: completed(),
                on_back: move |()| step.set(step().saturating_sub(1)),
                on_next: move |()| step.set((step() + 1).min(2)),
                on_submit: move |()| completed.set(true),
                if completed() {
                    div { style: "display:flex;align-items:center;justify-content:space-between;gap:var(--s-3)",
                        p { "Workspace \"{workspace}\" ready." }
                        Button {
                            size: ButtonSize::Sm,
                            onclick: move |_| {
                                completed.set(false);
                                step.set(0);
                            },
                            "Start over"
                        }
                    }
                } else if step() == 0 {
                    div { style: "display:grid;gap:var(--s-2)",
                        Label { r#for: "docs-wizard-name", "Workspace name" }
                        Input {
                            id: "docs-wizard-name",
                            value: workspace,
                            oninput: move |e: FormEvent| workspace.set(e.value()),
                        }
                    }
                } else if step() == 1 {
                    p { "Default allocation: 80 GB · Compact ledger layout." }
                } else {
                    p {
                        if compact {
                            "Ready to create \"{workspace}\"."
                        } else {
                            "Review: \"{workspace}\" with 80 GB allocation."
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn LoginBlockDemo() -> Element {
    let mut auth = use_signal(LoginAuthState::default);
    let submit = use_callback(move |credentials: LoginCredentials| {
        auth.set(LoginAuthState::Authenticated {
            identifier: credentials.identifier,
        });
    });
    let reset = use_callback(move |()| auth.set(LoginAuthState::Idle));
    rsx! {
        div { style: "width:min(100%,26rem)",
            LoginBlock {
                auth_state: auth,
                on_submit: submit,
                on_retry: Some(reset),
                on_sign_out: Some(reset),
                identifier_id: "docs-login-email",
                password_id: "docs-login-password",
                error_summary_id: "docs-login-errors",
            }
        }
    }
}

#[component]
fn OrderBlockDemo() -> Element {
    let totals = compute_order_totals([(2, MoneyCents(4900)), (1, MoneyCents(1900))], 825)
        .unwrap_or(ariadyne_ui::blocks::OrderTotals {
            subtotal: MoneyCents(11700),
            tax: MoneyCents(965),
            total: MoneyCents(12665),
        });
    rsx! {
        div { style: "width:min(100%,34rem)",
            OrderLayoutShell {
                summary: Some(rsx! {
                    OrderTotalsCard {
                        title: "Order summary",
                        totals,
                    }
                }),
                div { style: "display:grid;gap:var(--s-2);align-content:start",
                    p { "2 × Pro seat · $49.00" }
                    p { "1 × Storage pack · $19.00" }
                    p { style: "font-size:var(--fs-meta);color:var(--v-text-2)",
                        "Tax calculated with exact integer basis points (8.25%)."
                    }
                }
            }
        }
    }
}

#[component]
fn RecordsWorkspaceDemo(compact: bool) -> Element {
    let records = use_signal(|| {
        vec![
            RecordSummary::new("ops", "Platform Ops"),
            RecordSummary::new("design", "Design Systems"),
            RecordSummary::new("cafe", "Café Ops"),
        ]
    });
    let mut query = use_signal(String::new);
    let mut selected = use_signal(|| Some("ops".to_string()));
    let selected_label = records
        .read()
        .iter()
        .find(|r| Some(&r.id) == selected().as_ref())
        .map_or_else(|| "None".to_string(), |r| r.label.clone());
    rsx! {
        div { style: "width:min(100%,38rem)",
            RecordsWorkspace {
                title: "Teams",
                search_id: if compact { "docs-records-search-compact" } else { "docs-records-search" },
                records,
                query,
                on_query_change: move |next| query.set(next),
                selected_id: selected,
                on_select: move |id| selected.set(Some(id)),
                p { "Inspecting: {selected_label}" }
            }
        }
    }
}

#[component]
fn SavedViewPickerDemo(compact: bool) -> Element {
    let views = use_signal(|| {
        vec![
            RecordSummary::new("all", "All teams"),
            RecordSummary::new("at-capacity", "Operations at capacity"),
        ]
    });
    let mut current = use_signal(|| Some("all".to_string()));
    rsx! {
        div { style: "display:grid;gap:var(--s-3);width:min(100%,26rem)",
            SavedViewPicker {
                select_id: if compact { "docs-saved-view-compact" } else { "docs-saved-view" },
                label: "Team view",
                views,
                selected_id: current,
                on_select: move |id| current.set(Some(id)),
                if !compact {
                    Button {
                        size: ButtonSize::Sm,
                        onclick: move |_| current.set(None),
                        "Custom"
                    }
                }
            }
        }
    }
}

#[component]
fn VirtualTableDemo(compact: bool) -> Element {
    let total_rows = 10_000_usize;
    let mut scroll_top = use_signal(|| 0.0_f64);
    let mut active = use_signal(|| Some(0_usize));
    let height = if compact { 180_u32 } else { 220_u32 };
    let window = compute_virtual_window(total_rows, 44, scroll_top(), f64::from(height), 3);
    let first_row = window.start + 1;
    let last_row = window.end;
    rsx! {
        div { style: "width:min(100%,34rem)",
            VirtualTableShell {
                status: Some(rsx! {
                    p { style: "font-size:var(--fs-meta);color:var(--v-text-2)",
                        "Showing rows {first_row}–{last_row} of {total_rows}"
                    }
                }),
                VirtualListViewport {
                    total_rows,
                    window,
                    viewport_height_px: height,
                    active_index: active(),
                    on_active_index_change: move |idx| active.set(Some(idx)),
                    on_scroll_top_change: move |top| scroll_top.set(top),
                    header: Some(rsx! {
                        VirtualTableHeaderCell { "Instrument" }
                        VirtualTableHeaderCell { numeric: true, "Last" }
                        VirtualTableHeaderCell { numeric: true, "Change" }
                    }),
                    for idx in window.start..window.end {
                        {
                            let up = idx % 3 != 1;
                            let price = format!("{:.2}", 100.0 + (idx % 250) as f64 * 0.45);
                            let delta = if up { "1.25%" } else { "0.60%" };
                            rsx! {
                                VirtualTableRow {
                                    key: "{idx}",
                                    row_index: idx,
                                    active: active() == Some(idx),
                                    onclick: move |_| active.set(Some(idx)),
                                    VirtualTableCell { "ARD-{idx:04}" }
                                    VirtualTableCell { numeric: true,
                                        NumericText { tone: NumericTone::Default, "{price}" }
                                    }
                                    VirtualTableCell { numeric: true,
                                        ChangeIndicator {
                                            direction: if up { ChangeDirection::Up } else { ChangeDirection::Down },
                                            value: delta,
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
