//! An inertial translucent ink trail that follows the local pointer.
//!
//! Ported from `upstream/registry/cojeev/ui/ghost-cursor.tsx`.

use dioxus::prelude::*;

use crate::ui::reference_field::{FieldKind, ReferenceField, ReferenceFieldTone};

/// An inertial translucent ink trail follows the local pointer.
#[component]
pub fn GhostCursor(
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
            kind: FieldKind::GhostCursor,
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
