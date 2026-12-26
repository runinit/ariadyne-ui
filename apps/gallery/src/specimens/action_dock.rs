use ariadyne_ui::ui::action_dock::ActionDock;
use dioxus::prelude::*;

#[component]
pub fn Specimen() -> Element {
    let mut assembled = use_signal(|| true);
    let is_assembled = assembled();
    let plain_trigger = "min-width:96px;padding:6px 12px;border:1px solid var(--v-border);border-radius:var(--r-md);background:var(--v-surface);color:var(--v-text);font-size:13px;line-height:18px;cursor:pointer";

    rsx! {
        div { style: "display:grid;gap:12px;width:100%;max-width:440px;min-width:0;margin-inline:auto",
            div { style: "display:flex;align-items:center;gap:6px;flex-wrap:wrap",
                button {
                    id: "toggle-assembled",
                    r#type: "button",
                    style: plain_trigger,
                    "aria-pressed": if !is_assembled { "true" } else { "false" },
                    onclick: move |_| assembled.toggle(),
                    if is_assembled { "Scatter" } else { "Assemble" }
                }
            }

            ActionDock { assembled: is_assembled }
        }
    }
}
