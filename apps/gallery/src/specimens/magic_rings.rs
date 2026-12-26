//! Gallery specimen mirroring upstream `MagicRingsExample`.

use ariadyne_ui::ui::{Button, MagicRings, ReferenceFieldTone};
use dioxus::prelude::*;

use super::reference_studies::studio_images;

#[component]
pub fn Specimen() -> Element {
    let mut paused = use_signal(|| false);
    let images: Vec<String> = studio_images().into_iter().map(|img| img.src).collect();
    let is_paused = paused();

    rsx! {
        div { style: "width: 100%; min-width: 0; display: grid; gap: 20px;",
            MagicRings {
                paused: is_paused,
                tone: ReferenceFieldTone::Pink,
                images,
            }
            div { style: "display: flex; gap: 16px; flex-wrap: wrap; align-items: center;",
                Button {
                    aria_pressed: if is_paused { "true" } else { "false" },
                    onclick: move |_| paused.set(!paused()),
                    if is_paused { "Resume effect" } else { "Pause effect" }
                }
                p { style: "margin: 0; flex: 1 1 200px; color: var(--v-text-2); font-size: 14px;",
                    "Move through the rings to gently shift their center. Pause to study the composition."
                }
            }
        }
    }
}
