use ariadyne_ui::ui::{icons, *};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut active = use_signal(|| false);
    let mut open = use_signal(|| false);
    let row = "display:flex;flex-wrap:wrap;gap:10px;align-items:center;margin-bottom:14px";
    let btn = "display:inline-flex;align-items:center;gap:6px;min-height:44px;padding:0 12px;border:1px solid var(--v-border);border-radius:10px;background:var(--v-paper);color:var(--v-ink);font-size:13px";
    rsx! {
        div { style: row,
            button { id: "preset-auto", r#type: "button", style: btn,
                AnimatedIcon { icon: icons::CHECK }
                "Auto"
            }
            button { id: "preset-tremor", r#type: "button", style: btn,
                AnimatedIcon { icon: icons::BELL, preset: IconMotion::Tremor }
                "Tremor"
            }
            button { id: "preset-draw", r#type: "button", style: btn,
                AnimatedIcon { icon: icons::CAMERA, preset: IconMotion::Draw }
                "Draw"
            }
            button { id: "preset-spin", r#type: "button", style: btn,
                AnimatedIcon { icon: icons::LOADER, preset: IconMotion::Spin }
                "Spin"
            }
            button { id: "preset-bounce", r#type: "button", style: btn,
                AnimatedIcon { icon: icons::ARROW_RIGHT, preset: IconMotion::Bounce }
                "Bounce"
            }
            button { id: "preset-validation", r#type: "button", style: btn,
                AnimatedIcon { icon: icons::ALERT_CIRCLE, preset: IconMotion::Validation }
                "Valid"
            }
            button { id: "preset-pulse", r#type: "button", style: btn,
                AnimatedIcon { icon: icons::HEART, preset: IconMotion::Pulse }
                "Pulse"
            }
            button { id: "preset-none", r#type: "button", style: btn,
                AnimatedIcon { icon: icons::STAR, preset: IconMotion::None }
                "None"
            }
        }
        div { style: row,
            button {
                id: "btn-active",
                r#type: "button",
                style: btn,
                aria_pressed: if active() { "true" } else { "false" },
                onclick: move |_| active.toggle(),
                AnimatedIcon { icon: icons::HEART, preset: IconMotion::Pulse, active: active() }
                if active() { "Active" } else { "Idle" }
            }
            button { id: "btn-loader-active", r#type: "button", style: btn,
                AnimatedIcon { icon: icons::LOADER_CIRCLE, active: true }
                "Sync"
            }
            button { id: "btn-suppressed", r#type: "button", style: btn,
                AnimatedIcon { icon: icons::DOWNLOAD, amplitude: 0.0 }
                "Zero amp"
            }
            button { id: "btn-custom", r#type: "button", style: btn,
                AnimatedIcon {
                    icon: icons::CAMERA,
                    preset: IconMotion::Draw,
                    duration: 0.8,
                    ease: IconEase::Linear,
                    treatment: IconTreatment::Duotone,
                    tone: IconTone::Pink,
                }
                "Duotone"
            }
            button { id: "btn-disabled", r#type: "button", style: btn, disabled: true,
                AnimatedIcon { icon: icons::BELL }
                "Disabled"
            }
        }
        div { style: row,
            button {
                id: "chev-toggle",
                r#type: "button",
                style: btn,
                aria_expanded: if open() { "true" } else { "false" },
                onclick: move |_| open.toggle(),
                "Details"
                StateChevron { direction: StateChevronDirection::Down }
            }
            button {
                id: "chev-right-toggle",
                r#type: "button",
                style: btn,
                "data-state": if open() { "open" } else { "closed" },
                onclick: move |_| open.toggle(),
                "Branch"
                StateChevron { direction: StateChevronDirection::Right }
            }
            span { style: "display:inline-flex;align-items:center;gap:8px;padding:0 8px",
                StateChevron { id: "chev-down-closed", open: false }
                StateChevron { id: "chev-down-open", open: true }
                StateChevron { id: "chev-right-closed", open: false, direction: StateChevronDirection::Right }
                StateChevron { id: "chev-right-open", open: true, direction: StateChevronDirection::Right }
            }
        }
    }
}
