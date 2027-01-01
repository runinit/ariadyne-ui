//! Interactive surface geometry separating corner shape and treatment from decorative paths
//! and layout seams.
//!
//! Controls keep native rectangular hit bounds and unclipped focus rings while cut or asymmetric
//! surfaces draw their rigid visual face on a non-interactive child layer.

use crate::attributes::style;
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use std::fmt::Write;

/// Uniform corner preset inherited by controls through `--v-control-radius`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ControlRadius {
    /// Sharp corners (`0px`).
    Square,
    /// Gently rounded corners (`8px`).
    Soft,
    /// Generously rounded corners (`20px`).
    Round,
    /// Fully rounded capsule ends (`999px`).
    Pill,
}

impl ControlRadius {
    /// Pixel value represented by this preset.
    #[must_use]
    pub const fn px(self) -> f32 {
        match self {
            Self::Square => 0.0,
            Self::Soft => 8.0,
            Self::Round => 20.0,
            Self::Pill => 999.0,
        }
    }

    /// Emits `--v-control-radius` as a style attribute.
    #[doc(hidden)]
    #[allow(missing_docs)]
    pub fn style(self) -> Attribute {
        let radius = match self {
            Self::Square => "0px",
            Self::Soft => "8px",
            Self::Round => "20px",
            Self::Pill => "999px",
        };
        style("--v-control-radius", radius)
    }
}

/// Shape of a single corner on an interactive control surface.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Corner {
    /// Sharp 90° corner (`0px`).
    #[default]
    Square,
    /// Circular corner arc with radius in CSS pixels.
    Rounded(f32),
    /// Straight 45° chamfer cut with setback in CSS pixels.
    Cut(f32),
}

impl Corner {
    /// Constructs a rounded corner, normalizing non-finite or non-positive radii to [`Corner::Square`].
    #[must_use]
    pub const fn rounded(px: f32) -> Self {
        if px.is_finite() && px > 0.0 {
            Self::Rounded(px)
        } else {
            Self::Square
        }
    }

    /// Constructs a chamfered cut corner, normalizing non-finite or non-positive setbacks to [`Corner::Square`].
    #[must_use]
    pub const fn cut(px: f32) -> Self {
        if px.is_finite() && px > 0.0 {
            Self::Cut(px)
        } else {
            Self::Square
        }
    }

    /// Returns `true` when this corner uses a straight diagonal cut with positive setback.
    #[must_use]
    pub const fn is_cut(self) -> bool {
        matches!(self, Self::Cut(px) if px.is_finite() && px > 0.0)
    }

    /// Returns the positive chamfer setback in pixels, or `0.0` for square/rounded corners.
    #[must_use]
    pub const fn cut_px(self) -> f32 {
        match self {
            Self::Cut(px) if px.is_finite() && px > 0.0 => px,
            _ => 0.0,
        }
    }

    /// Returns the positive corner radius in pixels, or `0.0` for square/cut corners.
    #[must_use]
    pub const fn rounded_px(self) -> f32 {
        match self {
            Self::Rounded(px) if px.is_finite() && px > 0.0 => px,
            _ => 0.0,
        }
    }
}

/// Logical four-corner specification mirrored automatically in RTL containers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CornerSpec {
    /// Top-left corner in LTR; top-right in RTL.
    pub start_start: Corner,
    /// Top-right corner in LTR; top-left in RTL.
    pub start_end: Corner,
    /// Bottom-right corner in LTR; bottom-left in RTL.
    pub end_end: Corner,
    /// Bottom-left corner in LTR; bottom-right in RTL.
    pub end_start: Corner,
}

/// Physical corners after resolving writing direction (`ltr` vs `rtl`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PhysicalCorners {
    /// Physical top-left corner.
    pub top_left: Corner,
    /// Physical top-right corner.
    pub top_right: Corner,
    /// Physical bottom-right corner.
    pub bottom_right: Corner,
    /// Physical bottom-left corner.
    pub bottom_left: Corner,
}

