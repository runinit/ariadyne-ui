//! Layered sine ribbons in a bounded canvas.

use dioxus::prelude::*;

use crate::ui::reference_field::{FieldKind, ReferenceField, ReferenceFieldTone};

/// Draws decorative threads behind optional foreground content.
#[component]
pub fn Strands(
    /// Hold the current frame.
    #[props(default)]
    paused: bool,
    /// Accent palette for the field.
    #[props(default)]
    tone: ReferenceFieldTone,
    /// Motion rate relative to normal speed.
    #[props(default = 1.0)]
    speed: f64,
    /// Number of threads, up to twelve visible.
    #[props(default = 18.0)]
    count: f64,
    /// Field height in pixels, clamped to 120–1000.
    #[props(default = 320.0)]
    height: f64,
    /// Optional image source shared with other field effects.
    src: Option<String>,
    /// Image collection shared with other field effects.
    #[props(default)]
    images: Vec<String>,
    /// Content centered above the canvas.
    children: Option<Element>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        ReferenceField {
            kind: FieldKind::Strands,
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
