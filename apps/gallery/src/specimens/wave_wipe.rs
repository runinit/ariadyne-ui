use ariadyne_ui::ui::{Button, WaveWipe};
use dioxus::prelude::*;

fn scene(second: bool) -> Element {
    let background = if second {
        "var(--v-olive)"
    } else {
        "var(--v-blue)"
    };
    rsx! {
        div {
            style: "min-height:330px;display:grid;align-content:center;justify-items:center;gap:16px;padding:28px;background:{background};color:var(--v-on-accent);text-align:center",
            strong { style: "font-family:var(--font-display);font-size:30px;line-height:1.15",
                if second { "A rising crest." } else { "A calm surface." }
            }
            p { style: "margin:0;font-size:14px",
                if second { "The next study sweeps into view." } else { "Wait for the tide to turn." }
            }
        }
    }
}

#[component]
pub fn Specimen() -> Element {
    let mut active = use_signal(|| false);
    rsx! {
        div { style: "display:grid;gap:18px;width:100%;min-width:0;max-width:480px",
            WaveWipe { active, first: scene(false), second: scene(true) }
            div { style: "display:flex;flex-wrap:wrap",
                Button {
                    id: "wave-wipe-toggle",
                    aria_pressed: if active() { "true" } else { "false" },
                    onclick: move |_| active.toggle(),
                    "Change scene"
                }
            }
        }
    }
}