/// Clamped physical diagonal cut setbacks in CSS pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PhysicalCuts {
    /// Clamped cut setback at top-left.
    pub top_left: f32,
    /// Clamped cut setback at top-right.
    pub top_right: f32,
    /// Clamped cut setback at bottom-right.
    pub bottom_right: f32,
    /// Clamped cut setback at bottom-left.
    pub bottom_left: f32,
}

/// Conservative logical inline padding needed to keep labels clear of diagonal cuts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ContentClearance {
    /// Minimum safe inline-start padding in CSS pixels.
    pub inline_start: f32,
    /// Minimum safe inline-end padding in CSS pixels.
    pub inline_end: f32,
}

impl CornerSpec {
    /// All four corners sharp (`0px`).
    #[must_use]
    pub const fn square() -> Self {
        Self {
            start_start: Corner::Square,
            start_end: Corner::Square,
            end_end: Corner::Square,
            end_start: Corner::Square,
        }
    }

    /// All four corners rounded to `px` (non-finite or non-positive becomes square).
    #[must_use]
    pub const fn rounded(px: f32) -> Self {
        let corner = Corner::rounded(px);
        Self {
            start_start: corner,
            start_end: corner,
            end_end: corner,
            end_start: corner,
        }
    }

    /// Uniform `8px` rounded corners.
    #[must_use]
    pub const fn soft() -> Self {
        Self::rounded(8.0)
    }

    /// Uniform `20px` rounded corners.
    #[must_use]
    pub const fn round() -> Self {
        Self::rounded(20.0)
    }

    /// Uniform capsule ends (`999px`).
    #[must_use]
    pub const fn pill() -> Self {
        Self::rounded(999.0)
    }

    /// All four corners cut by `px`.
    #[must_use]
    pub const fn cut(px: f32) -> Self {
        let corner = Corner::cut(px);
        Self {
            start_start: corner,
            start_end: corner,
            end_end: corner,
            end_start: corner,
        }
    }

    /// Diagonal chamfer on top-end and bottom-start corners, leaving opposite corners square.
    #[must_use]
    pub const fn cut_diagonal(px: f32) -> Self {
        let cut = Corner::cut(px);
        Self {
            start_start: Corner::Square,
            start_end: cut,
            end_end: Corner::Square,
            end_start: cut,
        }
    }

    /// Explicit per-corner logical geometry.
    #[must_use]
    pub const fn asymmetric(
        start_start: Corner,
        start_end: Corner,
        end_end: Corner,
        end_start: Corner,
    ) -> Self {
        Self {
            start_start,
            start_end,
            end_end,
            end_start,
        }
    }

    /// Returns `true` if any corner is a chamfered cut with positive setback.
    #[must_use]
    pub const fn has_cut(self) -> bool {
        self.start_start.is_cut()
            || self.start_end.is_cut()
            || self.end_end.is_cut()
            || self.end_start.is_cut()
    }

    /// Returns `true` when all four corners are square (`0px`).
    #[must_use]
    pub const fn is_uniform_square(self) -> bool {
        self.is_uniform_rounded().is_some() && matches!(self.start_start, Corner::Square)
    }

    /// Returns the shared radius in pixels if all four corners are uniformly square or rounded.
    #[must_use]
    pub const fn is_uniform_rounded(self) -> Option<f32> {
        if self.has_cut() {
            return None;
        }
        let ss = self.start_start.rounded_px();
        let se = self.start_end.rounded_px();
        let ee = self.end_end.rounded_px();
        let es = self.end_start.rounded_px();
        if ss == se && se == ee && ee == es {
            Some(ss)
        } else {
            None
        }
    }

    /// Returns `true` when the four corners are not all identical.
    #[must_use]
    pub fn is_asymmetric(self) -> bool {
        let canonical = |corner: Corner| match corner {
            Corner::Square => (0u8, 0.0f32.to_bits()),
            Corner::Rounded(px) if px.is_finite() && px > 0.0 => (1u8, px.to_bits()),
            Corner::Cut(px) if px.is_finite() && px > 0.0 => (2u8, px.to_bits()),
            _ => (0u8, 0.0f32.to_bits()),
        };
        let first = canonical(self.start_start);
        canonical(self.start_end) != first
            || canonical(self.end_end) != first
            || canonical(self.end_start) != first
    }

