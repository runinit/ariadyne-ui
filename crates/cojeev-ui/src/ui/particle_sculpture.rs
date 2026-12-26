//! Area-sampled points that leave their surface under pointer forces and spring home.

use super::{
    MaterialEffect, SculptureRendererState, SculptureStage,
    sculpture_core::{GlyphForm, GlyphTone, SculptureGeometryInput, sculpture_number},
};
use dioxus::prelude::*;

const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

fn clamp_pulse(pulse: f64) -> f64 {
    sculpture_number(Some(pulse), 0.0, 0.0, MAX_SAFE_INTEGER)
}

/// Area-sampled points leave their real surface under pointer forces, then spring home.
#[component]
pub fn ParticleSculpture(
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
    /// Number of surface points from 300 to 8000.
    #[props(default = 3600.0)]
    count: f64,
    /// Point diameter in CSS pixels from 1 to 6.
    #[props(default = 2.3)]
    size: f64,
    /// Push intensity from 0 to 2.
    #[props(default = 1.0)]
    strength: f64,
    /// Pointer influence radius from 0.1 to 0.8.
    #[props(default = 0.4)]
    radius: f64,
    /// Restoring spring force from 0.25 to 3.
    #[props(default = 1.0)]
    spring: f64,
    /// Velocity decay from 0.25 to 2.
    #[props(default = 1.0)]
    damping: f64,
    /// Rotational impulse from 0 to 1.
    #[props(default = 0.35)]
    swirl: f64,
    /// Increment to scatter the points and let them return.
    #[props(default = 0.0)]
    pulse: f64,
    /// Additional attributes and listeners for the root element.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    let effect = MaterialEffect::Particle {
        count: sculpture_number(Some(count), 3600., 300., 8000.).round(),
        size: sculpture_number(Some(size), 2.3, 1., 6.),
        strength: sculpture_number(Some(strength), 1., 0., 2.),
        radius: sculpture_number(Some(radius), 0.4, 0.1, 0.8),
        spring: sculpture_number(Some(spring), 1., 0.25, 3.),
        damping: sculpture_number(Some(damping), 1., 0.25, 2.),
        swirl: sculpture_number(Some(swirl), 0.35, 0., 1.),
        pulse: clamp_pulse(pulse),
    };
    rsx! {
        SculptureStage {
            effect,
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
            on_renderer_change,
            attributes,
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
