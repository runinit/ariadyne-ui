use cojeev_ui::ui::{Button, ButtonVariant, ImageTrail};
use dioxus::prelude::*;

use super::reference_studies::studio_images;

#[component]
pub fn Specimen() -> Element {
    let mut paused = use_signal(|| false);
    let images: Vec<String> = studio_images().into_iter().map(|img| img.src).collect();

    rsx! {
        div {
            style: "display:grid;width:100%;gap:16px",
            ImageTrail {
                paused: paused(),
                images,
                div {
                    style: "max-width:340px;padding:18px",
                    p {
                        style: "margin:0;color:var(--v-ink);font-size:14px;line-height:1.45",
                        "Move across the field to leave a trail of shape studies. Tap to place one impression."
                    }
                }
            }
            div {
                style: "display:flex;gap:12px;flex-wrap:wrap",
                Button {
                    variant: ButtonVariant::Secondary,
                    aria_pressed: if paused() { "true" } else { "false" },
                    onclick: move |_| paused.set(!paused()),
                    if paused() { "Resume effect" } else { "Pause effect" }
                }
            }
        }
    }
}