    /// Resolves logical corners into physical corners for LTR (`rtl = false`) or RTL (`rtl = true`).
    #[must_use]
    pub const fn physical(self, rtl: bool) -> PhysicalCorners {
        if rtl {
            PhysicalCorners {
                top_left: self.start_end,
                top_right: self.start_start,
                bottom_right: self.end_start,
                bottom_left: self.end_end,
            }
        } else {
            PhysicalCorners {
                top_left: self.start_start,
                top_right: self.start_end,
                bottom_right: self.end_end,
                bottom_left: self.end_start,
            }
        }
    }

    /// Clamps physical cut setbacks against `width` and `height` so opposite cuts never cross.
    #[must_use]
    pub fn clamp_cuts(self, width: f32, height: f32, rtl: bool) -> PhysicalCuts {
        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            return PhysicalCuts::default();
        }
        let max_cut = 0.5 * width.min(height);
        let phys = self.physical(rtl);
        PhysicalCuts {
            top_left: phys.top_left.cut_px().clamp(0.0, max_cut),
            top_right: phys.top_right.cut_px().clamp(0.0, max_cut),
            bottom_right: phys.bottom_right.cut_px().clamp(0.0, max_cut),
            bottom_left: phys.bottom_left.cut_px().clamp(0.0, max_cut),
        }
    }

    /// Computes the eight clockwise polygon vertices in pixel coordinates using clamped cuts.
    #[must_use]
    pub fn polygon_vertices(self, width: f32, height: f32, rtl: bool) -> Vec<(f32, f32)> {
        if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
            return Vec::new();
        }
        let cuts = self.clamp_cuts(width, height, rtl);
        vec![
            (cuts.top_left, 0.0),
            (width - cuts.top_right, 0.0),
            (width, cuts.top_right),
            (width, height - cuts.bottom_right),
            (width - cuts.bottom_right, height),
            (cuts.bottom_left, height),
            (0.0, height - cuts.bottom_left),
            (0.0, cuts.top_left),
        ]
    }

    /// Conservative horizontal padding keeping text and icons clear of diagonal cuts.
    #[must_use]
    pub fn content_clearance(self) -> ContentClearance {
        let cushion = |cut: f32| if cut > 0.0 { cut + 4.0 } else { 0.0 };
        ContentClearance {
            inline_start: cushion(self.start_start.cut_px().max(self.end_start.cut_px())),
            inline_end: cushion(self.start_end.cut_px().max(self.end_end.cut_px())),
        }
    }
}

impl From<ControlRadius> for CornerSpec {
    fn from(value: ControlRadius) -> Self {
        match value {
            ControlRadius::Square => Self::square(),
            ControlRadius::Soft => Self::soft(),
            ControlRadius::Round => Self::round(),
            ControlRadius::Pill => Self::pill(),
        }
    }
}

/// Whether an interactive control allows organic contour morphing or uses a rigid face.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SurfaceTreatment {
    /// Uses morphing outlines when enabled by the surrounding motion policy.
    #[default]
    Adaptive,
    /// Keeps the surface silhouette crisp and disables contour morphing.
    Rigid,
}

/// Complete corner and treatment specification for an interactive control surface.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SurfaceStyle {
    /// Logical corner shapes.
    pub corners: CornerSpec,
    /// Morphing vs rigid visual face treatment.
    pub treatment: SurfaceTreatment,
}

impl SurfaceStyle {
    /// Builds a surface style, defaulting cut or asymmetric corners to [`SurfaceTreatment::Rigid`].
    #[must_use]
    pub fn new(corners: CornerSpec) -> Self {
        let treatment = if corners.has_cut() || corners.is_asymmetric() {
            SurfaceTreatment::Rigid
        } else {
            SurfaceTreatment::Adaptive
        };
        Self { corners, treatment }
    }

