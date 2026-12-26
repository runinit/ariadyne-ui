//! A persistent native component moving between a floating silhouette and its measured layout.
//!
//! Pass the native element through `r#as` (following decision D11) so `AssemblyPart` places its
//! geometry, clipping, paint variables, and motion locks directly on that root without an extra
//! wrapper element. Exit timing from upstream `usePresence()` is exposed via `present` and
//! `on_exit_complete`.
//!
//! Public prop types exported alongside [`AssemblyPart`]: [`AssemblyRect`], [`AssemblyContour`],
//! and [`AssemblyPartTone`]. Upstream `lib/assembly-geometry.ts` helpers live here as `pub(crate)`
//! items for reuse by `organism-composition` and `organism-assembly`.

use crate::{
    attributes::{AsChild, Slot, merge, style},
    motion::{
        BROWSER,
        animation::{Ease, Transition, bezier},
        browser::{
            dom::{self, ElementExt, StyleExt},
            frame,
            lane::LiveLane,
        },
        choreography,
        geometry::push_fixed,
        shapes, use_choreography,
    },
    ui::SignatureShape,
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::{
    cell::{Cell, RefCell},
    f64::consts::{FRAC_PI_2, TAU},
    fmt,
    rc::Rc,
};
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

/// Colour tone shown while an [`AssemblyPart`] is travelling.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AssemblyPartTone {
    /// Pink accent surface.
    #[default]
    Pink,
    /// Blue accent surface.
    Blue,
    /// Olive accent surface.
    Olive,
    /// Yellow accent surface.
    Yellow,
}

impl AssemblyPartTone {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Pink => "pink",
            Self::Blue => "blue",
            Self::Olive => "olive",
            Self::Yellow => "yellow",
        }
    }
}

/// Local stage rectangle for an [`AssemblyPart`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AssemblyRect {
    /// Horizontal offset from the stage left edge in pixels.
    pub x: f64,
    /// Vertical offset from the stage top edge in pixels.
    pub y: f64,
    /// Width in pixels.
    pub width: f64,
    /// Height in pixels.
    pub height: f64,
    /// Rotation around the centre in degrees.
    pub rotate: f64,
}

impl AssemblyRect {
    /// Creates an unrotated rectangle at `(x, y)` with the given dimensions.
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
            rotate: 0.0,
        }
    }

    /// Returns this rectangle rotated by `degrees` around its centre.
    pub const fn with_rotate(mut self, degrees: f64) -> Self {
        self.rotate = degrees;
        self
    }
}

/// Silhouette used to clip an [`AssemblyPart`] while it travels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AssemblyContour {
    /// Rounded rectangle matching the part's width, height, and corner radius.
    #[default]
    Rounded,
    /// Circular silhouette fitting inside the part's bounds.
    Circle,
    /// One of the twelve morphable signature shapes.
    Shape(SignatureShape),
}

/// Composition kinds supported by `organism_geometry`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code, reason = "reused by organism-composition/organism-assembly")]
pub(crate) enum OrganismKind {
    Profile,
    SidePanel,
    Dock,
    Chat,
    Focus,
    Invite,
    Dashboard,
}

/// Choice metadata displayed by the assembly studio chooser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code, reason = "reused by organism-assembly")]
pub(crate) struct OrganismChoice {
    pub value: OrganismKind,
    pub label: &'static str,
    pub icon: &'static str,
}

#[allow(dead_code, reason = "reused by organism-assembly")]
pub(crate) const ORGANISM_CHOICES: &[OrganismChoice] = &[
    OrganismChoice {
        value: OrganismKind::Profile,
        label: "Profile",
        icon: "user",
    },
    OrganismChoice {
        value: OrganismKind::SidePanel,
        label: "Panel",
        icon: "panel-left",
    },
    OrganismChoice {
        value: OrganismKind::Dock,
        label: "Dock",
        icon: "layout-grid",
    },
    OrganismChoice {
        value: OrganismKind::Chat,
        label: "Chat",
        icon: "message-circle",
    },
    OrganismChoice {
        value: OrganismKind::Focus,
        label: "Focus",
        icon: "timer",
    },
    OrganismChoice {
        value: OrganismKind::Invite,
        label: "Invite",
        icon: "calendar",
    },
];

/// Part identifier within a measured organism composition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(dead_code, reason = "reused by organism-composition")]
pub(crate) enum AssemblyPartId {
    Surface,
    Cover,
    Avatar,
    Badge,
    Identity,
    Stats,
    Composer,
    Primary,
    Secondary,
    Save,
    Thread,
    Progress,
    Caption,
    Participants,
    Task(usize),
    Tool(usize),
}

impl fmt::Display for AssemblyPartId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Surface => f.write_str("surface"),
            Self::Cover => f.write_str("cover"),
            Self::Avatar => f.write_str("avatar"),
            Self::Badge => f.write_str("badge"),
            Self::Identity => f.write_str("identity"),
            Self::Stats => f.write_str("stats"),
            Self::Composer => f.write_str("composer"),
            Self::Primary => f.write_str("primary"),
            Self::Secondary => f.write_str("secondary"),
            Self::Save => f.write_str("save"),
            Self::Thread => f.write_str("thread"),
            Self::Progress => f.write_str("progress"),
            Self::Caption => f.write_str("caption"),
            Self::Participants => f.write_str("participants"),
            Self::Task(index) => write!(f, "task-{index}"),
            Self::Tool(index) => write!(f, "tool-{index}"),
        }
    }
}

/// Measured layout returned by [`organism_geometry`].
#[derive(Clone, Debug, PartialEq)]
#[allow(dead_code, reason = "reused by organism-composition")]
pub(crate) struct AssemblyGeometry {
    pub height: f64,
    /// Part rectangles in insertion order (matching upstream scatter anchor assignment).
    pub parts: Vec<(AssemblyPartId, AssemblyRect)>,
}

impl AssemblyGeometry {
    #[allow(dead_code, reason = "reused by organism-composition and tests")]
    pub(crate) fn get(&self, id: AssemblyPartId) -> Option<&AssemblyRect> {
        self.parts
            .iter()
            .find(|(part_id, _)| *part_id == id)
            .map(|(_, rect)| rect)
    }

