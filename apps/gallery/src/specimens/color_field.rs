use ariadyne_ui::ui::{Button, ButtonSize, ButtonType, ColorField};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut accent = use_signal(|| "#536Ad1".to_string());
    rsx! {
        form { id: "color-form", style: "display:grid;gap:var(--s-5);width:min(100%,22rem)",
            ColorField {
                label: "Brand accent",
                name: "accent",
                required: true,
                value: accent,
                on_value_change: move |next| accent.set(next),
            }
            ColorField { label: "Border", name: "border", default_value: "#582" }
            ColorField { label: "Shadow (optional)", name: "shadow" }
            ColorField { label: "Highlight", default_value: "#f9" }
            ColorField { label: "Paper", default_value: "#fff", readonly: true }
            ColorField { label: "Ink", name: "ink", default_value: "#242424", disabled: true }
            Button { size: ButtonSize::Lg, r#type: ButtonType::Reset, "Reset fields" }
        }
    }
}
