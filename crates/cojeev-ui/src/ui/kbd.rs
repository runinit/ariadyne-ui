//! Keyboard shortcut keycap labels.
//!
//! Single-choice variant axes (`variant` and `size`) are omitted because upstream defines only
//! `"default"` with no modifier class. Displaying a shortcut does not install its keyboard handler.

use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{MorphCategory, use_morph},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Formats a key or key name as a recognizable keyboard instruction.
#[component]
pub fn Kbd(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = kbd)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Pills);
    let base = attributes!(kbd {
        class: "v-kbd",
        "data-slot": "kbd",
        "data-part": "root",
        onmounted: morph,
    });
    let attributes = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes,
            children,
        }),
        None => rsx! {
            kbd { ..attributes, {children} }
        },
    }
}