    fn set(&mut self, id: AssemblyPartId, rect: AssemblyRect) {
        if let Some((_, existing)) = self.parts.iter_mut().find(|(part_id, _)| *part_id == id) {
            *existing = rect;
        } else {
            self.parts.push((id, rect));
        }
    }
}

/// Optional layout parameters for [`organism_geometry`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[allow(dead_code, reason = "reused by organism-composition")]
pub(crate) struct AssemblyGeometryOptions {
    pub profile_composer: bool,
    pub item_count: Option<f64>,
}

const FLOATING_SHAPES: [SignatureShape; 8] = [
    SignatureShape::ScallopedSquare,
    SignatureShape::Daisy12,
    SignatureShape::RibbonSoft,
    SignatureShape::Cloud3,
    SignatureShape::SeedWing,
    SignatureShape::CloverSoft,
    SignatureShape::Petal7,
    SignatureShape::Cushion,
];

/// Deterministically picks a floating signature silhouette for a part identity.
#[allow(dead_code, reason = "reused by organism-composition and tests")]
pub(crate) fn floating_contour(part: &str) -> AssemblyContour {
    let sum: usize = part.encode_utf16().map(usize::from).sum();
    AssemblyContour::Shape(FLOATING_SHAPES[sum % FLOATING_SHAPES.len()])
}

const CONTOUR_POINTS: usize = 96;
type ContourPoints = [(f64, f64); CONTOUR_POINTS];

/// Extracts the 96 contour control vertices in percentage space `(0..=100)`.
fn contour_points(contour: AssemblyContour, width: f64, height: f64, radius: f64) -> ContourPoints {
    let mut out = [(50.0, 50.0); CONTOUR_POINTS];
    match contour {
        AssemblyContour::Shape(shape) => {
            let path = shapes::find(shape.name())
                .map(shapes::Shape::path)
                .unwrap_or_default();
            let numbers = parse_numbers(&path);
            for (i, slot) in out.iter_mut().enumerate() {
                let offset = if i == 0 { 0 } else { 2 + (i - 1) * 6 + 4 };
                if let (Some(&x), Some(&y)) = (numbers.get(offset), numbers.get(offset + 1)) {
                    *slot = (x, y);
                }
            }
        }
        AssemblyContour::Circle | AssemblyContour::Rounded => {
            let w = width.max(1.0) / 2.0;
            let h = height.max(1.0) / 2.0;
            let r = radius.min(w).min(h);
            for (i, slot) in out.iter_mut().enumerate() {
                let angle = i as f64 / CONTOUR_POINTS as f64 * TAU;
                if contour == AssemblyContour::Circle {
                    *slot = (50.0 + 49.8 * angle.cos(), 50.0 + 49.8 * angle.sin());
                    continue;
                }
                // Each corner keeps eight samples even on a tall panel or a very wide input.
                let quarter = i / 24;
                let u = (i % 24) as f64 / 8.0;
                let (bw, bh) = if quarter % 2 == 1 { (h, w) } else { (w, h) };
                let (lx, ly) = if u < 1.0 {
                    (bw, (bh - r) * u)
                } else if u < 2.0 {
                    let a = (u - 1.0) * FRAC_PI_2;
                    (bw - r + r * a.cos(), bh - r + r * a.sin())
                } else {
                    ((bw - r) * (3.0 - u), bh)
                };
                let turn = quarter as f64 * FRAC_PI_2;
                let px = lx * turn.cos() - ly * turn.sin();
                let py = lx * turn.sin() + ly * turn.cos();
                *slot = (50.0 + px / w * 49.8, 50.0 + py / h * 49.8);
            }
        }
    }
    out
}

fn parse_numbers(text: &str) -> Vec<f64> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let start = i;
        if bytes[i] == b'-' {
            i += 1;
        }
        let mut saw_digit = false;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            saw_digit = true;
            i += 1;
        }
        if i < bytes.len() && bytes[i] == b'.' {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                saw_digit = true;
                i += 1;
            }
        }
        if saw_digit {
            if let Ok(value) = text[start..i].parse::<f64>() {
                out.push(value);
            }
        } else {
            i += 1;
        }
    }
    out
}

fn format_polygon(points: &ContourPoints) -> String {
    let mut out = String::with_capacity(CONTOUR_POINTS * 16 + 10);
    out.push_str("polygon(");
    for (i, (x, y)) in points.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        push_fixed(&mut out, *x, 3);
        out.push_str("% ");
        push_fixed(&mut out, *y, 3);
        out.push('%');
    }
    out.push(')');
    out
}

fn lerp_points(from: &ContourPoints, to: &ContourPoints, progress: f64) -> ContourPoints {
    std::array::from_fn(|i| {
        let (ax, ay) = from[i];
        let (bx, by) = to[i];
        (ax + (bx - ax) * progress, ay + (by - ay) * progress)
    })
}

/// Matching 96-point `polygon(...)` topology so the native surface keeps one continuous contour.
#[allow(dead_code, reason = "reused by organism-composition and tests")]
pub(crate) fn assembly_contour(
    contour: AssemblyContour,
    width: f64,
    height: f64,
    radius: f64,
) -> String {
    format_polygon(&contour_points(contour, width, height, radius))
}

