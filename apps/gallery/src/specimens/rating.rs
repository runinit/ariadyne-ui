use ariadyne_ui::ui::{Button, ButtonSize, ButtonType, Direction, Rating};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut score = use_signal(|| 2u8);
    let mut disabled = use_signal(|| false);
    let mut preview = use_signal(|| false);
    rsx! {
        form { id: "rating-form", style: "display:grid;gap:var(--s-5)",
            Rating {
                label: "Your rating", name: "score", value: score, disabled,
                on_value_change: move |next| score.set(next),
            }
            div { style: "display:flex;flex-wrap:wrap;gap:var(--s-2)",
                Button { size: ButtonSize::Lg, onclick: move |_| score.set(0), "Clear" }
                Button { size: ButtonSize::Lg, aria_pressed: disabled().to_string(), onclick: move |_| disabled.toggle(), "Disable rating" }
                Button { size: ButtonSize::Lg, aria_pressed: preview().to_string(), onclick: move |_| preview.toggle(), "Preview RTL score" }
                Button { size: ButtonSize::Lg, r#type: ButtonType::Reset, "Reset defaults" }
            }
            Rating { label: "Unselected", name: "empty" }
            Direction { Rating { label: "Right to left", name: "rtl", default_value: 3, read_only: preview() } }
            Rating { label: "Disabled", default_value: 3, disabled: true, name: "disabled" }
            Rating { label: "Read-only", default_value: 4, read_only: true }
            Rating { label: "No reviews", read_only: true }
        }
    }
}
