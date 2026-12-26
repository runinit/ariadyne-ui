use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut shown = use_signal(|| true);
    let presets = [
        PresencePreset::Fade,
        PresencePreset::Rise,
        PresencePreset::Slide,
        PresencePreset::Scale,
        PresencePreset::Settle,
        PresencePreset::Soften,
        PresencePreset::Focus,
        PresencePreset::Mask,
    ];
    rsx! {
        button { id: "toggle", display: "block", height: "24px", onclick: move |_| shown.toggle(), "toggle" }
        div { style: "display:grid;align-items:start;grid-template-columns:repeat(4,68px);gap:12px;margin-top:16px;min-height:180px",
            for preset in presets {
                MotionPresence { present: shown,
                    MotionSurface { preset, style: "background:var(--v-pink);padding:16px;height:64px", "Note" }
                }
            }
            MotionPresence { present: shown,
                MotionSurface {
                    r#as: move |slot: Slot| rsx! { p { ..slot.attributes, {slot.children} } },
                    delay: 0.1,
                    exit_delay: 0.1,
                    exit_duration: 0.3,
                    "As a paragraph"
                }
            }
        }
    }
}
