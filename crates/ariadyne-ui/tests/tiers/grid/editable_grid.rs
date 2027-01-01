//! Server-rendered markup contract for `EditableDataGrid`.

use crate::common::*;
use ariadyne_ui::{Controlled, ui::*};
use dioxus::prelude::*;
use std::collections::BTreeMap;

fn sample_columns() -> Vec<GridColumn> {
    let mut cols = vec![
        GridColumn::new("sku", "SKU")
            .width_px(112)
            .pin(GridPin::Left)
            .sortable(true),
        GridColumn::new("name", "Item")
            .width_px(180)
            .pin(GridPin::Left)
            .editable(true)
            .sortable(true),
    ];
    for idx in 0..12 {
        let col = if idx == 0 {
            GridColumn::new("qty", "Qty")
                .width_px(96)
                .numeric(true)
                .editable(true)
                .sortable(true)
        } else {
            GridColumn::new(format!("c{idx:02}"), format!("Col {idx:02}"))
                .width_px(120)
                .editable(true)
                .sortable(true)
        };
        cols.push(col);
    }
    cols.push(
        GridColumn::new("total", "Total")
            .width_px(124)
            .pin(GridPin::Right)
            .numeric(true)
            .sortable(true),
    );
    cols.push(
        GridColumn::new("owner", "Owner")
            .width_px(124)
            .pin(GridPin::Right)
            .editable(true)
            .sortable(true),
    );
    cols
}

fn sample_rows(count: usize) -> Vec<GridRow> {
    (0..count)
        .map(|i| {
            let mut cells = BTreeMap::new();
            cells.insert("sku".to_string(), format!("SKU-{i:04}"));
            cells.insert("name".to_string(), format!("Widget {i}"));
            cells.insert("qty".to_string(), ((i * 7) % 100).to_string());
            for idx in 1..12 {
                cells.insert(format!("c{idx:02}"), format!("v-{i}-{idx}"));
            }
            cells.insert("total".to_string(), format!("{:.2}", (i + 1) as f64 * 12.5));
            cells.insert("owner".to_string(), format!("Team {}", i % 4));
            GridRow::new(format!("row-{i:04}"), cells)
        })
        .collect()
}

