//! Decorative sprouts background pattern layer.

use dioxus::prelude::*;

use crate::ui::pattern_background::{PatternBackground, PatternBackgroundVariant};

/// Props for [`SproutsBackground`].
#[derive(Clone, PartialEq, Props)]
pub struct SproutsBackgroundProps {
    /// Distance between marks, in pixels (`8`–`80`).
    #[props(default = 24.0)]
    pub spacing: f64,
    /// Decorative ink strength, from `0` to `1`.
    #[props(default = 0.12)]
    pub opacity: f64,
    /// CSS color value for the pattern ink.
    #[props(default = "var(--v-text-3)".to_string())]
    pub color: String,
    /// Extra attributes forwarded to the underlying [`PatternBackground`].
    #[props(extends = GlobalAttributes, extends = span)]
    pub attributes: Vec<Attribute>,
}

/// Decorative sprouts field built on [`PatternBackground`].
#[component]
pub fn SproutsBackground(props: SproutsBackgroundProps) -> Element {
    rsx! {
        PatternBackground {
            variant: PatternBackgroundVariant::Sprouts,
            spacing: props.spacing,
            opacity: props.opacity,
            color: props.color,
            attributes: props.attributes,
        }
    }
}
