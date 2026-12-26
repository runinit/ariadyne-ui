//! A local flock of ink seeds that follows the pointer.

use super::reference_field::{FieldKind, ReferenceField, ReferenceFieldTone};
use dioxus::prelude::*;

/// Seeds scatter on click or tap and gather again around the pointer.
#[component]
pub fn SwarmCursor(
    #[props(default)] paused: bool,
    #[props(default)] tone: ReferenceFieldTone,
    #[props(default = 1.0)] speed: f64,
    #[props(default = 18.0)] count: f64,
    #[props(default = 320.0)] height: f64,
    src: Option<String>,
    #[props(default)] images: Vec<String>,
    children: Option<Element>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        ReferenceField {
            kind: FieldKind::SwarmCursor,
            paused,
            tone,
            speed,
            count,
            height,
            src,
            images,
            children,
            attributes,
        }
    }
}