    /// Uniform sharp square corners (`0px`).
    #[must_use]
    pub fn square() -> Self {
        Self::new(CornerSpec::square())
    }

    /// Uniform soft rounded corners (`8px`).
    #[must_use]
    pub fn soft() -> Self {
        Self::new(CornerSpec::soft())
    }

    /// Uniform generously rounded corners (`20px`).
    #[must_use]
    pub fn round() -> Self {
        Self::new(CornerSpec::round())
    }

    /// Uniform capsule ends (`999px`).
    #[must_use]
    pub fn pill() -> Self {
        Self::new(CornerSpec::pill())
    }

    /// Uniform chamfered cut corners with `px` setback.
    #[must_use]
    pub fn cut(px: f32) -> Self {
        Self::new(CornerSpec::cut(px))
    }

    /// Diagonal top-end and bottom-start cut corners with `px` setback.
    #[must_use]
    pub fn cut_diagonal(px: f32) -> Self {
        Self::new(CornerSpec::cut_diagonal(px))
    }

    /// Asymmetric logical corners (rendered rigidly without contour morphing).
    #[must_use]
    pub fn asymmetric(
        start_start: Corner,
        start_end: Corner,
        end_end: Corner,
        end_start: Corner,
    ) -> Self {
        Self::new(CornerSpec::asymmetric(
            start_start,
            start_end,
            end_end,
            end_start,
        ))
    }

    /// Forces rigid non-morphing rendering even for uniform rounded corners.
    #[must_use]
    pub const fn rigid(mut self) -> Self {
        self.treatment = SurfaceTreatment::Rigid;
        self
    }

    /// Returns `true` when the surface must paint its rigid face via polygon clipping.
    #[must_use]
    pub const fn uses_polygon_face(self) -> bool {
        self.corners.has_cut()
    }

    /// Returns `true` when organic SVG contour morphing must be suppressed on this control.
    #[must_use]
    pub fn disables_morph(self) -> bool {
        self.corners.has_cut()
            || self.corners.is_asymmetric()
            || self.treatment == SurfaceTreatment::Rigid
    }

    /// Formats inline CSS custom properties (or logical radii) representing this surface.
    #[must_use]
    pub fn inline_style(self) -> String {
        if self.uses_polygon_face() {
            let clearance = self.corners.content_clearance();
            let mut out = String::with_capacity(192);
            let _ = write!(
                out,
                "--v-control-radius:0px;\
                 --v-cut-ss:{}px;--v-cut-se:{}px;--v-cut-ee:{}px;--v-cut-es:{}px;\
                 --v-corner-ss:{}px;--v-corner-se:{}px;--v-corner-ee:{}px;--v-corner-es:{}px;\
                 --v-surface-pad-start:{}px;--v-surface-pad-end:{}px;",
                format_px(self.corners.start_start.cut_px()),
                format_px(self.corners.start_end.cut_px()),
                format_px(self.corners.end_end.cut_px()),
                format_px(self.corners.end_start.cut_px()),
                format_px(self.corners.start_start.rounded_px()),
                format_px(self.corners.start_end.rounded_px()),
                format_px(self.corners.end_end.rounded_px()),
                format_px(self.corners.end_start.rounded_px()),
                format_px(clearance.inline_start),
                format_px(clearance.inline_end),
            );
            out
        } else if let Some(radius) = self.corners.is_uniform_rounded() {
            format!("--v-control-radius:{}px;", format_px(radius))
        } else {
            format!(
                "border-start-start-radius:{}px;border-start-end-radius:{}px;\
                 border-end-end-radius:{}px;border-end-start-radius:{}px;",
                format_px(self.corners.start_start.rounded_px()),
                format_px(self.corners.start_end.rounded_px()),
                format_px(self.corners.end_end.rounded_px()),
                format_px(self.corners.end_start.rounded_px()),
            )
        }
    }
}

