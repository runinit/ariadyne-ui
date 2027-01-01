//! Decorative material surfaces. Use the root mounted event in place of a React ref.

use super::{SculptureView, sculpture_core::*, sculpture_renderer};
use crate::attributes::merge;
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::rc::Rc;

/// Procedural scene seen through glass.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SculptureStudio {
    /// Waving bands.
    #[default]
    Ribbons,
    /// Five-lobed flowers.
    Petals,
    /// Diagonal lattice.
    Tiles,
}

impl SculptureStudio {
    /// Public option name.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ribbons => "ribbons",
            Self::Petals => "petals",
            Self::Tiles => "tiles",
        }
    }

    /// Recognize a studio option.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "ribbons" => Some(Self::Ribbons),
            "petals" => Some(Self::Petals),
            "tiles" => Some(Self::Tiles),
            _ => None,
        }
    }
}

/// What is currently displayed by the stage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SculptureRendererState {
    /// Static preview before the first GPU frame.
    #[default]
    Pending,
    /// Live material surface.
    Webgl,
    /// Static preview after GPU failure.
    Fallback,
    /// Geometry validation failed.
    Error,
}

impl SculptureRendererState {
    /// Value for the renderer data attribute.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Webgl => "webgl",
            Self::Fallback => "fallback",
            Self::Error => "error",
        }
    }
}

/// Material and interaction parameters for a shared sculpture stage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MaterialEffect {
    /// Transparent studio sculpture.
    Glass {
        /// Index of refraction.
        refraction: f64,
        /// Surface roughness.
        frost: f64,
        /// Optical path length.
        thickness: f64,
        /// Color separation.
        dispersion: f64,
        /// Pattern behind the mesh.
        studio: SculptureStudio,
    },
    /// Lit sculpture seen through a velocity field.
    Flow {
        /// Lens displacement.
        distortion: f64,
        /// Color separation.
        chromatic: f64,
        /// Pointer influence radius.
        spread: f64,
        /// Velocity decay rate.
        settle: f64,
        /// Rotational impulse.
        swirl: f64,
        /// Change to stir the field.
        pulse: f64,
    },
    /// Surface samples with individual springs.
    Particle {
        /// Number of points.
        count: f64,
        /// Diameter in CSS pixels.
        size: f64,
        /// Push intensity.
        strength: f64,
        /// Pointer influence radius.
        radius: f64,
        /// Restoring force.
        spring: f64,
        /// Velocity decay.
        damping: f64,
        /// Rotational impulse.
        swirl: f64,
        /// Change to scatter the points.
        pulse: f64,
    },
}

impl MaterialEffect {
    fn slot(self) -> &'static str {
        match self {
            Self::Glass { .. } => "glass-sculpture",
            Self::Flow { .. } => "flow-sculpture",
            Self::Particle { .. } => "particle-sculpture",
        }
    }
}

/// Translucent geometry refracting its own studio backdrop.
#[component]
pub fn GlassSculpture(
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
    #[props(default)]
    pointer_tracking: bool,
    /// Freeze automatic movement while retaining explicit view controls.
    #[props(default)]
    paused: bool,
    /// Reports invalid mesh data.
    on_geometry_error: Option<EventHandler<String>>,
    /// Reports transitions between preview, live, fallback and error states.
    on_renderer_change: Option<EventHandler<SculptureRendererState>>,
    /// Index of refraction from 1 to 2.2.
    #[props(default = 1.45)]
    refraction: f64,
    /// Surface roughness from zero to 0.8.
    #[props(default = 0.08)]
    frost: f64,
    /// Optical thickness from 0.1 to 3.
    #[props(default = 1.2)]
    thickness: f64,
    /// Color separation from zero to two.
    #[props(default = 0.55)]
    dispersion: f64,
    /// Procedural studio backdrop.
    #[props(default)]
    studio: SculptureStudio,
    /// Additional attributes and listeners for the root element.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    let effect = MaterialEffect::Glass {
        refraction: sculpture_number(Some(refraction), 1.45, 1., 2.2),
        frost: sculpture_number(Some(frost), 0.08, 0., 0.8),
        thickness: sculpture_number(Some(thickness), 1.2, 0.1, 3.),
        dispersion: sculpture_number(Some(dispersion), 0.55, 0., 2.),
        studio,
    };
    rsx! {
        SculptureStage {
            effect, form, tone, geometry, speed, turn, pitch, zoom, pointer_tracking, paused,
            on_geometry_error, on_renderer_change, attributes,
        }
    }
}

