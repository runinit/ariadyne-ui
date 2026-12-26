//! Curved wave-wipe scene transition from upstream `wave-wipe.tsx`.
//! The root forwards caller attributes, including `onmounted` in place of React's ref.

use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

use crate::{
    attributes::merge,
    ui::{
        reference_field::ReferenceFieldTone,
        reference_gallery::{use_gallery_transition, wave_boundary},
    },
};

/// Exchanges two mounted scenes with a curved wave clip path and tinted edge band.
#[component]
pub fn WaveWipe(
    /// Scene shown when inactive.
    first: Element,
    /// Scene shown when active.
    second: Element,
    /// Selects the second scene and immediately makes the first inert.
    active: ReadSignal<bool>,
    /// Full transition duration in milliseconds.
    #[props(default = 1100.0)]
    duration: f64,
    /// Settle immediately on the selected scene.
    #[props(default = false)]
    paused: bool,
    /// Accent token used for the moving wave edge band.
    #[props(default = ReferenceFieldTone::Blue)]
    tone: ReferenceFieldTone,
    /// Attributes forwarded to the scene container.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    let active = active();
    let (mount, progress, _) = use_gallery_transition(active, duration, paused);
    let id = use_hook(|| {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(1);
        format!("wave-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))
    });
    use std::fmt::Write as _;
    let mut points = String::with_capacity(33 * 16);
    let settled = progress == 0.0 || progress == 1.0;
    let mut edge = if settled {
        String::new()
    } else {
        String::with_capacity(33 * 16)
    };
    for i in 0..=32 {
        let x = f64::from(i) / 32.0;
        let y = wave_boundary(progress, x);
        if i > 0 {
            points.push(' ');
            if !settled {
                edge.push(' ');
            }
        }
        let _ = write!(points, "{x},{y}");
        if !settled {
            let _ = write!(edge, "{},{}", x * 600.0, y * 400.0);
        }
    }
    let offset_y = if progress == 0.0 {
        0.0
    } else {
        -progress * 8.0
    };
    let first_opacity = if progress == 1.0 { "0" } else { "1" };
    let second_style = if progress == 1.0 {
        None
    } else {
        Some(format!("clip-path:url(#{id})"))
    };
    let base = attributes!(div {
        class: "v-wave-wipe",
        "data-slot": "wave-wipe",
        "data-active": if active { "true" } else { "false" },
        onmounted: move |event| mount.call(event),
    });

    rsx! {
        div { ..merge(vec![base, attributes]),
            svg {
                "width": "0",
                "height": "0",
                "aria-hidden": "true",
                style: "position:absolute",
                defs {
                    clipPath {
                        id: "{id}",
                        "clipPathUnits": "objectBoundingBox",
                        polygon { "points": "0,1.3 {points} 1,1.3" }
                    }
                }
            }
            div {
                class: "v-wave-wipe__layer",
                "aria-hidden": if active { "true" } else { "false" },
                inert: active.then_some(true),
                style: "transform:translateY({offset_y}%);opacity:{first_opacity}",
                {first}
            }
            div {
                class: "v-wave-wipe__layer",
                "aria-hidden": if !active { "true" } else { "false" },
                inert: (!active).then_some(true),
                style: second_style,
                {second}
            }
            if progress > 0.0 && progress < 1.0 {
                svg {
                    class: "v-wave-wipe__field",
                    "aria-hidden": "true",
                    "viewBox": "0 0 600 400",
                    "preserveAspectRatio": "none",
                    polyline {
                        "points": "{edge}",
                        "fill": "none",
                        "stroke": "var(--v-{tone.as_str()})",
                        "stroke-width": "34",
                    }
                    polyline {
                        "points": "{edge}",
                        "fill": "none",
                        "stroke": "var(--v-paper)",
                        "stroke-width": "2",
                    }
                }
            }
        }
    }
}
