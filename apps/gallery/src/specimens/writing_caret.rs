use ariadyne_ui::ui::WritingCaret;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut active = use_signal(|| false);
    let mut replay = use_signal(|| 0_u64);
    rsx! {
        div { style: "display:grid;gap:16px;min-width:0;overflow-wrap:anywhere",
            p { style: "margin:0;font-size:28px",
                "A thoughtful beginning"
                WritingCaret { id: "cue", active, replay_key: replay, style: "margin-inline-start:.14em" }
            }
            div { style: "display:flex;gap:12px;flex-wrap:wrap",
                button {
                    id: "replay", style: "min-height:44px",
                    onclick: move |_| {
                        active.set(true);
                        replay += 1;
                    },
                    "Replay caret"
                }
                button {
                    id: "stop", style: "min-height:44px", aria_pressed: (!active()).to_string(),
                    onclick: move |_| active.set(false),
                    "Keep it still"
                }
            }
            div { "Short cue" WritingCaret { id: "short", active, replay_key: replay, blink_count: 2.0, duration: 320.0 } }
            div { "Zero cycles" WritingCaret { active: true, blink_count: 0.0 } }
            div { "Fixed opacity" WritingCaret { active: true, opacity: 0.35 } }
            div { "Styled mark" WritingCaret { active: true, style: "opacity:.6;width:.4em" } }
            div { "data-flow": "off", "Local motion off" WritingCaret { id: "local", active, replay_key: replay } }
        }
    }
}
