use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut rtl = use_signal(|| false);
    let mut selected = use_signal(|| "01".to_string());
    let mut scroll_events = use_signal(|| 0usize);

    let dir = if rtl() { "rtl" } else { "ltr" };

    rsx! {
        div { style: "display:grid;gap:12px;width:100%;min-width:0",
            div { style: "display:flex;align-items:center;gap:12px;flex-wrap:wrap;font-size:12px;color:var(--v-text-2)",
                button {
                    id: "toggle-rtl",
                    r#type: "button",
                    style: "min-height:32px;padding:0 10px;border:1px solid var(--v-border);border-radius:8px;background:var(--card);color:var(--v-text);cursor:pointer",
                    onclick: move |_| rtl.toggle(),
                    if rtl() { "Direction: RTL" } else { "Direction: LTR" }
                }
                span { id: "selected-note", "Selected: {selected}" }
                span { id: "scroll-count", "Scrolls: {scroll_events}" }
            }
            TableContainer {
                id: "ledger-container",
                dir,
                "aria-label": "Notebook ledger",
                onscroll: move |_| scroll_events += 1,
                Table { appearance: TableAppearance::Ledger,
                    TableCaption { "Ledger — compact register with footer totals" }
                    TableHeader {
                        TableRow {
                            TableHead { "Note" }
                            TableHead { "Status" }
                            TableHead { "Updated" }
                            TableHead { numeric: true, "Words" }
                        }
                    }
                    TableBody {
                        TableRow {
                            id: "ledger-row-1",
                            tabindex: "0",
                            "aria-selected": (selected() == "01").then_some("true"),
                            onclick: move |_| selected.set("01".to_string()),
                            onkeydown: move |event: KeyboardEvent| {
                                if matches!(event.key(), Key::Enter) || event.key() == Key::Character(" ".to_string()) {
                                    event.prevent_default();
                                    selected.set("01".to_string());
                                }
                            },
                            TableCell {
                                div { class: "v-table__record",
                                    span { class: "v-table__record-number", "01" }
                                    b { "Morning notes" }
                                }
                            }
                            TableCell {
                                span { class: "v-table__status", "data-ready": "false", "Draft" }
                            }
                            TableCell { "Today" }
                            TableCell { numeric: true, "230" }
                        }
                        TableRow {
                            id: "ledger-row-2",
                            tabindex: "0",
                            "aria-selected": (selected() == "02").then_some("true"),
                            onclick: move |_| selected.set("02".to_string()),
                            onkeydown: move |event: KeyboardEvent| {
                                if matches!(event.key(), Key::Enter) || event.key() == Key::Character(" ".to_string()) {
                                    event.prevent_default();
                                    selected.set("02".to_string());
                                }
                            },
                            TableCell {
                                div { class: "v-table__record",
                                    span { class: "v-table__record-number", "02" }
                                    b { "Reading list" }
                                }
                            }
                            TableCell {
                                span { class: "v-table__status", "data-ready": "true", "Ready" }
                            }
                            TableCell { "Yesterday" }
                            TableCell { numeric: true, "data-unavailable": "true", "—" }
                        }
                    }
                    TableFooter {
                        TableRow {
                            TableCell { colspan: "3", "Total words" }
                            TableCell { numeric: true, "230" }
                        }
                    }
                }
            }
            TableContainer {
                id: "rich-container",
                "aria-label": "Rich notebook record",
                Table { appearance: TableAppearance::Rich,
                    TableHeader {
                        TableRow {
                            TableHead { "Record" }
                            TableHead { "Status" }
                            TableHead { numeric: true, "Words" }
                        }
                    }
                    TableBody {
                        TableRow {
                            TableCell {
                                div { class: "v-table__record",
                                    span { class: "v-table__record-number", "03" }
                                    span {
                                        b { "Project ideas" }
                                        small { "Small possibilities, still taking shape." }
                                    }
                                }
                            }
                            TableCell {
                                span { class: "v-table__status", "data-ready": "true", "Ready" }
                                small { class: "v-table__updated", "Monday" }
                            }
                            TableCell { numeric: true, "450" }
                        }
                    }
                }
            }
            TableContainer {
                id: "comparison-container",
                "aria-label": "Compare notebook records",
                Table { appearance: TableAppearance::Comparison,
                    TableCaption { "Comparison — side by side with row headers" }
                    TableHeader {
                        TableRow {
                            TableHead { "Record" }
                            TableHead {
                                span { class: "v-table__record-number", "04" }
                                b { "Weekend plan" }
                            }
                            TableHead {
                                span { class: "v-table__record-number", "06" }
                                b { "A blank page" }
                            }
                        }
                    }
                    TableBody {
                        TableRow {
                            TableHead { scope: "row", "Status" }
                            TableCell {
                                span { class: "v-table__status", "data-ready": "true", "Ready" }
                            }
                            TableCell {
                                span { class: "v-table__status", "data-ready": "false", "Draft" }
                            }
                        }
                        TableRow {
                            TableHead { scope: "row", "Words" }
                            TableCell { numeric: true, "80" }
                            TableCell { numeric: true, "0" }
                        }
                    }
                }
            }
        }
    }
}
