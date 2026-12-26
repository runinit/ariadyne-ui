use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut paused = use_signal(|| false);
    let panel = "min-block-size:196px";
    rsx! {
        div { style: "display:grid;gap:12px;grid-template-columns:minmax(0,1fr)",
            button {
                id: "ambient-pause",
                r#type: "button",
                onclick: move |_| paused.toggle(),
                if paused() { "Resume background" } else { "Pause background" }
            }
            AmbientBackground { style: panel, paused, "Drift" }
            AmbientBackground { style: panel, paused, variant: AmbientBackgroundVariant::Orbit, "Orbit" }
            AmbientBackground { style: panel, paused, variant: AmbientBackgroundVariant::Contour }
        }
    }
}
