use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut paused = use_signal(|| true);
    let mut direction = use_signal(|| TextRibbonDirection::Forward);
    rsx! {
        div { style: "display:grid;gap:12px;width:100%;max-width:760px;min-width:0",
            Button {
                id: "ribbon-toggle",
                style: "justify-self:start",
                size: ButtonSize::Sm,
                variant: ButtonVariant::Outline,
                onclick: move |_| paused.toggle(),
                if paused() { "Play ribbons" } else { "Pause ribbons" }
            }
            div { style: "display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:12px;align-items:center",
                TextRibbon {
                    id: "ribbon-wave",
                    text: "A little room for wonder",
                    tone: TextRibbonTone::Pink,
                    auto: true,
                    paused: paused(),
                    draggable: true,
                    direction: direction(),
                    on_direction_change: move |next| direction.set(next),
                }
                TextRibbon {
                    text: "Slow turn",
                    shape: TextRibbonShape::Loop,
                    tone: TextRibbonTone::Olive,
                    auto: true,
                    paused: paused(),
                    hover_behavior: TextRibbonHoverBehavior::Slow,
                    font_size: 56.,
                }
                TextRibbon {
                    text: "Over the hill",
                    shape: TextRibbonShape::Arch,
                    curvature: 0.65,
                    tone: TextRibbonTone::Blue,
                    auto: true,
                    paused: paused(),
                    hover_behavior: TextRibbonHoverBehavior::Quicken,
                }
                TextRibbon {
                    id: "ribbon-line",
                    text: "Left and right",
                    shape: TextRibbonShape::Line,
                    guide: false,
                    draggable: true,
                    separator: " / ",
                    font_size: 24.,
                }
                TextRibbon {
                    text: "Round",
                    shape: TextRibbonShape::Circle,
                    tone: TextRibbonTone::Yellow,
                    auto: true,
                    paused: paused(),
                    hover_behavior: TextRibbonHoverBehavior::None,
                    direction: TextRibbonDirection::Backward,
                }
                TextRibbon {
                    text: "Cross paths",
                    shape: TextRibbonShape::FigureEight,
                }
            }
        }
    }
}