impl From<ControlRadius> for SurfaceStyle {
    fn from(value: ControlRadius) -> Self {
        Self::new(CornerSpec::from(value))
    }
}

/// Semantic component role used when adapting an inherited [`SurfaceStyle`] from a scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SurfaceRole {
    /// Interactive buttons, segmented items, and tab triggers.
    Action,
    /// Single-line and multiline form input surfaces.
    Field,
    /// Compact status labels, tags, and counters.
    Badge,
    /// Cards and content containers.
    Panel,
    /// Floating dialogs, popovers, and dropdown menus.
    Overlay,
}

impl SurfaceRole {
    /// Returns the stable `data-surface-role` attribute value for this role.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Action => "action",
            Self::Field => "field",
            Self::Badge => "badge",
            Self::Panel => "panel",
            Self::Overlay => "overlay",
        }
    }
}

const fn clamp_corner_for_role(corner: Corner, max_cut: f32, max_round: Option<f32>) -> Corner {
    match corner {
        Corner::Square => Corner::Square,
        Corner::Cut(px) => Corner::cut(if px > max_cut { max_cut } else { px }),
        Corner::Rounded(px) => match max_round {
            Some(limit) if px > limit => Corner::rounded(limit),
            _ => Corner::rounded(px),
        },
    }
}

const fn adapt_corners_for_role(corners: CornerSpec, role: SurfaceRole) -> CornerSpec {
    let (max_cut, max_round) = match role {
        SurfaceRole::Action => return corners,
        SurfaceRole::Field => (12.0, None),
        SurfaceRole::Badge => (8.0, None),
        SurfaceRole::Panel => (24.0, Some(24.0)),
        SurfaceRole::Overlay => (20.0, Some(24.0)),
    };
    CornerSpec {
        start_start: clamp_corner_for_role(corners.start_start, max_cut, max_round),
        start_end: clamp_corner_for_role(corners.start_end, max_cut, max_round),
        end_end: clamp_corner_for_role(corners.end_end, max_cut, max_round),
        end_start: clamp_corner_for_role(corners.end_start, max_cut, max_round),
    }
}

/// Resolves an effective [`SurfaceStyle`] from an explicit component override and an optional
/// enclosing scope surface, clamping scope-inherited corners safely for `role`.
#[must_use]
pub fn resolve_surface(
    explicit: Option<SurfaceStyle>,
    scope: Option<SurfaceStyle>,
    role: SurfaceRole,
) -> Option<SurfaceStyle> {
    if let Some(surface) = explicit {
        return Some(surface);
    }
    scope.map(|surface| SurfaceStyle {
        corners: adapt_corners_for_role(surface.corners, role),
        treatment: surface.treatment,
    })
}

/// Bridges an origin scope's reactive [`SurfaceStyle`] across portaled overlay containers such
/// as `ToastViewport`.
#[derive(Clone, Copy)]
#[doc(hidden)]
#[allow(missing_docs)]
pub struct BridgedSurfaceContext(pub dioxus::prelude::ReadSignal<Option<SurfaceStyle>>);

/// Keep a native editor's parent stable when its scope switches surface geometry.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn use_field_surface_wrapper(explicit: Option<SurfaceStyle>) -> bool {
    let wrapped = use_hook(|| {
        crate::theme::use_theme().is_some()
            || try_consume_context::<BridgedSurfaceContext>().is_some()
            || explicit.is_some()
    });
    wrapped || explicit.is_some()
}

/// Resolves a component's effective [`SurfaceStyle`] using explicit props, radius fallback,
/// bridged portal surface context, and the nearest [`ThemeScope`](crate::theme::ThemeScope).
///
/// Calls context lookup hooks unconditionally so hook order stays constant across renders.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn use_resolved_surface(
    explicit: Option<SurfaceStyle>,
    radius: Option<ControlRadius>,
    role: SurfaceRole,
) -> Option<SurfaceStyle> {
    let bridged = try_consume_context::<BridgedSurfaceContext>();
    let theme = crate::theme::use_theme();
    if let Some(local) = explicit.or_else(|| radius.map(SurfaceStyle::from)) {
        return resolve_surface(Some(local), None, role);
    }
    let scope_surface = match bridged {
        Some(bridged) => (bridged.0)(),
        None => theme.and_then(|ctx| (ctx.surface)()),
    };
    resolve_surface(None, scope_surface, role)
}

