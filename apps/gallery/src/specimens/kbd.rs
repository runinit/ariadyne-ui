use ariadyne_ui::{Slot, ui::*};
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let row = "display:flex;flex-wrap:wrap;gap:8px;align-items:center;margin-bottom:16px";
    rsx! {
        p { style: "margin:0 0 16px;font-size:14px;line-height:1.6",
            "Open search with "
            Kbd { id: "kbd-cmd", "⌘" }
            " "
            Kbd { "K" }
            ". Use "
            Kbd { "Esc" }
            " to close it."
        }
        div { style: row,
            Kbd { id: "kbd-ctrl", "Ctrl" }
            span { style: "font-size:12px", "+" }
            Kbd { "Shift" }
            span { style: "font-size:12px", "+" }
            Kbd { "P" }
            span { style: "margin-inline:8px;font-size:12px", "·" }
            Kbd { "Enter" }
            Kbd { "Tab" }
            Kbd { "Space" }
            Kbd { "↑" }
            Kbd { "↓" }
        }
        div { style: row,
            Kbd {
                id: "kbd-as-span",
                r#as: |slot: Slot| rsx! { span { ..slot.attributes, {slot.children} } },
                "As span"
            }
            Kbd { class: "custom-kbd", style: "letter-spacing:0.06em", "Option" }
            Kbd { aria_label: "Delete key", "⌫" }
        }
    }
}
