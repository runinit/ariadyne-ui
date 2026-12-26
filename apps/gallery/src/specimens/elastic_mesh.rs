//! Specimen mirroring upstream `ElasticMeshExample` in `reference-effects.tsx`.

use ariadyne_ui::ui::{Button, ElasticMesh, ReferenceFieldTone};
use dioxus::prelude::*;

use super::reference_studies::studio_images;

#[component]
pub fn Specimen() -> Element {
    let mut paused = use_signal(|| false);
    let images: Vec<String> = studio_images().into_iter().map(|img| img.src).collect();

    rsx! {
        div {
            style: "width: 100%; min-width: 0; display: grid; gap: 20px;",
            ElasticMesh {
                paused: paused(),
                tone: ReferenceFieldTone::Pink,
                images,
            }
            div {
                style: "display: flex; gap: 16px; flex-wrap: wrap; align-items: center;",
                Button {
                    "aria-pressed": if paused() { "true" } else { "false" },
                    onclick: move |_| paused.set(!paused()),
                    if paused() { "Resume effect" } else { "Pause effect" }
                }
                p {
                    style: "margin: 0; flex: 1 1 200px; color: var(--v-text-2); font-size: 14px;",
                    "Move across the printed sheet to stretch its mesh. Leave the field and it settles back."
                }
            }
        }
    }
}
