//! Finite radial accents respond to pointer or keyboard activation.
//!
//! Ported from `upstream/registry/cojeev/ui/click-spark.tsx`.

use dioxus::prelude::*;

use crate::ui::reference_field::{FieldKind, ReferenceField, ReferenceFieldTone};

/// Finite radial accents respond to pointer or keyboard activation.
#[component]
pub fn ClickSpark(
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
            kind: FieldKind::ClickSpark,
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
