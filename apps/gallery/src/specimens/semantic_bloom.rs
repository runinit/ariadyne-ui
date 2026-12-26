use ariadyne_ui::ui::{
    Button, ButtonSize, ButtonVariant, SemanticBloom, SemanticBloomControls, SemanticBloomTone,
};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut paused = use_signal(|| true);
    let mut tone = use_signal(SemanticBloomTone::default);
    let mut large = use_signal(|| false);
    let controls = use_signal(|| None::<SemanticBloomControls>);
    let palettes = [
        (SemanticBloomTone::Signature, "Signature"),
        (SemanticBloomTone::Memory, "Memory"),
        (SemanticBloomTone::Together, "Together"),
        (SemanticBloomTone::Ink, "Ink"),
    ];
    rsx! {
        div { style: "width:100%;min-width:0;display:grid;gap:16px;",
            SemanticBloom {
                id: "bloom-main",
                text: "In  bloom",
                tone: tone(),
                paused: paused(),
                controls_ref: controls,
                size: if large() { 1.6 } else { 1.0 },
            }
            div { style: "display:flex;flex-wrap:wrap;gap:8px;",
                for (palette, label) in palettes {
                    Button {
                        id: format!("bloom-{}", palette.as_str()),
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        aria_pressed: if tone() == palette { "true" } else { "false" },
                        onclick: move |_| tone.set(palette),
                        "{label}"
                    }
                }
                Button {
                    id: "bloom-large",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    aria_pressed: if large() { "true" } else { "false" },
                    onclick: move |_| large.toggle(),
                    "Large"
                }
            }
            div { style: "display:flex;flex-wrap:wrap;gap:8px;",
                Button {
                    id: "bloom-play",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    onclick: move |_| paused.toggle(),
                    if paused() { "Play" } else { "Pause" }
                }
                Button {
                    id: "bloom-gather",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    onclick: move |_| {
                        if let Some(handle) = controls() {
                            handle.gather();
                        }
                    },
                    "Gather"
                }
                Button {
                    id: "bloom-scatter",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    onclick: move |_| {
                        if let Some(handle) = controls() {
                            handle.scatter();
                        }
                    },
                    "Scatter"
                }
                Button {
                    id: "bloom-reset",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    onclick: move |_| {
                        if let Some(handle) = controls() {
                            handle.reset();
                        }
                    },
                    "Reset"
                }
            }
        }
    }
}
