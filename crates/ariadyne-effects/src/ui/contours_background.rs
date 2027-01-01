//! Subtle contour-line background layer delegating to [`PatternBackground`].

use dioxus::prelude::*;

use crate::ui::{PatternBackground, PatternBackgroundVariant};

/// Props for [`ContoursBackground`].
#[derive(Clone, PartialEq, Props)]
pub struct ContoursBackgroundProps {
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

/// Decorative contour-line pattern placed behind an isolated surface.
#[component]
pub fn ContoursBackground(props: ContoursBackgroundProps) -> Element {
    rsx! {
        PatternBackground {
            variant: PatternBackgroundVariant::Contours,
            spacing: props.spacing,
            opacity: props.opacity,
            color: props.color,
            attributes: props.attributes,
        }
    }
}