fn mesh(
    form: GlyphForm,
    geometry: Option<SculptureGeometryInput>,
) -> Result<Rc<SculptureGeometry>, String> {
    let input = geometry.unwrap_or_else(|| {
        let built = create_glyph_mesh(form);
        SculptureGeometryInput {
            positions: built.positions,
            triangles: Some(built.triangles.into_iter().map(u32::from).collect()),
            normals: Some(built.normals),
        }
    });
    sculpture_geometry(&input).map(Rc::new)
}

/// Geometry validation, static print and interactive WebGL surface for material sculptures.
#[component]
pub fn SculptureStage(
    /// Material parameters for this stage.
    effect: MaterialEffect,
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
    /// Additional attributes and listeners for the root element.
    #[props(extends = GlobalAttributes, extends = div)]
    attributes: Vec<Attribute>,
) -> Element {
    let view = SculptureView {
        turn: sculpture_number(Some(turn), 0., -180., 180.),
        pitch: sculpture_number(Some(pitch), 0., -80., 80.),
        zoom: sculpture_number(Some(zoom), 1., 0.6, 1.15),
    };
    let speed = sculpture_number(Some(speed), 1., 0., 3.);
    // Invalid coordinates may contain NaN. Keep them out of reactive dependency comparisons.
    let mut cached =
        use_hook(|| CopyValue::new((form, geometry.clone(), mesh(form, geometry.clone()))));
    let result = {
        let mut cache = cached.write();
        if cache.0 != form || cache.1 != geometry {
            let result = mesh(form, geometry.clone());
            *cache = (form, geometry, result);
        }
        cache.2.clone()
    };
    let error = result.as_ref().err().cloned();
    let surface = result.ok();
    #[cfg(target_arch = "wasm32")]
    let (mount, state, moving) = sculpture_renderer::use_stage(
        surface.clone(),
        effect,
        tone,
        view,
        speed,
        paused,
        pointer_tracking,
    );
    #[cfg(not(target_arch = "wasm32"))]
    let (mount, state, moving) = {
        let _ = (speed, paused, pointer_tracking);
        (
            use_callback(|_: MountedEvent| {}),
            SculptureRendererState::Pending,
            false,
        )
    };
    let state = if error.is_some() {
        SculptureRendererState::Error
    } else {
        state
    };
    // Avoid running expensive CPU software rasterization during 60fps `SculptureOrbit` drags when
    // the live WebGL renderer is already covering the still fallback.
    let live_webgl = state == SculptureRendererState::Webgl;
    let mut still_cache = use_hook(|| CopyValue::new(None::<(String, String)>));
    let still = use_memo(use_reactive(
        (&surface, &view, &live_webgl),
        move |(surface, view, live_webgl)| {
            if live_webgl && still_cache.peek().is_some() {
                return still_cache.peek().clone();
            }
            let next = surface.map(|mesh| {
                let grid = sculpture_grid(384., 288., 4.);
                let [pitch, turn] = sculpture_renderer::angles(view, 0., [0.; 2]);
                let frame = rasterize_sculpture(&mesh, grid, turn, pitch, view.zoom);
                let marks = sculpture_print(&frame, PrintOptions::default());
                (
                    format!("0 0 {} {}", grid.columns, grid.rows),
                    sculpture_print_path(&marks, grid.columns),
                )
            });
            still_cache.set(next.clone());
            next
        },
    ));
    use_effect(use_reactive(
        (&error, &on_geometry_error),
        move |(error, handler)| {
            if let (Some(message), Some(handler)) = (error, handler) {
                handler.call(message);
            }
        },
    ));
    use_effect(use_reactive(
        (&state, &on_renderer_change),
        move |(state, handler)| {
            if let Some(handler) = handler {
                handler.call(state);
            }
        },
    ));
    let base = attributes!(div {
        class: "v-material-sculpture",
        "data-slot": effect.slot(),
        "data-tone": tone.as_str(),
        "data-renderer": state.as_str(),
        "data-moving": if moving { "true" } else { "false" },
        onmounted: mount,
    });
    let fallback = state == SculptureRendererState::Fallback;
    rsx! {
        div { ..merge(vec![base, attributes]),
            if let Some(message) = &error {
                span { "data-slot": "material-status", role: "status", "{message}" }
            } else if let Some((bounds, path)) = still.read().as_ref() {
                svg { "data-slot": "material-still", view_box: "{bounds}", "aria-hidden": "true",
                    path { d: "{path}", fill: "currentColor" }
                }
            }
            canvas { "data-slot": "material-canvas", aria_hidden: "true", inert: true }
            if error.is_none() && state != SculptureRendererState::Webgl {
                span { "data-slot": "material-status", role: fallback.then_some("status"),
                    if fallback { "3D material is unavailable. " }
                    "Static shape preview"
                }
            }
        }
    }
}
