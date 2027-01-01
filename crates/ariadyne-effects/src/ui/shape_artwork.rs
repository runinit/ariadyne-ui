//! Layered signature silhouettes and their still SVG and Rust/Dioxus RSX exports.
//! Typed shapes and tones exclude unknown names before rendering.

use crate::{
    attributes::merge,
    motion::{use_choreography, use_motion_visibility},
    ui::SignatureShape,
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::fmt::Write;

/// Foreground palette token and its standalone fallback.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShapeArtworkTone {
    /// Rose pink.
    #[default]
    Pink,
    /// Olive green.
    Olive,
    /// Sky blue.
    Blue,
    /// Warm yellow.
    Yellow,
}

impl ShapeArtworkTone {
    fn rust_variant(self) -> &'static str {
        match self {
            Self::Pink => "Pink",
            Self::Olive => "Olive",
            Self::Blue => "Blue",
            Self::Yellow => "Yellow",
        }
    }

    fn palette(self) -> (&'static str, &'static str) {
        match self {
            Self::Pink => ("pink", "#F0A4CC"),
            Self::Olive => ("olive", "#A8BC75"),
            Self::Blue => ("blue", "#95BAE8"),
            Self::Yellow => ("yellow", "#F1D369"),
        }
    }
}

/// Resolved SVG paints. Omitted colors use the standalone palette.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShapeArtworkColors {
    /// Foreground fill or stroke.
    pub fill: Option<String>,
    /// Cast shadow.
    pub shadow: Option<String>,
    /// Rear outline.
    pub echo: Option<String>,
}

/// Editable composition shared by both exports.
#[derive(Clone, Debug, PartialEq)]
pub struct ShapeArtworkOptions {
    /// Resting silhouette.
    pub name: SignatureShape,
    /// Foreground palette.
    pub tone: ShapeArtworkTone,
    /// Foreground rotation in degrees.
    pub rotation: f64,
    /// Fill the face and shadow instead of outlining them.
    pub filled: bool,
    /// Include the cast shadow.
    pub shadow: bool,
    /// Clockwise from the right, in degrees.
    pub shadow_angle: f64,
    /// Include the rear outline.
    pub echo: bool,
    /// Rear rotation relative to the face, in degrees.
    pub echo_angle: f64,
    /// Accessible name for a meaningful image.
    pub label: Option<String>,
    /// Enable breathing in the usage snippet.
    pub ambient: bool,
    /// Far end of the breathing contour.
    pub morph_to: Option<SignatureShape>,
    /// Full cycle in seconds.
    pub morph_duration: f64,
    /// Initial delay in seconds.
    pub motion_delay: f64,
}

impl Default for ShapeArtworkOptions {
    fn default() -> Self {
        Self {
            name: SignatureShape::Daisy12,
            tone: ShapeArtworkTone::Pink,
            rotation: 0.0,
            filled: true,
            shadow: true,
            shadow_angle: 45.0,
            echo: true,
            echo_angle: -18.0,
            label: None,
            ambient: false,
            morph_to: None,
            morph_duration: 10.0,
            motion_delay: 0.0,
        }
    }
}

fn finite(value: f64, fallback: f64) -> f64 {
    if value.is_finite() { value } else { fallback }
}

fn rounded(value: f64) -> f64 {
    if !value.is_finite() {
        return 0.0;
    }
    (value * 1000.0).round() / 1000.0 + 0.0
}

fn degrees(value: f64, fallback: f64) -> f64 {
    rounded((finite(value, fallback) % 360.0 + 540.0) % 360.0 - 180.0)
}

struct Layer {
    key: &'static str,
    transform: String,
    opacity: &'static str,
    width: &'static str,
    fill: String,
    stroke: String,
}

impl ShapeArtworkOptions {
    fn normalized(&self) -> Self {
        Self {
            rotation: degrees(self.rotation, 0.0),
            shadow_angle: degrees(self.shadow_angle, 45.0),
            echo_angle: degrees(self.echo_angle, -18.0),
            morph_duration: finite(self.morph_duration, 10.0).clamp(4.0, 20.0),
            motion_delay: finite(self.motion_delay, 0.0).clamp(0.0, 3.0) + 0.0,
            label: self.label.clone().filter(|s| !s.is_empty()),
            ..self.clone()
        }
    }

