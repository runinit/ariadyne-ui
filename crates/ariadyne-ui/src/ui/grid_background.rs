//! Grid pattern background wrapper around [`PatternBackground`].

use dioxus::prelude::*;

use super::pattern_background::{PatternBackground, PatternBackgroundVariant};

/// Props for [`GridBackground`].
#[derive(Clone, PartialEq, Props)]
pub struct GridBackgroundProps {
    /// Distance between grid rules, in pixels (`8`–`80`).
    #[props(default = 24.0)]
    pub spacing: f64,
    /// Decorative ink strength, from `0` to `1`.
    #[props(default = 0.12)]
    pub opacity: f64,
    /// CSS color value for the pattern ink.
    #[props(default = "var(--v-text-3)".to_string())]
    pub color: String,
    /// Extra attributes forwarded to the root `<span>`.
    #[props(extends = GlobalAttributes, extends = span)]
    pub attributes: Vec<Attribute>,
}

/// Decorative grid pattern background layer.
#[component]
pub fn GridBackground(props: GridBackgroundProps) -> Element {
    rsx! {
        PatternBackground {
            variant: PatternBackgroundVariant::Grid,
            spacing: props.spacing,
            opacity: props.opacity,
            color: props.color,
            attributes: props.attributes,
        }
    }
}
