use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let swatch = "padding:10px 12px";
    rsx! {
        div { style: "display:grid;gap:12px;width:100%;min-width:0",
            Card {
                id: "depth-card",
                variant: CardVariant::Lift,
                size: CardSize::Sm,
                lift: true,
                style: "width:100%;max-width:420px",
                CardWatermark { class: "-cross" }
                CardHeader { style: "margin-bottom:8px",
                    CardTitle { "Depth card" }
                    CardAction { id: "depth-action", "Open" }
                }
                CardContent {
                    CardDescription { "Moves gently toward the pointer." }
                }
                CardFooter { style: "margin-top:10px",
                    span { class: "v-meta", "12 notes" }
                    span { class: "v-meta", "Updated today" }
                }
            }
            div { style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(92px,1fr));gap:8px;width:100%;min-width:0",
                Card { size: CardSize::Sm, style: swatch, CardTitle { "Default" } }
                Card { variant: CardVariant::Pink, size: CardSize::Sm, style: swatch, CardTitle { "Pink" } }
                Card { variant: CardVariant::Yellow, size: CardSize::Sm, style: swatch, CardTitle { "Yellow" } }
                Card { variant: CardVariant::Olive, size: CardSize::Sm, style: swatch, CardTitle { "Olive" } }
                Card { variant: CardVariant::Blue, size: CardSize::Sm, style: swatch, CardTitle { "Blue" } }
                Card { variant: CardVariant::Ink, size: CardSize::Sm, style: swatch, CardTitle { "Ink" } }
                Card { variant: CardVariant::Cream, size: CardSize::Sm, style: swatch, CardTitle { "Cream" } }
                Card { variant: CardVariant::Featured, size: CardSize::Sm, style: swatch, CardTitle { "Featured" } }
                Card { variant: CardVariant::Panel, size: CardSize::Sm, style: swatch, CardTitle { "Panel" } }
            }
            div { style: "display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:10px;width:100%;min-width:0;align-items:start",
                Card {
                    appearance: CardAppearance::Editorial,
                    size: CardSize::Sm,
                    CardCover { style: "min-height:64px",
                        span { class: "v-card__cover-orbit" }
                        span { class: "v-card__cover-label", "01" }
                    }
                    CardContent {
                        span { class: "v-card__eyebrow", "Editorial" }
                        CardTitle { "Quiet notes" }
                        CardDescription { "Clear framing for reading." }
                    }
                }
                Card {
                    appearance: CardAppearance::Project,
                    size: CardSize::Sm,
                    div { class: "v-card__project-head",
                        CardTitle { "Field study" }
                        span { class: "v-card__project-number", "3" }
                    }
                    CardDescription { "Grouped progress and next step." }
                }
                Card {
                    appearance: CardAppearance::Collection,
                    size: CardSize::Sm,
                    CardCover { style: "min-height:64px",
                        span { class: "v-card__stack-page", style: "width:110px;height:44px;padding:8px", "Archive" }
                    }
                    CardTitle { "Reading list" }
                    CardDescription { "A browsable stack of references." }
                }
            }
        }
    }
}
