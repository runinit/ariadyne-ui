use ariadyne_ui::ui::FoldsBackground;
use dioxus::prelude::*;

use super::subtle_background::SubtleBackgroundDemo;

#[component]
pub fn Specimen() -> Element {
    let background = use_callback(move |(spacing, opacity)| {
        rsx! {
            FoldsBackground { spacing, opacity }
        }
    });

    rsx! {
        SubtleBackgroundDemo {
            name: "Folds",
            description: "Subtle paper folds add depth without getting in the way.",
            background,
        }
    }
}
