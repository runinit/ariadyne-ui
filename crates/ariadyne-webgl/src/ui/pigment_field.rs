//! Decorative pigment wash driven by [`living_shader`](crate::ui::living_shader).
//!
//! Exports [`PigmentField`] and [`PigmentFieldProps`]. Import
//! [`FieldTone`](crate::ui::living_shader::FieldTone) from `ariadyne_ui::ui::living_shader`.

use crate::{
    attributes::{merge, style},
    ui::living_shader::{FieldTone, LivingShaderKind, use_living_shader},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// A decorative pigment wash. Give its parent a height and place content beside it.
#[component]
pub fn PigmentField(
    /// Relative animation pace, clamped to `0.0..=3.0` (nonfinite becomes `1.0`).
    #[props(default = 1.0)]
    speed: f64,
    /// Color strength, clamped to `0.0..=2.0` (nonfinite becomes `1.0`).
    #[props(default = 1.0)]
    intensity: f64,
    /// Accent selection from the inherited theme.
    #[props(default)]
    tone: FieldTone,
    /// Holds playback on the current frame.
    #[props(default)]
    paused: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let binding = use_living_shader(LivingShaderKind::Pigment, speed, intensity, tone, paused);
    let mut base = attributes!(div {
        class: "v-pigment-field",
        "data-slot": "pigment-field",
        "data-tone": binding.tone.as_str(),
        "data-renderer": binding.status.as_str(),
        "data-moving": if binding.moving { "true" } else { "false" },
        "aria-hidden": "true",
        inert: true,
        onmounted: binding.mount,
    });
    base.push(style("--field-intensity", binding.intensity.to_string()));
    rsx! {
        div { ..merge(vec![base, attributes]),
            span { "data-slot": "field-fallback" }
            canvas { "data-slot": "field-canvas", "aria-hidden": "true" }
        }
    }
}
