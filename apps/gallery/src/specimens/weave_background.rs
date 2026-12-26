use ariadyne_ui::ui::WeaveBackground;
use dioxus::prelude::*;

use super::subtle_background::SubtleBackgroundDemo;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        SubtleBackgroundDemo {
            name: "Weave",
            description: "Softly woven lines bring a little texture to the page.",
            background: use_callback(move |(spacing, opacity)| rsx! { WeaveBackground { spacing, opacity } }),
        }
    }
}