/// Preserve the original radius-only markup, including the button's square flow marker.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn use_control_surface(
    explicit: Option<SurfaceStyle>,
    radius: Option<ControlRadius>,
    role: SurfaceRole,
) -> (Vec<Attribute>, bool) {
    let surface = use_resolved_surface(explicit, radius, role);
    if let (None, Some(radius)) = (explicit, radius) {
        let mut attrs = vec![radius.style()];
        if role == SurfaceRole::Action && radius == ControlRadius::Square {
            attrs.push(Attribute::new(
                "data-surface-corners",
                "square",
                None,
                false,
            ));
        }
        return (attrs, false);
    }
    (
        surface_attributes(surface, role),
        surface.is_some_and(SurfaceStyle::uses_polygon_face),
    )
}

/// Emits shared surface geometry attributes (`data-surface-role`, corner markers, morph opt-out,
/// and inline CSS custom properties). Returns an empty vector when `surface` is `None`.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn surface_attributes(surface: Option<SurfaceStyle>, role: SurfaceRole) -> Vec<Attribute> {
    let Some(s) = surface else {
        return Vec::new();
    };
    let mut attrs = vec![Attribute::new(
        "data-surface-role",
        role.as_str(),
        None,
        false,
    )];
    if s.uses_polygon_face() {
        attrs.extend(attributes!(div {
            "data-surface-corners": "cut",
            "data-surface-cut": "true",
            "data-morph": "none",
            "data-stable-hit": "",
            style: s.inline_style(),
        }));
    } else if s.corners.is_asymmetric() {
        attrs.extend(attributes!(div {
            "data-surface-corners": "asymmetric",
            "data-morph": "none",
            "data-stable-hit": "",
            style: s.inline_style(),
        }));
    } else {
        if s.corners.is_uniform_square() {
            attrs.push(Attribute::new(
                "data-surface-corners",
                "square",
                None,
                false,
            ));
        }
        if s.disables_morph() {
            attrs.push(Attribute::new("data-morph", "none", None, false));
            attrs.push(Attribute::new("data-stable-hit", "", None, false));
        }
        attrs.push(Attribute::new("style", s.inline_style(), None, false));
    }
    attrs
}

/// Renders the non-interactive clipped polygon face layer for cut surfaces.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn render_surface_face(has_cut: bool) -> Element {
    if !has_cut {
        return rsx! {};
    }
    rsx! {
        span {
            class: "v-surface-face",
            "data-slot": "surface-face",
            aria_hidden: "true",
            span { class: "v-surface-face__fill" }
            span { class: "v-surface-face__stroke" }
        }
    }
}

