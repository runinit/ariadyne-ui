//! Pure SVG silhouette, merged-corner fillet, and edge-arrow geometry for the Living Graph.

use crate::model::{NodeBackgroundShape, NodeKind};
use ariadyne_foundation::{
    motion::shapes,
    surface::{CornerSpec, SurfaceStyle},
};
use std::f64::consts::TAU;

/// Resolved corner family used when generating custom SVG card outlines and corner fillets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SurfaceKind {
    Round(f64),
    Soft(f64),
    Square,
    Cut(f64),
}

impl SurfaceKind {
    pub(crate) const fn fillet_tightness(self) -> f64 {
        match self {
            Self::Round(_) => 1.0,
            Self::Soft(_) => 0.90,
            Self::Square => 0.68,
            Self::Cut(_) => 0.74,
        }
    }
}

/// Pocket anchor and tangent-matched cubic-Bezier fillet bridges for `NodeStyle::MergedCorner`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MergedCornerGeometry {
    pub(crate) cx: f64,
    pub(crate) cy: f64,
    pub(crate) outer_scale: f64,
    pub(crate) inlay_scale: f64,
    pub(crate) collar_extra_stroke: f64,
    pub(crate) top_join: String,
    pub(crate) left_join: String,
}

#[derive(Clone, Copy)]
struct PocketSpec {
    cx: f64,
    size: f64,
    collar_inset: f64,
    top: (isize, f64, f64),
    left: (isize, f64, f64),
}

const POCKET_CY: f64 = 12.0;

fn pocket_spec(kind: NodeKind) -> PocketSpec {
    match kind {
        NodeKind::Trigger => PocketSpec {
            cx: 5.0,
            size: 78.0,
            collar_inset: 5.0,
            top: (88, 14.5, 5.0),
            left: (28, 12.0, 3.4),
        },
        NodeKind::Transform => PocketSpec {
            cx: 5.0,
            size: 92.0,
            collar_inset: 0.0,
            top: (87, 13.5, 6.7),
            left: (31, 13.5, 6.7),
        },
        NodeKind::Condition => PocketSpec {
            cx: 5.0,
            size: 82.0,
            collar_inset: 0.0,
            top: (89, 12.0, 3.0),
            left: (28, 16.0, 5.0),
        },
        NodeKind::Action => PocketSpec {
            cx: 4.0,
            size: 92.0,
            collar_inset: 0.0,
            top: (88, 27.0, 10.0),
            left: (30, 13.5, 6.7),
        },
        NodeKind::Notify => PocketSpec {
            cx: 1.0,
            size: 94.0,
            collar_inset: 0.0,
            top: (87, 17.5, 5.0),
            left: (29, 16.0, 7.6),
        },
    }
}

/// Resolves the effective [`SurfaceStyle`] from the user's background shape override and the
/// enclosing theme scope.
#[must_use]
pub(crate) fn resolve_background_surface(
    bg: NodeBackgroundShape,
    theme_surface: Option<SurfaceStyle>,
) -> Option<SurfaceStyle> {
    match bg {
        NodeBackgroundShape::Theme => theme_surface,
        NodeBackgroundShape::Round => Some(SurfaceStyle::new(CornerSpec::rounded(20.0))),
        NodeBackgroundShape::Soft => Some(SurfaceStyle::new(CornerSpec::rounded(8.0))),
        NodeBackgroundShape::Square => Some(SurfaceStyle::square()),
        NodeBackgroundShape::Cut => Some(SurfaceStyle::cut(12.0)),
    }
}

/// Maps a resolved [`SurfaceStyle`] into the four SVG corner families used by card shells.
#[must_use]
pub(crate) fn surface_kind(surface: Option<SurfaceStyle>) -> SurfaceKind {
    let Some(s) = surface else {
        return SurfaceKind::Round(20.0);
    };
    if s.uses_polygon_face() {
        let max_cut = s
            .corners
            .start_start
            .cut_px()
            .max(s.corners.start_end.cut_px())
            .max(s.corners.end_end.cut_px())
            .max(s.corners.end_start.cut_px());
        return SurfaceKind::Cut(f64::from(max_cut.clamp(8.0, 14.0)));
    }
    if s.corners.is_uniform_square() {
        return SurfaceKind::Square;
    }
    if let Some(r) = s.corners.is_uniform_rounded() {
        let r = f64::from(r);
        return if r <= 11.0 {
            SurfaceKind::Soft(r.max(2.0))
        } else {
            SurfaceKind::Round(r.clamp(12.0, 24.0))
        };
    }
    SurfaceKind::Round(20.0)
}

/// Canonical Ariadyne `SignatureShape` name assigned to each [`NodeKind`].
#[must_use]
pub(crate) const fn signature_shape_name(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Trigger => "sunburst-24",
        NodeKind::Transform => "cushion",
        NodeKind::Condition => "clover-soft",
        NodeKind::Action => "seed-wing",
        NodeKind::Notify => "cloud-3",
    }
}

