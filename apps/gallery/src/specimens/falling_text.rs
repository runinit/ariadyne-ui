use ariadyne_ui::ui::{Button, ButtonSize, ButtonVariant, FallingText, ReferenceTextSize};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut paused = use_signal(|| false);
    let mut replay = use_signal(|| 0_u64);
    let mut size = use_signal(|| ReferenceTextSize::Default);
    let mut gentle = use_signal(|| false);

    let gravity = if gentle() { 500.0 } else { 1200.0 };
    let pause_label = if paused() {
        "Resume motion"
    } else {
        "Pause motion"
    };
    let gravity_label = if gentle() { "Gentle" } else { "Default" };

    rsx! {
        div { style: "display:grid;gap:12px;width:100%;min-width:0",
            FallingText {
                id: "ft-main",
                text: "Let the rigid ways of working fall away.",
                gravity,
                size: size(),
                paused: paused(),
                replay_key: replay(),
            }
            div { style: "display:flex;gap:8px;flex-wrap:wrap;align-items:center",
                Button {
                    id: "ft-pause",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    "aria-pressed": if paused() { "true" } else { "false" },
                    onclick: move |_| paused.toggle(),
                    "{pause_label}"
                }
                Button {
                    id: "ft-replay",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| {
                        let next = replay.peek().wrapping_add(1);
                        replay.set(next);
                        paused.set(false);
                    },
                    "Replay"
                }
                Button {
                    id: "ft-size-sm",
                    size: ButtonSize::Sm,
                    variant: if size() == ReferenceTextSize::Sm {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Outline
                    },
                    onclick: move |_| size.set(ReferenceTextSize::Sm),
                    "Small"
                }
                Button {
                    id: "ft-size-default",
                    size: ButtonSize::Sm,
                    variant: if size() == ReferenceTextSize::Default {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Outline
                    },
                    onclick: move |_| size.set(ReferenceTextSize::Default),
                    "Default"
                }
                Button {
                    id: "ft-size-lg",
                    size: ButtonSize::Sm,
                    variant: if size() == ReferenceTextSize::Lg {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Outline
                    },
                    onclick: move |_| size.set(ReferenceTextSize::Lg),
                    "Large"
                }
                Button {
                    id: "ft-gravity",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    "aria-pressed": if gentle() { "true" } else { "false" },
                    onclick: move |_| gentle.toggle(),
                    "{gravity_label}"
                }
            }
            FallingText {
                id: "ft-small",
                text: "Small calm words settle cleanly.",
                gravity: 500.0,
                size: ReferenceTextSize::Sm,
                paused: true,
            }
        }
    }
}
