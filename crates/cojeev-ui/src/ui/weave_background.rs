//! A decorative background of interlaced strokes.

use dioxus::prelude::*;

use super::{PatternBackground, PatternBackgroundVariant};

/// Props for [`WeaveBackground`].
#[derive(Clone, PartialEq, Props)]
pub struct WeaveBackgroundProps {
    /// Distance between marks in pixels, clamped to 8–80.
    #[props(default = 24.0)]
    pub spacing: f64,
    /// Ink strength, clamped to 0–1.
    #[props(default = 0.12)]
    pub opacity: f64,
    /// CSS color for the woven strokes.
    #[props(default = "var(--v-text-3)".to_string())]
    pub color: String,
    /// Extra attributes forwarded to the decorative span.
    #[props(extends = GlobalAttributes, extends = span)]
    pub attributes: Vec<Attribute>,
}

/// Paints a weave behind the content of a positioned, isolated surface.
#[component]
pub fn WeaveBackground(props: WeaveBackgroundProps) -> Element {
    let WeaveBackgroundProps {
        spacing,
        opacity,
        color,
        attributes,
    } = props;
    rsx! {
        PatternBackground {
            variant: PatternBackgroundVariant::Weave,
            spacing,
            opacity,
            color,
            attributes,
        }
    }
}