/// Returns the 96-cubic-segment SVG path string for `kind` in a `100 × 100` viewBox.
#[must_use]
pub(crate) fn signature_path(kind: NodeKind) -> String {
    shapes::find(signature_shape_name(kind))
        .map(shapes::Shape::path)
        .unwrap_or_default()
}

fn shape_sample(kind: NodeKind, t: f64) -> (f64, f64) {
    let polar = |r: f64, sy: f64| (50.0 + r * t.cos(), 50.0 + r * t.sin() * sy);
    match kind {
        NodeKind::Trigger => polar(39.0 + 7.0 * (24.0 * t).cos(), 1.0),
        NodeKind::Transform => polar(37.0 - 5.0 * (4.0 * t).cos() + 1.5 * (8.0 * t).cos(), 1.0),
        NodeKind::Condition => polar(35.0 + 10.0 * (4.0 * t).cos(), 1.0),
        NodeKind::Action => polar(34.0 + 8.0 * (3.0 * t).cos() + 4.0 * (2.0 * t).sin(), 1.0),
        NodeKind::Notify => polar(37.0 + 7.0 * (3.0 * t - 0.8).cos(), 0.82),
    }
}

/// Builds a closed SVG card outline path for `(w, h)`. When `merge_top_left` is `true`, the
/// top-left corner terminates cleanly at `(0, 0)` so it fuses into the corner token silhouette.
#[must_use]
pub(crate) fn card_outline_path(
    w: f64,
    h: f64,
    surface: Option<SurfaceStyle>,
    merge_top_left: bool,
) -> String {
    let limit = (w * 0.45).min(h * 0.45);
    match surface_kind(surface) {
        SurfaceKind::Square => format!("M0 0 H{w:.2} V{h:.2} H0 Z"),
        SurfaceKind::Cut(c) => {
            let c = c.min(limit);
            if merge_top_left {
                format!(
                    "M0 0 H{:.2} l{:.2} {:.2} V{:.2} l{:.2} {:.2} H{:.2} l{:.2} {:.2} Z",
                    w - c,
                    c,
                    c,
                    h - c,
                    -c,
                    c,
                    c,
                    -c,
                    -c
                )
            } else {
                format!(
                    "M{:.2} 0 H{:.2} l{:.2} {:.2} V{:.2} l{:.2} {:.2} H{:.2} l{:.2} {:.2} V{:.2} l{:.2} {:.2} Z",
                    c,
                    w - c,
                    c,
                    c,
                    h - c,
                    -c,
                    c,
                    c,
                    -c,
                    -c,
                    c,
                    c,
                    -c
                )
            }
        }
        SurfaceKind::Round(r) | SurfaceKind::Soft(r) => {
            let r = r.min(limit);
            if merge_top_left {
                format!(
                    "M0 0 H{:.2} a{:.2} {:.2} 0 0 1 {:.2} {:.2} V{:.2} a{:.2} {:.2} 0 0 1 {:.2} {:.2} H{:.2} a{:.2} {:.2} 0 0 1 {:.2} {:.2} Z",
                    w - r,
                    r,
                    r,
                    r,
                    r,
                    h - r,
                    r,
                    r,
                    -r,
                    r,
                    r,
                    r,
                    r,
                    -r,
                    -r
                )
            } else {
                format!(
                    "M{:.2} 0 H{:.2} a{:.2} {:.2} 0 0 1 {:.2} {:.2} V{:.2} a{:.2} {:.2} 0 0 1 {:.2} {:.2} H{:.2} a{:.2} {:.2} 0 0 1 {:.2} {:.2} V{:.2} a{:.2} {:.2} 0 0 1 {:.2} {:.2} Z",
                    r,
                    w - r,
                    r,
                    r,
                    r,
                    r,
                    h - r,
                    r,
                    r,
                    -r,
                    r,
                    r,
                    r,
                    r,
                    -r,
                    -r,
                    r,
                    r,
                    r,
                    r,
                    -r
                )
            }
        }
    }
}

