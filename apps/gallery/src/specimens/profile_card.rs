use ariadyne_ui::ui::profile_card::ProfileCard;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        div { style: "width:100%;max-width:440px;min-width:0;margin-inline:auto",
            ProfileCard {}
        }
    }
}
