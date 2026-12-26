use ariadyne_ui::ui::{DepthBackground, DepthBackgroundVariant::*};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut still = use_signal(|| false);
    rsx! {
        div { style: "display:grid;gap:12px;width:100%;min-width:0",
            for (variant, label) in [(Pollen, "Pollen"), (Contour, "Contour"), (Orbital, "Orbital")] {
                div {
                    key: "{label}",
                    style: "position:relative;isolation:isolate;height:220px;display:grid;place-items:center;border-radius:24px;overflow:clip;background:var(--v-paper)",
                    DepthBackground {
                        variant,
                        density: 1.2,
                        seed: "documentation",
                        intensity: if still() { 0.0 } else { 1.0 },
                    }
                    strong { style: "position:relative", "{label}" }
                }
            }
            button {
                id: "depth-toggle",
                aria_pressed: still(),
                style: "min-height:44px",
                onclick: move |_| still.toggle(),
                "Still artwork"
            }
        }
    }
}
