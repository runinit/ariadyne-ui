//! Gallery specimen for [`ContoursBackground`].

use ariadyne_ui::ui::ContoursBackground;
use dioxus::prelude::*;

use super::subtle_background::SubtleBackgroundDemo;

#[component]
pub fn Specimen() -> Element {
    let background = use_callback(move |(spacing, opacity)| {
        rsx! {
            ContoursBackground { spacing, opacity }
        }
    });

    rsx! {
        SubtleBackgroundDemo {
            name: "Contours",
            description: "Quiet contour lines make space for ideas to take shape.",
            background,
        }
    }
}