/// Computes distinct native compositions in local stage coordinates.
#[allow(dead_code, reason = "reused by organism-composition and tests")]
pub(crate) fn organism_geometry(
    kind: OrganismKind,
    available: f64,
    scattered: bool,
    options: AssemblyGeometryOptions,
) -> AssemblyGeometry {
    let width = if available.is_finite() {
        available
    } else {
        360.0
    }
    .max(240.0);
    let max_frame = match kind {
        OrganismKind::SidePanel | OrganismKind::Dashboard => 356.0,
        OrganismKind::Dock => 400.0,
        OrganismKind::Profile | OrganismKind::Focus => 364.0,
        OrganismKind::Invite => 384.0,
        OrganismKind::Chat => 416.0,
    };
    let frame_width = (width - 24.0).min(max_frame);
    let left = (width - frame_width) / 2.0;
    let pad = 20.0;
    let inside = frame_width - pad * 2.0;
    let x = left + pad;
    let rect = |x: f64, y: f64, width: f64, height: f64| AssemblyRect::new(x, y, width, height);
    let count_raw = options
        .item_count
        .filter(|value| value.is_finite())
        .unwrap_or(3.0)
        .floor();
    let count = count_raw.clamp(0.0, 4.0) as usize;
    let mut geometry = AssemblyGeometry {
        height: 454.0,
        parts: Vec::new(),
    };

    match kind {
        OrganismKind::Profile => {
            geometry.height = if options.profile_composer {
                510.0
            } else {
                454.0
            };
            geometry.set(
                AssemblyPartId::Surface,
                rect(left, 20.0, frame_width, geometry.height - 44.0),
            );
            geometry.set(
                AssemblyPartId::Cover,
                rect(left + 8.0, 28.0, frame_width - 16.0, 124.0),
            );
            geometry.set(AssemblyPartId::Avatar, rect(x, 118.0, 72.0, 72.0));
            geometry.set(
                AssemblyPartId::Badge,
                rect(x + inside - 104.0, 168.0, 104.0, 24.0),
            );
            geometry.set(AssemblyPartId::Identity, rect(x, 212.0, inside, 64.0));
            geometry.set(AssemblyPartId::Stats, rect(x, 294.0, inside, 40.0));
            geometry.set(
                AssemblyPartId::Primary,
                rect(x, 356.0, (inside - 10.0) / 2.0, 40.0),
            );
            geometry.set(
                AssemblyPartId::Secondary,
                rect(
                    x + (inside + 10.0) / 2.0,
                    356.0,
                    (inside - 10.0) / 2.0,
                    40.0,
                ),
            );
            geometry.set(
                AssemblyPartId::Save,
                rect(left + frame_width - 56.0, 44.0, 32.0, 32.0),
            );
            if options.profile_composer {
                geometry.set(AssemblyPartId::Composer, rect(x, 418.0, inside, 52.0));
            }
        }
        OrganismKind::Dock => {
            geometry.height = 262.0;
            let gap = 8.0;
            let tool_size = 68.0_f64.min(
                (frame_width - 80.0 - (count.saturating_sub(1) as f64) * gap)
                    / (count.max(1) as f64),
            );
            let lead = 52.0;
            let content_width =
                lead + count as f64 * tool_size + count.saturating_sub(1) as f64 * gap;
            let start = (width - content_width) / 2.0;
            geometry.set(
                AssemblyPartId::Identity,
                rect(left, 40.0, frame_width, 32.0),
            );
            geometry.set(AssemblyPartId::Surface, rect(left, 92.0, frame_width, 96.0));
            geometry.set(AssemblyPartId::Avatar, rect(start, 119.0, 40.0, 40.0));
            for index in 0..count {
                geometry.set(
                    AssemblyPartId::Tool(index),
                    rect(
                        start + lead + index as f64 * (tool_size + gap),
                        106.0,
                        tool_size,
                        68.0,
                    ),
                );
            }
            geometry.set(
                AssemblyPartId::Caption,
                rect(left, 208.0, frame_width, 34.0),
            );
        }
        OrganismKind::Chat => {
            geometry.height = 528.0;
            geometry.set(
                AssemblyPartId::Surface,
                rect(left, 20.0, frame_width, 484.0),
            );
            geometry.set(AssemblyPartId::Avatar, rect(x, 46.0, 40.0, 40.0));
            geometry.set(
                AssemblyPartId::Identity,
                rect(x + 52.0, 43.0, inside - 92.0, 48.0),
            );
            geometry.set(
                AssemblyPartId::Save,
                rect(x + inside - 32.0, 48.0, 32.0, 32.0),
            );
            geometry.set(AssemblyPartId::Badge, rect(x, 104.0, inside, 24.0));
            geometry.set(AssemblyPartId::Thread, rect(x, 144.0, inside, 242.0));
            geometry.set(AssemblyPartId::Composer, rect(x, 411.0, inside, 52.0));
            geometry.set(AssemblyPartId::Caption, rect(x, 477.0, inside, 16.0));
        }
        OrganismKind::Focus => {
            geometry.height = 448.0;
            geometry.set(
                AssemblyPartId::Surface,
                rect(left, 20.0, frame_width, 404.0),
            );
            geometry.set(AssemblyPartId::Identity, rect(x, 48.0, inside - 64.0, 70.0));
            geometry.set(
                AssemblyPartId::Cover,
                rect(x + inside - 60.0, 44.0, 60.0, 76.0),
            );
            geometry.set(AssemblyPartId::Stats, rect(x, 146.0, inside, 88.0));
            geometry.set(AssemblyPartId::Progress, rect(x, 259.0, inside, 12.0));
            geometry.set(AssemblyPartId::Badge, rect(x, 285.0, inside, 40.0));
            geometry.set(AssemblyPartId::Primary, rect(x, 342.0, inside - 54.0, 44.0));
            geometry.set(
                AssemblyPartId::Secondary,
                rect(x + inside - 44.0, 342.0, 44.0, 44.0),
            );
            geometry.set(AssemblyPartId::Caption, rect(x, 398.0, inside, 16.0));
        }
        OrganismKind::Invite => {
            geometry.height = 538.0;
            geometry.set(
                AssemblyPartId::Surface,
                rect(left, 20.0, frame_width, 494.0),
            );
            geometry.set(
                AssemblyPartId::Cover,
                rect(left + 8.0, 28.0, frame_width - 16.0, 116.0),
            );
            geometry.set(AssemblyPartId::Identity, rect(x, 166.0, inside, 88.0));
            geometry.set(AssemblyPartId::Stats, rect(x, 271.0, inside, 56.0));
            geometry.set(AssemblyPartId::Participants, rect(x, 349.0, inside, 40.0));
            geometry.set(AssemblyPartId::Caption, rect(x, 409.0, inside, 22.0));
            geometry.set(
                AssemblyPartId::Primary,
                rect(x, 452.0, (inside - 10.0) / 2.0, 44.0),
            );
            geometry.set(
                AssemblyPartId::Secondary,
                rect(
                    x + (inside + 10.0) / 2.0,
                    452.0,
                    (inside - 10.0) / 2.0,
                    44.0,
                ),
            );
        }
        OrganismKind::SidePanel | OrganismKind::Dashboard => {
            geometry.height = 304.0 + count as f64 * 74.0;
            geometry.set(
                AssemblyPartId::Surface,
                rect(left, 20.0, frame_width, geometry.height - 44.0),
            );
            geometry.set(AssemblyPartId::Identity, rect(x, 48.0, inside - 70.0, 70.0));
            geometry.set(
                AssemblyPartId::Cover,
                rect(x + inside - 62.0, 44.0, 62.0, 84.0),
            );
            geometry.set(AssemblyPartId::Badge, rect(x, 140.0, inside, 24.0));
            geometry.set(
                AssemblyPartId::Progress,
                rect(x, 184.0 + count as f64 * 74.0, inside, 26.0),
            );
            geometry.set(
                AssemblyPartId::Secondary,
                rect(x, 218.0 + count as f64 * 74.0, inside, 40.0),
            );
            for index in 0..count {
                geometry.set(
                    AssemblyPartId::Task(index),
                    rect(x, 178.0 + index as f64 * 74.0, inside, 64.0),
                );
            }
        }
    }

    if scattered {
        let stage_height = geometry.height.max(360.0);
        let unit = (width * 0.21).min(stage_height * 0.14).min(82.0);
        // Authored, uneven anchors retain identity without hydration randomness or a visible grid.
        const ANCHORS: [[f64; 4]; 10] = [
            [0.23, 0.15, 0.96, -12.0],
            [0.70, 0.13, 0.70, 14.0],
            [0.50, 0.34, 1.20, -9.0],
            [0.13, 0.44, 0.80, 8.0],
            [0.84, 0.48, 0.90, -17.0],
            [0.29, 0.66, 0.67, 13.0],
            [0.70, 0.72, 1.0, -8.0],
            [0.13, 0.88, 0.73, 18.0],
            [0.57, 0.91, 0.84, -11.0],
            [0.85, 0.90, 0.64, 9.0],
        ];
        for (index, (_, part)) in geometry.parts.iter_mut().enumerate() {
            if let Some(&[cx, cy, scale, rotation]) = ANCHORS.get(index) {
                let size = unit * scale;
                *part = AssemblyRect::new(
                    width * cx - size / 2.0,
                    stage_height * cy - size / 2.0,
                    size,
                    size,
                )
                .with_rotate(rotation);
            }
        }
        geometry.height = stage_height;
    }

    geometry
}

