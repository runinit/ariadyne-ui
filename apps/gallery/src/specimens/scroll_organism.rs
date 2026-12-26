use ariadyne_ui::ui::{Body, ScrollOrganism};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        div { style: "position:relative;min-height:300px;padding:24px",
            Body { "Scroll this page. The organism follows native scroll with a softly changing silhouette. Motion Off leaves it still." }
            ScrollOrganism { style: "position:absolute;top:50%;right:15%;opacity:.8", travel: 20.0 }
        }
    }
}
