use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut paused = use_signal(|| false);
    let mut replay = use_signal(|| 0_u64);
    let mut size = use_signal(ReferenceTextSize::default);

    let is_paused = paused();
    let current_size = size();
    let trigger = "min-height:40px;padding:6px 12px;border:1px solid var(--v-border);border-radius:var(--r-md);background:var(--v-surface);color:var(--v-text);font-size:13px;line-height:18px;cursor:pointer";

    rsx! {
        div { style: "display:grid;gap:12px;width:100%;min-width:0",
            ZoomWords {
                id: "zoom-sm",
                text: "A quiet room to think.",
                size: ReferenceTextSize::Sm,
                paused: is_paused,
                replay_key: replay(),
            }
            ZoomWords {
                id: "zoom-main",
                text: "Follow every word closely.",
                size: current_size,
                paused: is_paused,
                replay_key: replay(),
            }
            div { style: "display:flex;gap:8px;flex-wrap:wrap;align-items:center",
                button {
                    id: "zoom-pause",
                    r#type: "button",
                    style: trigger,
                    "aria-pressed": if is_paused { "true" } else { "false" },
                    onclick: move |_| paused.toggle(),
                    if is_paused { "Resume motion" } else { "Pause motion" }
                }
                button {
                    id: "zoom-replay",
                    r#type: "button",
                    style: trigger,
                    onclick: move |_| {
                        let next = *replay.peek() + 1;
                        replay.set(next);
                        paused.set(false);
                    },
                    "Replay"
                }
                button {
                    id: "zoom-size-sm",
                    r#type: "button",
                    style: trigger,
                    "aria-pressed": if current_size == ReferenceTextSize::Sm { "true" } else { "false" },
                    onclick: move |_| size.set(ReferenceTextSize::Sm),
                    "Sm"
                }
                button {
                    id: "zoom-size-default",
                    r#type: "button",
                    style: trigger,
                    "aria-pressed": if current_size == ReferenceTextSize::Default { "true" } else { "false" },
                    onclick: move |_| size.set(ReferenceTextSize::Default),
                    "Default"
                }
                button {
                    id: "zoom-size-lg",
                    r#type: "button",
                    style: trigger,
                    "aria-pressed": if current_size == ReferenceTextSize::Lg { "true" } else { "false" },
                    onclick: move |_| size.set(ReferenceTextSize::Lg),
                    "Lg"
                }
            }
        }
    }
}
