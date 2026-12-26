use ariadyne_ui::ui::{
    Button, ButtonSize, ButtonVariant, PortalField, PortalSize, living_shader::FieldTone,
};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut paused = use_signal(|| false);
    let mut tone = use_signal(|| FieldTone::Balanced);
    let mut size = use_signal(|| PortalSize::Default);
    let pause_label = if paused() {
        "Resume motion"
    } else {
        "Pause motion"
    };

    rsx! {
        div { style: "width: 100%; min-width: 0; display: grid; gap: 16px;",
            PortalField { tone: tone(), size: size(), paused: paused(),
                div { style: "text-align: center; max-width: 340px;",
                    p { style: "font-size: 12px; color: var(--v-text-2); margin: 0 0 12px;",
                        "Room for what comes next"
                    }
                    p { style: "font-family: var(--font-display); font-size: clamp(2rem,5vw,3.5rem); line-height: 1.08; margin: 0;",
                        "An open possibility."
                    }
                }
            }
            div { style: "display: flex; align-items: center; gap: 8px; flex-wrap: wrap;",
                Button {
                    id: "pf-pause",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    aria_pressed: if paused() { "true" } else { "false" },
                    onclick: move |_| paused.toggle(),
                    "{pause_label}"
                }
                for (value, label) in [(FieldTone::Balanced, "Balanced"), (FieldTone::Warm, "Warm"), (FieldTone::Cool, "Cool")] {
                    Button {
                        id: format!("pf-tone-{}", value.as_str()),
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        aria_pressed: if tone() == value { "true" } else { "false" },
                        onclick: move |_| tone.set(value),
                        "{label}"
                    }
                }
                for (value, label) in [(PortalSize::Sm, "Small"), (PortalSize::Default, "Default"), (PortalSize::Lg, "Large")] {
                    Button {
                        id: format!("pf-size-{}", value.as_str()),
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        aria_pressed: if size() == value { "true" } else { "false" },
                        onclick: move |_| size.set(value),
                        "{label}"
                    }
                }
            }
            span { style: "font-size: 13px; color: var(--v-text-2);",
                "Move across the halo. The page keeps its own rhythm."
            }
        }
    }
}
