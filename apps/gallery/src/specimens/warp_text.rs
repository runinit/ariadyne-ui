use ariadyne_ui::ui::*;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut paused = use_signal(|| false);
    let mut size = use_signal(ReferenceTextSize::default);
    let mut strong = use_signal(|| false);

    let is_paused = paused();
    let current_size = size();
    let is_strong = strong();
    let trigger = "min-height:40px;padding:6px 12px;border:1px solid var(--v-border);border-radius:var(--r-md);background:var(--v-surface);color:var(--v-text);font-size:13px;line-height:18px;cursor:pointer";

    rsx! {
        div { style: "display:grid;gap:12px;width:100%;min-width:0",
            WarpText {
                id: "warp-sm",
                text: "Soft heat",
                size: ReferenceTextSize::Sm,
                strength: 8.0,
                speed: 0.9,
                paused: is_paused,
            }
            WarpText {
                id: "warp-main",
                text: "A soft surface shifts without losing the line.",
                size: current_size,
                strength: if is_strong { 20.0 } else { 12.0 },
                speed: if is_strong { 1.8 } else { 1.0 },
                paused: is_paused,
            }
            div { style: "display:flex;gap:8px;flex-wrap:wrap;align-items:center",
                button {
                    id: "warp-pause",
                    r#type: "button",
                    style: trigger,
                    "aria-pressed": if is_paused { "true" } else { "false" },
                    onclick: move |_| paused.toggle(),
                    if is_paused { "Resume motion" } else { "Pause motion" }
                }
                button {
                    id: "warp-strength",
                    r#type: "button",
                    style: trigger,
                    "aria-pressed": if is_strong { "true" } else { "false" },
                    onclick: move |_| strong.toggle(),
                    if is_strong { "Default warp" } else { "Strong warp" }
                }
                button {
                    id: "warp-size-sm",
                    r#type: "button",
                    style: trigger,
                    "aria-pressed": if current_size == ReferenceTextSize::Sm { "true" } else { "false" },
                    onclick: move |_| size.set(ReferenceTextSize::Sm),
                    "Sm"
                }
                button {
                    id: "warp-size-default",
                    r#type: "button",
                    style: trigger,
                    "aria-pressed": if current_size == ReferenceTextSize::Default { "true" } else { "false" },
                    onclick: move |_| size.set(ReferenceTextSize::Default),
                    "Default"
                }
                button {
                    id: "warp-size-lg",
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
