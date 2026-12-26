use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut paused = use_signal(|| false);
    let mut replay = use_signal(|| 0_u64);
    let mut pulse = use_signal(|| 0_u64);
    let mut focused = use_signal(|| false);
    let mut size = use_signal(|| ReferenceTextSize::Default);

    let ring_count = if focused() { 4.0 } else { 8.0 };
    let current_size = size();

    let toggle_variant = |active: bool| {
        if active {
            ButtonVariant::Accent
        } else {
            ButtonVariant::Outline
        }
    };

    rsx! {
        div { style: "width:100%;max-width:960px;display:grid;gap:16px;min-width:0",
            div { style: "display:flex;gap:8px;flex-wrap:wrap;align-items:center",
                Button {
                    id: "vortex-pause",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    "aria-pressed": if paused() { "true" } else { "false" },
                    onclick: move |_| paused.set(!paused()),
                    if paused() { "Resume motion" } else { "Pause motion" }
                }
                Button {
                    id: "vortex-pulse",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| pulse.set(pulse() + 1),
                    "Gather rings"
                }
                Button {
                    id: "vortex-replay",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    onclick: move |_| {
                        replay.set(replay() + 1);
                        paused.set(false);
                    },
                    "Replay"
                }
                Button {
                    id: "vortex-rings-orbit",
                    size: ButtonSize::Sm,
                    variant: toggle_variant(!focused()),
                    onclick: move |_| focused.set(false),
                    "Orbit"
                }
                Button {
                    id: "vortex-rings-focused",
                    size: ButtonSize::Sm,
                    variant: toggle_variant(focused()),
                    onclick: move |_| focused.set(true),
                    "Focused"
                }
                Button {
                    id: "vortex-size-sm",
                    size: ButtonSize::Sm,
                    variant: toggle_variant(current_size == ReferenceTextSize::Sm),
                    onclick: move |_| size.set(ReferenceTextSize::Sm),
                    "Sm"
                }
                Button {
                    id: "vortex-size-default",
                    size: ButtonSize::Sm,
                    variant: toggle_variant(current_size == ReferenceTextSize::Default),
                    onclick: move |_| size.set(ReferenceTextSize::Default),
                    "Default"
                }
                Button {
                    id: "vortex-size-lg",
                    size: ButtonSize::Sm,
                    variant: toggle_variant(current_size == ReferenceTextSize::Lg),
                    onclick: move |_| size.set(ReferenceTextSize::Lg),
                    "Lg"
                }
            }
            div { style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:16px;min-width:0",
                TypographyVortex {
                    key: "{replay}",
                    id: "vortex-main",
                    text: "Ideas find their orbit",
                    rings: ring_count,
                    size: current_size,
                    paused: paused(),
                    pulse: pulse(),
                }
                TypographyVortex {
                    id: "vortex-focused",
                    text: "Focused orbit",
                    rings: 4.0,
                    size: ReferenceTextSize::Sm,
                    paused: true,
                }
            }
        }
    }
}
