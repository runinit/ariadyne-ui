//! Server-rendered markup and helper tests for the `virtual_table` workflow block.

use crate::common::{assert_has, assert_lacks, render};
use ariadyne_ui::blocks::order::MoneyCents;
use ariadyne_ui::blocks::virtual_table::{
    BasisPoints, DEFAULT_COMPACT_ROW_HEIGHT_PX, DEFAULT_STANDARD_ROW_HEIGHT_PX, QuoteDirection,
    QuoteTick, VirtualListViewport, VirtualTableCell, VirtualTableHeaderCell, VirtualTableRow,
    VirtualTableShell, apply_watchlist_tick, compute_virtual_window, density_row_height_px,
    generate_batch_ticks, generate_watchlist_instruments, next_virtual_index, scroll_top_for_row,
};
use ariadyne_ui::theme::Density;
use dioxus::prelude::*;

#[test]
fn virtual_table_shell_viewport_and_rows_render_accessible_grid() {
    let html = render(|| {
        let window = compute_virtual_window(200, 44, 0.0, 220.0, 2);
        rsx! {
            VirtualTableShell {
                toolbar: rsx! { div { "Stream toolbar" } },
                status: rsx! { div { "200 rows" } },
                footer: rsx! { div { "Stream footer" } },
                VirtualListViewport {
                    total_rows: 200,
                    window,
                    row_height_px: Some(44),
                    viewport_height_px: 220,
                    active_index: Some(0),
                    aria_label: "Market watchlist",
                    header: rsx! {
                        div { role: "row",
                            VirtualTableHeaderCell { "Symbol" }
                            VirtualTableHeaderCell { numeric: true, "Last" }
                        }
                    },
                    VirtualTableRow {
                        row_index: 0,
                        selected: true,
                        active: true,
                        VirtualTableCell { "NVA001" }
                        VirtualTableCell { numeric: true, "$123.45" }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="virtual-table-shell""#,
            "Stream toolbar",
            "200 rows",
            "Stream footer",
            r#"data-slot="virtual-table-viewport""#,
            "data-morph-isolate",
            r#"role="grid""#,
            r#"aria-rowcount="200""#,
            r#"aria-label="Market watchlist""#,
            r#"tabindex="0""#,
            "v-block-vtable-spacer",
            r#"data-slot="virtual-table-head""#,
            r#"role="columnheader""#,
            "v-block-vtable-head -num",
            r#"data-slot="virtual-table-row""#,
            r#"aria-rowindex="1""#,
            r#"aria-selected="true""#,
            r#"data-selected="true""#,
            r#"data-active="true""#,
            r#"data-slot="virtual-table-cell""#,
            r#"role="gridcell""#,
            "v-block-vtable-cell -num",
            "NVA001",
            "$123.45",
        ],
    );
}

#[test]
fn virtual_table_renders_empty_slot_when_total_rows_is_zero() {
    let html = render(|| {
        let window = compute_virtual_window(0, 44, 0.0, 220.0, 2);
        rsx! {
            VirtualListViewport {
                total_rows: 0,
                window,
                empty: rsx! { div { "No instruments match" } },
            }
        }
    });
    assert_has(&html, &[r#"aria-rowcount="0""#, "No instruments match"]);
    assert_lacks(&html, &["v-block-vtable-spacer"]);
}

#[test]
fn virtual_window_navigation_and_watchlist_tick_helpers_stay_bounded() {
    assert_eq!(
        density_row_height_px(
            Density::Standard,
            DEFAULT_STANDARD_ROW_HEIGHT_PX,
            DEFAULT_COMPACT_ROW_HEIGHT_PX
        ),
        DEFAULT_STANDARD_ROW_HEIGHT_PX
    );
    assert_eq!(
        density_row_height_px(
            Density::Compact,
            DEFAULT_STANDARD_ROW_HEIGHT_PX,
            DEFAULT_COMPACT_ROW_HEIGHT_PX
        ),
        DEFAULT_COMPACT_ROW_HEIGHT_PX
    );

    let win = compute_virtual_window(100, 40, 200.0, 160.0, 2);
    assert_eq!(win.start, 3);
    assert_eq!(win.end, 11);
    assert_eq!(win.visible_count(), 8);
    assert!(!win.is_empty());
    assert_eq!(win.top_spacer_px, 120);
    assert_eq!(win.bottom_spacer_px, 3_560);
    assert_eq!(win.total_height_px, 4_000);

    assert_eq!(next_virtual_index(None, 10, 4, "ArrowDown"), Some(0));
    assert_eq!(next_virtual_index(Some(0), 10, 4, "End"), Some(9));
    assert_eq!(next_virtual_index(Some(5), 10, 4, "PageUp"), Some(1));
    assert_eq!(next_virtual_index(Some(0), 0, 4, "Home"), None);
    assert_eq!(scroll_top_for_row(10, 40, 0.0, 160.0), 280.0);

    assert_eq!(
        BasisPoints::from_money_change(MoneyCents(10_000), MoneyCents(10_125)),
        Some(BasisPoints(125))
    );
    assert_eq!(BasisPoints(125).format_percent(), "+1.25%");
    assert_eq!(BasisPoints(-50).format_percent(), "-0.50%");

    let mut instruments = generate_watchlist_instruments(24);
    assert_eq!(instruments.len(), 24);
    let ticks = generate_batch_ticks(instruments.len(), 1, 6, Some(0..8));
    assert_eq!(ticks.len(), 6);
    let before = instruments[0].last_cents;
    let updated = apply_watchlist_tick(
        &mut instruments,
        2,
        &[QuoteTick {
            index: 0,
            delta_cents: 15,
            volume_delta: 250,
        }],
    );
    assert_eq!(updated, 1);
    assert_eq!(instruments[0].last_cents, MoneyCents(before.cents() + 15));
    assert_eq!(instruments[0].last_direction, QuoteDirection::Up);
    assert_eq!(instruments[0].last_tick, 2);
}
