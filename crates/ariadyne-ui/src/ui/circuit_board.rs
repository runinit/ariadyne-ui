//! An original ARIADYNE routing diagram with optional one-shot signal traces.

use super::border_beam::use_trace_replay;
use crate::attributes::merge;
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Shows how named sources feed one hub and which destinations receive its signal.
/// Empty branches are omitted. All labels remain selectable and wrap in place.
#[component]
pub fn CircuitBoard(
    /// Accessible name for the complete diagram.
    #[props(into)]
    label: String,
    /// Sources feeding the hub, in reading order.
    inputs: ReadSignal<Vec<String>>,
    /// Shared routing point.
    hub: ReadSignal<String>,
    /// Destinations reached from the hub.
    outputs: ReadSignal<Vec<String>>,
    /// Change to a positive value to send one pulse. Mounting never starts a pulse.
    #[props(default)]
    replay_key: ReadSignal<u64>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let (watch, pulse, finish) = use_trace_replay(replay_key);
    let base = attributes!(div {
        class: "v-circuit-board",
        "data-slot": "circuit-board",
        "data-replay": pulse.map(|key| key.to_string()),
        role: "group",
        aria_label: label,
        onmounted: watch,
    });
    let hub = hub.read();
    rsx! {
        div { ..merge(vec![base, attributes]),
            div { class: "v-circuit-board__route",
                {branch(&inputs.read(), "input", format!("Inputs to {hub}"), pulse)}
                div { "data-part": "hub",
                    span { "data-part": "caption", "Hub" }
                    bdi { "{hub}" }
                    for key in pulse {
                        span { key: "{key}", "data-part": "pulse", aria_hidden: "true", onanimationend: finish }
                    }
                }
                {branch(&outputs.read(), "output", format!("Outputs from {hub}"), pulse)}
            }
        }
    }
}

fn branch(nodes: &[String], part: &'static str, label: String, pulse: Option<u64>) -> Element {
    if nodes.is_empty() {
        return rsx! {};
    }
    rsx! {
        ul { "data-branch": part, role: "list", aria_label: label,
            for node in nodes {
                li {
                    bdi { "data-part": part, "{node}" }
                    span { "data-part": "trace", aria_hidden: "true",
                        for key in pulse {
                            span { key: "{key}", "data-part": "pulse" }
                        }
                    }
                }
            }
        }
    }
}