/// Computes tangent-matched concave fillet bridges joining the top-left 1:1 `SignatureShape`
/// token to the straight top and left walls of the card body.
#[must_use]
pub(crate) fn merged_corner_geometry(
    kind: NodeKind,
    surface: Option<SurfaceStyle>,
) -> MergedCornerGeometry {
    let pocket = pocket_spec(kind);
    let tightness = surface_kind(surface).fillet_tightness();
    let join_bridge = |wall: (isize, f64, f64), is_top: bool| -> String {
        let (k, reach, handle) = wall;
        let dir = if is_top { 1_isize } else { -1_isize };
        let point = |idx: isize| -> (f64, f64) {
            let t = (idx.rem_euclid(96) as f64) / 96.0 * TAU;
            let (a, b) = shape_sample(kind, t);
            let x = pocket.cx + (a - 50.0) * pocket.size / 100.0;
            let y = POCKET_CY + (b - 50.0) * pocket.size / 100.0;
            if is_top { (x, y) } else { (y, x) }
        };
        let (u, v) = point(k);
        let (a, b) = point(k - dir);
        let (c, d) = point(k + dir);
        let span = (c - a).hypot(d - b).max(1e-6);
        let factor = handle * tightness / span;
        let end = u + reach * tightness;
        let xy = |pu: f64, pv: f64| -> (f64, f64) { if is_top { (pu, pv) } else { (pv, pu) } };
        let (p0x, p0y) = xy(u, v);
        let (c1x, c1y) = xy(u + (c - a) * factor, v + (d - b) * factor);
        let (c2x, c2y) = xy(u + 0.46 * (end - u), 0.0);
        let (p1x, p1y) = xy(end, 0.0);
        let (p2x, p2y) = xy(end, 10.0);
        format!(
            "M{p0x:.3} {p0y:.3} C{c1x:.3} {c1y:.3} {c2x:.3} {c2y:.3} {p1x:.3} {p1y:.3} L{p2x:.3} {p2y:.3} L{:.3} {:.3} Z",
            pocket.cx, POCKET_CY
        )
    };
    MergedCornerGeometry {
        cx: pocket.cx,
        cy: POCKET_CY,
        outer_scale: (pocket.size - pocket.collar_inset) / 100.0,
        inlay_scale: pocket.size * 0.0086,
        collar_extra_stroke: 2.0 * pocket.collar_inset * 0.46,
        top_join: join_bridge(pocket.top, true),
        left_join: join_bridge(pocket.left, false),
    }
}

/// Evaluates midpoint position and tangent angle (degrees) for the exact cubic Bezier curve
/// emitted by [`crate::model::edge_bezier_path`].
#[must_use]
pub(crate) fn bezier_midpoint_arrow(from: (i32, i32), to: (i32, i32)) -> (f64, f64, f64) {
    let tension = f64::from(((to.0 - from.0).abs() / 2).clamp(48, 180));
    let p0 = (f64::from(from.0), f64::from(from.1));
    let p1 = (p0.0 + tension, p0.1);
    let p2 = (f64::from(to.0) - tension, f64::from(to.1));
    let p3 = (f64::from(to.0), f64::from(to.1));
    let mx = 0.125 * p0.0 + 0.375 * p1.0 + 0.375 * p2.0 + 0.125 * p3.0;
    let my = 0.125 * p0.1 + 0.375 * p1.1 + 0.375 * p2.1 + 0.125 * p3.1;
    let dx = 0.75 * ((p1.0 - p0.0) + 2.0 * (p2.0 - p1.0) + (p3.0 - p2.0));
    let dy = 0.75 * ((p1.1 - p0.1) + 2.0 * (p2.1 - p1.1) + (p3.1 - p2.1));
    let angle = dy.atan2(dx).to_degrees();
    (mx, my, angle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merged_corner_and_outline_paths_are_valid_across_all_kinds_and_shapes() {
        for bg in [
            NodeBackgroundShape::Round,
            NodeBackgroundShape::Soft,
            NodeBackgroundShape::Square,
            NodeBackgroundShape::Cut,
        ] {
            let surface = resolve_background_surface(bg, None);
            for kind in NodeKind::ALL {
                let outline_merged = card_outline_path(244.0, 126.0, surface, true);
                let outline_full = card_outline_path(244.0, 126.0, surface, false);
                for path in [&outline_merged, &outline_full] {
                    assert!(path.starts_with('M') && path.ends_with('Z'));
                    assert!(!path.contains("NaN") && !path.contains("inf"));
                }
                let geo = merged_corner_geometry(kind, surface);
                assert!(geo.outer_scale > 0.5 && geo.inlay_scale > 0.5);
                for path in [&geo.top_join, &geo.left_join] {
                    assert!(path.starts_with('M') && path.ends_with('Z'));
                    assert!(!path.contains("NaN") && !path.contains("inf"));
                }
                if kind == NodeKind::Trigger {
                    assert!(geo.collar_extra_stroke > 0.0);
                }
                assert!(signature_path(kind).matches('C').count() == 96);
            }
        }
    }

    #[test]
    fn bezier_midpoint_arrow_returns_finite_center_and_angle() {
        let (mx, my, angle) = bezier_midpoint_arrow((308, 170), (376, 142));
        assert!((mx - 342.0).abs() < 1.0);
        assert!((my - 156.0).abs() < 1.0);
        assert!(angle.is_finite());
        let (_, _, flat_angle) = bezier_midpoint_arrow((100, 100), (300, 100));
        assert!(flat_angle.abs() < 0.01);
    }
}
