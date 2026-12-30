use ariadyne_ui::ui::Meter;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        Meter { label: "Storage", value: 7.5, max: 10.0, value_text: "7.5 of 10 GB" }
        Meter { label: "Seats", value: 5.0, max: 20.0 }
        Meter { label: "Capacity", value: 100.0 }
    }
}