    fn layers(&self, colors: Option<&ShapeArtworkColors>) -> Vec<Layer> {
        let (tone, hex) = self.tone.palette();
        let mut layers = Vec::with_capacity(3);
        let rotate = format!("rotate({} 50 50)", self.rotation);
        let mut add = |key, transform, opacity, width, filled: bool, paint: String| {
            let (fill, stroke) = if filled {
                (paint, "none".into())
            } else {
                ("none".into(), paint)
            };
            layers.push(Layer {
                key,
                transform,
                opacity,
                width,
                fill,
                stroke,
            });
        };
        if self.shadow {
            let angle = self.shadow_angle * std::f64::consts::PI / 180.0;
            let dx = rounded(angle.cos() * 9.0);
            let dy = rounded(angle.sin() * 9.0);
            add(
                "shadow",
                format!("translate({dx} {dy}) {rotate}"),
                "0.18",
                "1.5",
                self.filled,
                match colors {
                    Some(c) => escape(c.shadow.as_deref().unwrap_or("#111111")),
                    None => "var(--ink-fixed, #111111)".into(),
                },
            );
        }
        if self.echo {
            let angle = degrees(self.rotation + self.echo_angle, 0.0);
            add(
                "echo",
                format!("translate(9 -6) rotate({angle} 50 50)"),
                "0.42",
                "0.85",
                false,
                match colors {
                    Some(c) => escape(c.echo.as_deref().unwrap_or("#14171B")),
                    None => "var(--v-text, #14171B)".into(),
                },
            );
        }
        add(
            "fill",
            rotate,
            "1",
            "1.5",
            self.filled,
            match colors {
                Some(c) => escape(c.fill.as_deref().unwrap_or(hex)),
                None => format!("var(--v-{tone}, {hex})"),
            },
        );
        layers
    }
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

const VIEW_BOX: &str = "-20 -20 140 140";

/// Export the resting contour as a standalone, transparent 512-pixel SVG.
pub fn shape_artwork_svg(
    options: &ShapeArtworkOptions,
    colors: Option<&ShapeArtworkColors>,
) -> String {
    let model = options.normalized();
    let path = model.name.path();
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{VIEW_BOX}" width="512" height="512""#
    );
    if let Some(label) = &model.label {
        let label = escape(label);
        let _ = writeln!(
            svg,
            " role=\"img\" aria-label=\"{label}\">\n  <title>{label}</title>"
        );
    } else {
        svg.push_str(" aria-hidden=\"true\">\n");
    }
    let defaults = ShapeArtworkColors::default();
    for layer in model.layers(Some(colors.unwrap_or(&defaults))) {
        let _ = writeln!(
            svg,
            r#"  <g data-artwork-layer="{}" transform="{}" opacity="{}"><path d="{path}" fill="{}" stroke="{}" stroke-width="{}" stroke-linejoin="round" /></g>"#,
            layer.key, layer.transform, layer.opacity, layer.fill, layer.stroke, layer.width
        );
    }
    svg + "</svg>"
}

fn signature_shape_rust(shape: SignatureShape) -> &'static str {
    match shape {
        SignatureShape::Daisy12 => "Daisy12",
        SignatureShape::Petal7 => "Petal7",
        SignatureShape::Aster9 => "Aster9",
        SignatureShape::Sunburst24 => "Sunburst24",
        SignatureShape::CloverSoft => "CloverSoft",
        SignatureShape::Cloud3 => "Cloud3",
        SignatureShape::PebbleSoft => "PebbleSoft",
        SignatureShape::PebbleTall => "PebbleTall",
        SignatureShape::RibbonSoft => "RibbonSoft",
        SignatureShape::ScallopedSquare => "ScallopedSquare",
        SignatureShape::Cushion => "Cushion",
        SignatureShape::SeedWing => "SeedWing",
    }
}

