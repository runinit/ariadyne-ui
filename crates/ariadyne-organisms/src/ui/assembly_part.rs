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
        animation::{Ease, Lane, Transition, bezier},
        browser::{
            dom::{self, ElementExt, StyleExt},
            frame,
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
    cell::RefCell,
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

/// Measured frame of an [`AssemblyPart`] shared with the particle system.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AssemblyPartFrame {
    /// Left offset in stage pixels.
    pub x: f64,
    /// Top offset in stage pixels.
    pub y: f64,
    /// Width in pixels.
    pub width: f64,
    /// Height in pixels.
    pub height: f64,
    /// Rotation angle in degrees.
    pub rotation: f64,
}

impl From<AssemblyRect> for AssemblyPartFrame {
    fn from(rect: AssemblyRect) -> Self {
        Self {
            x: rect.x,
            y: rect.y,
            width: rect.width,
            height: rect.height,
            rotation: rect.rotate,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct PoseSlot {
    pub identity: String,
    pub pose: AssemblyPartFrame,
    pub present: bool,
    pub seq: u64,
}

#[derive(Default)]
struct AssemblyPoseTableInner {
    slots: Vec<Option<PoseSlot>>,
    topology_version: u64,
    next_seq: u64,
}

/// Scoped numeric pose buffer updated directly by [`AssemblyPart`] motion and read by particles.
#[derive(Clone, Default)]
pub(crate) struct AssemblyPoseTable(Rc<RefCell<AssemblyPoseTableInner>>);

impl PartialEq for AssemblyPoseTable {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl AssemblyPoseTable {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn register(
        &self,
        identity: &str,
        pose: AssemblyPartFrame,
        present: bool,
    ) -> PoseSlotGuard {
        let mut inner = self.0.borrow_mut();
        inner.next_seq = inner.next_seq.wrapping_add(1);
        let seq = inner.next_seq;
        let slot = PoseSlot {
            identity: identity.to_owned(),
            pose,
            present,
            seq,
        };
        let index = if let Some(free) = inner.slots.iter().position(Option::is_none) {
            inner.slots[free] = Some(slot);
            free
        } else {
            let idx = inner.slots.len();
            inner.slots.push(Some(slot));
            idx
        };
        inner.topology_version = inner.topology_version.wrapping_add(1);
        PoseSlotGuard {
            table: Rc::clone(&self.0),
            index,
        }
    }

    pub(crate) fn topology_version(&self) -> u64 {
        self.0.borrow().topology_version
    }

    #[cfg(test)]
    pub(crate) fn active_count(&self) -> usize {
        self.0
            .borrow()
            .slots
            .iter()
            .filter(|slot| slot.is_some())
            .count()
    }

    pub(crate) fn find_slot(&self, identity: &str) -> Option<usize> {
        let inner = self.0.borrow();
        let mut best: Option<(usize, bool, u64)> = None;
        for (idx, slot) in inner.slots.iter().enumerate() {
            let Some(slot) = slot else { continue };
            if slot.identity != identity {
                continue;
            }
            let replace = match best {
                None => true,
                Some((_, best_present, best_seq)) => {
                    (slot.present && !best_present)
                        || (slot.present == best_present && slot.seq > best_seq)
                }
            };
            if replace {
                best = Some((idx, slot.present, slot.seq));
            }
        }
        best.map(|(idx, _, _)| idx)
    }

    #[allow(
        dead_code,
        reason = "helper for diagnostics and pose fallback discovery"
    )]
    pub(crate) fn collect_identities(&self, out: &mut Vec<String>) {
        out.clear();
        let inner = self.0.borrow();
        for slot in inner.slots.iter().flatten() {
            out.push(slot.identity.clone());
        }
    }

    pub(crate) fn with_slots<R>(&self, f: impl FnOnce(&[Option<PoseSlot>]) -> R) -> R {
        let inner = self.0.borrow();
        f(&inner.slots)
    }
}

pub(crate) struct PoseSlotGuard {
    table: Rc<RefCell<AssemblyPoseTableInner>>,
    index: usize,
}

impl PoseSlotGuard {
    pub(crate) fn update(&self, pose: AssemblyPartFrame) {
        if let Ok(mut inner) = self.table.try_borrow_mut()
            && let Some(Some(slot)) = inner.slots.get_mut(self.index)
        {
            slot.pose = pose;
        }
    }

    pub(crate) fn set_identity(&self, identity: &str, present: bool) {
        if let Ok(mut inner) = self.table.try_borrow_mut()
            && let Some(Some(slot)) = inner.slots.get_mut(self.index)
            && (slot.identity != identity || slot.present != present)
        {
            slot.identity.clear();
            slot.identity.push_str(identity);
            slot.present = present;
            inner.topology_version = inner.topology_version.wrapping_add(1);
        }
    }
}

impl Drop for PoseSlotGuard {
    fn drop(&mut self) {
        if let Ok(mut inner) = self.table.try_borrow_mut()
            && let Some(slot) = inner.slots.get_mut(self.index)
            && slot.is_some()
        {
            *slot = None;
            inner.topology_version = inner.topology_version.wrapping_add(1);
        }
    }
}

/// GPU-composited transform mapping an anchored layout rect onto the current animated rect.
#[derive(Clone, Copy, Debug, PartialEq)]
struct PartTransform {
    dx: f64,
    dy: f64,
    sx: f64,
    sy: f64,
    rotate: f64,
}

/// Uses `translate3d rotate scale` order around `transform-origin: center` so non-uniform scaling
/// happens in the part's unrotated frame with zero shear.
fn compute_part_transform(layout: AssemblyRect, current: AssemblyRect) -> PartTransform {
    let lw = layout.width.max(1.0);
    let lh = layout.height.max(1.0);
    let cw = current.width.max(0.001);
    let ch = current.height.max(0.001);
    let dx = (current.x + cw * 0.5) - (layout.x + lw * 0.5);
    let dy = (current.y + ch * 0.5) - (layout.y + lh * 0.5);
    PartTransform {
        dx,
        dy,
        sx: cw / lw,
        sy: ch / lh,
        rotate: current.rotate,
    }
}

fn is_identity_transform(t: PartTransform) -> bool {
    t.dx.abs() <= 1e-4
        && t.dy.abs() <= 1e-4
        && t.rotate.abs() <= 1e-4
        && (t.sx - 1.0).abs() <= 1e-5
        && (t.sy - 1.0).abs() <= 1e-5
}

fn write_part_transform(out: &mut String, t: PartTransform) {
    out.clear();
    out.push_str("translate3d(");
    push_fixed(out, t.dx, 3);
    out.push_str("px,");
    push_fixed(out, t.dy, 3);
    out.push_str("px,0) rotate(");
    push_fixed(out, t.rotate, 3);
    out.push_str("deg) scale(");
    push_fixed(out, t.sx, 4);
    out.push(',');
    push_fixed(out, t.sy, 4);
    out.push(')');
}

fn format_polygon_into(out: &mut String, points: &ContourPoints) {
    out.clear();
    out.push_str("polygon(");
    for (i, (x, y)) in points.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        push_fixed(out, *x, 3);
        out.push_str("% ");
        push_fixed(out, *y, 3);
        out.push('%');
    }
    out.push(')');
}

fn format_polygon(points: &ContourPoints) -> String {
    let mut out = String::with_capacity(CONTOUR_POINTS * 16 + 10);
    format_polygon_into(&mut out, points);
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

fn tick_lane(lane: &mut Lane, time: f64) -> bool {
    let before = lane.get();
    lane.tick(time);
    lane.get() != before
}

fn write_layout_box(node: &HtmlElement, rect: AssemblyRect, buf: &mut String) {
    for (prop, value) in [
        ("left", rect.x),
        ("top", rect.y),
        ("width", rect.width),
        ("height", rect.height),
    ] {
        buf.clear();
        push_fixed(buf, value, 3);
        buf.push_str("px");
        node.style_to(prop, buf);
    }
}

fn write_num_prop(node: &HtmlElement, prop: &str, value: f64, last: &mut f64, buf: &mut String) {
    if (*last - value).abs() <= 1e-6 && last.is_finite() {
        return;
    }
    *last = value;
    buf.clear();
    push_fixed(buf, value, 4);
    node.style_to(prop, buf);
}

struct PartMotion {
    node: HtmlElement,
    layout: AssemblyRect,
    destination: AssemblyRect,
    snap_layout_on_settle: bool,
    x: Lane,
    y: Lane,
    width: Lane,
    height: Lane,
    rotate: Lane,
    shape: Lane,
    content_opacity: Lane,
    opacity: Lane,
    paint: Lane,
    drifted_y: Option<f64>,
    contour: ContourState,
    shape_endpoints: (ContourPoints, ContourPoints),
    paint_state: Rc<RefCell<Option<PaintState>>>,
    transform_buf: String,
    clip_buf: String,
    num_buf: String,
    last_transform: String,
    last_rotate_override: String,
    last_rotation_var: String,
    last_content_opacity: f64,
    last_opacity: f64,
    cleared_transform_at: Option<f64>,
    pose_slot: Option<PoseSlotGuard>,
    callbacks: PartCallbacks,
    generation: u64,
    present: bool,
    floating: bool,
    ticker: Option<frame::Ticker>,
}

impl PartMotion {
    fn current_rect(&self) -> AssemblyRect {
        AssemblyRect {
            x: self.x.get(),
            y: self.y.get(),
            width: self.width.get(),
            height: self.height.get(),
            rotate: self.rotate.get(),
        }
    }

    fn set_transform(&mut self, value: &str) {
        if self.last_transform == value {
            return;
        }
        self.last_transform.clear();
        self.last_transform.push_str(value);
        self.node.style_to("transform", value);
    }

    fn set_rotate_override(&mut self, value: &str) {
        if self.last_rotate_override == value {
            return;
        }
        self.last_rotate_override.clear();
        self.last_rotate_override.push_str(value);
        self.node.style_to("rotate", value);
    }

    fn set_rotation_var(&mut self, degrees: f64) {
        self.num_buf.clear();
        push_fixed(&mut self.num_buf, degrees, 3);
        self.num_buf.push_str("deg");
        if self.last_rotation_var == self.num_buf {
            return;
        }
        self.last_rotation_var.clear();
        self.last_rotation_var.push_str(&self.num_buf);
        self.node.style_to("--assembly-rotation", &self.num_buf);
    }

    fn apply_gpu_transform(&mut self, current: AssemblyRect, now: f64) {
        let tr = compute_part_transform(self.layout, current);
        if is_identity_transform(tr) {
            self.set_rotation_var(current.rotate);
            if self.clear_gpu_transform() {
                self.cleared_transform_at = Some(now);
            }
            return;
        }
        self.set_rotate_override("none");
        write_part_transform(&mut self.transform_buf, tr);
        if self.last_transform != self.transform_buf {
            self.last_transform.clear();
            self.last_transform.push_str(&self.transform_buf);
            self.cleared_transform_at = None;
            self.node.style_to("transform", &self.transform_buf);
        }
    }

    fn clear_gpu_transform(&mut self) -> bool {
        let had = !self.last_transform.is_empty();
        self.set_transform("");
        self.set_rotate_override("");
        had
    }

    /// Commits `transform: none` under `data-assembly-released="false"` (`transition: none`)
    /// only when a transform was cleared in the same animation frame as release, avoiding
    /// synchronous style flushes during the gather settle tail while still protecting standalone
    /// callers that flip `release: true` synchronously from `on_rest`.
    fn clear_gpu_transform_for_settle(&mut self, now: f64) {
        let cleared_now = self.clear_gpu_transform();
        let cleared_same_frame = self
            .cleared_transform_at
            .take()
            .is_some_and(|at| (now - at).abs() < 4.0);
        if cleared_now || cleared_same_frame {
            let el: &web_sys::Element = self.node.as_ref();
            let _ = el.computed("transform");
        }
    }

    fn write_paint(&mut self, progress: f64) -> Option<Callback<f64>> {
        let update = {
            let mut guard = self.paint_state.borrow_mut();
            guard.as_mut().map(|st| {
                st.now = progress;
                let amount = ((progress - st.from) / (1.0 - st.from).max(0.001)).clamp(0.0, 1.0);
                (
                    colour_mix(&st.start.background, &st.end.background, amount),
                    colour_mix(&st.start.ink, &st.end.ink, amount),
                    amount,
                )
            })
        };
        if let Some((bg, ink, amount)) = update {
            self.node.style_to("--assembly-paint-bg", &bg);
            self.node.style_to("--assembly-paint-ink", &ink);
            self.num_buf.clear();
            push_fixed(&mut self.num_buf, amount, 4);
            self.node
                .style_to("--assembly-paint-progress", &self.num_buf);
        }
        self.callbacks.on_progress
    }

    fn write_shape(&mut self, progress: f64) {
        let (from, to) = self.shape_endpoints;
        let points = lerp_points(&from, &to, progress);
        self.contour.last = points;
        self.contour.has_clip = true;
        format_polygon_into(&mut self.clip_buf, &points);
        self.node.style_to("clip-path", &self.clip_buf);
    }

    fn all_lanes_idle(&self) -> bool {
        !self.x.is_running()
            && !self.y.is_running()
            && !self.width.is_running()
            && !self.height.is_running()
            && !self.rotate.is_running()
            && !self.shape.is_running()
            && !self.content_opacity.is_running()
            && !self.opacity.is_running()
            && !self.paint.is_running()
    }

    fn update_pose(&self, rect: AssemblyRect) {
        if let Some(slot) = &self.pose_slot {
            slot.update(rect.into());
        }
    }
}

struct PartDriver {
    node: HtmlElement,
    motion: Rc<RefCell<PartMotion>>,
    paint_state: Rc<RefCell<Option<PaintState>>>,
    has_traveled: bool,
    was_released: bool,
    theme_observer: Option<dom::Mutations>,
    last_target: Option<PartTarget>,
}

struct PartInit<'a> {
    identity: &'a str,
    origin: AssemblyRect,
    points: ContourPoints,
    reveal: bool,
    present: bool,
    released: bool,
    callbacks: PartCallbacks,
    pose_table: Option<&'a AssemblyPoseTable>,
}

impl PartDriver {
    fn new(node: HtmlElement, init: PartInit<'_>) -> Self {
        let PartInit {
            identity,
            origin,
            points: initial_points,
            reveal: initial_reveal,
            present,
            released,
            callbacks,
            pose_table,
        } = init;
        let paint_state = Rc::new(RefCell::new(None::<PaintState>));
        let pose_slot = pose_table.map(|table| table.register(identity, origin.into(), present));
        let initial_content_opacity = if initial_reveal { 1.0 } else { 0.0 };
        let motion = Rc::new(RefCell::new(PartMotion {
            node: node.clone(),
            layout: origin,
            destination: origin,
            snap_layout_on_settle: false,
            x: Lane::new(origin.x),
            y: Lane::new(origin.y),
            width: Lane::new(origin.width),
            height: Lane::new(origin.height),
            rotate: Lane::new(origin.rotate),
            shape: Lane::new(0.0),
            content_opacity: Lane::new(initial_content_opacity),
            opacity: Lane::new(1.0),
            paint: Lane::new(0.0),
            drifted_y: None,
            contour: ContourState {
                last: initial_points,
                has_clip: !released,
            },
            shape_endpoints: (initial_points, initial_points),
            paint_state: Rc::clone(&paint_state),
            transform_buf: String::with_capacity(96),
            clip_buf: String::with_capacity(CONTOUR_POINTS * 16 + 10),
            num_buf: String::with_capacity(24),
            last_transform: String::new(),
            last_rotate_override: String::new(),
            last_rotation_var: format!("{}deg", origin.rotate),
            last_content_opacity: initial_content_opacity,
            last_opacity: 1.0,
            cleared_transform_at: None,
            pose_slot,
            callbacks,
            generation: 0,
            present,
            floating: false,
            ticker: None,
        }));

        Self {
            node,
            motion,
            paint_state,
            has_traveled: false,
            was_released: released,
            theme_observer: None,
            last_target: None,
        }
    }

