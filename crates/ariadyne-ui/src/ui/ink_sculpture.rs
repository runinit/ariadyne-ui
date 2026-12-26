//! Engraved lines that bend with real surface depth, opening into dashes toward the light.

use super::glyph_sculpture::{
    GlyphForm, GlyphTone, InkTreatment, SculptureGeometryInput, SculptureSurface, SurfaceKind,
    SurfaceOptions,
};
use dioxus::prelude::*;

/// Engraved lines bend with real surface depth, opening into dashes toward the light.
#[component]
pub fn InkSculpture(
    #[props(default)] form: GlyphForm,
    #[props(default)] tone: GlyphTone,
    geometry: Option<SculptureGeometryInput>,
    #[props(default = 1.0)] speed: f64,
    #[props(default)] turn: f64,
    #[props(default)] pitch: f64,
    #[props(default = 1.0)] zoom: f64,
    #[props(default)] pointer_tracking: bool,
    #[props(default)] paused: bool,
    #[props(default)] on_geometry_error: Callback<String>,
    #[props(default)] treatment: InkTreatment,
    #[props(default = 8.0)] mark_size: f64,
    #[props(default = 1.0)] density: f64,
    #[props(default = -25.0)] angle: f64,
    #[props(default = 0.55)] relief: f64,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let surface_options = SurfaceOptions {
        kind: SurfaceKind::Ink,
        treatment,
        mark_size,
        density,
        angle,
        relief,
        ..Default::default()
    };
    rsx! {
        SculptureSurface {
            form,
            tone,
            geometry,
            speed,
            turn,
            pitch,
            zoom,
            pointer_tracking,
            paused,
            on_geometry_error,
            surface_options,
            attributes,
        }
    }
}