fn colour_mix(start: &str, end: &str, amount: f64) -> String {
    if amount >= 1.0 {
        end.to_string()
    } else if amount <= 0.0 {
        start.to_string()
    } else {
        format!(
            "color-mix(in oklab, {start} {}%, {end} {}%)",
            (1.0 - amount) * 100.0,
            amount * 100.0
        )
    }
}

#[derive(Clone, PartialEq)]
struct PartPaint {
    background: String,
    ink: String,
}

/// Samples the authored endpoint on the real native root while excluding only the owned morph SVG.
fn native_paint(node: &HtmlElement) -> PartPaint {
    let body = node.query_selector(":scope > svg.v-morph").ok().flatten();
    let next = body.as_ref().and_then(|el| el.next_sibling());
    let classes = node.class_list();
    let live = classes.contains("v-morph-live");
    let style = node.style();
    let fill = style.get_property_value("--mfill").unwrap_or_default();
    let priority = style.get_property_priority("--mfill");
    let element: &web_sys::Element = node.as_ref();
    element.attr("data-assembly-paint-probe", "");
    if let Some(body) = &body {
        body.remove();
    }
    if live {
        let _ = classes.remove_1("v-morph-live");
    }
    if element.has_attribute("data-auto-morph") {
        let _ = style.remove_property("--mfill");
    }
    let paint = PartPaint {
        background: element.computed("background-color"),
        ink: element.computed("color"),
    };
    if let Some(body) = &body {
        let _ = node.insert_before(body, next.as_ref());
    }
    if live {
        let _ = classes.add_1("v-morph-live");
    }
    if !fill.is_empty() {
        let _ = style.set_property_with_priority("--mfill", &fill, &priority);
    }
    let _ = element.remove_attribute("data-assembly-paint-probe");
    paint
}

fn sample_target(node: &HtmlElement, arriving: bool, tone: AssemblyPartTone) -> PartPaint {
    if arriving {
        native_paint(node)
    } else {
        let background = node.computed("--assembly-tone").trim().to_string();
        PartPaint {
            background: if background.is_empty() {
                format!("var(--v-{})", tone.as_str())
            } else {
                background
            },
            ink: "var(--v-on-accent)".to_string(),
        }
    }
}

#[derive(Clone, PartialEq)]
struct PartTarget {
    identity: String,
    transition_key: Option<String>,
    destination: AssemblyRect,
    target_contour: AssemblyContour,
    path: String,
    points: ContourPoints,
    radius: f64,
    duration: f64,
    delay: f64,
    curve: f64,
    floating: bool,
    released: bool,
    reveal: bool,
    present: bool,
    quiet: bool,
    immediate: bool,
    tone: AssemblyPartTone,
}

#[derive(Clone, Copy)]
struct PartCallbacks {
    on_progress: Option<Callback<f64>>,
    on_rest: Option<Callback<()>>,
    on_exit_complete: Option<Callback<()>>,
}

struct PaintState {
    start: PartPaint,
    end: PartPaint,
    from: f64,
    now: f64,
}

struct ContourState {
    last: ContourPoints,
    has_clip: bool,
}

const SHAPE_EASE: Ease = [0.22, 0.7, 0.2, 1.0];
const DRIFT_DURATION_MS: f64 = 4400.0;

fn drift_offset(start_y: f64, dest_y: f64, elapsed_ms: f64) -> f64 {
    let phase = (elapsed_ms % DRIFT_DURATION_MS) / (DRIFT_DURATION_MS / 3.0);
    let seg = phase.floor() as usize;
    let eased = bezier(choreography::ease::IN_OUT, phase.fract());
    match seg {
        0 => start_y + ((dest_y - 4.0) - start_y) * eased,
        1 => (dest_y - 4.0) + ((dest_y + 2.0) - (dest_y - 4.0)) * eased,
        _ => (dest_y + 2.0) + (dest_y - (dest_y + 2.0)) * eased,
    }
}

