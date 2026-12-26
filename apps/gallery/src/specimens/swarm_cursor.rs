use super::reference_studies::studio_images;
use ariadyne_ui::ui::{Button, SwarmCursor};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut paused = use_signal(|| false);
    let images = studio_images().into_iter().map(|image| image.src).collect::<Vec<_>>();
    rsx! {
        div { style: "width:100%;min-width:0;display:grid;gap:20px",
            SwarmCursor { paused: paused(), images }
            div { style: "display:flex;gap:16px;flex-wrap:wrap;align-items:center",
                Button {
                    aria_pressed: paused().to_string(),
                    onclick: move |_| paused.toggle(),
                    if paused() { "Resume effect" } else { "Pause effect" }
                }
                p { style: "margin:0;flex:1 1 200px;color:var(--v-text-2);font-size:14px",
                    "Move inside the field. Click or tap to scatter the seeds; they gather again around your pointer."
                }
            }
        }
    }
}
