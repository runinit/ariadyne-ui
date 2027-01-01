//! Live documentation guide, 1,000×16 interactive showcase, and standalone RSX snippets
//! for `EditableDataGrid`.

use super::ComponentGuide;
use crate::preview::PreviewConfig;
use ariadyne_ui::ui::{
    EditableDataGrid, GridColumn, GridCommitDecision, GridContextualAction,
    GridContextualActionEvent, GridEditCommitRequest, GridPin, GridRow, GridSelectionRect,
    GridSort, GridViewportMetrics, apply_fill_down, compute_column_layout, format_selection_tsv,
    row_index_by_id, sort_grid_rows,
};
use dioxus::prelude::*;
use std::collections::BTreeMap;

static EDITABLE_GRID_GUIDE: ComponentGuide = ComponentGuide {
    name: "editable-grid",
    description: "Dual-axis virtualized editable data grid with sticky pinned columns, keyboard and pointer range selection, deterministic sorting, contextual actions, and validated inline commits.",
    variants: &["default", "compact", "readonly"],
    sizes: &[],
    configurable_radius: false,
    extra_controls: &[],
    usage: &[
        "Keep row records owned by your application: EditableDataGrid emits GridEditCommitRequest through on_commit and never mutates the rows signal directly.",
        "Return GridCommitDecision::Reject(message) (or resolve an async commit_feedback with accepted: false) to keep the inline editor open with the user's draft intact and announce the error via role=\"alert\".",
        "Pin leading or trailing summary columns with GridPin::Left and GridPin::Right while scrollable middle columns remain horizontally virtualized.",
        "Use the Extend selection toggle button for non-drag keyboard range selection alongside Shift+Arrow and pointer drag selection.",
    ],
    accessibility: &[
        "Renders role=\"grid\" with aria-rowcount, aria-colcount, aria-multiselectable=\"true\", role=\"columnheader\" with aria-sort, and role=\"gridcell\" with aria-selected and aria-readonly.",
        "Arrow keys, Home/End, Ctrl/Cmd+Home/End, and PageUp/PageDown navigate and auto-scroll cells into view; F2, Enter, double-click, or typing opens inline editing, and Escape cancels without mutating data.",
        "Rejected edits expose aria-invalid=\"true\" linked via aria-describedby to the role=\"alert\" error banner.",
    ],
    related: &["data-table", "table", "pagination", "toolbar"],
    rust_exports: &[
        "EditableDataGrid",
        "GridColumn",
        "GridPin",
        "GridRow",
        "GridCellId",
        "GridSort",
        "GridSortDirection",
        "GridEditCommitRequest",
        "GridCommitDecision",
        "GridCommitFeedback",
        "GridContextualAction",
        "GridContextualActionEvent",
        "GridViewportMetrics",
        "apply_fill_down",
        "format_selection_tsv",
        "resolve_selection_rect",
        "compute_column_layout",
        "sort_grid_rows",
    ],
    artwork_shape: "table-grid",
};

/// Looks up guide metadata for `"editable-grid"`.
pub(crate) fn guide(name: &str) -> Option<&'static ComponentGuide> {
    (name == "editable-grid").then_some(&EDITABLE_GRID_GUIDE)
}

/// Renders the interactive inline preview for `"editable-grid"`.
pub(crate) fn render(name: &str, config: &PreviewConfig, compact: bool) -> Element {
    if name == "editable-grid" {
        rsx! { EditableGridDemo { variant: config.variant.clone(), compact } }
    } else {
        rsx! { p { "No live example registered for {name}." } }
    }
}

/// Returns standalone copyable RSX source for the active editable-grid guide variant.
pub(crate) fn code(_name: &str, config: &PreviewConfig) -> String {
    let readonly_line = if config.variant == "readonly" {
        "\n        readonly: true,"
    } else {
        ""
    };
    let row_height_line = if config.variant == "compact" {
        "\n        row_height_px: 34,"
    } else {
        ""
    };
    format!(
        r#"use ariadyne_ui::ui::{{
    EditableDataGrid, GridColumn, GridCommitDecision, GridContextualAction,
    GridEditCommitRequest, GridPin, GridRow,
}};
use dioxus::prelude::*;
use std::collections::BTreeMap;