struct PartDriver {
    node: HtmlElement,
    x: LiveLane,
    y: LiveLane,
    width: LiveLane,
    height: LiveLane,
    rotate: LiveLane,
    shape: LiveLane,
    content_opacity: LiveLane,
    opacity: LiveLane,
    paint: LiveLane,
    contour: Rc<RefCell<ContourState>>,
    paint_state: Rc<RefCell<Option<PaintState>>>,
    shape_endpoints: Rc<RefCell<(ContourPoints, ContourPoints)>>,
    has_traveled: bool,
    generation: Rc<Cell<u64>>,
    drift: Rc<RefCell<Option<frame::Ticker>>>,
    theme_observer: Option<dom::Mutations>,
    last_target: Option<PartTarget>,
    callbacks: Rc<Cell<PartCallbacks>>,
}

impl PartDriver {
    fn new(
        node: HtmlElement,
        origin: AssemblyRect,
        initial_points: ContourPoints,
        initial_reveal: bool,
        released: bool,
        callbacks: PartCallbacks,
    ) -> Self {
        let contour = Rc::new(RefCell::new(ContourState {
            last: initial_points,
            has_clip: !released,
        }));
        let paint_state = Rc::new(RefCell::new(None::<PaintState>));
        let shape_endpoints = Rc::new(RefCell::new((initial_points, initial_points)));
        let callbacks_cell = Rc::new(Cell::new(callbacks));

        let x_node = node.clone();
        let x = LiveLane::new(origin.x, move |v| {
            x_node.style_to("left", &format!("{v}px"))
        });
        let y_node = node.clone();
        let y = LiveLane::new(origin.y, move |v| y_node.style_to("top", &format!("{v}px")));
        let w_node = node.clone();
        let width = LiveLane::new(origin.width, move |v| {
            w_node.style_to("width", &format!("{v}px"))
        });
        let h_node = node.clone();
        let height = LiveLane::new(origin.height, move |v| {
            h_node.style_to("height", &format!("{v}px"))
        });
        let r_node = node.clone();
        let rotate = LiveLane::new(origin.rotate, move |v| {
            r_node.style_to("--assembly-rotation", &format!("{v}deg"))
        });

        let s_node = node.clone();
        let s_contour = contour.clone();
        let s_endpoints = shape_endpoints.clone();
        let shape = LiveLane::new(0.0, move |progress| {
            let (from, to) = *s_endpoints.borrow();
            let points = lerp_points(&from, &to, progress);
            s_contour.borrow_mut().last = points;
            s_contour.borrow_mut().has_clip = true;
            s_node.style_to("clip-path", &format_polygon(&points));
        });

        let c_node = node.clone();
        let content_opacity = LiveLane::new(if initial_reveal { 1.0 } else { 0.0 }, move |v| {
            c_node.style_to("--assembly-content-opacity", &v.to_string())
        });
        let o_node = node.clone();
        let opacity = LiveLane::new(1.0, move |v| o_node.style_to("opacity", &v.to_string()));

        let p_node = node.clone();
        let p_state = paint_state.clone();
        let p_cb = callbacks_cell.clone();
        let paint = LiveLane::new(0.0, move |progress| {
            let update = {
                let mut guard = p_state.borrow_mut();
                guard.as_mut().map(|st| {
                    st.now = progress;
                    let amount =
                        ((progress - st.from) / (1.0 - st.from).max(0.001)).clamp(0.0, 1.0);
                    (
                        colour_mix(&st.start.background, &st.end.background, amount),
                        colour_mix(&st.start.ink, &st.end.ink, amount),
                        amount,
                    )
                })
            };
            if let Some((bg, ink, amount)) = update {
                p_node.style_to("--assembly-paint-bg", &bg);
                p_node.style_to("--assembly-paint-ink", &ink);
                p_node.style_to("--assembly-paint-progress", &amount.to_string());
            }
            if let Some(cb) = p_cb.get().on_progress {
                cb.call(progress);
            }
        });

        Self {
            node,
            x,
            y,
            width,
            height,
            rotate,
            shape,
            content_opacity,
            opacity,
            paint,
            contour,
            paint_state,
            shape_endpoints,
            has_traveled: false,
            generation: Rc::new(Cell::new(0)),
            drift: Rc::new(RefCell::new(None)),
            theme_observer: None,
            last_target: None,
            callbacks: callbacks_cell,
        }
    }

    fn set_callbacks(&self, callbacks: PartCallbacks) {
        self.callbacks.set(callbacks);
    }

    fn watch_theme(&mut self, released: bool, arriving: bool, tone: AssemblyPartTone) {
        self.theme_observer = None;
        let Some(root) = dom::root() else { return };
        let node = self.node.clone();
        let paint_state = self.paint_state.clone();
        let observer = dom::Mutations::new(move |_| {
            if released {
                let paint = native_paint(&node);
                node.style_to("--assembly-paint-bg", &paint.background);
                node.style_to("--assembly-paint-ink", &paint.ink);
                return;
            }
            let mut guard = paint_state.borrow_mut();
            let Some(st) = guard.as_mut() else { return };
            if st.now >= 1.0 {
                return;
            }
            let el: &web_sys::Element = node.as_ref();
            st.start = PartPaint {
                background: el.computed("background-color"),
                ink: el.computed("color"),
            };
            st.end = sample_target(&node, arriving, tone);
            st.from = st.now;
        });
        if let Some(observer) = observer {
            observer.attributes(root.as_ref(), &["data-mode", "data-skin", "style"]);
            self.theme_observer = Some(observer);
        }
    }

    fn stop_drift(&mut self) {
        self.drift.borrow_mut().take();
    }

