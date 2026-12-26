//! Gallery specimen mirroring upstream `MetaBallsExample` in `reference-effects.tsx`.

use ariadyne_ui::ui::{Button, MetaBalls, ReferenceFieldTone};
use dioxus::prelude::*;

use super::reference_studies::studio_images;

#[component]
pub fn Specimen() -> Element {
    let mut paused = use_signal(|| false);
    let images = studio_images()
        .into_iter()
        .map(|image| image.src)
        .collect::<Vec<_>>();

    rsx! {
        div { style: "width:100%;min-width:0;display:grid;gap:20px",
            MetaBalls {
                paused: paused(),
                tone: ReferenceFieldTone::Pink,
                images,
            }
            div { style: "display:flex;gap:16px;flex-wrap:wrap;align-items:center",
                Button {
                    aria_pressed: if paused() { "true" } else { "false" },
                    onclick: move |_| paused.set(!paused()),
                    if paused() { "Resume effect" } else { "Pause effect" }
                }
                p { style: "margin:0;flex:1 1 200px;color:var(--v-text-2);font-size:14px",
                    "Move or tap to add a local body. Nearby shapes meet and separate through liquid contours."
                }
            }
        }
    }
}
