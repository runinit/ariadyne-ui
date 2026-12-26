//! Concentric open rings expand through the Cojeev palette.
//!
//! Ported from `upstream/registry/cojeev/ui/magic-rings.tsx`.

use dioxus::prelude::*;

use crate::ui::reference_field::{FieldKind, ReferenceField, ReferenceFieldTone};

/// Concentric open rings expand through the Cojeev palette.
#[component]
pub fn MagicRings(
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
            kind: FieldKind::MagicRings,
            paused,
            tone,
            speed,
            count,
            height,
            src,
            images,
            attributes,
            {children}
        }
    }
}
