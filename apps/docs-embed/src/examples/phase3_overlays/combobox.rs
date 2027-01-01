use ariadyne_ui::ui::{Meta, *};
use dioxus::prelude::*;

#[component]
pub fn Example() -> Element {
    let mut selected = use_signal(|| Some("notes".to_owned()));
    let status = match selected().as_deref() {
        Some("notes") => "Selected collection: Personal notes",
        Some("ideas") => "Selected collection: Project ideas",
        Some("books") => "Selected collection: Reading list",
        _ => "No collection selected.",
    };
    rsx! {
        Combobox {
            style: "width:100%",
            "aria-label": "Choose a collection",
            placeholder: "Search collections…",
            value: selected,
            on_value_change: move |next| selected.set(next),
            options: vec![
                ComboboxOption::new("notes", "Personal notes"),
                ComboboxOption::new("ideas", "Project ideas"),
                ComboboxOption::new("books", "Reading list"),
                ComboboxOption::new("archive", "Archive").disabled(true),
            ],
        }
        div { style: "display:flex;align-items:center;flex-wrap:wrap;gap:var(--s-2)",
            Meta { role: "status", "{status}" }
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onclick: move |_| selected.set(None),
                "Clear selection"
            }
        }
    }
}
