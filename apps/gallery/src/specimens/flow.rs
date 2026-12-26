//! The travelling surface on its own: one group per character, before any component uses it.

use ariadyne_ui::motion::{FlowOptions, use_flow_group};
use dioxus::prelude::*;

#[component]
fn Group(flow: &'static str) -> Element {
    let mut active = use_signal(|| 0);
    let mount = use_flow_group(FlowOptions::default());
    rsx! {
        div { "data-flow": flow,
            div { onmounted: mount, "data-flow-group": "", "data-group": flow, display: "inline-flex", gap: "4px",
                for (i, name) in ["One", "Second", "A third"].into_iter().enumerate() {
                    button {
                        key: "{name}",
                        r#type: "button",
                        aria_pressed: if active() == i { "true" } else { "false" },
                        onclick: move |_| active.set(i),
                        {name}
                    }
                }
            }
        }
    }
}

#[component]
pub fn Specimen() -> Element {
    rsx! {
        div { style: "display:grid;gap:8px",
            for flow in ["glide", "stretch", "jelly", "comet", "drop", "rubber", "pebble", "ripple", "halo"] {
                Group { key: "{flow}", flow }
            }
        }
    }
}
