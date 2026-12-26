use ariadyne_ui::ui::{Adjuster, MotionControls};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut preview = use_signal(|| true);
    rsx! {
        div { style: "width:100%;max-width:680px;min-width:0;max-height:720px;overflow:auto",
            Adjuster { id: "editor", default_open: false }
            button {
                id: "toggle-preview", r#type: "button", style: "margin-block:12px",
                onclick: move |_| preview.toggle(),
                if preview() { "Hide preview" } else { "Show preview" }
            }
            MotionControls { id: "selection", show_preview: preview() }
        }
    }
}
