//! Pebbles decorative background pattern component.

use dioxus::prelude::*;

use super::pattern_background::{PatternBackground, PatternBackgroundVariant};

/// Props for [`PebblesBackground`].
#[derive(Clone, PartialEq, Props)]
pub struct PebblesBackgroundProps {
    /// Distance between marks, in pixels (`8`–`80`).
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

/// Scattered organic outlines rendered behind an isolated surface.
#[component]
pub fn PebblesBackground(props: PebblesBackgroundProps) -> Element {
    rsx! {
        PatternBackground {
            variant: PatternBackgroundVariant::Pebbles,
            spacing: props.spacing,
            opacity: props.opacity,
            color: props.color,
            attributes: props.attributes,
        }
    }
}
