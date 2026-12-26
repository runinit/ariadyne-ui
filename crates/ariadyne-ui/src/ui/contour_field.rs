//! Quiet topographic lines on the inherited paper. Decorative, with a still fallback.
//!
//! Exports [`ContourField`] and [`ContourFieldProps`]. Pass tone values using
//! [`crate::ui::living_shader::FieldTone`] (not re-exported here to avoid ambiguous glob
//! re-exports with `pigment_field`).

use crate::{
    attributes::{merge, style},
    ui::living_shader::{FieldTone, LivingShaderKind, use_living_shader},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Quiet topographic lines on the inherited paper. Decorative, with a still fallback.
#[component]
pub fn ContourField(
    /// Relative animation pace, clamped to `0.0..=3.0`.
    #[props(default = 1.0)]
    speed: f64,
    /// Color and relief strength, clamped to `0.0..=2.0`.
    #[props(default = 1.0)]
    intensity: f64,
    /// Accent palette from the inherited theme.
    #[props(default = FieldTone::Cool)]
    tone: FieldTone,
    /// Pauses shader animation while preserving the current frame.
    #[props(default)]
    paused: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let binding = use_living_shader(LivingShaderKind::Contour, speed, intensity, tone, paused);
    let base = attributes!(div {
        "data-slot": "contour-field",
        "data-tone": binding.tone.as_str(),
        "data-renderer": binding.status.as_str(),
        "data-moving": if binding.moving { "true" } else { "false" },
        class: "v-contour-field",
        "aria-hidden": "true",
        inert: true,
        onmounted: binding.mount,
    });
    let field_intensity = style("--field-intensity", binding.intensity.to_string());
    let merged = merge(vec![base, vec![field_intensity], attributes]);
    rsx! {
        div { ..merged,
            span { "data-slot": "field-fallback" }
            canvas { "data-slot": "field-canvas", "aria-hidden": "true" }
        }
    }
}
