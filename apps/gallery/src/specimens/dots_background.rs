//! Gallery specimen for `dots-background`.

use cojeev_ui::ui::DotsBackground;
use dioxus::prelude::*;

use super::subtle_background::SubtleBackgroundDemo;

#[component]
pub fn Specimen() -> Element {
    let background = use_callback(move |(spacing, opacity)| {
        rsx! { DotsBackground { spacing, opacity } }
    });

    rsx! {
        SubtleBackgroundDemo {
            name: "Dots",
            description: "A light rhythm of dots leaves your notes in focus.",
            background,
        }
    }
}
