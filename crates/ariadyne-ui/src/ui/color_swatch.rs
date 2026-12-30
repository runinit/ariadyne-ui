//! A labelled sample of an opaque sRGB colour.

use crate::{
    attributes::{merge, style},
    theme::Rgb,
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Displays one colour. Pass `aria_hidden: "true"` beside equivalent text.
#[component]
pub fn ColorSwatch(
    /// The colour to display.
    color: ReadSignal<Rgb>,
    /// Accessible colour name, falling back to its hexadecimal value.
    label: Option<String>,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
) -> Element {
    let hex = color().to_hex();
    let mut base = attributes!(span {
        class: "v-color-swatch",
        "data-slot": "color-swatch",
        role: "img",
        aria_label: label.filter(|name| !name.trim().is_empty()).unwrap_or_else(|| hex.clone()),
    });
    base.push(style("background-color", hex));
    rsx! { span { ..merge(vec![base, attributes]) } }
}
