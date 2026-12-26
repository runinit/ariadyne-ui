use ariadyne_ui::ui::*;
use dioxus::prelude::*;

const SAMPLE_SVG: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 160 120'%3E%3Crect width='160' height='120' fill='%232e6fa8'/%3E%3Ccircle cx='120' cy='38' r='22' fill='%23f4d35e'/%3E%3Cpath d='M0 88 L48 52 L92 84 L126 60 L160 92 L160 120 L0 120 Z' fill='%235b7c4f'/%3E%3C/svg%3E";

#[component]
pub fn Specimen() -> Element {
    let mut square = use_signal(|| false);
    let ratio = if square() { 1.0 } else { 16.0 / 9.0 };
    let label = if square() { "1:1" } else { "16:9" };
    let next_label = if square() {
        "Switch to 16:9"
    } else {
        "Switch to 1:1"
    };

    rsx! {
        div { style: "display:grid;gap:12px;width:100%;min-width:0",
            div { style: "display:flex;align-items:center;justify-content:space-between;gap:8px;flex-wrap:wrap",
                Button {
                    id: "ratio-toggle",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    onclick: move |_| square.toggle(),
                    "{next_label}"
                }
                span {
                    id: "ratio-readout",
                    style: "font-size:var(--fs-small);color:var(--v-text-2);font-variant-numeric:tabular-nums",
                    "Active ratio: {label}"
                }
            }
            div { style: "width:100%;max-width:240px",
                AspectRatio {
                    id: "frame-ratio",
                    variant: AspectRatioVariant::Pink,
                    ratio,
                    Shape { class: "v-wm", name: ShapeName::Star4 }
                    span { "{label} · frame" }
                }
            }
            div { style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(100px,1fr));gap:8px;width:100%;min-width:0",
                AspectRatio { id: "variant-default", ratio: 16.0 / 9.0, span { "Default" } }
                AspectRatio { variant: AspectRatioVariant::Pink, ratio: 16.0 / 9.0, span { "Pink" } }
                AspectRatio { variant: AspectRatioVariant::Yellow, ratio: 16.0 / 9.0, span { "Yellow" } }
                AspectRatio { variant: AspectRatioVariant::Blue, ratio: 16.0 / 9.0, span { "Blue" } }
                AspectRatio { variant: AspectRatioVariant::Olive, ratio: 16.0 / 9.0, span { "Olive" } }
            }
            div { style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(96px,1fr));gap:8px;width:100%;min-width:0;align-items:start",
                AspectRatio { id: "ratio-media", ratio: 4.0 / 3.0,
                    img { src: SAMPLE_SVG, alt: "Sample landscape artwork" }
                }
                AspectRatio { variant: AspectRatioVariant::Blue, ratio: 1.0,
                    Shape { class: "v-wm", name: ShapeName::Blob4 }
                    span { "1:1" }
                }
                AspectRatio { variant: AspectRatioVariant::Olive, ratio: 21.0 / 9.0,
                    span { "21:9" }
                }
            }
        }
    }
}
