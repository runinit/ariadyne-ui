use ariadyne_ui::ui::work_side_panel::WorkSidePanel;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        div { style: "display:grid;gap:12px;width:100%;max-width:440px;min-width:0;margin-inline:auto",
            WorkSidePanel {}
        }
    }
}
