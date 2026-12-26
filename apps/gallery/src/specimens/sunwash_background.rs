use ariadyne_ui::ui::SunwashBackground;
use dioxus::prelude::*;

use super::subtle_background::SubtleBackgroundDemo;

#[component]
pub fn Specimen() -> Element {
    let background =
        use_callback(move |(spacing, opacity)| rsx! { SunwashBackground { spacing, opacity } });
    rsx! {
        SubtleBackgroundDemo {
            name: "Sunwash",
            description: "A broad wash of light sits quietly behind your work.",
            background,
        }
    }
}
