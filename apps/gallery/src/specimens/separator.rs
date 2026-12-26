use ariadyne_ui::ui::{Separator, SeparatorOrientation};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        Separator {}
        div { display: "flex", height: "40px",
            "Left"
            Separator { orientation: SeparatorOrientation::Vertical }
            "Right"
        }
        Separator { decorative: true }
    }
}
