//! Ordered dither transition from upstream `dither-dissolve.tsx`.
//! The root forwards caller attributes, including `onmounted` in place of React's ref.

use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

use crate::{
    attributes::merge,
    ui::{
        reference_field::ReferenceFieldTone,
        reference_gallery::{
            TransitionKind, dither_cells, transition_layers, use_gallery_transition,
        },
    },
};

/// Exchanges two mounted scenes beneath a 16 × 16 ordered dither field.
#[component]
pub fn DitherDissolve(
    /// Scene shown when inactive.
    first: Element,
    /// Scene shown when active.
    second: Element,
    /// Selects the second scene and immediately makes the first inert.
    active: ReadSignal<bool>,
    /// Full transition duration in milliseconds.
    #[props(default = 1200.0)]
    duration: f64,
    /// Settle immediately on the selected scene.
    #[props(default)]
    paused: bool,
    /// Accent for cells alternating with ink.
    #[props(default = ReferenceFieldTone::Olive)]
    tone: ReferenceFieldTone,
    /// Attributes forwarded to the scene container.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    let active = active();
    let (mount, progress, _) = use_gallery_transition(active, duration, paused);
    let layers = transition_layers(progress, TransitionKind::Dither);
    let cells = dither_cells(layers.cover);
    let base = attributes!(div {
        class: "v-dither-dissolve",
        "data-slot": "dither-dissolve",
        "data-active": if active { "true" } else { "false" },
        onmounted: move |event| mount.call(event),
    });

    let accent = format!("var(--v-{})", tone.as_str());
    rsx! {
        div { ..merge(vec![base, attributes]),
            div {
                class: "v-dither-dissolve__layer",
                "aria-hidden": if active { "true" } else { "false" },
                inert: active.then_some(true),
                style: "opacity:{layers.first}",
                {first}
            }
            div {
                class: "v-dither-dissolve__layer",
                "aria-hidden": if !active { "true" } else { "false" },
                inert: (!active).then_some(true),
                style: "opacity:{layers.second}",
                {second}
            }
            if !cells.is_empty() {
                svg {
                    class: "v-dither-dissolve__field",
                    "aria-hidden": "true",
                    "viewBox": "0 0 16 16",
                    "preserveAspectRatio": "none",
                    "shape-rendering": "crispEdges",
                    rect {
                        "width": "16", "height": "16",
                        "fill": "var(--v-paper)", "opacity": "{layers.cover}",
                    }
                    for cell in cells {
                        rect {
                            key: "{cell.x}-{cell.y}",
                            "x": "{cell.x}", "y": "{cell.y}",
                            "width": "1.01", "height": "1.01",
                            "fill": if (cell.x + cell.y) % 3 == 0 {
                                "var(--v-ink)"
                            } else {
                                accent.as_str()
                            },
                        }
                    }
                }
            }
        }
    }
}