fn extract_attr(fragment: &str, name: &str) -> Option<String> {
    let needle = format!(r#"{name}=""#);
    let start = fragment.find(&needle)? + needle.len();
    let rest = &fragment[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

#[test]
fn editable_grid_renders_roles_aria_counts_and_quoted_bool_attrs() {
    let html = render(|| {
        let cols = use_signal(sample_columns);
        let rows = use_signal(|| sample_rows(1_000));
        rsx! {
            EditableDataGrid {
                columns: cols,
                rows,
                aria_label: "Inventory grid",
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-slot="editable-grid""#,
            r#"data-slot="editable-grid-context-bar""#,
            r#"data-slot="editable-grid-selection-summary""#,
            r#"data-slot="editable-grid-extend-toggle""#,
            r#"aria-pressed="false""#,
            r#"data-slot="editable-grid-edit-trigger""#,
            r#"data-slot="editable-grid-viewport""#,
            r#"data-morph-isolate="""#,
            r#"role="grid""#,
            r#"aria-label="Inventory grid""#,
            r#"aria-rowcount="1001""#,
            r#"aria-colcount="16""#,
            r#"aria-multiselectable="true""#,
            r#"data-slot="editable-grid-header""#,
            r#"role="row""#,
            r#"aria-rowindex="1""#,
            r#"data-slot="editable-grid-head""#,
            r#"role="columnheader""#,
            r#"data-slot="editable-grid-sort-btn""#,
            r#"data-slot="editable-grid-row""#,
            r#"data-slot="editable-grid-cell""#,
            r#"role="gridcell""#,
            r#"data-selected="false""#,
            r#"data-focused="false""#,
            r#"data-editing="false""#,
            r#"data-invalid="false""#,
            r#"aria-selected="false""#,
            r#"aria-readonly="true""#,
            r#"aria-readonly="false""#,
        ],
    );
}

#[test]
fn editable_grid_virtualizes_1000_by_16_under_300_cells() {
    let html = render(|| {
        let cols = use_signal(sample_columns);
        let rows = use_signal(|| sample_rows(1_000));
        rsx! {
            EditableDataGrid { columns: cols, rows }
        }
    });

    let cell_count = html.matches(r#"data-slot="editable-grid-cell""#).count();
    assert!(
        cell_count > 0 && cell_count < 300,
        "expected materialized cell count in (0, 300), got {cell_count}"
    );
    let rendered_cells = extract_attr(&html, "data-rendered-cells");
    let expected = cell_count.to_string();
    assert_eq!(rendered_cells.as_deref(), Some(expected.as_str()));
    assert_has(&html, &[r#"data-row-id="row-0000""#]);
    assert_lacks(&html, &[r#"data-row-id="row-0999""#]);
}

#[test]
fn editable_grid_marks_pinned_columns_and_inner_edges() {
    let html = render(|| {
        let cols = use_signal(sample_columns);
        let rows = use_signal(|| sample_rows(4));
        rsx! {
            EditableDataGrid { columns: cols, rows }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-col-id="sku" data-pinned="left" data-pin-edge="none""#,
            r#"data-col-id="name" data-pinned="left" data-pin-edge="left""#,
            r#"data-col-id="qty" data-pinned="none" data-pin-edge="none""#,
            r#"data-col-id="total" data-pinned="right" data-pin-edge="right""#,
            r#"data-col-id="owner" data-pinned="right" data-pin-edge="none""#,
        ],
    );
}

#[test]
fn editable_grid_controlled_sort_renders_aria_sort_and_reorders_rows() {
    let html = render(|| {
        let cols = use_signal(sample_columns);
        let rows = use_signal(|| {
            let mut r = Vec::new();
            for (id, qty) in [("r-low", "5"), ("r-high", "42"), ("r-mid", "12")] {
                let mut cells = BTreeMap::new();
                cells.insert("sku".to_string(), id.to_string());
                cells.insert("qty".to_string(), qty.to_string());
                r.push(GridRow::new(id, cells));
            }
            r
        });
        let sort = Controlled::value(Some(GridSort {
            column_id: "qty".to_string(),
            direction: GridSortDirection::Desc,
        }));
        rsx! {
            EditableDataGrid {
                columns: cols,
                rows,
                sort,
            }
        }
    });

    assert_has(&html, &[r#"aria-sort="descending""#]);
    let pos_high = html.find(r#"data-row-id="r-high""#);
    let pos_mid = html.find(r#"data-row-id="r-mid""#);
    let pos_low = html.find(r#"data-row-id="r-low""#);
    assert!(
        matches!((pos_high, pos_mid, pos_low), (Some(h), Some(m), Some(l)) if h < m && m < l),
        "expected descending numeric row order r-high, r-mid, r-low in {html}"
    );
}

#[test]
fn editable_grid_renders_contextual_actions_and_readonly_cells() {
    let html = render(|| {
        let cols = use_signal(sample_columns);
        let rows = use_signal(|| sample_rows(3));
        let actions = vec![
            GridContextualAction::new("copy-tsv", "Copy TSV"),
            GridContextualAction::new("fill-down", "Fill down"),
        ];
        rsx! {
            EditableDataGrid {
                columns: cols,
                rows,
                readonly: true,
                contextual_actions: actions,
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-slot="editable-grid-action""#,
            r#"data-action-id="copy-tsv""#,
            r#"data-action-id="fill-down""#,
            "Copy TSV",
            "Fill down",
        ],
    );
    assert_lacks(&html, &[r#"aria-readonly="false""#]);
}

#[test]
fn editable_grid_forwards_root_attributes_and_handles_empty_rows() {
    let html = render(|| {
        let cols = use_signal(sample_columns);
        let rows = use_signal(Vec::<GridRow>::new);
        rsx! {
            EditableDataGrid {
                id: "inv-grid",
                class: "custom-grid",
                "data-testid": "inv-grid-test",
                columns: cols,
                rows,
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"id="inv-grid""#,
            r#"class="v-eg custom-grid""#,
            r#"data-testid="inv-grid-test""#,
            r#"aria-rowcount="1""#,
            r#"data-rendered-rows="0""#,
            r#"data-rendered-cells="0""#,
        ],
    );
    assert_lacks(&html, &[r#"data-slot="editable-grid-cell""#]);
}
