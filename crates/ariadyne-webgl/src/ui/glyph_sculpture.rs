//! Character, dither and ink renderings of a depth-tested mesh.
//! GLB and SVG work on all targets. For PNG and JPEG use the wasm32
//! `load_sculpture_file` decoder or pass decoded RGBA to [sculpture_from_pixels].

pub use super::sculpture_core::{
    DitherPattern, GlyphForm, GlyphSet, GlyphTone, InkTreatment, SculptureGeometry,
    SculptureGeometryInput, sculpture_from_glb, sculpture_from_pixels, sculpture_geometry,
};
use super::sculpture_core::{
    PrintKind, PrintOptions, SCULPTURE_MAX_FILE_BYTES, SCULPTURE_MAX_IMAGE_PIXELS, SculptureFrame,
    create_glyph_mesh, glyph_grid, image_dimensions, normalize_glyph_options, rasterize_sculpture,
    sculpture_characters, sculpture_grid, sculpture_number, sculpture_print, sculpture_print_path,
};
use crate::attributes::attributes;
use crate::{
    attributes::merge,
    motion::{BROWSER, use_motion_visibility},
};
use dioxus::prelude::*;
use std::rc::Rc;

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
pub use browser::load_sculpture_file;

impl From<SculptureGeometry> for SculptureGeometryInput {
    fn from(mesh: SculptureGeometry) -> Self {
        Self {
            positions: mesh.positions,
            triangles: Some(mesh.triangles.into_iter().map(u32::from).collect()),
            normals: Some(mesh.normals),
        }
    }
}

/// Extrude a filled SVG with depth relative to its longest dimension.
pub fn sculpture_from_svg(source: &str, depth: f32) -> Result<SculptureGeometry, String> {
    let mesh = super::svg_extrude::extrude_shape_for_sculpture(source, depth)?;
    sculpture_geometry(&SculptureGeometryInput {
        positions: mesh.positions,
        triangles: Some(mesh.indices.into_iter().map(u32::from).collect()),
        normals: None,
    })
}

const SIZE_ERROR: &str = "Choose a GLB, SVG, PNG or JPEG under 8 MiB.";
const IMAGE_ERROR: &str = "Image import is unavailable. Use a GLB or SVG instead.";

// An image needs a separate asynchronous decode after checking its dimensions.
fn parse_asset(bytes: &[u8]) -> Result<Option<SculptureGeometry>, String> {
    if bytes.is_empty() || bytes.len() > SCULPTURE_MAX_FILE_BYTES {
        return Err(SIZE_ERROR.into());
    }
    if bytes.starts_with(b"glTF") {
        return sculpture_from_glb(bytes).map(Some);
    }
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(1024)]);
    let head = head.trim_start_matches('\u{feff}').trim_start();
    if head.starts_with("<svg") || head.starts_with("<?xml") {
        let source = String::from_utf8_lossy(bytes);
        return sculpture_from_svg(source.trim_start_matches('\u{feff}'), 0.14).map(Some);
    }
    let Some((w, h, _)) = image_dimensions(bytes) else {
        return Err("Choose a self-contained GLB, a filled SVG, PNG or JPEG. Other image formats and .gltf sidecar files are not supported.".into());
    };
    if w < 2 || h < 2 || u64::from(w) * u64::from(h) > SCULPTURE_MAX_IMAGE_PIXELS as u64 {
        return Err("Resize the image to 4 million pixels or fewer before importing.".into());
    }
    Ok(None)
}

/// Read a self-contained GLB or filled SVG without browser APIs.
pub fn load_sculpture_bytes(bytes: &[u8]) -> Result<SculptureGeometry, String> {
    parse_asset(bytes)?.ok_or_else(|| IMAGE_ERROR.into())
}

/// Rendering method shared by the three sculpture components.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SurfaceKind {
    /// Shaded characters.
    #[default]
    Glyph,
    /// Printed dots.
    Dither,
    /// Engraved lines.
    Ink,
}

impl SurfaceKind {
    /// Name used in the surface class and slot.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Glyph => "glyph",
            Self::Dither => "dither",
            Self::Ink => "ink",
        }
    }
}

/// Character and print controls for [SculptureSurface].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceOptions {
    /// Select the rendering method.
    pub kind: SurfaceKind,
    /// Character height in CSS pixels.
    pub cell_size: f64,
    /// Characters used for shading.
    pub glyph_set: GlyphSet,
    /// Trace edges with directional density marks.
    pub edge_matching: bool,
    /// Dither cell size in CSS pixels.
    pub grain_size: f64,
    /// Distribution of dither dots.
    pub pattern: DitherPattern,
    /// Linework used for ink.
    pub treatment: InkTreatment,
    /// Ink line spacing.
    pub mark_size: f64,
    /// Print darkness.
    pub density: f64,
    /// Ink angle in degrees.
    pub angle: f64,
    /// Amount of depth displacement in linework.
    pub relief: f64,
}

impl Default for SurfaceOptions {
    fn default() -> Self {
        let print = PrintOptions::default();
        Self {
            kind: SurfaceKind::Glyph,
            cell_size: 10.,
            glyph_set: GlyphSet::Density,
            edge_matching: true,
            grain_size: 3.,
            pattern: print.pattern,
            treatment: print.treatment,
            mark_size: print.mark_size,
            density: print.density,
            angle: print.angle,
            relief: print.relief,
        }
    }
}

impl SurfaceOptions {
    fn marks(self, frame: &SculptureFrame) -> Vec<u8> {
        sculpture_print(
            frame,
            PrintOptions {
                kind: if self.kind == SurfaceKind::Ink {
                    PrintKind::Ink
                } else {
                    PrintKind::Dither
                },
                pattern: self.pattern,
                treatment: self.treatment,
                mark_size: self.mark_size,
                density: self.density,
                angle: self.angle,
                relief: self.relief,
            },
        )
    }
}

