//! Gallery specimen for `SproutsBackground`.

use ariadyne_ui::ui::SproutsBackground;
use dioxus::prelude::*;

use super::subtle_background::SubtleBackgroundDemo;

#[component]
pub fn Specimen() -> Element {
    let background = use_callback(move |(spacing, opacity)| {
        rsx! {
            SproutsBackground { spacing, opacity }
        }
    });

    rsx! {
        SubtleBackgroundDemo {
            name: "Sprouts",
            description: "Small botanical marks give new thoughts room to grow.",
            background,
        }
    }
}
