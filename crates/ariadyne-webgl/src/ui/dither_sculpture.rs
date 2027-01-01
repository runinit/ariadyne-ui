//! A depth-tested object printed as ordered dots, halftone, error diffusion or seeded stipple.

use super::glyph_sculpture::{
    DitherPattern, GlyphForm, GlyphTone, SculptureGeometryInput, SculptureSurface, SurfaceKind,
    SurfaceOptions,
};
use dioxus::prelude::*;

/// A depth-tested object printed as ordered dots, halftone, error diffusion or seeded stipple.
#[component]
pub fn DitherSculpture(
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
    #[props(default)] pattern: DitherPattern,
    #[props(default = 3.0)] grain_size: f64,
    #[props(default = 1.0)] density: f64,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let surface_options = SurfaceOptions {
        kind: SurfaceKind::Dither,
        pattern,
        grain_size,
        density,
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