    fn set_callbacks(&self, callbacks: PartCallbacks) {
        self.motion.borrow_mut().callbacks = callbacks;
    }

    fn watch_theme(&mut self, arriving: bool, tone: AssemblyPartTone) {
        self.theme_observer = None;
        let Some(root) = dom::root() else { return };
        let node = self.node.clone();
        let paint_state = self.paint_state.clone();
        let observer = dom::Mutations::new(move |_| {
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

    fn apply(&mut self, target: PartTarget) {
        if self.last_target.as_ref() == Some(&target) {
            return;
        }
        let previously_released = self.was_released;
        self.was_released = target.released;
        self.last_target = Some(target.clone());

        let arriving = target.present
            && matches!(
                target.target_contour,
                AssemblyContour::Rounded | AssemblyContour::Circle
            );

        let immediate_cbs = {
            let mut m_guard = self.motion.borrow_mut();
            let m = &mut *m_guard;
            m.ticker = None;
            m.generation = m.generation.wrapping_add(1);
            let next_gen = m.generation;
            m.present = target.present;
            m.floating = target.floating;
            m.destination = target.destination;
            if let Some(slot) = &m.pose_slot {
                slot.set_identity(&target.identity, target.present);
            }
            if let Some(drifted_y) = m.drifted_y.take() {
                m.y.jump(drifted_y);
            }

            if target.released || target.quiet || target.immediate {
                self.theme_observer = None;
                m.x.jump(target.destination.x);
                m.y.jump(target.destination.y);
                m.width.jump(target.destination.width);
                m.height.jump(target.destination.height);
                m.rotate.jump(target.destination.rotate);
                let layout_changed = m.layout != target.destination;
                m.layout = target.destination;
                m.snap_layout_on_settle = false;

                if layout_changed || !target.released {
                    write_layout_box(&m.node, target.destination, &mut m.num_buf);
                }
                m.clear_gpu_transform_for_settle(dom::now());
                m.set_rotation_var(target.destination.rotate);
                m.update_pose(target.destination);

                m.shape.jump(1.0);
                m.contour.last = target.points;
                if target.released {
                    if m.contour.has_clip {
                        m.contour.has_clip = false;
                        m.node.style_to("clip-path", "");
                    }
                    // Native CSS owns paint once `data-assembly-released="true"` (assembly-part.css
                    // only reads `--assembly-paint-*` while released="false"), so skip `native_paint`
                    // DOM detach/re-attach and forced `getComputedStyle` flushes on settle.
                    m.paint.jump(1.0);
                    *self.paint_state.borrow_mut() = None;
                } else {
                    m.contour.has_clip = true;
                    m.node.style_to("clip-path", &target.path);
                    let paint_end = sample_target(&self.node, arriving, target.tone);
                    m.paint.jump(1.0);
                    *self.paint_state.borrow_mut() = Some(PaintState {
                        start: paint_end.clone(),
                        end: paint_end.clone(),
                        from: 1.0,
                        now: 1.0,
                    });
                    m.node
                        .style_to("--assembly-paint-bg", &paint_end.background);
                    m.node.style_to("--assembly-paint-ink", &paint_end.ink);
                    m.node.style_to("--assembly-paint-progress", "1");
                }

                let content_op = if target.present && (target.reveal || arriving) {
                    1.0
                } else {
                    0.0
                };
                m.content_opacity.jump(content_op);
                let node = m.node.clone();
                write_num_prop(
                    &node,
                    "--assembly-content-opacity",
                    content_op,
                    &mut m.last_content_opacity,
                    &mut m.num_buf,
                );
                let op = if target.present { 1.0 } else { 0.0 };
                m.opacity.jump(op);
                write_num_prop(&node, "opacity", op, &mut m.last_opacity, &mut m.num_buf);

                Some((m.callbacks, next_gen))
            } else {
                // Anchor layout box once: arriving targets land immediately at destination
                // (0 Layout during travel and settle); scatter/exit keep current valid box.
                let anchor = if arriving || m.layout.width < 1.0 || m.layout.height < 1.0 {
                    m.snap_layout_on_settle = false;
                    target.destination
                } else {
                    m.snap_layout_on_settle = m.layout != target.destination;
                    m.layout
                };
                m.layout = anchor;
                write_layout_box(&m.node, anchor, &mut m.num_buf);

                let paint_start = if previously_released && !arriving {
                    native_paint(&self.node)
                } else {
                    let el: &web_sys::Element = self.node.as_ref();
                    PartPaint {
                        background: el.computed("background-color"),
                        ink: el.computed("color"),
                    }
                };
                let paint_end = sample_target(&self.node, arriving, target.tone);

                // Preserve visible contour before starting the next polygon tween.
                if !m.contour.has_clip {
                    m.contour.has_clip = true;
                    format_polygon_into(&mut m.clip_buf, &m.contour.last);
                    m.node.style_to("clip-path", &m.clip_buf);
                }
                m.shape_endpoints = (m.contour.last, target.points);
                *self.paint_state.borrow_mut() = Some(PaintState {
                    start: paint_start,
                    end: paint_end,
                    from: 0.0,
                    now: 0.0,
                });

                let now = dom::now();
                let current = m.current_rect();
                m.apply_gpu_transform(current, now);
                m.update_pose(current);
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

                m.x.to(
                    target.destination.x,
                    Transition::spring(stiffness, damping, 1.0).after(initial_delay),
                    now,
                );
                m.y.to(
                    target.destination.y,
                    Transition::spring(stiffness * (1.0 - curve * 0.16), damping, 1.0)
                        .after(initial_delay),
                    now,
                );
                m.width.to(
                    target.destination.width,
                    Transition::spring(stiffness, damping + 5.0, 1.0).after(initial_delay),
                    now,
                );
                m.height.to(
                    target.destination.height,
                    Transition::spring(stiffness, damping + 5.0, 1.0).after(initial_delay),
                    now,
                );
                m.rotate.to(
                    target.destination.rotate,
                    Transition::spring(stiffness, damping + 5.0, 1.0).after(initial_delay),
                    now,
                );

                m.shape.set(0.0, now);
                m.shape.to(
                    1.0,
                    Transition::tween(speed * 0.8, SHAPE_EASE).after(initial_delay),
                    now,
                );

                let label_target = if arriving { 1.0 } else { 0.0 };
                let label_duration = if arriving { 0.48 } else { 0.3 };
                let label_delay = if arriving && m.content_opacity.get() < 0.05 {
                    initial_delay + 0.24
                } else {
                    0.0
                };
                m.content_opacity.to(
                    label_target,
                    Transition::tween(label_duration, choreography::ease::OUT).after(label_delay),
                    now,
                );

                m.opacity.to(
                    if target.present { 1.0 } else { 0.0 },
                    Transition::tween(
                        if target.present { 0.22 } else { 0.4 },
                        choreography::ease::OUT,
                    )
                    .native(),
                    now,
                );

                m.paint.set(0.0, now);
                m.paint.to(
                    1.0,
                    Transition::tween(speed * 0.8, choreography::ease::IN_OUT).after(initial_delay),
                    now,
                );

                let motion_weak = Rc::downgrade(&self.motion);
                let ticker = frame::repeat_clock(move |time| {
                    let Some(motion_rc) = motion_weak.upgrade() else {
                        return;
                    };
                    let mut progress_cb: Option<(Callback<f64>, f64)> = None;
                    let mut settled_cb: Option<(PartCallbacks, bool)> = None;
                    let mut start_drift: Option<(u64, AssemblyRect)> = None;
                    {
                        let Ok(mut m_guard) = motion_rc.try_borrow_mut() else {
                            return;
                        };
                        let m = &mut *m_guard;
                        if m.generation != next_gen {
                            m.ticker = None;
                            return;
                        }
                        let mut pose_changed = false;
                        pose_changed |= tick_lane(&mut m.x, time);
                        pose_changed |= tick_lane(&mut m.y, time);
                        pose_changed |= tick_lane(&mut m.width, time);
                        pose_changed |= tick_lane(&mut m.height, time);
                        pose_changed |= tick_lane(&mut m.rotate, time);

                        let shape_changed = tick_lane(&mut m.shape, time);
                        let content_changed = tick_lane(&mut m.content_opacity, time);
                        let opacity_changed = tick_lane(&mut m.opacity, time);
                        let paint_changed = tick_lane(&mut m.paint, time);

                        if pose_changed {
                            let current = m.current_rect();
                            m.apply_gpu_transform(current, time);
                            m.update_pose(current);
                        }
                        if shape_changed {
                            let progress = m.shape.get();
                            m.write_shape(progress);
                        }
                        if content_changed {
                            let value = m.content_opacity.get();
                            let node = m.node.clone();
                            write_num_prop(
                                &node,
                                "--assembly-content-opacity",
                                value,
                                &mut m.last_content_opacity,
                                &mut m.num_buf,
                            );
                        }
                        if opacity_changed {
                            let value = m.opacity.get();
                            let node = m.node.clone();
                            write_num_prop(
                                &node,
                                "opacity",
                                value,
                                &mut m.last_opacity,
                                &mut m.num_buf,
                            );
                        }
                        if paint_changed {
                            let progress = m.paint.get();
                            if let Some(cb) = m.write_paint(progress) {
                                progress_cb = Some((cb, progress));
                            }
                        }

                        if m.all_lanes_idle() {
                            m.ticker = None;
                            let dest = m.destination;
                            if m.snap_layout_on_settle {
                                write_layout_box(&m.node, dest, &mut m.num_buf);
                                m.layout = dest;
                                m.snap_layout_on_settle = false;
                            }
                            // Restore resting CSS rotation and clear the GPU transform while
                            // `data-assembly-released="false"` (`transition: none`) is active.
                            // Record the frame timestamp instead of forcing `getComputedStyle`
                            // inside the rAF tick; `clear_gpu_transform_for_settle` only flushes
                            // if a caller flips `release: true` in the very same frame.
                            m.set_rotation_var(dest.rotate);
                            if m.clear_gpu_transform() {
                                m.cleared_transform_at = Some(time);
                            }
                            m.update_pose(dest);
                            settled_cb = Some((m.callbacks, m.present));
                            if m.present && m.floating {
                                start_drift = Some((next_gen, dest));
                            }
                        }
                    }

                    if let Some((cb, progress)) = progress_cb {
                        cb.call(progress);
                    }
                    if let Some((cbs, present)) = settled_cb {
                        if let Some(cb) = cbs.on_progress {
                            cb.call(1.0);
                        }
                        if present {
                            if let Some(cb) = cbs.on_rest {
                                cb.call(());
                            }
                        } else if let Some(cb) = cbs.on_exit_complete {
                            cb.call(());
                        }
                    }
                    if let Some((drift_gen, dest)) = start_drift {
                        let Ok(mut m) = motion_rc.try_borrow_mut() else {
                            return;
                        };
                        if m.generation != drift_gen {
                            return;
                        }
                        let drift_weak = Rc::downgrade(&motion_rc);
                        let drift_ticker = frame::repeat(move |elapsed| {
                            let Some(rc) = drift_weak.upgrade() else {
                                return;
                            };
                            let Ok(mut m_guard) = rc.try_borrow_mut() else {
                                return;
                            };
                            let m = &mut *m_guard;
                            if m.generation != drift_gen {
                                m.ticker = None;
                                return;
                            }
                            let y = drift_offset(dest.y, dest.y, elapsed);
                            let dy = y - dest.y;
                            m.drifted_y = Some(y);
                            if dy.abs() <= 1e-6 {
                                m.set_rotation_var(dest.rotate);
                                m.clear_gpu_transform();
                            } else {
                                m.set_rotate_override("none");
                                write_part_transform(
                                    &mut m.transform_buf,
                                    PartTransform {
                                        dx: 0.0,
                                        dy,
                                        sx: 1.0,
                                        sy: 1.0,
                                        rotate: dest.rotate,
                                    },
                                );
                                if m.last_transform != m.transform_buf {
                                    m.last_transform.clear();
                                    m.last_transform.push_str(&m.transform_buf);
                                    m.node.style_to("transform", &m.transform_buf);
                                }
                            }
                            m.update_pose(AssemblyRect { y, ..dest });
                        });
                        m.ticker = Some(drift_ticker);
                    }
                });
                m.ticker = Some(ticker);
                None
            }
        };

        if let Some((cbs, _)) = immediate_cbs {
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
        } else {
            self.watch_theme(arriving, target.tone);
        }
    }
}

impl Drop for PartDriver {
    fn drop(&mut self) {
        self.theme_observer = None;
        if let Ok(mut m) = self.motion.try_borrow_mut() {
            m.generation = m.generation.wrapping_add(1);
            m.ticker = None;
            m.pose_slot = None;
        }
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
    let target_contour_key = (
        target_contour,
        destination.width.to_bits(),
        destination.height.to_bits(),
        radius.to_bits(),
    );
    let mut cached_target_contour = use_hook(|| {
        let points = contour_points(
            target_contour,
            destination.width,
            destination.height,
            radius,
        );
        let path = if released {
            String::new()
        } else {
            format_polygon(&points)
        };
        CopyValue::new((target_contour_key, points, path))
    });
    let (target_points, target_path) = {
        let needs_points = cached_target_contour.peek().0 != target_contour_key;
        let needs_path = !released && cached_target_contour.peek().2.is_empty();
        if needs_points {
            let points = contour_points(
                target_contour,
                destination.width,
                destination.height,
                radius,
            );
            let path = if released {
                String::new()
            } else {
                format_polygon(&points)
            };
            cached_target_contour.set((target_contour_key, points, path));
        } else if needs_path {
            let points = cached_target_contour.peek().1;
            let path = format_polygon(&points);
            cached_target_contour.set((target_contour_key, points, path));
        }
        let guard = cached_target_contour.peek();
        (guard.1, guard.2.clone())
    };
    let initial_state = use_hook(|| {
        let points = if let Some(start) = from {
            contour_points(
                from_contour.unwrap_or(contour),
                start.width,
                start.height,
                radius,
            )
        } else {
            target_points
        };
        let path = if released {
            String::new()
        } else if from.is_some() {
            format_polygon(&points)
        } else {
            target_path.clone()
        };
        CopyValue::new((origin, points, path, reveal, released))
    });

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

    let pose_table = try_use_context::<AssemblyPoseTable>();
    let mut host = use_signal(|| None::<HtmlElement>);
    let driver: Rc<RefCell<Option<PartDriver>>> = use_hook(|| Rc::new(RefCell::new(None)));
    let mut latest_callbacks = use_hook(|| CopyValue::new(callbacks));
    latest_callbacks.set(callbacks);

    let driver_for_drop = Rc::clone(&driver);
    use_drop(move || {
        let _ = driver_for_drop.borrow_mut().take();
    });

    let driver_for_effect = Rc::clone(&driver);
    use_effect(use_reactive((&target,), move |(next_target,)| {
        let Some(node) = host() else { return };
        if !BROWSER {
            return;
        }
        let callbacks = *latest_callbacks.peek();
        let mut guard = driver_for_effect.borrow_mut();
        if let Some(active) = guard.as_mut() {
            if active.node != node {
                let (origin, points, _, initial_reveal, initial_released) =
                    initial_state.peek().clone();
                *active = PartDriver::new(
                    node,
                    PartInit {
                        identity: &next_target.identity,
                        origin,
                        points,
                        reveal: initial_reveal,
                        present: next_target.present,
                        released: initial_released,
                        callbacks,
                        pose_table: pose_table.as_ref(),
                    },
                );
            } else {
                active.set_callbacks(callbacks);
            }
            active.apply(next_target);
        } else {
            let (origin, points, _, initial_reveal, initial_released) =
                initial_state.peek().clone();
            let mut created = PartDriver::new(
                node,
                PartInit {
                    identity: &next_target.identity,
                    origin,
                    points,
                    reveal: initial_reveal,
                    present: next_target.present,
                    released: initial_released,
                    callbacks,
                    pose_table: pose_table.as_ref(),
                },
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
    let rendered_rect = if released || quiet || immediate {
        destination
    } else {
        origin
    };
    base.extend([
        style("left", format!("{}px", rendered_rect.x)),
        style("top", format!("{}px", rendered_rect.y)),
        style("width", format!("{}px", rendered_rect.width)),
        style("height", format!("{}px", rendered_rect.height)),
        style("opacity", "1"),
    ]);
    if !released {
        let initial_path = initial_state.peek().2.clone();
        if !initial_path.is_empty() {
            base.push(style("clip-path", initial_path));
        }
    }
    base.extend([
        style(
            "--assembly-rotation",
            format!("{}deg", rendered_rect.rotate),
        ),
        style("--assembly-content-opacity", if reveal { "1" } else { "0" }),
    ]);
    if !released {
        base.extend([
            style("--assembly-paint-bg", format!("var(--v-{})", tone.as_str())),
            style("--assembly-paint-ink", "var(--v-on-accent)"),
            style("--assembly-paint-progress", "0"),
        ]);
    }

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

    #[test]
    fn part_transform_maps_center_and_corners_without_shear() {
        let layout = AssemblyRect::new(20.0, 40.0, 320.0, 40.0);
        let current = AssemblyRect::new(100.0, 12.0, 64.0, 64.0).with_rotate(-17.0);
        let tr = compute_part_transform(layout, current);
        let lcx = layout.x + layout.width * 0.5;
        let lcy = layout.y + layout.height * 0.5;
        let ccx = current.x + current.width * 0.5;
        let ccy = current.y + current.height * 0.5;
        assert!((lcx + tr.dx - ccx).abs() < 1e-9);
        assert!((lcy + tr.dy - ccy).abs() < 1e-9);
        assert!((tr.rotate - (-17.0)).abs() < 1e-9);

        let angle = tr.rotate.to_radians();
        let (sin, cos) = angle.sin_cos();
        for (lx, ly) in [
            (-layout.width * 0.5, -layout.height * 0.5),
            (layout.width * 0.5, -layout.height * 0.5),
            (layout.width * 0.5, layout.height * 0.5),
            (-layout.width * 0.5, layout.height * 0.5),
        ] {
            // Apply CSS order: translate3d(dx, dy, 0) * rotate(deg) * scale(sx, sy) around center.
            let sx = lx * tr.sx;
            let sy = ly * tr.sy;
            let rx = sx * cos - sy * sin;
            let ry = sx * sin + sy * cos;
            let fx = lcx + tr.dx + rx;
            let fy = lcy + tr.dy + ry;

            // Expected corner of rotated `current` rect.
            let ex = lx.signum() * current.width * 0.5;
            let ey = ly.signum() * current.height * 0.5;
            let erx = ccx + ex * cos - ey * sin;
            let ery = ccy + ex * sin + ey * cos;
            assert!((fx - erx).abs() < 1e-9 && (fy - ery).abs() < 1e-9);
        }

        let mut css = String::new();
        write_part_transform(&mut css, tr);
        assert!(css.starts_with("translate3d("));
        assert!(css.contains(") rotate(-17.000deg) scale("));
        assert!(!css.contains("NaN") && !css.contains("Infinity"));
        assert!(!is_identity_transform(tr));
        assert!(is_identity_transform(compute_part_transform(
            layout, layout
        )));
    }

    #[test]
    fn pose_table_updates_in_place_cleans_up_and_reuses_slots() {
        let table = AssemblyPoseTable::new();
        assert_eq!(table.active_count(), 0);
        let v0 = table.topology_version();

        let guard_a = table.register(
            "avatar",
            AssemblyRect::new(10.0, 20.0, 40.0, 40.0).into(),
            true,
        );
        let v1 = table.topology_version();
        assert!(v1 > v0);
        let idx_a = table.find_slot("avatar").expect("avatar slot");

        // In-place pose update does not bump topology_version.
        guard_a.update(
            AssemblyRect::new(55.0, 66.0, 72.0, 72.0)
                .with_rotate(12.0)
                .into(),
        );
        assert_eq!(table.topology_version(), v1);
        table.with_slots(|slots| {
            let pose = slots[idx_a].as_ref().expect("active slot").pose;
            assert_eq!(pose.x, 55.0);
            assert_eq!(pose.y, 66.0);
            assert_eq!(pose.width, 72.0);
            assert_eq!(pose.rotation, 12.0);
        });

        // Prefer present=true over an exiting duplicate with the same identity.
        let exiting = table.register(
            "badge",
            AssemblyRect::new(0.0, 0.0, 20.0, 20.0).into(),
            false,
        );
        let entering = table.register(
            "badge",
            AssemblyRect::new(10.0, 10.0, 30.0, 30.0).into(),
            true,
        );
        let badge_idx = table.find_slot("badge").expect("badge slot");
        table.with_slots(|slots| {
            assert!(slots[badge_idx].as_ref().expect("slot").present);
            assert_eq!(slots[badge_idx].as_ref().expect("slot").pose.width, 30.0);
        });
        drop(entering);
        drop(exiting);
        drop(guard_a);
        assert_eq!(table.active_count(), 0);
        assert_eq!(table.find_slot("avatar"), None);

        // 50 simulated composition switches keep slot table bounded via reuse.
        for cycle in 0..50 {
            let guards: Vec<_> = (0..9)
                .map(|i| {
                    table.register(
                        &format!("part-{i}"),
                        AssemblyRect::new(cycle as f64, i as f64, 50.0, 50.0).into(),
                        true,
                    )
                })
                .collect();
            assert_eq!(table.active_count(), 9);
            assert!(table.with_slots(|slots| slots.len() <= 9));
            drop(guards);
        }
        assert_eq!(table.active_count(), 0);
    }
}
