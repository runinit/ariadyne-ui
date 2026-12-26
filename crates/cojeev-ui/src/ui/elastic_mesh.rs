//! A textured spring mesh yields to the pointer and settles back.
//!
//! Ported from `upstream/registry/cojeev/ui/elastic-mesh.tsx` and
//! `upstream/registry/cojeev/styles/elastic-mesh.css`.

use dioxus::prelude::*;

use crate::ui::reference_field::{FieldKind, ReferenceField, ReferenceFieldTone};

/// A textured spring mesh yields to the pointer and settles back.
#[component]
pub fn ElasticMesh(
    /// Pauses the field animation loop when `true`.
    #[props(default)]
    paused: bool,
    /// Accent palette token (`pink`, `olive`, `blue`, or `yellow`).
    #[props(default)]
    tone: ReferenceFieldTone,
    /// Animation speed multiplier (clamped to `0.1..=3.0`).
    #[props(default = 1.0)]
    speed: f64,
    /// Effect element count (clamped to `1..=64`).
    #[props(default = 18.0)]
    count: f64,
    /// Canvas container height in pixels (clamped to `120..=1000`).
    #[props(default = 320.0)]
    height: f64,
    /// Optional single image source used to texture the mesh.
    src: Option<String>,
    /// Optional list of image sources used to texture the mesh.
    #[props(default)]
    images: Vec<String>,
    /// Optional overlay content rendered inside the field.
    children: Option<Element>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        ReferenceField {
            kind: FieldKind::ElasticMesh,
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
