//! Gallery specimen for `GridBackground`.

use ariadyne_ui::ui::GridBackground;
use dioxus::prelude::*;

use super::subtle_background::SubtleBackgroundDemo;

#[component]
pub fn Specimen() -> Element {
    let background = use_callback(move |(spacing, opacity)| {
        rsx! { GridBackground { spacing, opacity } }
    });

    rsx! {
        SubtleBackgroundDemo {
            name: "Grid",
            description: "Fine rules give everyday work a little structure.",
            background,
        }
    }
}
