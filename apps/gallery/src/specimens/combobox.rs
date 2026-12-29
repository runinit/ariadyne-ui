use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut main_value = use_signal(|| None::<String>);
    let mut preset_value = use_signal(|| Some("notes".to_string()));
    let mut grouped_value = use_signal(|| Some("reading".to_string()));

    let collection_options = vec![
        ComboboxOption::new("notes", "Personal notes"),
        ComboboxOption::new("ideas", "Project ideas"),
        ComboboxOption::new("reading", "Reading list"),
        ComboboxOption::new("archive", "Archive").disabled(true),
    ];

    rsx! {
        div { style: "display:grid;gap:16px;max-width:380px;width:100%",
            div { style: "display:grid;gap:8px",
                Combobox {
                    id: "combo-main",
                    value: main_value,
                    on_value_change: move |next| main_value.set(next),
                    placeholder: "Search collections…",
                    "aria-label": "Choose a collection",
                    options: collection_options.clone(),
                }
                p {
                    id: "combo-status",
                    role: "status",
                    style: "margin:0;font-size:var(--fs-control);color:var(--v-text-2)",
                    if let Some(selected) = main_value() {
                        "Selected collection: {selected}"
                    } else {
                        "Selected collection: none"
                    }
                }
            }
            Combobox {
                id: "combo-preset",
                value: preset_value,
                on_value_change: move |next| preset_value.set(next),
                "aria-label": "Saved collection",
                options: collection_options,
            }
            Combobox {
                id: "combo-grouped",
                value: grouped_value,
                on_value_change: move |next| grouped_value.set(next),
                "aria-label": "Grouped collections",
                ComboboxInput { placeholder: "Filter library…" }
                ComboboxContent {
                    ComboboxEmpty { "No matching collections." }
                    ComboboxGroup { heading: "Library",
                        ComboboxItem {
                            id: "grouped-notes",
                            value: "notes",
                            label: "Personal notes",
                            show_indicator: true,
                            "Personal notes"
                        }
                        ComboboxItem {
                            id: "grouped-reading",
                            value: "reading",
                            label: "Reading list",
                            show_indicator: true,
                            "Reading list"
                        }
                    }
                    ComboboxGroup { heading: "Other",
                        ComboboxItem {
                            id: "grouped-plain",
                            value: "inbox",
                            label: "Inbox",
                            adornment: ItemAdornmentValue::None,
                            show_indicator: true,
                            "Inbox"
                        }
                    }
                }
            }
        }
    }
}