#[derive(Clone, Copy, PartialEq)]
struct View {
    yaw: f64,
    pitch: f64,
    zoom: f64,
}

#[derive(Clone, PartialEq)]
enum Still {
    Text(String),
    Print(String, String),
}

fn still(mesh: &SculptureGeometry, options: SurfaceOptions, view: View) -> Still {
    let glyph = options.kind == SurfaceKind::Glyph;
    let grid = if glyph {
        glyph_grid(432., 324., 10.8)
    } else {
        sculpture_grid(384., 288., 4.)
    };
    let frame = rasterize_sculpture(mesh, grid, view.yaw, view.pitch, view.zoom);
    if glyph {
        let chars = sculpture_characters(&frame, options.glyph_set, options.edge_matching);
        let lines = chars
            .chunks(grid.columns)
            .map(|row| row.iter().collect::<String>())
            .collect::<Vec<_>>();
        Still::Text(lines.join("\n"))
    } else {
        Still::Print(
            format!("0 0 {} {}", grid.columns, grid.rows),
            sculpture_print_path(&options.marks(&frame), grid.columns),
        )
    }
}

/// A decorative surface drawn with characters and optional contour marks.
#[component]
pub fn GlyphSculpture(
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
    #[props(default = 10.0)] cell_size: f64,
    #[props(default)] glyph_set: GlyphSet,
    #[props(default = true)] edge_matching: bool,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let surface_options = SurfaceOptions {
        cell_size,
        glyph_set,
        edge_matching,
        ..Default::default()
    };
    rsx! {
        SculptureSurface {
            form, tone, geometry, speed, turn, pitch, zoom, pointer_tracking, paused,
            on_geometry_error, surface_options, attributes,
        }
    }
}

/// A decorative canvas with a geometry-derived still and accessible error feedback.
#[component]
pub fn SculptureSurface(
    surface_options: SurfaceOptions,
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
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let (watch, stage) = use_motion_visibility();
    let pace = normalize_glyph_options(Some(speed), Some(surface_options.cell_size), Some(turn));
    let view = View {
        yaw: 0.35 + pace.turn.to_radians(),
        pitch: -0.2 + sculpture_number(Some(pitch), 0., -80., 80.).to_radians(),
        zoom: sculpture_number(Some(zoom), 1., 0.6, 1.15),
    };
    let moving = stage().enabled && stage().in_view && !paused && pace.speed > 0.;
    let mesh = use_memo(use_reactive((&geometry, &form), |(geometry, form)| {
        let input = geometry.unwrap_or_else(|| create_glyph_mesh(form).into());
        sculpture_geometry(&input).map(Rc::new)
    }));
    use_effect(use_reactive(&on_geometry_error, move |callback| {
        if let Err(error) = mesh() {
            callback.call(error);
        }
    }));
    let has_mesh = mesh.read().is_ok();
    let renderer = use_signal(|| "pending");
    #[cfg(target_arch = "wasm32")]
    let mount = browser::use_canvas(
        mesh,
        renderer,
        browser::Configuration {
            options: SurfaceOptions {
                cell_size: pace.cell_size,
                ..surface_options
            },
            view,
            run: moving,
            visible: stage().in_view,
            pointer: pointer_tracking,
            speed: pace.speed,
        },
        tone,
    );
    #[cfg(not(target_arch = "wasm32"))]
    let mount = {
        let _ = pointer_tracking;
        use_callback(|_: MountedEvent| {})
    };
    // Keep the static still preview for SSR and Canvas2D fallback only; skip eager CPU
    // rasterization while pending or rendering live on canvas.
    let needs_still = !BROWSER || renderer() == "fallback";
    let fallback = use_memo(use_reactive(
        (&surface_options, &view, &needs_still),
        move |(options, view, needs_still)| -> Result<Option<Still>, String> {
            let mesh = mesh()?;
            if !needs_still {
                return Ok(None);
            }
            Ok(Some(still(&mesh, options, view)))
        },
    ));
    let kind = surface_options.kind.as_str();
    // An import error must remain available to assistive technology.
    let mut attributes = attributes;
    if !has_mesh {
        attributes.retain(|attr| !matches!(attr.name, "aria-hidden" | "inert" | "role"));
    }
    let base = attributes!(div {
        class: format!("v-sculpture-surface v-{kind}-sculpture"),
        "data-slot": format!("{kind}-sculpture"),
        "data-form": if geometry.is_some() { "custom" } else { form.as_str() },
        "data-tone": tone.as_str(),
        "data-renderer": if has_mesh { renderer() } else { "error" },
        "data-moving": if moving && renderer() == "canvas2d" && has_mesh { "true" } else { "false" },
        aria_hidden: has_mesh.then_some("true"),
        inert: has_mesh.then_some(true),
        role: (!has_mesh).then_some("status"),
        onmounted: move |event| watch.call(event),
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            match fallback() {
                Err(message) => rsx! { span { "data-slot": "sculpture-error", "{message}" } },
                Ok(Some(Still::Text(text))) => rsx! { pre { "data-slot": "glyph-sculpture-still", "{text}" } },
                Ok(Some(Still::Print(bounds, path))) => rsx! {
                    svg { "data-slot": "sculpture-print-still", view_box: bounds,
                        path { d: path, fill: "currentColor" }
                    }
                },
                Ok(None) => rsx! {},
            }
            canvas { "data-slot": "glyph-sculpture-canvas", onmounted: move |event| mount.call(event) }
        }
    }
}
