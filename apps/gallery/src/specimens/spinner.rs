use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    rsx! {
        div { style: "display:flex;flex-wrap:wrap;gap:40px;padding:16px 32px",
            Spinner {}
            Spinner { variant: SpinnerVariant::Point }
            Spinner { appearance: SpinnerAppearance::Orbit }
            Spinner { appearance: SpinnerAppearance::Relay, label: "Loading notes" }
            Spinner { paused: true }
        }
    }
}