/// Generates a Rust/Dioxus `Artwork` component with normalized angles and optional motion.
pub fn shape_artwork_code(options: &ShapeArtworkOptions) -> String {
    let m = options.normalized();
    // Debug formatting keeps whole-valued floats valid as Rust f64 literals.
    let mut code = format!(
        "use ariadyne_ui::ui::{{ShapeArtwork, ShapeArtworkTone, SignatureShape}};
use dioxus::prelude::*;

#[component]
pub fn Artwork() -> Element {{
    rsx! {{
        ShapeArtwork {{
            name: SignatureShape::{},
            tone: ShapeArtworkTone::{},
            rotation: {:?},
            filled: {},
            shadow: {},
            shadow_angle: {:?},
            echo: {},
            echo_angle: {:?},
",
        signature_shape_rust(m.name),
        m.tone.rust_variant(),
        m.rotation,
        m.filled,
        m.shadow,
        m.shadow_angle,
        m.echo,
        m.echo_angle
    );
    if m.ambient {
        code.push_str("            ambient: true,\n");
        if let Some(target) = m.morph_to {
            let _ = writeln!(
                code,
                "            morph_to: SignatureShape::{},",
                signature_shape_rust(target)
            );
        }
        let _ = writeln!(code, "            morph_duration: {:?},", m.morph_duration);
        let _ = writeln!(code, "            motion_delay: {:?},", m.motion_delay);
    }
    if let Some(label) = m.label {
        // RSX interprets braces in string props as interpolation.
        let label = label.replace('{', "{{").replace('}', "}}");
        let _ = writeln!(code, "            label: {label:?},");
    }
    code + r#"            style: "width: 100%; max-width: 400px;",
        }
    }
}
"#
}

#[cfg(target_arch = "wasm32")]
fn use_contour(
    model: &ShapeArtworkOptions,
    choreography: ReadSignal<crate::motion::choreography::Choreography>,
    stage: ReadSignal<crate::motion::Stage>,
) -> crate::motion::Mount {
    use crate::motion::{
        animation::bezier,
        browser::{dom::ElementExt, frame},
        choreography::ease,
        shapes, use_live_behaviour,
    };
    use web_sys::Element as WebElement;

    let settings = (
        model.name,
        model.ambient.then_some(model.morph_to).flatten(),
        model.morph_duration,
        model.motion_delay,
    );
    let motion = use_memo(use_reactive(&settings, |s| s));
    use_live_behaviour(move |svg| {
        let (name, target, duration, delay) = motion();
        let rest = name.path();
        // A live collection follows layer toggles without restarting the cycle.
        let host: &WebElement = svg;
        let paths = host.get_elements_by_tag_name("path");
        let paint = move |d: &str| {
            for index in 0..paths.length() {
                if let Some(path) = paths.item(index) {
                    path.attr("d", d);
                }
            }
        };
        let timing = choreography();
        if timing.quiet || !stage().enabled || !stage().in_view {
            paint(&rest);
            return None;
        }
        if let Some(target) = target.filter(|t| *t != name) {
            let far = target.path();
            let blended = shapes::BlendedPath::new(&rest, &far);
            let scratch = std::cell::RefCell::new(String::new());
            paint(&rest);
            let ticker = frame::repeat(move |ms| {
                let seconds = ms / 1000.0 - delay;
                if seconds < 0.0 {
                    return;
                }
                let phase = (seconds / duration).fract() * 2.0;
                let share = if phase < 1.0 {
                    bezier(ease::SETTLE, phase)
                } else {
                    1.0 - bezier(ease::SETTLE, phase - 1.0)
                };
                let mut buf = scratch.borrow_mut();
                blended.write_into(share, &mut buf);
                paint(&buf);
            });
            return Some(ticker);
        }
        paint(&rest);
        None
    })
}

/// A signature silhouette with an optional cast shadow and rear outline.
/// Supply a label for meaningful artwork. Ambient motion needs a distinct target.
#[component]
pub fn ShapeArtwork(
    #[props(default)] name: SignatureShape,
    #[props(default)] tone: ShapeArtworkTone,
    #[props(default)] rotation: f64,
    #[props(default = true)] filled: bool,
    #[props(default = true)] shadow: bool,
    #[props(default = 45.0)] shadow_angle: f64,
    #[props(default = true)] echo: bool,
    #[props(default = -18.0)] echo_angle: f64,
    #[props(into)] label: Option<String>,
    #[props(default)] ambient: bool,
    morph_to: Option<SignatureShape>,
    #[props(default = 10.0)] morph_duration: f64,
    #[props(default)] motion_delay: f64,
    #[props(extends = GlobalAttributes, extends = svg)] attributes: Vec<Attribute>,
) -> Element {
    let model = ShapeArtworkOptions {
        name,
        tone,
        rotation,
        filled,
        shadow,
        shadow_angle,
        echo,
        echo_angle,
        label,
        ambient,
        morph_to,
        morph_duration,
        motion_delay,
    }
    .normalized();
    let choreography = use_choreography();
    let (watch, stage) = use_motion_visibility();
    let quiet = choreography().quiet || !stage().enabled || !stage().in_view;
    #[cfg(target_arch = "wasm32")]
    let animate = use_contour(&model, choreography, stage);
    let path = use_memo(use_reactive(&name, SignatureShape::path));
    let layers = model.layers(None);
    let base = attributes!(svg {
        class: "v-shape-artwork",
        "data-slot": "shape-artwork",
        "data-shape": name.name(),
        "data-morph-to": morph_to.filter(|_| ambient).map(SignatureShape::name),
        "data-ambient": ambient.then_some("true"),
        "data-tone": tone.palette().0,
        "data-quiet": if quiet { "true" } else { "false" },
        "viewBox": VIEW_BOX,
        "role": model.label.is_some().then_some("img"),
        "aria-hidden": model.label.is_none().then_some("true"),
        "aria-label": model.label,
        "focusable": "false",
        onmounted: move |event: MountedEvent| {
            #[cfg(target_arch = "wasm32")]
            animate.call(event.clone());
            watch.call(event);
        },
    });
    rsx! {
        svg { ..merge(vec![base, attributes]),
            for layer in layers {
                g {
                    key: "{layer.key}",
                    "data-artwork-layer": layer.key,
                    "transform": layer.transform,
                    "opacity": layer.opacity,
                    path {
                        "d": path(),
                        "fill": layer.fill,
                        "stroke": layer.stroke,
                        "stroke-width": layer.width,
                        "stroke-linejoin": "round",
                    }
                }
            }
        }
    }
}
