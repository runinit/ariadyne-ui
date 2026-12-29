use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut busy = use_signal(|| false);
    let mut plain = use_signal(|| false);
    let mut count = use_signal(|| 0);
    let row = "display:flex;flex-wrap:wrap;gap:12px;align-items:center;margin-bottom:16px";
    rsx! {
        div { style: row,
            Button { "Default" }
            Button { variant: ButtonVariant::Accent, "Accent" }
            Button { variant: ButtonVariant::Secondary, "Secondary" }
            Button { variant: ButtonVariant::Ghost, "Ghost" }
            Button { variant: ButtonVariant::Outline, "Outline" }
            Button { variant: ButtonVariant::Danger, "Danger" }
        }
        div { style: row,
            Button { size: ButtonSize::Sm, "Small" }
            Button { size: ButtonSize::Lg, "Large" }
            Button { shape: ButtonShape::Card, variant: ButtonVariant::Outline, "Card" }
            Button { shape: ButtonShape::Pill, radius: ControlRadius::Soft, "Soft" }
            Button { disabled: true, "Disabled" }
            Button { loading: true, "Loading" }
            Button { loading: true, disabled: true, variant: ButtonVariant::Accent, "Both" }
            Button { loading: true, loading_indicator: rsx! { "…" }, "Custom" }
            Button {
                variant: ButtonVariant::Secondary,
                r#as: move |slot: Slot| rsx! { a { href: "#link", ..slot.attributes, {slot.children} } },
                "Link"
            }
        }
        Button { full_width: true, "Full width" }
        // Changes class, children and state after mounting, which the outline has to survive.
        div { style: row, margin_top: "16px",
            Button {
                id: "action",
                variant: if plain() { ButtonVariant::Ghost } else { ButtonVariant::Accent },
                loading: busy,
                onclick: move |_| count += 1,
                if count() > 0 { b { "Pressed {count}" } } else { "Press" }
            }
            button { id: "busy", onclick: move |_| busy.toggle(), "busy" }
            button { id: "plain", onclick: move |_| plain.toggle(), "plain" }
            form { onsubmit: move |event: FormEvent| { event.prevent_default(); count += 1; },
                Button { id: "submit", r#type: ButtonType::Submit, "Submit" }
            }
        }
    }
}
