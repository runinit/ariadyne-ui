use ariadyne_ui::{theme::Rgb, ui::ColorContrast};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        for ink in [Rgb::BLACK, Rgb::new(112, 120, 125), Rgb::WHITE] {
            div {
                "{ink.to_hex()} on white "
                ColorContrast { foreground: ink, background: Rgb::WHITE }
            }
        }
    }
}