    fn apply(&mut self, target: PartTarget) {
        if self.last_target.as_ref() == Some(&target) {
            return;
        }
        self.last_target = Some(target.clone());
        self.stop_drift();
        let next_gen = self.generation.get().wrapping_add(1);
        self.generation.set(next_gen);

        let arriving = target.present
            && matches!(
                target.target_contour,
                AssemblyContour::Rounded | AssemblyContour::Circle
            );
        let el: &web_sys::Element = self.node.as_ref();
        let paint_start = PartPaint {
            background: el.computed("background-color"),
            ink: el.computed("color"),
        };
        let paint_end = sample_target(&self.node, arriving, target.tone);

        if target.released || target.quiet || target.immediate {
            self.theme_observer = None;
            self.x.stop();
            self.x.jump(target.destination.x);
            self.y.stop();
            self.y.jump(target.destination.y);
            self.width.stop();
            self.width.jump(target.destination.width);
            self.height.stop();
            self.height.jump(target.destination.height);
            self.rotate.stop();
            self.rotate.jump(target.destination.rotate);

            self.shape.stop();
            {
                let mut cs = self.contour.borrow_mut();
                cs.last = target.points;
                cs.has_clip = !target.released;
            }
            if target.released {
                self.node.style_to("clip-path", "");
            } else {
                self.node.style_to("clip-path", &target.path);
            }

            self.paint.stop();
            *self.paint_state.borrow_mut() = Some(PaintState {
                start: paint_end.clone(),
                end: paint_end.clone(),
                from: 1.0,
                now: 1.0,
            });
            self.node
                .style_to("--assembly-paint-bg", &paint_end.background);
            self.node.style_to("--assembly-paint-ink", &paint_end.ink);
            self.node.style_to("--assembly-paint-progress", "1");

            self.content_opacity.stop();
            self.content_opacity
                .jump(if target.present && (target.reveal || arriving) {
                    1.0
                } else {
                    0.0
                });
            self.opacity.stop();
            self.opacity.jump(if target.present { 1.0 } else { 0.0 });

            if target.released {
                self.watch_theme(true, arriving, target.tone);
            }

            let cbs = self.callbacks.get();
            if target.present {
                if let Some(cb) = cbs.on_progress {
                    cb.call(1.0);
                }
                if let Some(cb) = cbs.on_rest {
                    cb.call(());
                }
            } else if (target.quiet || target.immediate)
                && let Some(cb) = cbs.on_exit_complete
            {
                cb.call(());
            }
            return;
        }

        // Preserve visible contour before starting the next polygon tween.
        let from_points = {
            let mut cs = self.contour.borrow_mut();
            if !cs.has_clip {
                cs.has_clip = true;
                self.node.style_to("clip-path", &format_polygon(&cs.last));
            }
            cs.last
        };
        *self.shape_endpoints.borrow_mut() = (from_points, target.points);
        *self.paint_state.borrow_mut() = Some(PaintState {
            start: paint_start,
            end: paint_end,
            from: 0.0,
            now: 0.0,
        });
        self.watch_theme(false, arriving, target.tone);

        let speed = if target.duration.is_finite() {
            target.duration.clamp(0.35, 3.0)
        } else {
            1.15
        };
        let stiffness = 110.0 / (speed * speed);
        let damping = 23.0 / speed;
        let initial_delay = if self.has_traveled {
            0.0
        } else if target.delay.is_finite() {
            target.delay.clamp(0.0, 0.4)
        } else {
            0.0
        };
        self.has_traveled = true;
        let curve = if target.curve.is_finite() {
            target.curve.clamp(0.0, 1.0)
        } else {
            0.65
        };

        let remaining = Rc::new(Cell::new(9_usize));
        let generation = self.generation.clone();
        let callbacks = self.callbacks.clone();
        let drift_slot = self.drift.clone();
        let drift_node = self.node.clone();
        let present = target.present;
        let floating = target.floating;
        let dest_y = target.destination.y;

        let make_done = move || {
            let remaining = remaining.clone();
            let generation = generation.clone();
            let callbacks = callbacks.clone();
            let drift_slot = drift_slot.clone();
            let drift_node = drift_node.clone();
            move || {
                if generation.get() != next_gen {
                    return;
                }
                let left = remaining.get().saturating_sub(1);
                remaining.set(left);
                if left != 0 {
                    return;
                }
                let cbs = callbacks.get();
                if let Some(cb) = cbs.on_progress {
                    cb.call(1.0);
                }
                if present {
                    if let Some(cb) = cbs.on_rest {
                        cb.call(());
                    }
                    if floating {
                        let start_y = dest_y;
                        let ticker = frame::repeat(move |elapsed| {
                            if generation.get() != next_gen {
                                return;
                            }
                            let y = drift_offset(start_y, dest_y, elapsed);
                            drift_node.style_to("top", &format!("{y}px"));
                        });
                        *drift_slot.borrow_mut() = Some(ticker);
                    }
                } else if let Some(cb) = cbs.on_exit_complete {
                    cb.call(());
                }
            }
        };

        self.x.to(
            target.destination.x,
            Transition::spring(stiffness, damping, 1.0).after(initial_delay),
            make_done(),
        );
        self.y.to(
            target.destination.y,
            Transition::spring(stiffness * (1.0 - curve * 0.16), damping, 1.0).after(initial_delay),
            make_done(),
        );
        self.width.to(
            target.destination.width,
            Transition::spring(stiffness, damping + 5.0, 1.0).after(initial_delay),
            make_done(),
        );
        self.height.to(
            target.destination.height,
            Transition::spring(stiffness, damping + 5.0, 1.0).after(initial_delay),
            make_done(),
        );
        self.rotate.to(
            target.destination.rotate,
            Transition::spring(stiffness, damping + 5.0, 1.0).after(initial_delay),
            make_done(),
        );

        self.shape.set(0.0);
        self.shape.to(
            1.0,
            Transition::tween(speed * 0.8, SHAPE_EASE).after(initial_delay),
            make_done(),
        );

        let label_target = if arriving { 1.0 } else { 0.0 };
        let label_duration = if arriving { 0.48 } else { 0.3 };
        let label_delay = if arriving && self.content_opacity.get() < 0.05 {
            initial_delay + 0.24
        } else {
            0.0
        };
        self.content_opacity.to(
            label_target,
            Transition::tween(label_duration, choreography::ease::OUT).after(label_delay),
            make_done(),
        );

        self.opacity.to(
            if target.present { 1.0 } else { 0.0 },
            Transition::tween(
                if target.present { 0.22 } else { 0.4 },
                choreography::ease::OUT,
            )
            .native(),
            make_done(),
        );

        self.paint.set(0.0);
        self.paint.to(
            1.0,
            Transition::tween(speed * 0.8, choreography::ease::IN_OUT).after(initial_delay),
            make_done(),
        );
    }
}

