use ariadyne_ui::ui::{Button, ButtonSize, ButtonVariant, ParticleText, ReferenceTextSize};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut paused = use_signal(|| false);
    let mut replay = use_signal(|| 0_u64);
    let mut fine = use_signal(|| false);
    let mut size = use_signal(|| ReferenceTextSize::Default);

    let pause_label = if paused() {
        "Resume motion"
    } else {
        "Pause motion"
    };
    let density = if fine() { 3.0 } else { 5.0 };
    let particle_size = if fine() { 1.0 } else { 1.7 };

    rsx! {
        div { style: "width: 100%; display: grid; gap: 16px; min-width: 0;",
            ParticleText {
                id: "pt-main",
                text: "Made of ideas",
                density,
                particle_size,
                size: size(),
                paused: paused(),
                replay_key: replay(),
            }
            div { style: "display: flex; gap: 8px; flex-wrap: wrap; align-items: center;",
                Button {
                    id: "pt-pause",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    aria_pressed: if paused() { "true" } else { "false" },
                    onclick: move |_| paused.toggle(),
                    "{pause_label}"
                }
                Button {
                    id: "pt-replay",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| {
                        replay += 1;
                        paused.set(false);
                    },
                    "Replay"
                }
                Button {
                    id: "pt-density-default",
                    size: ButtonSize::Sm,
                    variant: if !fine() { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                    onclick: move |_| fine.set(false),
                    "Default"
                }
                Button {
                    id: "pt-density-fine",
                    size: ButtonSize::Sm,
                    variant: if fine() { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                    onclick: move |_| fine.set(true),
                    "Fine"
                }
                Button {
                    id: "pt-size-sm",
                    size: ButtonSize::Sm,
                    variant: if size() == ReferenceTextSize::Sm { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                    onclick: move |_| size.set(ReferenceTextSize::Sm),
                    "Sm"
                }
                Button {
                    id: "pt-size-default",
                    size: ButtonSize::Sm,
                    variant: if size() == ReferenceTextSize::Default { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                    onclick: move |_| size.set(ReferenceTextSize::Default),
                    "Md"
                }
                Button {
                    id: "pt-size-lg",
                    size: ButtonSize::Sm,
                    variant: if size() == ReferenceTextSize::Lg { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                    onclick: move |_| size.set(ReferenceTextSize::Lg),
                    "Lg"
                }
                span { style: "font-size: 13px; color: var(--v-text-2);",
                    "Move over the letters; particles return to their word."
                }
            }
            ParticleText {
                id: "pt-still-sm",
                text: "Still small fine",
                density: 3.0,
                particle_size: 1.0,
                size: ReferenceTextSize::Sm,
                paused: true,
            }
        }
    }
}
