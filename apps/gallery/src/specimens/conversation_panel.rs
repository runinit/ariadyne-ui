use ariadyne_ui::ui::conversation_panel::ConversationPanel;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        div { style: "display:grid;gap:12px;width:100%;max-width:440px;min-width:0;margin-inline:auto",
            ConversationPanel {}
        }
    }
}
