use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut paused = use_signal(|| false);
    let mut replay = use_signal(|| 0_u64);
    let mut size = use_signal(ReferenceTextSize::default);
    let mut memory = use_signal(|| false);

    let is_paused = paused();
    let current_size = size();
    let is_memory = memory();
    let trigger = "min-height:40px;padding:6px 12px;border:1px solid var(--v-border);border-radius:var(--r-md);background:var(--v-surface);color:var(--v-text);font-size:13px;line-height:18px;cursor:pointer";

    rsx! {
        div { style: "display:grid;gap:12px;width:100%;min-width:0",
            CaretSwap {
                id: "caret-sm",
                from_text: "Before",
                to_text: "A place to remember.",
                size: ReferenceTextSize::Sm,
                paused: is_paused,
                replay_key: replay(),
            }
            CaretSwap {
                id: "caret-main",
                from_text: "Another open tab?",
                to_text: if is_memory { "A place to remember." } else { "A little room to think." },
                size: current_size,
                paused: is_paused,
                replay_key: replay(),
            }
            div { style: "display:flex;gap:8px;flex-wrap:wrap;align-items:center",
                button {
                    id: "caret-pause",
                    r#type: "button",
                    style: trigger,
                    "aria-pressed": if is_paused { "true" } else { "false" },
                    onclick: move |_| paused.toggle(),
                    if is_paused { "Resume motion" } else { "Pause motion" }
                }
                button {
                    id: "caret-replay",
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
                    id: "caret-variant",
                    r#type: "button",
                    style: trigger,
                    "aria-pressed": if is_memory { "true" } else { "false" },
                    onclick: move |_| memory.toggle(),
                    if is_memory { "Default phrase" } else { "Memory phrase" }
                }
                button {
                    id: "caret-size-sm",
                    r#type: "button",
                    style: trigger,
                    "aria-pressed": if current_size == ReferenceTextSize::Sm { "true" } else { "false" },
                    onclick: move |_| size.set(ReferenceTextSize::Sm),
                    "Sm"
                }
                button {
                    id: "caret-size-default",
                    r#type: "button",
                    style: trigger,
                    "aria-pressed": if current_size == ReferenceTextSize::Default { "true" } else { "false" },
                    onclick: move |_| size.set(ReferenceTextSize::Default),
                    "Default"
                }
                button {
                    id: "caret-size-lg",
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
