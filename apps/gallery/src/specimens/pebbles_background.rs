//! Gallery specimen for `PebblesBackground`.

use ariadyne_ui::ui::PebblesBackground;
use dioxus::prelude::*;

use super::subtle_background::SubtleBackgroundDemo;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        SubtleBackgroundDemo {
            name: "Pebbles",
            description: "Scattered organic outlines keep the surface gently irregular.",
            background: use_callback(move |(spacing, opacity)| {
                rsx! {
                    PebblesBackground { spacing, opacity }
                }
            }),
        }
    }
}