/// One persistent atomic root whose real surface changes contour, dimensions, paint, and location.
#[component]
pub fn AssemblyPart(
    /// Stable identity for this part across composition transitions.
    #[props(into)]
    identity: String,
    /// Marks a new composition even when a reused part has identical target geometry.
    #[props(into)]
    transition_key: Option<String>,
    /// Target rectangle in the local stage.
    rect: AssemblyRect,
    /// Initial geometry for a newly introduced native part; existing roots keep current motion values.
    from: Option<AssemblyRect>,
    /// Initial contour used when entering from `from`.
    from_contour: Option<AssemblyContour>,
    /// Target contour while present.
    #[props(default)]
    contour: AssemblyContour,
    /// Corner radius in pixels for rounded contours.
    #[props(default = 16.0)]
    radius: f64,
    /// Whether the part's `.v-assembly-content` is revealed.
    #[props(default = true)]
    reveal: bool,
    /// Whether the native element accepts pointer and keyboard interaction.
    #[props(default = true)]
    interactive: bool,
    /// Skip travel springs and settle immediately.
    #[props(default)]
    immediate: bool,
    /// Whether the part is present. Setting `false` plays the exit transition.
    #[props(default = true)]
    present: bool,
    /// Approximate travel duration in seconds (clamped to `0.35..=3.0`).
    #[props(default = 1.15)]
    duration: f64,
    /// Delay before starting the first journey in seconds (clamped to `0.0..=0.4`).
    #[props(default = 0.0)]
    delay: f64,
    /// Curved travel strength from `0.0` (straight) to `1.0`.
    #[props(default = 0.65)]
    curve: f64,
    /// Reports travel progress in `0.0..=1.0`.
    on_progress: Option<Callback<f64>>,
    /// Gives native paint, clipping, focus, and hover motion back after arrival.
    #[props(default)]
    release: bool,
    /// Gently drifts vertically after arriving while present.
    #[props(default)]
    floating: bool,
    /// Tone shown while travelling.
    #[props(default)]
    tone: AssemblyPartTone,
    /// Called once arrival finishes (or immediately when released/quiet/immediate).
    on_rest: Option<Callback<()>>,
    /// Called once an exit transition finishes (or immediately when quiet/immediate).
    on_exit_complete: Option<Callback<()>>,
    /// Render directly onto the native element without a wrapper `div`.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let timing = use_choreography();
    let quiet = timing().quiet;
    let destination = if present { rect } else { from.unwrap_or(rect) };
    let target_contour = if present {
        contour
    } else {
        from_contour.unwrap_or(contour)
    };
    let released = release && present;
    let origin = from.unwrap_or(rect);
    let target_points = contour_points(
        target_contour,
        destination.width,
        destination.height,
        radius,
    );
    let target_path = format_polygon(&target_points);
    let initial_points = if let Some(start) = from {
        contour_points(
            from_contour.unwrap_or(contour),
            start.width,
            start.height,
            radius,
        )
    } else {
        target_points
    };
    let initial_path = format_polygon(&initial_points);

    let callbacks = PartCallbacks {
        on_progress,
        on_rest,
        on_exit_complete,
    };

    let target = PartTarget {
        identity: identity.clone(),
        transition_key,
        destination,
        target_contour,
        path: target_path,
        points: target_points,
        radius,
        duration,
        delay,
        curve,
        floating,
        released,
        reveal,
        present,
        quiet,
        immediate,
        tone,
    };

    let mut host = use_signal(|| None::<HtmlElement>);
    let mut driver = use_hook(|| CopyValue::new(None::<PartDriver>));
    let mut latest_callbacks = use_hook(|| CopyValue::new(callbacks));
    let initial_state = use_hook(|| CopyValue::new((origin, initial_points, reveal, released)));
    latest_callbacks.set(callbacks);

    use_effect(use_reactive((&target,), move |(next_target,)| {
        let Some(node) = host() else { return };
        if !BROWSER {
            return;
        }
        let callbacks = *latest_callbacks.peek();
        let mut guard = driver.write();
        if let Some(active) = guard.as_mut() {
            if active.node != node {
                let (origin, points, initial_reveal, initial_released) = *initial_state.peek();
                *active = PartDriver::new(
                    node,
                    origin,
                    points,
                    initial_reveal,
                    initial_released,
                    callbacks,
                );
            } else {
                active.set_callbacks(callbacks);
            }
            active.apply(next_target);
        } else {
            let (origin, points, initial_reveal, initial_released) = *initial_state.peek();
            let mut created = PartDriver::new(
                node,
                origin,
                points,
                initial_reveal,
                initial_released,
                callbacks,
            );
            created.apply(next_target);
            *guard = Some(created);
        }
    }));

    let mount = use_callback(move |event: MountedEvent| {
        if !BROWSER {
            return;
        }
        let element = event
            .data()
            .downcast::<web_sys::Element>()
            .map(|el| el.clone().unchecked_into::<HtmlElement>());
        host.set(element);
    });

    let mut base = attributes!(div {
        class: "v-assembly-part",
        "data-assembly-part": identity,
        "data-assembly-reveal": if reveal && present { "true" } else { "false" },
        "data-assembly-revealing": "true",
        "data-assembly-released": if released { "true" } else { "false" },
        "data-assembly-tone": tone.as_str(),
        "data-assembly-exiting": (!present).then_some("true"),
        "data-motion": (!released).then_some("off"),
        "data-flow": (!released).then_some("off"),
        "aria-hidden": (!reveal || !present).then_some("true"),
        onmounted: mount,
    });
    if !interactive || !present {
        base.extend(attributes!(div { inert: true }));
    }
    base.extend([
        style("left", format!("{}px", origin.x)),
        style("top", format!("{}px", origin.y)),
        style("width", format!("{}px", origin.width)),
        style("height", format!("{}px", origin.height)),
        style("opacity", "1"),
    ]);
    if !released {
        base.push(style("clip-path", initial_path));
    }
    base.extend([
        style("--assembly-rotation", format!("{}deg", origin.rotate)),
        style("--assembly-content-opacity", if reveal { "1" } else { "0" }),
        style("--assembly-paint-bg", format!("var(--v-{})", tone.as_str())),
        style("--assembly-paint-ink", "var(--v-on-accent)"),
        style("--assembly-paint-progress", "0"),
    ]);

    let attributes = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes,
            children,
        }),
        None => rsx! { div { ..attributes, {children} } },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Upstream's `assembly-geometry.test.ts`: bounded targets at narrow and wide sizes.
    #[test]
    fn all_native_targets_and_floating_silhouettes_remain_bounded() {
        let mut kinds: Vec<_> = ORGANISM_CHOICES.iter().map(|c| c.value).collect();
        kinds.push(OrganismKind::Dashboard);
        for width in [240.0, 280.0, 328.0, 360.0, 390.0, 500.0, 700.0] {
            for &kind in &kinds {
                for scattered in [true, false] {
                    for item_count in [0.0, 3.0, 4.0] {
                        for profile_composer in [false, true] {
                            let result = organism_geometry(
                                kind,
                                width,
                                scattered,
                                AssemblyGeometryOptions {
                                    profile_composer,
                                    item_count: Some(item_count),
                                },
                            );
                            for (id, part) in &result.parts {
                                assert!(
                                    part.width > 0.0 && part.height > 0.0,
                                    "{kind:?}/{id} has positive dimensions"
                                );
                                assert!(
                                    part.x >= 0.0
                                        && part.y >= 0.0
                                        && part.x + part.width <= width
                                        && part.y + part.height <= result.height,
                                    "{kind:?}/{id} fits {width}px"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    /// Upstream's `assembly-geometry.test.ts`: independent layouts, compact dock, intact composer.
    #[test]
    fn compositions_have_independent_layouts_compact_dock_and_intact_composer() {
        assert_eq!(
            ORGANISM_CHOICES.iter().map(|c| c.value).collect::<Vec<_>>(),
            vec![
                OrganismKind::Profile,
                OrganismKind::SidePanel,
                OrganismKind::Dock,
                OrganismKind::Chat,
                OrganismKind::Focus,
                OrganismKind::Invite,
            ]
        );
        let opts = AssemblyGeometryOptions::default();
        let profile = organism_geometry(OrganismKind::Profile, 360.0, false, opts);
        let chat = organism_geometry(OrganismKind::Chat, 360.0, false, opts);
        let panel = organism_geometry(OrganismKind::SidePanel, 360.0, false, opts);
        let dock = organism_geometry(OrganismKind::Dock, 360.0, false, opts);

        assert!(profile.get(AssemblyPartId::Cover).is_some());
        assert!(profile.get(AssemblyPartId::Stats).is_some());
        assert!(profile.get(AssemblyPartId::Composer).is_none());

        assert!(chat.get(AssemblyPartId::Thread).is_some());
        assert!(chat.get(AssemblyPartId::Composer).is_some());
        assert!(chat.get(AssemblyPartId::Stats).is_none());

        assert!(panel.get(AssemblyPartId::Task(0)).is_some());
        assert!(panel.get(AssemblyPartId::Avatar).is_none());
        assert!(panel.get(AssemblyPartId::Composer).is_none());

        assert!(dock.height < 280.0);
        assert!(dock.get(AssemblyPartId::Surface).unwrap().height < 100.0);
        assert!(dock.get(AssemblyPartId::Composer).is_none());
        assert_eq!(chat.get(AssemblyPartId::Composer).unwrap().height, 52.0);

        let expanded = organism_geometry(
            OrganismKind::Profile,
            360.0,
            false,
            AssemblyGeometryOptions {
                profile_composer: true,
                item_count: None,
            },
        );
        let composer = expanded.get(AssemblyPartId::Composer).unwrap();
        let primary = expanded.get(AssemblyPartId::Primary).unwrap();
        assert_eq!(composer.height, 52.0);
        assert!(composer.y > primary.y + primary.height);
    }

    /// Upstream's `assembly-geometry.test.ts`: 96-point finite topology through large aspect changes.
    #[test]
    fn all_silhouettes_keep_finite_matching_topology() {
        let opts = AssemblyGeometryOptions::default();
        let mut ids = HashSet::new();
        for choice in ORGANISM_CHOICES {
            for (id, _) in organism_geometry(choice.value, 360.0, false, opts).parts {
                ids.insert(id.to_string());
            }
        }
        let mut shapes: Vec<AssemblyContour> = ids.iter().map(|id| floating_contour(id)).collect();
        shapes.push(AssemblyContour::Rounded);
        shapes.push(AssemblyContour::Circle);

        for shape in shapes {
            for (width, height) in [(32.0, 32.0), (300.0, 52.0), (320.0, 500.0)] {
                let path = assembly_contour(shape, width, height, 16.0);
                assert!(!path.contains("NaN") && !path.contains("Infinity"));
                assert_eq!(path.split(',').count(), 96);
                for value in parse_numbers(&path) {
                    assert!((0.0..=100.0).contains(&value), "out of range: {value}");
                }
            }
        }
    }

    /// Upstream's `assembly-geometry.test.ts`: deterministic non-overlapping asymmetric scatter.
    #[test]
    fn asymmetric_scatter_is_deterministic_and_rotated_parts_remain_separate() {
        for width in [240.0, 280.0, 328.0, 360.0, 390.0, 500.0, 700.0] {
            for choice in ORGANISM_CHOICES {
                for item_count in [0.0, 3.0, 4.0] {
                    let opts = AssemblyGeometryOptions {
                        profile_composer: true,
                        item_count: Some(item_count),
                    };
                    let result = organism_geometry(choice.value, width, true, opts);
                    assert_eq!(result, organism_geometry(choice.value, width, true, opts));
                    let boxes: Vec<_> = result
                        .parts
                        .iter()
                        .map(|(_, part)| {
                            let angle = part.rotate.to_radians();
                            let radius = part.width / 2.0 * (angle.cos().abs() + angle.sin().abs());
                            let cx = part.x + part.width / 2.0;
                            let cy = part.y + part.height / 2.0;
                            (cx - radius, cx + radius, cy - radius - 5.0, cy + radius)
                        })
                        .collect();
                    for (index, &(left, right, top, bottom)) in boxes.iter().enumerate() {
                        assert!(
                            left >= 0.0 && right <= width && top >= 0.0 && bottom <= result.height
                        );
                        for &(ol, or, ot, ob) in &boxes[index + 1..] {
                            assert!(
                                right <= ol || or <= left || bottom <= ot || ob <= top,
                                "{:?} scatter overlaps at {width}px",
                                choice.value
                            );
                        }
                    }
                }
            }
        }
    }
}
