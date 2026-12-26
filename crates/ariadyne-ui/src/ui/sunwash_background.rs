//! Soft radial washes for a positioned, isolated surface.

use dioxus::prelude::*;

use super::{PatternBackground, PatternBackgroundVariant};

/// Controls the scale and tint of a [`SunwashBackground`].
#[derive(Clone, PartialEq, Props)]
pub struct SunwashBackgroundProps {
    /// Base spacing in pixels, clamped to 8–80.
    #[props(default = 24.0)]
    pub spacing: f64,
    /// Strength of the wash, from 0 to 1.
    #[props(default = 0.12)]
    pub opacity: f64,
    /// CSS color used to tint the wash.
    #[props(default = "var(--v-text-3)".to_string())]
    pub color: String,
    /// Extra attributes forwarded to the decorative span.
    #[props(extends = GlobalAttributes, extends = span)]
    pub attributes: Vec<Attribute>,
}

/// Paints broad pools of color behind the surface content.
#[component]
pub fn SunwashBackground(props: SunwashBackgroundProps) -> Element {
    rsx! {
        PatternBackground {
            variant: PatternBackgroundVariant::Sunwash,
            spacing: props.spacing,
            opacity: props.opacity,
            color: props.color,
            attributes: props.attributes,
        }
    }
}
