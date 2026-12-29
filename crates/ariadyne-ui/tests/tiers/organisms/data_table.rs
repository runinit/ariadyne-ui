//! Server-rendered markup contract for the `DataTable` family.

use crate::common;

use ariadyne_ui::ui::*;
use common::*;
use dioxus::prelude::*;

#[derive(Clone, Debug, PartialEq)]
struct Row {
    id: &'static str,
    name: &'static str,
    status: &'static str,
    words: usize,
}

fn sample_rows() -> Vec<Row> {
    vec![
        Row {
            id: "01",
            name: "Morning notes",
            status: "Draft",
            words: 230,
        },
        Row {
            id: "02",
            name: "Reading list",
            status: "Ready",
            words: 125,
        },
        Row {
            id: "03",
            name: "Project ideas",
            status: "Draft",
            words: 450,
        },
        Row {
            id: "04",
            name: "Weekend plan",
            status: "Ready",
            words: 80,
        },
    ]
}

#[test]
fn data_table_renders_filters_sort_aria_caption_and_pagination() {
    let html = render(|| {
        let columns = vec![
            DataTableColumn::new(
                "name",
                "Note",
                Callback::new(|row: Row| rsx! { b { "{row.name}" } }),
            )
            .sort_value(Callback::new(|row: Row| {
                DataTableSortValue::Text(row.name.to_string())
            })),
            DataTableColumn::new(
                "status",
                "Status",
                Callback::new(|row: Row| rsx! { span { "{row.status}" } }),
            ),
            DataTableColumn::new(
                "words",
                "Words",
                Callback::new(|row: Row| rsx! { "{row.words}" }),
            )
            .numeric(true)
            .sort_value(Callback::new(|row: Row| {
                DataTableSortValue::Number(row.words as f64)
            })),
        ];
        let filters = vec![
            DataTableFilter::new(
                "ready",
                "Ready",
                Callback::new(|row: Row| row.status == "Ready"),
            ),
            DataTableFilter::new(
                "draft",
                "Draft",
                Callback::new(|row: Row| row.status == "Draft"),
            ),
        ];
        rsx! {
            DataTable {
                data: sample_rows(),
                columns,
                filters,
                get_row_id: Callback::new(|(row, _): (Row, usize)| row.id.to_string()),
                page_size: 2,
                caption: "Notebook records",
                appearance: TableAppearance::Ledger,
                on_row_click: Callback::new(|_| {}),
                "aria-label": "Records",
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-slot="data-table""#,
            r#"data-appearance="ledger""#,
            r#"data-state="full""#,
            r#"aria-label="Records""#,
            r#"data-slot="data-table-filters""#,
            r#"data-part="filters""#,
            r#"role="group""#,
            r#"aria-label="Filter records""#,
            r#"data-slot="data-table-filter-button""#,
            r#"aria-pressed="true""#,
            r#"aria-pressed="false""#,
            r#"data-state="on""#,
            r#"data-state="off""#,
            r#"data-part="viewport""#,
            r#"<caption class="v-sr">Notebook records</caption>"#,
            r#"aria-sort="none""#,
            r#"aria-label="Sort Note ascending""#,
            r#"aria-label="Sort Words ascending""#,
            r#"class="v-btn -ghost -sm v-data-table__sort""#,
            r#"data-row-id="01""#,
            r#"data-row-id="02""#,
            r#"tabindex="0""#,
            "1\u{2013}2 of 4 records",
            r#"data-slot="pagination""#,
            r#"data-part="pagination""#,
            r#"data-pages="2""#,
            r#"data-page="1""#,
        ],
    );
    assert_lacks(
        &html,
        &[r#"data-row-id="03""#, r#"data-slot="data-table-empty""#],
    );
}

#[test]
fn controlled_page_drives_visible_rows_and_pager() {
    let html = render(|| {
        let mut page = use_signal(|| 2_usize);
        rsx! {
            DataTable {
                data: sample_rows(),
                columns: vec![DataTableColumn::new(
                    "name",
                    "Note",
                    Callback::new(|row: Row| rsx! { "{row.name}" }),
                )],
                page_size: 2,
                page,
                on_page_change: move |next| page.set(next),
            }
        }
    });

    assert_has(
        &html,
        &[r#"data-page="2""#, "Project ideas", "Weekend plan"],
    );
    assert_lacks(&html, &["Morning notes", "Reading list"]);
}

#[test]
fn data_table_renders_filtered_empty_state_with_clear_button() {
    let html = render(|| {
        let columns = vec![DataTableColumn::new(
            "name",
            "Note",
            Callback::new(|row: Row| rsx! { "{row.name}" }),
        )];
        let filters = vec![DataTableFilter::new(
            "none",
            "Empty",
            Callback::new(|_: Row| false),
        )];
        rsx! {
            DataTable {
                data: sample_rows(),
                columns,
                filters,
                default_filter: "none".to_string(),
                empty_message: "Nothing here".to_string(),
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"data-state="filtered-empty""#,
            r#"data-slot="data-table-empty""#,
            r#"data-part="empty""#,
            r#"role="status""#,
            "Nothing here",
            "Try another filter to see more records.",
            "Clear filters",
            "0 records \u{00b7} 4 total",
        ],
    );
    assert_lacks(&html, &[r#"data-slot="pagination""#]);
}

#[test]
fn data_table_renders_empty_dataset_without_clear_button_and_preserves_caller_attrs() {
    let html = render(|| {
        let columns = vec![DataTableColumn::new(
            "name",
            "Note",
            Callback::new(|row: Row| rsx! { "{row.name}" }),
        )];
        rsx! {
            DataTable {
                id: "custom-dt",
                class: "custom-class",
                "data-testid": "dt",
                data: Vec::<Row>::new(),
                columns,
            }
        }
    });

    assert_has(
        &html,
        &[
            r#"id="custom-dt""#,
            r#"class="custom-class""#,
            r#"data-testid="dt""#,
            r#"data-state="filtered-empty""#,
            "No matching records",
            "Add a record to begin this collection.",
            "0 records",
        ],
    );
    assert_lacks(
        &html,
        &["Clear filters", r#"data-slot="data-table-filters""#],
    );
}

#[test]
fn data_table_subcomponents_forward_attributes_and_slots() {
    let html = render(|| {
        rsx! {
            DataTableFilters { id: "filters", "aria-label": "Custom filters",
                DataTableFilterButton { id: "f-on", pressed: true, "Active" }
                DataTableFilterButton { id: "f-off", pressed: false, disabled: true, "Off" }
            }
            DataTableViewport { id: "vp", "aria-label": "Custom viewport",
                Table {
                    TableBody {
                        TableRow {
                            TableCell { "Row" }
                        }
                    }
                }
            }
            DataTablePagination { id: "pg", default_page: 2, total_pages: 4 }
            DataTableEmpty { id: "empty", "Nothing found" }
        }
    });

    assert_has(
        &html,
        &[
            r#"id="filters""#,
            r#"data-slot="data-table-filters""#,
            r#"data-filters="""#,
            r#"id="f-on""#,
            r#"data-state="on""#,
            r#"aria-pressed="true""#,
            r#"id="f-off""#,
            r#"data-state="off""#,
            r#"aria-pressed="false""#,
            "disabled",
            r#"id="vp""#,
            r#"data-part="viewport""#,
            r#"id="pg""#,
            r#"data-part="pagination""#,
            r#"data-page="2""#,
            r#"id="empty""#,
            r#"data-slot="data-table-empty""#,
            "Nothing found",
        ],
    );
}
