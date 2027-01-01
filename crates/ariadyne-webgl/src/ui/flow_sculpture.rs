//! Flow material sculpture. Wraps [`SculptureStage`] with [`MaterialEffect::Flow`].

use super::{
    MaterialEffect, SculptureRendererState, SculptureStage,
    sculpture_core::{GlyphForm, GlyphTone, SculptureGeometryInput, sculpture_number},
};
use dioxus::prelude::*;

const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

fn clamp_pulse(pulse: f64) -> f64 {
    sculpture_number(Some(pulse), 0.0, 0.0, MAX_SAFE_INTEGER)
}

/// Pointer impulses advect and dissipate in a bounded field above a real rendered object.
#[component]
pub fn FlowSculpture(
    /// Built-in shape used when no custom mesh is supplied.
    #[props(default)]
    form: GlyphForm,
    /// Theme palette for the material.
    #[props(default = GlyphTone::Sky)]
    tone: GlyphTone,
    /// Custom mesh, validated before drawing.
    geometry: Option<SculptureGeometryInput>,
    /// Animation rate from zero to three.
    #[props(default = 1.0)]
    speed: f64,
    /// Horizontal rotation in degrees.
    #[props(default)]
    turn: f64,
    /// Vertical tilt in degrees.
    #[props(default)]
    pitch: f64,
    /// Uniform magnification from 0.6 to 1.15.
    #[props(default = 1.0)]
    zoom: f64,
    /// Respond to hovering fine pointers while moving.
    #[props(default = true)]
    pointer_tracking: bool,
    /// Freeze automatic movement while retaining explicit view controls.
    #[props(default)]
    paused: bool,
    /// Reports invalid mesh data.
    on_geometry_error: Option<EventHandler<String>>,
    /// Reports transitions between preview, live, fallback and error states.
    on_renderer_change: Option<EventHandler<SculptureRendererState>>,
    /// Lens displacement from zero to two.
    #[props(default = 1.0)]
    distortion: f64,
    /// Color separation from zero to one.
    #[props(default = 0.5)]
    chromatic: f64,
    /// Pointer influence radius from 0.035 to 0.3.
    #[props(default = 0.14)]
    spread: f64,
    /// Velocity decay rate from 0.25 to three.
    #[props(default = 1.0)]
    settle: f64,
    /// Rotational impulse from zero to one.
    #[props(default = 0.35)]
    swirl: f64,
    /// Increment to stir the flow field.
    #[props(default)]
    pulse: f64,
    /// Additional attributes and listeners for the root element.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    let effect = MaterialEffect::Flow {
        distortion: sculpture_number(Some(distortion), 1.0, 0.0, 2.0),
        chromatic: sculpture_number(Some(chromatic), 0.5, 0.0, 1.0),
        spread: sculpture_number(Some(spread), 0.14, 0.035, 0.3),
        settle: sculpture_number(Some(settle), 1.0, 0.25, 3.0),
        swirl: sculpture_number(Some(swirl), 0.35, 0.0, 1.0),
        pulse: clamp_pulse(pulse),
    };
    rsx! {
        SculptureStage {
            effect, form, tone, geometry, speed, turn, pitch, zoom, pointer_tracking, paused,
            on_geometry_error, on_renderer_change, attributes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pulse_clamps_to_max_safe_integer() {
        assert_eq!(clamp_pulse(1e20), MAX_SAFE_INTEGER);
        assert_eq!(clamp_pulse(-5.0), 0.0);
        assert_eq!(clamp_pulse(f64::NAN), 0.0);
        assert_eq!(clamp_pulse(f64::INFINITY), 0.0);
        assert_eq!(clamp_pulse(42.0), 42.0);
    }
}
