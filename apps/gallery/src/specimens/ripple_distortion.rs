use ariadyne_ui::ui::{Button, RippleDistortion};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut paused = use_signal(|| false);
    let images = super::reference_studies::studio_images()
        .into_iter()
        .map(|image| image.src)
        .collect::<Vec<_>>();

    rsx! {
        div { style: "width:100%;min-width:0;display:grid;gap:20px",
            RippleDistortion { paused: paused(), images }
            div { style: "display:flex;gap:16px;flex-wrap:wrap;align-items:center",
                Button {
                    onclick: move |_| paused.toggle(),
                    aria_pressed: if paused() { "true" } else { "false" },
                    if paused() { "Resume effect" } else { "Pause effect" }
                }
                p { style: "margin:0;flex:1 1 200px;color:var(--v-text-2);font-size:14px",
                    "Move or tap the print to send a ripple through it. The image itself bends as the wave travels."
                }
            }
        }
    }
}
