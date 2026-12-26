use ariadyne_ui::ui::{Button, ButtonVariant, GrainDissolve};
use dioxus::prelude::*;

fn study(color: &str, title: &str, caption: &str) -> Element {
    rsx! {
        div {
            style: "display:grid;align-content:center;gap:16px;min-height:330px;padding:28px;background:var(--v-{color});color:var(--v-on-accent);text-align:center",
            strong { style: "font-family:var(--font-display);font-size:30px;line-height:1.15", "{title}" }
            p { style: "margin:0;font-size:14px", "{caption}" }
        }
    }
}

#[component]
pub fn Specimen() -> Element {
    let mut active = use_signal(|| false);
    let mut paused = use_signal(|| false);
    rsx! {
        div { style: "display:grid;gap:18px;width:100%;min-width:0;grid-template-columns:minmax(0,1fr)",
            GrainDissolve {
                active: active(),
                paused: paused(),
                first: study("pink", "A seed of an idea.", "Begin with something small."),
                second: study("blue", "A little more possibility.", "One thought, taking shape."),
            }
            div { style: "display:flex;flex-wrap:wrap;gap:12px",
                Button {
                    id: "grain-toggle",
                    "aria-pressed": if active() { "true" } else { "false" },
                    onclick: move |_| active.toggle(),
                    "Change scene"
                }
                Button {
                    variant: ButtonVariant::Secondary,
                    "aria-pressed": if paused() { "true" } else { "false" },
                    onclick: move |_| paused.toggle(),
                    if paused() { "Enable transition" } else { "Use still transitions" }
                }
            }
        }
    }
}