/// Formats a non-negative finite pixel value cleanly without trailing `.0` or `-0`.
fn format_px(px: f32) -> String {
    if !px.is_finite() || px <= 0.0 {
        return "0".to_string();
    }
    let rounded = (px * 100.0).round() / 100.0;
    if (rounded - rounded.round()).abs() < 1e-4 {
        format!("{}", rounded.round() as i64)
    } else {
        let raw = format!("{rounded:.2}");
        raw.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corner_constructors_normalize_invalid_values() {
        assert_eq!(Corner::rounded(0.0), Corner::Square);
        assert_eq!(Corner::rounded(-4.0), Corner::Square);
        assert_eq!(Corner::rounded(f32::NAN), Corner::Square);
        assert_eq!(Corner::cut(f32::INFINITY), Corner::Square);
        assert_eq!(Corner::cut(-8.0), Corner::Square);
        assert_eq!(Corner::cut(8.0), Corner::Cut(8.0));
        assert!(Corner::cut(8.0).is_cut());
        assert_eq!(Corner::cut(8.0).cut_px(), 8.0);
        assert_eq!(Corner::cut(8.0).rounded_px(), 0.0);
    }

    #[test]
    fn rtl_mirrors_logical_corners_and_polygon_vertices() {
        let spec = CornerSpec::cut_diagonal(8.0);
        let ltr = spec.physical(false);
        assert_eq!(ltr.top_left, Corner::Square);
        assert_eq!(ltr.top_right, Corner::Cut(8.0));
        assert_eq!(ltr.bottom_right, Corner::Square);
        assert_eq!(ltr.bottom_left, Corner::Cut(8.0));

        let rtl = spec.physical(true);
        assert_eq!(rtl.top_left, Corner::Cut(8.0));
        assert_eq!(rtl.top_right, Corner::Square);
        assert_eq!(rtl.bottom_right, Corner::Cut(8.0));
        assert_eq!(rtl.bottom_left, Corner::Square);

        assert_eq!(
            spec.polygon_vertices(100.0, 40.0, false),
            vec![
                (0.0, 0.0),
                (92.0, 0.0),
                (100.0, 8.0),
                (100.0, 40.0),
                (100.0, 40.0),
                (8.0, 40.0),
                (0.0, 32.0),
                (0.0, 0.0),
            ]
        );
        assert_eq!(
            spec.polygon_vertices(100.0, 40.0, true),
            vec![
                (8.0, 0.0),
                (100.0, 0.0),
                (100.0, 0.0),
                (100.0, 32.0),
                (92.0, 40.0),
                (0.0, 40.0),
                (0.0, 40.0),
                (0.0, 8.0),
            ]
        );
    }

    #[test]
    fn clamp_cuts_protects_small_and_degenerate_boxes() {
        let diag = CornerSpec::cut_diagonal(24.0);
        assert_eq!(
            diag.clamp_cuts(40.0, 32.0, false),
            PhysicalCuts {
                top_left: 0.0,
                top_right: 16.0,
                bottom_right: 0.0,
                bottom_left: 16.0,
            }
        );
        assert_eq!(
            CornerSpec::cut(24.0).clamp_cuts(12.0, 12.0, false),
            PhysicalCuts {
                top_left: 6.0,
                top_right: 6.0,
                bottom_right: 6.0,
                bottom_left: 6.0,
            }
        );
        assert_eq!(diag.clamp_cuts(0.0, 32.0, false), PhysicalCuts::default());
        assert_eq!(
            diag.clamp_cuts(f32::NAN, 32.0, false),
            PhysicalCuts::default()
        );
        assert_eq!(diag.clamp_cuts(40.0, -10.0, false), PhysicalCuts::default());
        assert!(diag.polygon_vertices(0.0, 32.0, false).is_empty());
    }

    #[test]
    fn content_clearance_adds_optical_cushion_only_for_cut_sides() {
        assert_eq!(
            CornerSpec::cut_diagonal(8.0).content_clearance(),
            ContentClearance {
                inline_start: 12.0,
                inline_end: 12.0,
            }
        );
        assert_eq!(
            CornerSpec::asymmetric(
                Corner::Square,
                Corner::cut(10.0),
                Corner::Square,
                Corner::Square
            )
            .content_clearance(),
            ContentClearance {
                inline_start: 0.0,
                inline_end: 14.0,
            }
        );
        assert_eq!(
            CornerSpec::soft().content_clearance(),
            ContentClearance {
                inline_start: 0.0,
                inline_end: 0.0,
            }
        );
    }

    #[test]
    fn surface_style_from_control_radius_and_inline_style() {
        let sq = SurfaceStyle::from(ControlRadius::Square);
        assert!(!sq.uses_polygon_face());
        assert!(!sq.disables_morph());
        assert!(sq.corners.is_uniform_square());
        assert_eq!(sq.inline_style(), "--v-control-radius:0px;");

        assert_eq!(
            SurfaceStyle::from(ControlRadius::Soft).inline_style(),
            "--v-control-radius:8px;"
        );
        assert_eq!(
            SurfaceStyle::from(ControlRadius::Pill).inline_style(),
            "--v-control-radius:999px;"
        );
        assert!(SurfaceStyle::pill().rigid().disables_morph());

        let cut = SurfaceStyle::cut_diagonal(8.0);
        assert!(cut.uses_polygon_face());
        assert!(cut.disables_morph());
        assert_eq!(cut.treatment, SurfaceTreatment::Rigid);
        assert_eq!(
            cut.inline_style(),
            "--v-control-radius:0px;--v-cut-ss:0px;--v-cut-se:8px;--v-cut-ee:0px;--v-cut-es:8px;--v-corner-ss:0px;--v-corner-se:0px;--v-corner-ee:0px;--v-corner-es:0px;--v-surface-pad-start:12px;--v-surface-pad-end:12px;"
        );

        let asym = SurfaceStyle::asymmetric(
            Corner::rounded(16.0),
            Corner::Square,
            Corner::rounded(16.0),
            Corner::rounded(4.5),
        );
        assert!(!asym.uses_polygon_face());
        assert!(asym.disables_morph());
        assert_eq!(
            asym.inline_style(),
            "border-start-start-radius:16px;border-start-end-radius:0px;border-end-end-radius:16px;border-end-start-radius:4.5px;"
        );
    }

    #[test]
    fn resolve_surface_preserves_explicit_and_clamps_scope_by_role() {
        assert_eq!(resolve_surface(None, None, SurfaceRole::Action), None);

        let large_cut = SurfaceStyle::cut_diagonal(32.0);
        let explicit_pill = SurfaceStyle::pill();
        assert_eq!(
            resolve_surface(Some(explicit_pill), Some(large_cut), SurfaceRole::Panel),
            Some(explicit_pill)
        );
        assert_eq!(
            resolve_surface(None, Some(large_cut), SurfaceRole::Action),
            Some(large_cut)
        );
        assert_eq!(
            resolve_surface(None, Some(large_cut), SurfaceRole::Field),
            Some(SurfaceStyle::cut_diagonal(12.0))
        );
        assert_eq!(
            resolve_surface(None, Some(large_cut), SurfaceRole::Badge),
            Some(SurfaceStyle::cut_diagonal(8.0))
        );
        assert_eq!(
            resolve_surface(None, Some(large_cut), SurfaceRole::Panel),
            Some(SurfaceStyle::cut_diagonal(24.0))
        );
        assert_eq!(
            resolve_surface(None, Some(large_cut), SurfaceRole::Overlay),
            Some(SurfaceStyle::cut_diagonal(20.0))
        );

        let pill = SurfaceStyle::pill();
        assert_eq!(
            resolve_surface(None, Some(pill), SurfaceRole::Action),
            Some(pill)
        );
        assert_eq!(
            resolve_surface(None, Some(pill), SurfaceRole::Field),
            Some(pill)
        );
        assert_eq!(
            resolve_surface(None, Some(pill), SurfaceRole::Badge),
            Some(pill)
        );
        assert_eq!(
            resolve_surface(None, Some(pill), SurfaceRole::Panel),
            Some(SurfaceStyle::new(CornerSpec::rounded(24.0)))
        );
        assert_eq!(
            resolve_surface(None, Some(pill), SurfaceRole::Overlay),
            Some(SurfaceStyle::new(CornerSpec::rounded(24.0)))
        );

        let rigid_pill = SurfaceStyle::pill().rigid();
        assert_eq!(
            resolve_surface(None, Some(rigid_pill), SurfaceRole::Panel),
            Some(SurfaceStyle::new(CornerSpec::rounded(24.0)).rigid())
        );

        assert_eq!(SurfaceRole::Action.as_str(), "action");
        assert_eq!(SurfaceRole::Field.as_str(), "field");
        assert_eq!(SurfaceRole::Badge.as_str(), "badge");
        assert_eq!(SurfaceRole::Panel.as_str(), "panel");
        assert_eq!(SurfaceRole::Overlay.as_str(), "overlay");
    }
}
