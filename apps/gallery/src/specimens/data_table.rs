use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[derive(Clone, Debug, PartialEq)]
struct Record {
    id: &'static str,
    name: &'static str,
    status: &'static str,
    words: usize,
}

const RECORDS: &[Record] = &[
    Record {
        id: "01",
        name: "Morning notes",
        status: "Draft",
        words: 230,
    },
    Record {
        id: "02",
        name: "Reading list",
        status: "Ready",
        words: 125,
    },
    Record {
        id: "03",
        name: "Project ideas",
        status: "Draft",
        words: 450,
    },
    Record {
        id: "04",
        name: "Weekend plan",
        status: "Ready",
        words: 80,
    },
    Record {
        id: "05",
        name: "Small discoveries",
        status: "Ready",
        words: 312,
    },
    Record {
        id: "06",
        name: "A blank page",
        status: "Draft",
        words: 0,
    },
];

#[component]
pub fn Specimen() -> Element {
    let mut selected = use_signal(String::new);
    let mut pinned = use_signal(Vec::<&'static str>::new);

    let name_cell = use_callback(|row: Record| {
        rsx! {
            div { class: "v-table__record",
                span { class: "v-table__record-number", "{row.id}" }
                b { "{row.name}" }
            }
        }
    });
    let name_sort = use_callback(|row: Record| DataTableSortValue::Text(row.name.to_string()));
    let status_cell = use_callback(|row: Record| {
        let ready = if row.status == "Ready" {
            "true"
        } else {
            "false"
        };
        rsx! {
            span { class: "v-table__status", "data-ready": "{ready}", "{row.status}" }
        }
    });
    let status_sort = use_callback(|row: Record| DataTableSortValue::Text(row.status.to_string()));
    let words_cell = use_callback(|row: Record| rsx! { "{row.words}" });
    let words_sort = use_callback(|row: Record| DataTableSortValue::Number(row.words as f64));
    let action_cell = use_callback(move |row: Record| {
        let is_pinned = pinned().contains(&row.id);
        let verb = if is_pinned { "Unpin" } else { "Pin" };
        let label = format!("{verb} {}", row.name);
        let row_id = row.id;
        rsx! {
            Button {
                variant: if is_pinned { ButtonVariant::Accent } else { ButtonVariant::Outline },
                size: ButtonSize::Sm,
                onclick: move |_| {
                    let mut list = pinned.write();
                    if let Some(pos) = list.iter().position(|id| *id == row_id) {
                        list.remove(pos);
                    } else {
                        list.push(row_id);
                    }
                },
                "data-stable-hit": "",
                aria_label: label,
                aria_pressed: if is_pinned { "true" } else { "false" },
                "{verb}"
            }
        }
    });

    let ready_pred = use_callback(|row: Record| row.status == "Ready");
    let draft_pred = use_callback(|row: Record| row.status == "Draft");
    let empty_pred = use_callback(|_: Record| false);
    let get_row_id = use_callback(|(row, _): (Record, usize)| row.id.to_string());

    let columns = use_hook(|| {
        vec![
            DataTableColumn::new("name", "Note", name_cell).sort_value(name_sort),
            DataTableColumn::new("status", "Status", status_cell).sort_value(status_sort),
            DataTableColumn::new("words", "Words", words_cell)
                .numeric(true)
                .sort_value(words_sort),
            DataTableColumn::new("action", "Action", action_cell),
        ]
    });

    let filters = use_hook(|| {
        vec![
            DataTableFilter::new("ready", "Ready", ready_pred),
            DataTableFilter::new("draft", "Draft", draft_pred),
            DataTableFilter::new("empty", "Empty", empty_pred),
        ]
    });

    let data = RECORDS.to_vec();
    let sel = selected();
    let pin_count = pinned.read().len();

    rsx! {
        div { style: "display:grid;gap:12px;width:100%;min-width:0",
            DataTable {
                id: "data-table-demo",
                appearance: TableAppearance::Ledger,
                data,
                columns,
                filters,
                get_row_id,
                page_size: 3,
                caption: "Notebook records — sort, filter or select a note",
                on_row_click: move |row: Record| selected.set(row.name.to_string()),
                "aria-label": "Notebook records",
            }
            div {
                id: "dt-receipt",
                role: "status",
                style: "display:flex;align-items:center;justify-content:space-between;gap:12px;flex-wrap:wrap;font-size:12px;color:var(--v-text-2)",
                span { id: "dt-selected",
                    if sel.is_empty() {
                        "Selected: none"
                    } else {
                        "Selected: {sel}"
                    }
                }
                span { id: "dt-pinned", "Pinned: {pin_count}" }
            }
        }
    }
}
