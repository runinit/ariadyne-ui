use ariadyne_ui::ui::{Button, ButtonVariant, Preview};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        Preview {
            title: "A reusable example",
            code: "<Button variant=\"accent\">Add a note</Button>",
            Button { variant: ButtonVariant::Accent, "Add a note" }
        }
    }
}