#[component]
pub fn InventoryGrid() -> Element {{
    let columns = use_signal(|| vec![
        GridColumn::new("sku", "SKU").width_px(112).pin(GridPin::Left).sortable(true),
        GridColumn::new("name", "Item").width_px(180).pin(GridPin::Left).editable(true).sortable(true),
        GridColumn::new("qty", "Qty").width_px(96).numeric(true).editable(true).sortable(true),
        GridColumn::new("unit_price", "Unit Price").width_px(116).numeric(true).editable(true).sortable(true),
        GridColumn::new("total", "Total").width_px(124).pin(GridPin::Right).numeric(true).sortable(true),
    ]);
    let mut rows = use_signal(|| vec![
        GridRow::new("row-0000", BTreeMap::from([
            ("sku".into(), "SKU-0000".into()),
            ("name".into(), "Sensor Module 0".into()),
            ("qty".into(), "12".into()),
            ("unit_price".into(), "24.50".into()),
            ("total".into(), "294.00".into()),
        ])),
    ]);
    let actions = vec![
        GridContextualAction::new("copy-tsv", "Copy TSV"),
        GridContextualAction::new("fill-down", "Fill down"),
    ];
    let on_commit = use_callback(move |req: GridEditCommitRequest| {{
        if req.col_id == "qty" {{
            let Ok(qty) = req.next_value.trim().parse::<i64>() else {{
                return GridCommitDecision::Reject("Quantity must be a non-negative integer".into());
            }};
            if qty < 0 {{
                return GridCommitDecision::Reject("Quantity must be a non-negative integer".into());
            }}
        }}
        if let Some(row) = rows.write().iter_mut().find(|r| r.id == req.row_id) {{
            row.cells.insert(req.col_id, req.next_value);
        }}
        GridCommitDecision::Accept
    }});
    rsx! {{
        EditableDataGrid {{
            columns,
            rows,
            contextual_actions: actions,
            on_commit,
            aria_label: "Inventory ledger",{readonly_line}{row_height_line}
        }}
    }}
}}"#
    )
}

fn demo_columns() -> Vec<GridColumn> {
    vec![
        GridColumn::new("sku", "SKU")
            .width_px(112)
            .pin(GridPin::Left)
            .sortable(true),
        GridColumn::new("name", "Item")
            .width_px(180)
            .pin(GridPin::Left)
            .editable(true)
            .sortable(true),
        GridColumn::new("category", "Category")
            .width_px(128)
            .editable(true)
            .sortable(true),
        GridColumn::new("warehouse", "Warehouse")
            .width_px(120)
            .editable(true)
            .sortable(true),
        GridColumn::new("qty", "Qty")
            .width_px(96)
            .numeric(true)
            .editable(true)
            .sortable(true),
        GridColumn::new("unit_price", "Unit Price")
            .width_px(116)
            .numeric(true)
            .editable(true)
            .sortable(true),
        GridColumn::new("reorder_pt", "Reorder Pt")
            .width_px(110)
            .numeric(true)
            .editable(true)
            .sortable(true),
        GridColumn::new("lead_days", "Lead Days")
            .width_px(104)
            .numeric(true)
            .editable(true)
            .sortable(true),
        GridColumn::new("status", "Status")
            .width_px(116)
            .editable(true)
            .sortable(true),
        GridColumn::new("supplier", "Supplier")
            .width_px(148)
            .editable(true)
            .sortable(true),
        GridColumn::new("lot", "Lot")
            .width_px(116)
            .editable(true)
            .sortable(true),
        GridColumn::new("bin", "Bin")
            .width_px(92)
            .editable(true)
            .sortable(true),
        GridColumn::new("updated", "Updated")
            .width_px(120)
            .editable(true)
            .sortable(true),
        GridColumn::new("notes", "Notes")
            .width_px(180)
            .editable(true)
            .sortable(true)
            .placeholder("Add note"),
        GridColumn::new("total", "Total")
            .width_px(124)
            .pin(GridPin::Right)
            .numeric(true)
            .sortable(true),
        GridColumn::new("owner", "Owner")
            .width_px(124)
            .pin(GridPin::Right)
            .editable(true)
            .sortable(true),
    ]
}

