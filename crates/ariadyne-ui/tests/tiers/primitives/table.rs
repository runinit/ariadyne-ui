//! Server-rendered markup contract for the `Table` family.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

/// Ported from `upstream/tests/table-scroll.test.ts`.
#[test]
fn table_container_shares_explicit_direction_with_scroll_area() {
    let html = render(|| {
        rsx! {
            TableContainer {
                id: "ledger",
                dir: "rtl",
                "aria-label": "Ledger",
                Table {
                    TableBody {
                        TableRow {
                            TableCell { "Entry" }
                        }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="scroll-area""#,
            r#"dir="rtl""#,
            r#"id="ledger""#,
            r#"data-radix-scroll-area-viewport="""#,
            r#"data-slot="table-container""#,
            r#"data-part="viewport""#,
            r#"aria-label="Ledger""#,
            "Entry",
        ],
    );
    assert_eq!(html.matches(r#"dir="rtl""#).count(), 2);
    assert_eq!(html.matches(r#"aria-label="Ledger""#).count(), 1);
}

#[test]
fn table_parts_emit_slots_semantics_and_appearances() {
    let html = render(|| {
        rsx! {
            TableContainer {
                "aria-label": "Notebook records",
                Table { appearance: TableAppearance::Ledger,
                    TableCaption { "Summary caption" }
                    TableHeader {
                        TableRow {
                            TableHead { "Note" }
                            TableHead { numeric: true, "Words" }
                        }
                    }
                    TableBody {
                        TableRow {
                            TableHead { scope: "row", "Morning notes" }
                            TableCell { numeric: true, "230" }
                        }
                    }
                    TableFooter {
                        TableRow {
                            TableCell { "Total" }
                            TableCell { numeric: true, "230" }
                        }
                    }
                }
            }
            Table { appearance: TableAppearance::Rich,
                TableBody {
                    TableRow {
                        TableCell { "Rich row" }
                    }
                }
            }
            Table { appearance: TableAppearance::Comparison,
                TableBody {
                    TableRow {
                        TableCell { "Comparison cell" }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="scroll-area""#,
            "v-scroll -plain v-table-scroll v-table-wrap",
            "v-table-viewport",
            r#"data-slot="table-container""#,
            r#"data-part="viewport""#,
            r#"data-slot="table""#,
            r#"data-part="root""#,
            r#"data-appearance="ledger""#,
            r#"data-appearance="rich""#,
            r#"data-appearance="comparison""#,
            r#"data-slot="table-caption""#,
            r#"data-slot="table-header""#,
            r#"data-slot="table-body""#,
            r#"data-slot="table-footer""#,
            r#"data-slot="table-row""#,
            r#"data-slot="table-head""#,
            r#"scope="col""#,
            r#"scope="row""#,
            r#"data-slot="table-cell""#,
            "-num",
            "Summary caption",
            "Morning notes",
            "Total",
        ],
    );
    assert_lacks(&html, &["data-scrollable"]);
}

#[test]
fn table_defaults_omit_appearance_and_preserve_caller_overrides() {
    let html = render(|| {
        rsx! {
            TableContainer {
                class: "custom-wrap",
                "data-slot": "custom-slot",
                Table {
                    id: "plain-table",
                    class: "custom-table",
                    "data-custom": "yes",
                    TableBody {
                        TableRow {
                            "aria-selected": "true",
                            TableCell { class: "custom-cell", "Value" }
                        }
                    }
                }
            }
        }
    });
    assert_has(
        &html,
        &[
            r#"data-slot="table-container""#,
            r#"data-part="viewport""#,
            "custom-wrap",
            r#"id="plain-table""#,
            "v-table custom-table",
            r#"data-custom="yes""#,
            r#"aria-selected="true""#,
            "custom-cell",
        ],
    );
    assert_lacks(&html, &["data-appearance", r#"data-slot="custom-slot""#]);
}
