use ariadyne_ui::ui::{Button, PixelSwap};
use dioxus::prelude::*;

fn study(color: &str, caption: &str) -> Element {
    rsx! {
        div {
            style: "display:grid;place-items:center;min-height:320px;padding:32px;background:var(--v-{color});color:var(--v-on-accent);text-align:center",
            strong { "{caption}" }
        }
    }
}

#[component]
pub fn Specimen() -> Element {
    let mut active = use_signal(|| false);
    rsx! {
        div { style: "display:grid;gap:20px;width:100%;min-width:0",
            PixelSwap {
                active,
                first: study("pink", "A seed of an idea."),
                second: study("blue", "Something taking shape."),
            }
            Button {
                id: "pixel-toggle",
                aria_pressed: if active() { "true" } else { "false" },
                onclick: move |_| active.toggle(),
                "Swap the study"
            }
        }
    }
}