fn recompute_row_total(row: &mut GridRow) {
    let qty = row
        .cell("qty")
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .unwrap_or(0.0);
    let price = row
        .cell("unit_price")
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .unwrap_or(0.0);
    row.cells
        .insert("total".to_string(), format!("{:.2}", qty * price));
}

fn demo_rows(count: usize) -> Vec<GridRow> {
    const CATEGORIES: [&str; 5] = ["Optics", "Sensors", "Relays", "Enclosures", "Fasteners"];
    const WAREHOUSES: [&str; 4] = ["BER-01", "MUC-02", "HAM-03", "FRA-04"];
    const STATUSES: [&str; 4] = ["Active", "Low", "Hold", "Ordered"];
    const SUPPLIERS: [&str; 4] = ["NordWerk", "AlpenTech", "RheinParts", "KuesteLab"];
    const OWNERS: [&str; 4] = ["A. Weber", "M. Lind", "S. Kaya", "T. Novak"];

    (0..count)
        .map(|i| {
            let qty = ((i * 7) % 140) + 1;
            let unit_price = 8.0 + ((i * 13) % 90) as f64 + ((i % 4) as f64 * 0.25);
            let mut cells = BTreeMap::new();
            cells.insert("sku".to_string(), format!("SKU-{i:04}"));
            cells.insert("name".to_string(), format!("Module {i:04}"));
            cells.insert(
                "category".to_string(),
                CATEGORIES[i % CATEGORIES.len()].to_string(),
            );
            cells.insert(
                "warehouse".to_string(),
                WAREHOUSES[i % WAREHOUSES.len()].to_string(),
            );
            cells.insert("qty".to_string(), qty.to_string());
            cells.insert("unit_price".to_string(), format!("{unit_price:.2}"));
            cells.insert("reorder_pt".to_string(), (10 + (i % 25)).to_string());
            cells.insert("lead_days".to_string(), (2 + (i % 14)).to_string());
            cells.insert(
                "status".to_string(),
                STATUSES[i % STATUSES.len()].to_string(),
            );
            cells.insert(
                "supplier".to_string(),
                SUPPLIERS[i % SUPPLIERS.len()].to_string(),
            );
            cells.insert("lot".to_string(), format!("LOT-{}", 1000 + (i % 500)));
            cells.insert(
                "bin".to_string(),
                format!("{}-{}", (b'A' + (i % 6) as u8) as char, 1 + (i % 20)),
            );
            cells.insert(
                "updated".to_string(),
                format!("2026-11-{:02}", 1 + (i % 28)),
            );
            cells.insert("notes".to_string(), String::new());
            cells.insert(
                "total".to_string(),
                format!("{:.2}", qty as f64 * unit_price),
            );
            cells.insert("owner".to_string(), OWNERS[i % OWNERS.len()].to_string());
            GridRow::new(format!("row-{i:04}"), cells)
        })
        .collect()
}

fn selection_bounds_from_event(
    event: &GridContextualActionEvent,
    sorted: &[GridRow],
    layout: &ariadyne_ui::ui::GridColumnLayout,
) -> Option<GridSelectionRect> {
    let mut row_min = usize::MAX;
    let mut row_max = 0_usize;
    let mut col_min = usize::MAX;
    let mut col_max = 0_usize;
    let mut found = false;
    for cell in &event.selection {
        if let (Some(r), Some(c)) = (
            row_index_by_id(sorted, &cell.row_id),
            layout.col_index_by_id(&cell.col_id),
        ) {
            row_min = row_min.min(r);
            row_max = row_max.max(r);
            col_min = col_min.min(c);
            col_max = col_max.max(c);
            found = true;
        }
    }
    found.then_some(GridSelectionRect {
        row_start: row_min,
        row_end: row_max,
        col_start: col_min,
        col_end: col_max,
    })
}

