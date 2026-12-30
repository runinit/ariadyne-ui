use ariadyne_ui::{theme::Rgb, ui::ColorSwatch};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        div { style: "display:flex;flex-wrap:wrap;align-items:center;gap:var(--s-3)",
            ColorSwatch { id: "swatch-white", color: Rgb::WHITE, label: "Snow" }
            ColorSwatch { color: Rgb::BLACK }
            ColorSwatch { color: Rgb::new(38, 93, 131), aria_hidden: "true" }
            "Ocean"
        }
    }
}
