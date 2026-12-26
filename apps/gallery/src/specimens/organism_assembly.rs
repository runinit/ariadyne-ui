use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        div { style: "width:100%;max-width:640px;min-width:0;margin-inline:auto",
            OrganismAssembly {}
        }
    }
}