#[component]
fn EditableGridDemo(variant: String, compact: bool) -> Element {
    let row_total = if compact { 40 } else { 1_000 };
    let columns = use_signal(demo_columns);
    let mut rows = use_signal(move || demo_rows(row_total));
    let mut sort = use_signal(|| None::<GridSort>);
    let mut metrics = use_signal(move || GridViewportMetrics {
        total_rows: row_total,
        rendered_rows: 0,
        total_cols: 16,
        rendered_cols: 0,
        rendered_cells: 0,
    });
    let mut last_commit = use_signal(|| "No commits yet".to_string());
    let mut last_action = use_signal(|| "No actions yet".to_string());
    let mut last_focus_row = use_signal(|| "row-0000".to_string());
    let mut scroll_nonce = use_signal(|| 0_u64);
    let mut scroll_to_row_id = use_signal(|| None::<(u64, String)>);

    let readonly = variant == "readonly";
    let row_height_px = (variant == "compact").then_some(34);
    let viewport_height_px = if compact { 280 } else { 420 };

    let actions = vec![
        GridContextualAction::new("copy-tsv", "Copy TSV"),
        GridContextualAction::new("fill-down", "Fill down"),
        GridContextualAction::new("mark-review", "Mark review"),
    ];

    let on_commit = use_callback(move |req: GridEditCommitRequest| {
        if req.col_id == "qty" {
            let valid = req
                .next_value
                .trim()
                .parse::<i64>()
                .ok()
                .is_some_and(|v| v >= 0);
            if !valid {
                let msg = "Quantity must be a non-negative integer".to_string();
                last_commit.set(format!("Rejected {}.{}: {msg}", req.row_id, req.col_id));
                return GridCommitDecision::Reject(msg);
            }
        }
        if req.col_id == "unit_price" {
            let valid = req
                .next_value
                .trim()
                .parse::<f64>()
                .ok()
                .is_some_and(|v| v.is_finite() && v >= 0.0);
            if !valid {
                let msg = "Unit price must be a non-negative number".to_string();
                last_commit.set(format!("Rejected {}.{}: {msg}", req.row_id, req.col_id));
                return GridCommitDecision::Reject(msg);
            }
        }
        {
            let mut rows_write = rows.write();
            if let Some(row) = rows_write.iter_mut().find(|r| r.id == req.row_id) {
                row.cells.insert(req.col_id.clone(), req.next_value.clone());
                if req.col_id == "qty" || req.col_id == "unit_price" {
                    recompute_row_total(row);
                }
            }
        }
        last_focus_row.set(req.row_id.clone());
        last_commit.set(format!(
            "Committed {}.{} = {}",
            req.row_id, req.col_id, req.next_value
        ));
        GridCommitDecision::Accept
    });

    let on_action = use_callback(move |event: GridContextualActionEvent| {
        if let Some(focused) = &event.focused_cell {
            last_focus_row.set(focused.row_id.clone());
        }
        let cols_ref = columns.peek();
        let layout = compute_column_layout(&cols_ref);
        let sort_ref = sort.peek().clone();
        match event.action_id.as_str() {
            "copy-tsv" => {
                let rows_ref = rows.peek();
                let sorted = sort_grid_rows(&rows_ref, &cols_ref, sort_ref.as_ref());
                drop(rows_ref);
                drop(cols_ref);
                let text = selection_bounds_from_event(&event, &sorted, &layout)
                    .map(|rect| format_selection_tsv(rect, &sorted, &layout))
                    .unwrap_or_default();
                let preview: String = text.chars().take(60).collect();
                last_action.set(format!("copy-tsv ({} chars): {preview}", text.len()));
            }
            "fill-down" => {
                let mut rows_write = rows.write();
                let mut sorted = sort_grid_rows(&rows_write, &cols_ref, sort_ref.as_ref());
                let Some(rect) = selection_bounds_from_event(&event, &sorted, &layout) else {
                    last_action.set("fill-down: select at least 2 rows".to_string());
                    return;
                };
                let changed = apply_fill_down(&mut sorted, rect, &layout);
                let mut updated = BTreeMap::new();
                let start = rect.row_start.saturating_add(1);
                let end = rect.row_end.min(sorted.len().saturating_sub(1));
                if start <= end {
                    for row in &mut sorted[start..=end] {
                        recompute_row_total(row);
                        updated.insert(row.id.clone(), row.cells.clone());
                    }
                }
                for row in rows_write.iter_mut() {
                    if let Some(next_cells) = updated.remove(&row.id) {
                        row.cells = next_cells;
                    }
                }
                last_action.set(format!("fill-down: updated {changed} cells"));
            }
            "mark-review" => {
                let mut count = 0_usize;
                let mut rows_write = rows.write();
                for row in rows_write.iter_mut() {
                    if event.selected_row_ids.iter().any(|id| id == &row.id) {
                        row.cells.insert("status".to_string(), "Review".to_string());
                        count = count.saturating_add(1);
                    }
                }
                last_action.set(format!("mark-review: flagged {count} rows"));
            }
            other => {
                last_action.set(format!("{other}: {} selected", event.selection.len()));
            }
        }
    });

    let scroll_to_index = use_callback(move |target_idx: usize| {
        let rows_ref = rows.peek();
        let cols_ref = columns.peek();
        let sort_ref = sort.peek().clone();
        let sorted = sort_grid_rows(&rows_ref, &cols_ref, sort_ref.as_ref());
        let Some(row) = sorted
            .get(target_idx.min(sorted.len().saturating_sub(1)))
            .cloned()
        else {
            return;
        };
        drop(rows_ref);
        drop(cols_ref);
        let nonce = scroll_nonce.peek().wrapping_add(1);
        scroll_nonce.set(nonce);
        scroll_to_row_id.set(Some((nonce, row.id)));
    });

    let jump_to_focus = use_callback(move |()| {
        let target_id = last_focus_row.peek().clone();
        let nonce = scroll_nonce.peek().wrapping_add(1);
        scroll_nonce.set(nonce);
        scroll_to_row_id.set(Some((nonce, target_id)));
    });

    let m = metrics();
    let mid_row = row_total / 2;

    rsx! {
        div {
            "data-testid": "editable-grid-showcase",
            style: "display:grid;gap:var(--s-3);width:100%;min-width:0;",
            if !compact {
                div {
                    style: "display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:var(--s-2);",
                    span {
                        "data-testid": "grid-metrics-hud",
                        style: "font-size:var(--fs-meta);color:var(--v-text-2);font-variant-numeric:tabular-nums;",
                        "Rows {m.rendered_rows}/{m.total_rows} \u{00b7} Cols {m.rendered_cols}/{m.total_cols} \u{00b7} Cells {m.rendered_cells}"
                    }
                    div {
                        style: "display:flex;flex-wrap:wrap;gap:var(--s-2);",
                        button {
                            r#type: "button",
                            class: "v-btn -secondary -sm",
                            "data-testid": "grid-scroll-mid",
                            onclick: move |_| scroll_to_index.call(mid_row),
                            "Scroll row {mid_row}"
                        }
                        button {
                            r#type: "button",
                            class: "v-btn -secondary -sm",
                            "data-testid": "grid-scroll-top",
                            onclick: move |_| scroll_to_index.call(0),
                            "Scroll top"
                        }
                        button {
                            r#type: "button",
                            class: "v-btn -secondary -sm",
                            "data-testid": "grid-jump-focus",
                            onclick: move |_| jump_to_focus.call(()),
                            "Jump to focused"
                        }
                    }
                }
            }
            EditableDataGrid {
                columns,
                rows,
                sort,
                on_sort_change: move |next| sort.set(next),
                on_commit,
                contextual_actions: actions,
                on_contextual_action: on_action,
                on_metrics_change: move |next| metrics.set(next),
                row_height_px,
                viewport_height_px,
                readonly,
                scroll_to_row_id,
                aria_label: "Editable inventory ledger",
            }
            if !compact {
                div {
                    style: "display:grid;gap:var(--s-1);font-size:var(--fs-meta);color:var(--v-text-2);",
                    span {
                        "data-testid": "grid-last-commit",
                        "Last commit: {last_commit()}"
                    }
                    span {
                        "data-testid": "grid-last-action",
                        "Last action: {last_action()}"
                    }
                }
            }
        }
    }
}
