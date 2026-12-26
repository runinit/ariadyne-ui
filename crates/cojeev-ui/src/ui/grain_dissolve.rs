//! A soft-focus scene exchange under a grainy pigment wash.

use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

use crate::{
    attributes::{merge, style},
    ui::{
        reference_field::ReferenceFieldTone,
        reference_gallery::{TransitionKind, transition_layers, use_gallery_transition},
    },
};

/// Dissolves between two mounted scenes. Only the selected scene accepts interaction.
#[component]
pub fn GrainDissolve(
    /// Scene selected when inactive.
    first: Element,
    /// Scene selected when active.
    second: Element,
    /// Select the second scene.
    active: ReadSignal<bool>,
    /// Time in milliseconds for a full transition.
    #[props(default = 1300.0)]
    duration: f64,
    /// Settle immediately on the selected scene.
    #[props(default = false)]
    paused: bool,
    /// Pigment used during the exchange.
    #[props(default = ReferenceFieldTone::Pink)]
    tone: ReferenceFieldTone,
    /// Attributes forwarded to the scene container.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    let active = active();
    let (mount, progress, _) = use_gallery_transition(active, duration, paused);
    let layers = transition_layers(progress, TransitionKind::Grain);
    let id = use_hook(|| {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(1);
        format!("grain-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))
    });
    let mut base = attributes!(div {
        class: "v-grain-dissolve",
        "data-slot": "grain-dissolve",
        "data-active": if active { "true" } else { "false" },
        onmounted: mount,
    });
    base.push(style(
        "--gallery-pigment",
        format!("var(--v-{})", tone.as_str()),
    ));
    let first_blur = (1.0 - layers.first) * 9.0;
    let second_blur = (1.0 - layers.second) * 9.0;
    let scale = 1.0 + (1.0 - layers.second) * 0.025;
    rsx! {
        div { ..merge(vec![base, attributes]),
            div {
                class: "v-grain-dissolve__layer",
                aria_hidden: if active { "true" } else { "false" },
                inert: active.then_some(true),
                style: "opacity:{layers.first};filter:blur({first_blur}px)",
                {first}
            }
            div {
                class: "v-grain-dissolve__layer",
                aria_hidden: if active { "false" } else { "true" },
                inert: (!active).then_some(true),
                style: "opacity:{layers.second};filter:blur({second_blur}px);transform:scale({scale})",
                {second}
            }
            if layers.cover > 0.0 {
                svg {
                    class: "v-grain-dissolve__field",
                    "aria-hidden": "true",
                    "viewBox": "0 0 600 400",
                    "preserveAspectRatio": "none",
                    style: "opacity:{layers.cover}",
                    defs {
                        filter { id: "{id}",
                            feTurbulence {
                                "type": "fractalNoise", "baseFrequency": ".65",
                                "numOctaves": "3", "seed": "17",
                            }
                            feColorMatrix { "type": "saturate", "values": "0" }
                            feBlend { "in": "SourceGraphic", "mode": "soft-light" }
                        }
                        radialGradient { id: "{id}-wash",
                            stop { "stop-color": "var(--gallery-pigment)" }
                            stop { "offset": "1", "stop-color": "var(--v-paper)" }
                        }
                    }
                    rect { "width": "600", "height": "400", "fill": "var(--v-paper)" }
                    ellipse {
                        "cx": 180.0 + progress * 230.0,
                        "cy": 230.0 - progress * 60.0,
                        "rx": 220.0 + progress * 140.0,
                        "ry": "290", "fill": "url(#{id}-wash)",
                    }
                    rect {
                        "width": "600", "height": "400", "fill": "var(--gallery-pigment)",
                        "opacity": ".3", "filter": "url(#{id})",
                    }
                }
            }
        }
    }
}
