//! Decorative edge animation around an optional foreground surface.

use super::{Shape, ShapeName};
use crate::{attributes::merge, motion::use_ambient_motion};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Composition around the foreground of an [`AmbientBackground`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AmbientBackgroundVariant {
    /// Three shapes drifting independently.
    #[default]
    Drift,
    /// Three shapes rotating together.
    Orbit,
    /// Four nested elliptical outlines.
    Contour,
}

/// A decorative background that pauses outside the visible page.
#[component]
pub fn AmbientBackground(
    /// Arrangement and movement of the decoration.
    #[props(default)]
    variant: AmbientBackgroundVariant,
    /// Hold the animation at its current position.
    #[props(default)]
    paused: ReadSignal<bool>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    /// Foreground content on an opaque surface.
    children: Option<Element>,
) -> Element {
    let (watch, motion) = use_ambient_motion(paused());
    let (name, class) = match variant {
        AmbientBackgroundVariant::Drift => ("drift", "v-ambient-background -drift"),
        AmbientBackgroundVariant::Orbit => ("orbit", "v-ambient-background -orbit"),
        AmbientBackgroundVariant::Contour => ("contour", "v-ambient-background -contour"),
    };
    let base = attributes!(div {
        class: class,
        "data-slot": "ambient-background",
        "data-variant": name,
        "data-motion": motion,
        onmounted: watch,
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            div { "data-slot": "ambient-background-decoration", aria_hidden: "true", inert: true,
                if variant == AmbientBackgroundVariant::Contour {
                    svg {
                        class: "v-ambient-background__contour",
                        "aria-hidden": "true",
                        view_box: "0 0 600 600",
                        fill: "none",
                        ellipse { cx: "300", cy: "300", rx: "260", ry: "214" }
                        ellipse { cx: "300", cy: "300", rx: "210", ry: "172" }
                        ellipse { cx: "300", cy: "300", rx: "160", ry: "130" }
                        ellipse { cx: "300", cy: "300", rx: "110", ry: "88" }
                    }
                } else {
                    div { class: "v-ambient-background__field",
                        span { class: "v-ambient-background__piece -one", Shape { name: ShapeName::Blob4 } }
                        span { class: "v-ambient-background__piece -two", Shape { name: ShapeName::Star8 } }
                        span { class: "v-ambient-background__piece -three", Shape { name: ShapeName::Circle } }
                    }
                }
            }
            if let Some(children) = children {
                div { "data-slot": "ambient-background-content", {children} }
            }
        }
    }
}
