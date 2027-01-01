//! Pure overlay placement maths matching Radix Popper's Floating UI middleware pipeline.
//!
//! Computes fixed-strategy viewport coordinates, collision flipping and shifting, available
//! width/height bounds, Radix `transform-origin`, DPR-rounded coordinates, and reference
//! visibility without touching the DOM.

/// Which side of the anchor an overlay prefers to sit on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Side {
    /// Above the anchor.
    Top,
    /// To the right of the anchor.
    Right,
    /// Below the anchor.
    #[default]
    Bottom,
    /// To the left of the anchor.
    Left,
}

impl Side {
    /// CSS / `data-side` attribute name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Right => "right",
            Self::Bottom => "bottom",
            Self::Left => "left",
        }
    }

    fn is_y(self) -> bool {
        matches!(self, Self::Top | Self::Bottom)
    }

    fn is_origin(self) -> bool {
        matches!(self, Self::Top | Self::Left)
    }

    fn opposite(self) -> Self {
        match self {
            Self::Top => Self::Bottom,
            Self::Right => Self::Left,
            Self::Bottom => Self::Top,
            Self::Left => Self::Right,
        }
    }
}

/// How an overlay aligns along the cross axis of its [`Side`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    /// Aligned to the starting edge of the anchor.
    Start,
    /// Centered against the anchor.
    #[default]
    Center,
    /// Aligned to the ending edge of the anchor.
    End,
}

impl Align {
    /// CSS / `data-align` attribute name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
        }
    }

    fn opposite(self) -> Self {
        match self {
            Self::Start => Self::End,
            Self::Center => Self::Center,
            Self::End => Self::Start,
        }
    }
}

/// How far collision shifting is allowed to detach an overlay from its anchor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sticky {
    /// Keep at least one edge touching the anchor's cross-axis span (`limitShift`).
    #[default]
    Partial,
    /// Keep the overlay inside the viewport regardless of anchor overlap.
    Always,
}

/// An axis-aligned rectangle in viewport CSS pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    /// Left edge.
    pub x: f64,
    /// Top edge.
    pub y: f64,
    /// Box width.
    pub width: f64,
    /// Box height.
    pub height: f64,
}

impl Rect {
    /// Creates a rectangle from origin and dimensions.
    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

/// Viewport inset kept clear when detecting collisions and computing available space.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Padding {
    /// Top inset in pixels.
    pub top: f64,
    /// Right inset in pixels.
    pub right: f64,
    /// Bottom inset in pixels.
    pub bottom: f64,
    /// Left inset in pixels.
    pub left: f64,
}

impl Padding {
    /// Equal padding on all four edges.
    pub const fn all(value: f64) -> Self {
        Self {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }

    /// Individual padding per edge.
    pub const fn new(top: f64, right: f64, bottom: f64, left: f64) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }
}

impl From<f64> for Padding {
    fn from(value: f64) -> Self {
        Self::all(value)
    }
}

/// Inputs controlling overlay placement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PositionOptions {
    /// Preferred side relative to the anchor.
    pub side: Side,
    /// Preferred alignment along the cross axis.
    pub align: Align,
    /// Distance in pixels from the anchor along the main axis.
    pub side_offset: f64,
    /// Offset in pixels along the alignment axis (`start` moves positively, `end` negatively).
    pub align_offset: f64,
    /// Whether to shift and flip to stay inside the viewport.
    pub avoid_collisions: bool,
    /// Padding inside the viewport edge for collision detection and available size.
    pub collision_padding: Padding,
    /// Whether shifting stops at the anchor edge (`Partial`) or always stays in view (`Always`).
    pub sticky: Sticky,
    /// Arrow width in pixels (0 when no arrow is rendered).
    pub arrow_width: f64,
    /// Arrow height in pixels (0 when no arrow is rendered).
    pub arrow_height: f64,
    /// Whether the floating element has right-to-left writing direction.
    pub rtl: bool,
}

impl Default for PositionOptions {
    fn default() -> Self {
        Self {
            side: Side::Bottom,
            align: Align::Center,
            side_offset: 0.0,
            align_offset: 0.0,
            avoid_collisions: true,
            collision_padding: Padding::default(),
            sticky: Sticky::Partial,
            arrow_width: 0.0,
            arrow_height: 0.0,
            rtl: false,
        }
    }
}

/// Final placement and exposed CSS custom property values for an overlay.
#[derive(Clone, Debug, PartialEq)]
pub struct ComputedPosition {
    /// Rounded viewport X translation in CSS pixels.
    pub x: f64,
    /// Rounded viewport Y translation in CSS pixels.
    pub y: f64,
    /// Placed side after collision flipping.
    pub side: Side,
    /// Placed alignment after collision flipping.
    pub align: Align,
    /// Available width inside the viewport bounds (`--radix-popper-available-width`).
    pub available_width: f64,
    /// Available height inside the viewport bounds (`--radix-popper-available-height`).
    pub available_height: f64,
    /// Measured anchor width (`--radix-popper-anchor-width`).
    pub anchor_width: f64,
    /// Measured anchor height (`--radix-popper-anchor-height`).
    pub anchor_height: f64,
    /// Horizontal transform origin value (e.g. `"0%"`, `"50%"`, `"100%"`, `"42px"`).
    pub transform_origin_x: String,
    /// Vertical transform origin value (e.g. `"0px"`, `"120px"`, `"50%"`).
    pub transform_origin_y: String,
    /// Whether the anchor is completely outside the viewport clipping bounds.
    pub reference_hidden: bool,
}

#[derive(Clone, Copy, Debug)]
struct Overflow {
    top: f64,
    right: f64,
    bottom: f64,
    left: f64,
}

impl Overflow {
    fn get(self, side: Side) -> f64 {
        match side {
            Side::Top => self.top,
            Side::Right => self.right,
            Side::Bottom => self.bottom,
            Side::Left => self.left,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct ShiftEnabled {
    x: bool,
    y: bool,
}

/// Matches JS `Math.round` (half toward `+Infinity`).
fn js_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

/// Rounds `value` to physical device pixels.
pub fn round_by_dpr(value: f64, dpr: f64) -> f64 {
    let dpr = if dpr.is_finite() && dpr > 0.0 {
        dpr
    } else {
        1.0
    };
    js_round(value * dpr) / dpr
}

/// Matches `@floating-ui/utils` `clamp` (`max(start, min(value, end))`), never panicking if
/// `start > end`.
fn js_clamp(start: f64, value: f64, end: f64) -> f64 {
    start.max(value.min(end))
}

fn format_px(value: f64) -> String {
    let value = if value == 0.0 { 0.0 } else { value };
    format!("{value}px")
}

fn compute_coords_from_placement(
    anchor: Rect,
    floating: Rect,
    side: Side,
    align: Align,
    rtl: bool,
) -> (f64, f64) {
    let (side_val, align_val) = if side.is_y() {
        let s = if side == Side::Top {
            anchor.y - floating.height
        } else {
            anchor.y + anchor.height
        };
        let common_align = anchor.width / 2.0 - floating.width / 2.0;
        let align_offset = match align {
            Align::Center => 0.0,
            Align::Start => -common_align * if rtl { -1.0 } else { 1.0 },
            Align::End => common_align * if rtl { -1.0 } else { 1.0 },
        };
        (
            s,
            anchor.x + anchor.width / 2.0 - floating.width / 2.0 + align_offset,
        )
    } else {
        let s = if side == Side::Left {
            anchor.x - floating.width
        } else {
            anchor.x + anchor.width
        };
        let common_align = anchor.height / 2.0 - floating.height / 2.0;
        let align_offset = match align {
            Align::Center => 0.0,
            Align::Start => -common_align,
            Align::End => common_align,
        };
        (
            s,
            anchor.y + anchor.height / 2.0 - floating.height / 2.0 + align_offset,
        )
    };
    if side.is_y() {
        (align_val, side_val)
    } else {
        (side_val, align_val)
    }
}

fn detect_overflow(rect: Rect, viewport: Rect, padding: Padding) -> Overflow {
    Overflow {
        top: viewport.y - rect.y + padding.top,
        bottom: (rect.y + rect.height) - (viewport.y + viewport.height) + padding.bottom,
        left: viewport.x - rect.x + padding.left,
        right: (rect.x + rect.width) - (viewport.x + viewport.width) + padding.right,
    }
}

fn apply_offset(
    x: f64,
    y: f64,
    side: Side,
    align: Align,
    main_axis: f64,
    alignment_axis: f64,
    rtl: bool,
) -> (f64, f64, f64, f64) {
    let main_multi = if side.is_origin() { -1.0 } else { 1.0 };
    let cross_multi = if rtl && side.is_y() { -1.0 } else { 1.0 };
    let cross_axis = match align {
        Align::Start => alignment_axis,
        Align::End => -alignment_axis,
        Align::Center => 0.0,
    };
    let (dx, dy) = if side.is_y() {
        (cross_axis * cross_multi, main_axis * main_multi)
    } else {
        (main_axis * main_multi, cross_axis * cross_multi)
    };
    (x + dx, y + dy, dx, dy)
}

fn apply_shift(
    (x, y): (f64, f64),
    side: Side,
    anchor: Rect,
    floating: Rect,
    viewport: Rect,
    options: &PositionOptions,
    offset_diff: (f64, f64),
) -> (f64, f64, ShiftEnabled) {
    let overflow = detect_overflow(
        Rect::new(x, y, floating.width, floating.height),
        viewport,
        options.collision_padding,
    );
    let (mut next_x, mut next_y) = (x, y);
    let is_y_side = side.is_y();
    // Floating UI `shift` defines mainAxis as the opposite of sideAxis, with mainAxis: true and
    // crossAxis: false in Radix Popper.
    if is_y_side {
        next_x = js_clamp(x + overflow.left, x, x - overflow.right);
    } else {
        next_y = js_clamp(y + overflow.top, y, y - overflow.bottom);
    }

    if options.sticky == Sticky::Partial {
        let is_origin_side = side.is_origin();
        if is_y_side {
            let main_min = anchor.x - floating.width;
            let main_max = anchor.x + anchor.width;
            if next_x < main_min {
                next_x = main_min;
            } else if next_x > main_max {
                next_x = main_max;
            }
            let cross_min =
                anchor.y - floating.height + if is_origin_side { offset_diff.1 } else { 0.0 };
            let cross_max =
                anchor.y + anchor.height + if is_origin_side { 0.0 } else { offset_diff.1 };
            if next_y < cross_min {
                next_y = cross_min;
            } else if next_y > cross_max {
                next_y = cross_max;
            }
        } else {
            let main_min = anchor.y - floating.height;
            let main_max = anchor.y + anchor.height;
            if next_y < main_min {
                next_y = main_min;
            } else if next_y > main_max {
                next_y = main_max;
            }
            let cross_min =
                anchor.x - floating.width + if is_origin_side { offset_diff.0 } else { 0.0 };
            let cross_max =
                anchor.x + anchor.width + if is_origin_side { 0.0 } else { offset_diff.0 };
            if next_x < cross_min {
                next_x = cross_min;
            } else if next_x > cross_max {
                next_x = cross_max;
            }
        }
    }

    let enabled = if is_y_side {
        ShiftEnabled { x: true, y: false }
    } else {
        ShiftEnabled { x: false, y: true }
    };
    (next_x, next_y, enabled)
}

fn alignment_sides(
    side: Side,
    align: Align,
    anchor: Rect,
    floating: Rect,
    rtl: bool,
) -> (Side, Side) {
    let is_y_side = side.is_y();
    let mut main_alignment_side = if is_y_side {
        let is_start = align == if rtl { Align::End } else { Align::Start };
        if is_start { Side::Right } else { Side::Left }
    } else if align == Align::Start {
        Side::Bottom
    } else {
        Side::Top
    };
    let (ref_len, float_len) = if is_y_side {
        (anchor.width, floating.width)
    } else {
        (anchor.height, floating.height)
    };
    if ref_len > float_len {
        main_alignment_side = main_alignment_side.opposite();
    }
    (main_alignment_side, main_alignment_side.opposite())
}

fn flip_candidates(side: Side, align: Align) -> Vec<(Side, Align)> {
    let initial = (side, align);
    if align == Align::Center {
        vec![initial, (side.opposite(), Align::Center)]
    } else {
        vec![
            initial,
            (side, align.opposite()),
            (side.opposite(), align),
            (side.opposite(), align.opposite()),
        ]
    }
}

fn transform_origin(side: Side, align: Align, floating: Rect) -> (String, String) {
    let no_arrow_align = match align {
        Align::Start => "0%",
        Align::Center => "50%",
        Align::End => "100%",
    };
    match side {
        Side::Bottom => (no_arrow_align.to_owned(), format_px(0.0)),
        Side::Top => (no_arrow_align.to_owned(), format_px(floating.height)),
        Side::Right => (format_px(0.0), no_arrow_align.to_owned()),
        Side::Left => (format_px(floating.width), no_arrow_align.to_owned()),
    }
}

/// Intersects a child iframe's local viewport with the visible portion of `frame_in_parent`
/// clipped by `parent_viewport`.
///
/// `frame_in_parent` and `parent_viewport` are in the parent window's viewport coordinates;
/// `child_viewport` and the returned rectangle are in the child iframe's local viewport
/// coordinates. Returns a zero-size rectangle at `(0, 0)` when the frame is completely clipped
/// out of view, and falls back to `child_viewport` if either parent rectangle has non-finite
/// values or non-positive dimensions.
pub fn intersect_iframe_viewport(
    child_viewport: Rect,
    frame_in_parent: Rect,
    parent_viewport: Rect,
) -> Rect {
    let valid = |rect: Rect| {
        rect.x.is_finite()
            && rect.y.is_finite()
            && rect.width.is_finite()
            && rect.height.is_finite()
            && rect.width > 0.0
            && rect.height > 0.0
    };
    if !valid(frame_in_parent) || !valid(parent_viewport) {
        return child_viewport;
    }

    let left = parent_viewport.x.max(frame_in_parent.x);
    let top = parent_viewport.y.max(frame_in_parent.y);
    let right =
        (parent_viewport.x + parent_viewport.width).min(frame_in_parent.x + frame_in_parent.width);
    let bottom = (parent_viewport.y + parent_viewport.height)
        .min(frame_in_parent.y + frame_in_parent.height);

    let ix0 = child_viewport.x.max(left - frame_in_parent.x);
    let iy0 = child_viewport.y.max(top - frame_in_parent.y);
    let ix1 = (child_viewport.x + child_viewport.width).min(right - frame_in_parent.x);
    let iy1 = (child_viewport.y + child_viewport.height).min(bottom - frame_in_parent.y);

    if !ix0.is_finite()
        || !iy0.is_finite()
        || !ix1.is_finite()
        || !iy1.is_finite()
        || ix1 <= ix0
        || iy1 <= iy0
    {
        return Rect::new(0.0, 0.0, 0.0, 0.0);
    }

    Rect::new(ix0, iy0, ix1 - ix0, iy1 - iy0)
}

/// Computes the final fixed-strategy placement for `floating` relative to `anchor` inside
/// `viewport`, matching Radix Popper's Floating UI middleware pipeline:
/// `offset` -> `shift` (when `avoid_collisions`) -> `flip` (resetting to re-run `offset` and
/// `shift` when switching placement) -> `size` -> `transformOrigin` -> `hide` -> DPR rounding.
pub fn compute_position(
    anchor: Rect,
    floating: Rect,
    viewport: Rect,
    dpr: f64,
    options: &PositionOptions,
) -> ComputedPosition {
    const MAX_RESET_COUNT: usize = 50;

    let candidates = flip_candidates(options.side, options.align);
    let mut placement = (options.side, options.align);
    let mut flip_index = 0usize;
    let mut flip_overflows: Vec<((Side, Align), [f64; 3])> = Vec::new();
    let mut resets = 0usize;

    let main_offset = options.side_offset + options.arrow_height;
    let mut shift_enabled: Option<ShiftEnabled> = None;

    let (x, y) = loop {
        let (side, align) = placement;
        let (base_x, base_y) =
            compute_coords_from_placement(anchor, floating, side, align, options.rtl);
        let (mut x, mut y, dx, dy) = apply_offset(
            base_x,
            base_y,
            side,
            align,
            main_offset,
            options.align_offset,
            options.rtl,
        );

        if options.avoid_collisions {
            let (sx, sy, enabled) =
                apply_shift((x, y), side, anchor, floating, viewport, options, (dx, dy));
            x = sx;
            y = sy;
            shift_enabled = Some(enabled);

            let overflow = detect_overflow(
                Rect::new(x, y, floating.width, floating.height),
                viewport,
                options.collision_padding,
            );
            let (align_a, align_b) = alignment_sides(side, align, anchor, floating, options.rtl);
            let current = [
                overflow.get(side),
                overflow.get(align_a),
                overflow.get(align_b),
            ];
            flip_overflows.push((placement, current));

            if current.iter().any(|&v| v > 0.0) && resets < MAX_RESET_COUNT {
                let next_index = flip_index + 1;
                if let Some(&next_placement) = candidates.get(next_index) {
                    flip_index = next_index;
                    placement = next_placement;
                    resets += 1;
                    continue;
                }

                // Prefer a main-axis fit. Strict comparisons keep the first placement on ties.
                let mut main_fit: Option<(_, f64)> = None;
                for &(candidate, overflow) in &flip_overflows {
                    if overflow[0] <= 0.0
                        && main_fit.is_none_or(|(_, score)| overflow[1].total_cmp(&score).is_lt())
                    {
                        main_fit = Some((candidate, overflow[1]));
                    }
                }
                let chosen = if let Some((candidate, _)) = main_fit {
                    candidate
                } else {
                    let mut best: Option<(_, f64)> = None;
                    for &(candidate, overflow) in &flip_overflows {
                        let sum: f64 = overflow.into_iter().filter(|&v| v > 0.0).sum();
                        if best.is_none_or(|(_, score)| sum.total_cmp(&score).is_lt()) {
                            best = Some((candidate, sum));
                        }
                    }
                    best.map_or(placement, |(candidate, _)| candidate)
                };
                if placement != chosen {
                    placement = chosen;
                    resets += 1;
                    continue;
                }
            }
        }
        break (x, y);
    };

    let (placed_side, placed_align) = placement;
    let overflow = detect_overflow(
        Rect::new(x, y, floating.width, floating.height),
        viewport,
        options.collision_padding,
    );
    let is_y_side = placed_side.is_y();
    let height_side = if is_y_side {
        placed_side
    } else if placed_align == Align::End {
        Side::Top
    } else {
        Side::Bottom
    };
    let width_side = if is_y_side {
        let is_left = (placed_align == Align::Start && options.rtl)
            || (placed_align == Align::End && !options.rtl);
        if is_left { Side::Left } else { Side::Right }
    } else {
        placed_side
    };
    let max_clip_height = floating.height - overflow.top - overflow.bottom;
    let max_clip_width = floating.width - overflow.left - overflow.right;
    let mut available_height = (floating.height - overflow.get(height_side)).min(max_clip_height);
    let mut available_width = (floating.width - overflow.get(width_side)).min(max_clip_width);
    if let Some(enabled) = shift_enabled {
        if enabled.x {
            available_width = max_clip_width;
        }
        if enabled.y {
            available_height = max_clip_height;
        }
    } else if placed_align == Align::Center {
        if is_y_side {
            available_width = floating.width - 2.0 * overflow.left.max(overflow.right);
        } else {
            available_height = floating.height - 2.0 * overflow.top.max(overflow.bottom);
        }
    }

    let (transform_origin_x, transform_origin_y) =
        transform_origin(placed_side, placed_align, floating);

    let ref_overflow = detect_overflow(anchor, viewport, options.collision_padding);
    let reference_hidden = (ref_overflow.top - anchor.height) >= 0.0
        || (ref_overflow.right - anchor.width) >= 0.0
        || (ref_overflow.bottom - anchor.height) >= 0.0
        || (ref_overflow.left - anchor.width) >= 0.0;

    ComputedPosition {
        x: round_by_dpr(x, dpr),
        y: round_by_dpr(y, dpr),
        side: placed_side,
        align: placed_align,
        available_width,
        available_height,
        anchor_width: anchor.width,
        anchor_height: anchor.height,
        transform_origin_x,
        transform_origin_y,
        reference_hidden,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEWPORT: Rect = Rect::new(0.0, 0.0, 1280.0, 720.0);
    const ANCHOR: Rect = Rect::new(400.0, 300.0, 100.0, 40.0);
    const FLOATING: Rect = Rect::new(0.0, 0.0, 200.0, 120.0);

    #[test]
    fn all_four_sides_and_three_alignments() {
        let cases = [
            (Side::Bottom, Align::Start, 400.0, 340.0),
            (Side::Bottom, Align::Center, 350.0, 340.0),
            (Side::Bottom, Align::End, 300.0, 340.0),
            (Side::Top, Align::Start, 400.0, 180.0),
            (Side::Top, Align::Center, 350.0, 180.0),
            (Side::Top, Align::End, 300.0, 180.0),
            (Side::Right, Align::Start, 500.0, 300.0),
            (Side::Right, Align::Center, 500.0, 260.0),
            (Side::Right, Align::End, 500.0, 220.0),
            (Side::Left, Align::Start, 200.0, 300.0),
            (Side::Left, Align::Center, 200.0, 260.0),
            (Side::Left, Align::End, 200.0, 220.0),
        ];
        for (side, align, ex, ey) in cases {
            let pos = compute_position(
                ANCHOR,
                FLOATING,
                VIEWPORT,
                1.0,
                &PositionOptions {
                    side,
                    align,
                    ..Default::default()
                },
            );
            assert_eq!((pos.side, pos.align), (side, align));
            assert_eq!((pos.x, pos.y), (ex, ey), "{side:?} {align:?}");
            assert_eq!(pos.anchor_width, 100.0);
            assert_eq!(pos.anchor_height, 40.0);
            assert!(!pos.reference_hidden);
        }
    }

    #[test]
    fn side_and_align_offsets_follow_floating_ui_signs() {
        let bottom_start = compute_position(
            ANCHOR,
            FLOATING,
            VIEWPORT,
            1.0,
            &PositionOptions {
                side: Side::Bottom,
                align: Align::Start,
                side_offset: 6.0,
                align_offset: 10.0,
                ..Default::default()
            },
        );
        assert_eq!((bottom_start.x, bottom_start.y), (410.0, 346.0));

        let bottom_end = compute_position(
            ANCHOR,
            FLOATING,
            VIEWPORT,
            1.0,
            &PositionOptions {
                side: Side::Bottom,
                align: Align::End,
                side_offset: 6.0,
                align_offset: 10.0,
                ..Default::default()
            },
        );
        assert_eq!((bottom_end.x, bottom_end.y), (290.0, 346.0));

        let top_start = compute_position(
            ANCHOR,
            FLOATING,
            VIEWPORT,
            1.0,
            &PositionOptions {
                side: Side::Top,
                align: Align::Start,
                side_offset: 8.0,
                align_offset: 5.0,
                arrow_height: 4.0,
                ..Default::default()
            },
        );
        assert_eq!((top_start.x, top_start.y), (405.0, 168.0));

        let right_center = compute_position(
            ANCHOR,
            FLOATING,
            VIEWPORT,
            1.0,
            &PositionOptions {
                side: Side::Right,
                align: Align::Center,
                side_offset: 6.0,
                align_offset: 15.0,
                ..Default::default()
            },
        );
        assert_eq!((right_center.x, right_center.y), (506.0, 260.0));
    }

    #[test]
    fn flips_when_bottom_or_right_overflows() {
        let near_bottom = Rect::new(200.0, 650.0, 100.0, 40.0);
        let pos = compute_position(
            near_bottom,
            FLOATING,
            VIEWPORT,
            1.0,
            &PositionOptions {
                side: Side::Bottom,
                align: Align::Start,
                side_offset: 6.0,
                ..Default::default()
            },
        );
        assert_eq!((pos.side, pos.align), (Side::Top, Align::Start));
        assert_eq!((pos.x, pos.y), (200.0, 524.0));
        assert_eq!(pos.transform_origin_x, "0%");
        assert_eq!(pos.transform_origin_y, "120px");

        let near_right = Rect::new(1150.0, 300.0, 100.0, 40.0);
        let pos = compute_position(
            near_right,
            FLOATING,
            VIEWPORT,
            1.0,
            &PositionOptions {
                side: Side::Right,
                align: Align::Center,
                side_offset: 6.0,
                ..Default::default()
            },
        );
        assert_eq!((pos.side, pos.align), (Side::Left, Align::Center));
        assert_eq!((pos.x, pos.y), (944.0, 260.0));
        assert_eq!(pos.transform_origin_x, "200px");
        assert_eq!(pos.transform_origin_y, "50%");
    }

    #[test]
    fn shifts_with_partial_vs_always_sticky() {
        // Anchor is completely past the left edge (`anchor.right == -60`) so Always clamps
        // floating inside the viewport (`x = 0`), while Partial stops at `anchor.right = -60`.
        let off_left = Rect::new(-160.0, 200.0, 100.0, 40.0);
        let partial = compute_position(
            off_left,
            FLOATING,
            VIEWPORT,
            1.0,
            &PositionOptions {
                side: Side::Bottom,
                align: Align::Start,
                sticky: Sticky::Partial,
                ..Default::default()
            },
        );
        assert_eq!(partial.x, -60.0);
        assert_eq!(partial.y, 240.0);

        let always = compute_position(
            off_left,
            FLOATING,
            VIEWPORT,
            1.0,
            &PositionOptions {
                side: Side::Bottom,
                align: Align::Start,
                sticky: Sticky::Always,
                ..Default::default()
            },
        );
        assert_eq!(always.x, 0.0);
        assert_eq!(always.y, 240.0);
    }

    #[test]
    fn collision_padding_and_available_dimensions() {
        let padding = Padding::all(12.0);
        let pos = compute_position(
            Rect::new(10.0, 100.0, 80.0, 36.0),
            Rect::new(0.0, 0.0, 260.0, 180.0),
            VIEWPORT,
            1.0,
            &PositionOptions {
                side: Side::Bottom,
                align: Align::Start,
                side_offset: 6.0,
                collision_padding: padding,
                ..Default::default()
            },
        );
        assert_eq!(pos.x, 12.0);
        assert_eq!(pos.y, 142.0);
        assert_eq!(pos.available_width, 1280.0 - 24.0);
        assert_eq!(pos.available_height, 720.0 - 12.0 - 142.0);

        let near_bottom = compute_position(
            Rect::new(100.0, 500.0, 80.0, 36.0),
            Rect::new(0.0, 0.0, 200.0, 200.0),
            VIEWPORT,
            1.0,
            &PositionOptions {
                side: Side::Bottom,
                align: Align::Start,
                side_offset: 6.0,
                collision_padding: padding,
                ..Default::default()
            },
        );
        assert_eq!(near_bottom.side, Side::Top);
        assert_eq!(near_bottom.y, 294.0);
        assert_eq!(near_bottom.available_height, 494.0 - 12.0);
    }

    #[test]
    fn avoid_collisions_false_keeps_desired_placement() {
        let near_bottom = Rect::new(1200.0, 700.0, 80.0, 40.0);
        let pos = compute_position(
            near_bottom,
            FLOATING,
            VIEWPORT,
            1.0,
            &PositionOptions {
                side: Side::Bottom,
                align: Align::Start,
                side_offset: 6.0,
                avoid_collisions: false,
                ..Default::default()
            },
        );
        assert_eq!((pos.side, pos.align), (Side::Bottom, Align::Start));
        assert_eq!((pos.x, pos.y), (1200.0, 746.0));
    }

    #[test]
    fn transform_origin_matches_radix_for_all_sides() {
        for (side, align, ox, oy) in [
            (Side::Bottom, Align::Start, "0%", "0px"),
            (Side::Bottom, Align::Center, "50%", "0px"),
            (Side::Bottom, Align::End, "100%", "0px"),
            (Side::Top, Align::Start, "0%", "120px"),
            (Side::Top, Align::Center, "50%", "120px"),
            (Side::Top, Align::End, "100%", "120px"),
            (Side::Right, Align::Start, "0px", "0%"),
            (Side::Right, Align::Center, "0px", "50%"),
            (Side::Right, Align::End, "0px", "100%"),
            (Side::Left, Align::Start, "200px", "0%"),
            (Side::Left, Align::Center, "200px", "50%"),
            (Side::Left, Align::End, "200px", "100%"),
        ] {
            let pos = compute_position(
                ANCHOR,
                FLOATING,
                VIEWPORT,
                1.0,
                &PositionOptions {
                    side,
                    align,
                    ..Default::default()
                },
            );
            assert_eq!(pos.transform_origin_x, ox, "{side:?} {align:?}");
            assert_eq!(pos.transform_origin_y, oy, "{side:?} {align:?}");
        }
    }

    #[test]
    fn dpr_rounding_snaps_to_device_pixels() {
        assert_eq!(round_by_dpr(10.3, 1.0), 10.0);
        assert_eq!(round_by_dpr(10.6, 1.0), 11.0);
        assert_eq!(round_by_dpr(10.3, 2.0), 10.5);
        assert_eq!(round_by_dpr(10.74, 2.0), 10.5);
        assert_eq!(round_by_dpr(10.76, 2.0), 11.0);
        assert_eq!(round_by_dpr(10.33, 0.0), 10.0);

        let anchor = Rect::new(100.2, 200.3, 50.0, 30.0);
        let pos = compute_position(
            anchor,
            FLOATING,
            VIEWPORT,
            2.0,
            &PositionOptions {
                side: Side::Bottom,
                align: Align::Start,
                side_offset: 6.0,
                ..Default::default()
            },
        );
        assert_eq!(pos.x, 100.0);
        assert_eq!(pos.y, 236.5);
    }

    #[test]
    fn reference_hidden_when_anchor_outside_viewport() {
        let offscreen = Rect::new(200.0, 800.0, 100.0, 40.0);
        let pos = compute_position(
            offscreen,
            FLOATING,
            VIEWPORT,
            1.0,
            &PositionOptions::default(),
        );
        assert!(pos.reference_hidden);

        let partial = Rect::new(200.0, 700.0, 100.0, 40.0);
        let pos = compute_position(
            partial,
            FLOATING,
            VIEWPORT,
            1.0,
            &PositionOptions::default(),
        );
        assert!(!pos.reference_hidden);
    }

    #[test]
    fn narrow_viewport_never_panics_when_floating_wider_than_viewport() {
        let narrow = Rect::new(0.0, 0.0, 100.0, 400.0);
        let anchor = Rect::new(20.0, 50.0, 60.0, 30.0);
        let pos = compute_position(
            anchor,
            Rect::new(0.0, 0.0, 200.0, 120.0),
            narrow,
            1.0,
            &PositionOptions {
                side: Side::Bottom,
                align: Align::Start,
                collision_padding: Padding::all(12.0),
                ..Default::default()
            },
        );
        assert!(pos.x.is_finite() && pos.y.is_finite());
        assert_eq!(pos.available_width, 76.0);
    }

    #[test]
    fn iframe_viewport_fully_visible_keeps_child_bounds() {
        let child = Rect::new(0.0, 0.0, 324.0, 360.0);
        let frame = Rect::new(33.0, 120.0, 324.0, 360.0);
        let parent = Rect::new(0.0, 0.0, 390.0, 844.0);
        assert_eq!(intersect_iframe_viewport(child, frame, parent), child);
    }

    #[test]
    fn iframe_viewport_bottom_clipped_flips_to_top() {
        let child = Rect::new(0.0, 0.0, 324.0, 360.0);
        let frame = Rect::new(33.0, 504.0, 324.0, 360.0);
        let parent = Rect::new(0.0, 0.0, 390.0, 844.0);
        let visible = intersect_iframe_viewport(child, frame, parent);
        assert_eq!(visible, Rect::new(0.0, 0.0, 324.0, 340.0));

        // Plenty of room above inside the visible slice, very little below.
        let trigger = Rect::new(16.0, 270.0, 292.0, 40.0);
        let floating = Rect::new(0.0, 0.0, 292.0, 240.0);
        let pos = compute_position(
            trigger,
            floating,
            visible,
            1.0,
            &PositionOptions {
                side: Side::Bottom,
                align: Align::Start,
                side_offset: 6.0,
                collision_padding: Padding::all(12.0),
                ..Default::default()
            },
        );
        assert_eq!(pos.side, Side::Top);
        assert_eq!(pos.y, 24.0);
        assert_eq!(pos.available_height, 252.0);
    }

    #[test]
    fn iframe_viewport_top_clipped_stays_bottom_and_bounds_available_height() {
        let child = Rect::new(0.0, 0.0, 324.0, 360.0);
        let frame = Rect::new(33.0, -120.0, 324.0, 360.0);
        let parent = Rect::new(0.0, 0.0, 390.0, 844.0);
        let visible = intersect_iframe_viewport(child, frame, parent);
        assert_eq!(visible, Rect::new(0.0, 120.0, 324.0, 240.0));

        let trigger = Rect::new(16.0, 150.0, 292.0, 40.0);
        let floating = Rect::new(0.0, 0.0, 292.0, 240.0);
        let pos = compute_position(
            trigger,
            floating,
            visible,
            1.0,
            &PositionOptions {
                side: Side::Bottom,
                align: Align::Start,
                side_offset: 6.0,
                collision_padding: Padding::all(12.0),
                ..Default::default()
            },
        );
        assert_eq!(pos.side, Side::Bottom);
        assert_eq!(pos.y, 196.0);
        assert_eq!(pos.available_height, 152.0);
        assert!(!pos.reference_hidden);
    }

    #[test]
    fn iframe_viewport_horizontally_clipped() {
        let child = Rect::new(0.0, 0.0, 400.0, 300.0);
        let frame = Rect::new(-50.0, 100.0, 400.0, 300.0);
        let parent = Rect::new(0.0, 0.0, 320.0, 844.0);
        assert_eq!(
            intersect_iframe_viewport(child, frame, parent),
            Rect::new(50.0, 0.0, 320.0, 300.0)
        );
    }

    #[test]
    fn iframe_viewport_disjoint_returns_zero_rect_and_hides_reference() {
        let child = Rect::new(0.0, 0.0, 324.0, 360.0);
        let frame = Rect::new(33.0, 900.0, 324.0, 360.0);
        let parent = Rect::new(0.0, 0.0, 390.0, 844.0);
        let visible = intersect_iframe_viewport(child, frame, parent);
        assert_eq!(visible, Rect::new(0.0, 0.0, 0.0, 0.0));

        let pos = compute_position(
            Rect::new(16.0, 37.0, 292.0, 40.0),
            Rect::new(0.0, 0.0, 292.0, 240.0),
            visible,
            1.0,
            &PositionOptions {
                side: Side::Bottom,
                align: Align::Start,
                side_offset: 6.0,
                collision_padding: Padding::all(12.0),
                ..Default::default()
            },
        );
        assert!(pos.x.is_finite() && pos.y.is_finite());
        assert!(pos.reference_hidden);
    }

    #[test]
    fn iframe_viewport_nested_folds_outermost_to_innermost() {
        let grandparent = Rect::new(0.0, 0.0, 1000.0, 600.0);
        let outer_vp = Rect::new(0.0, 0.0, 500.0, 400.0);
        let outer_in_grandparent = Rect::new(100.0, 400.0, 500.0, 400.0);
        let inner_vp = Rect::new(0.0, 0.0, 300.0, 250.0);
        let inner_in_outer = Rect::new(20.0, 100.0, 300.0, 250.0);

        let visible_outer = intersect_iframe_viewport(outer_vp, outer_in_grandparent, grandparent);
        assert_eq!(visible_outer, Rect::new(0.0, 0.0, 500.0, 200.0));

        let visible_inner = intersect_iframe_viewport(inner_vp, inner_in_outer, visible_outer);
        assert_eq!(visible_inner, Rect::new(0.0, 0.0, 300.0, 100.0));
    }

    #[test]
    fn iframe_viewport_invalid_parent_falls_back_to_child() {
        let child = Rect::new(0.0, 0.0, 324.0, 360.0);
        let valid = Rect::new(0.0, 0.0, 390.0, 844.0);
        for invalid in [
            Rect::new(0.0, 0.0, 0.0, 360.0),
            Rect::new(0.0, 0.0, 324.0, -10.0),
            Rect::new(f64::NAN, 0.0, 324.0, 360.0),
            Rect::new(0.0, f64::INFINITY, 324.0, 360.0),
        ] {
            assert_eq!(intersect_iframe_viewport(child, invalid, valid), child);
            assert_eq!(intersect_iframe_viewport(child, valid, invalid), child);
        }
    }

    #[test]
    fn iframe_viewport_select_mobile_bounds_weekly_inside_host() {
        let floating = Rect::new(0.0, 0.0, 278.0, 240.0);
        let opts = PositionOptions {
            side: Side::Bottom,
            align: Align::Start,
            side_offset: 6.0,
            collision_padding: Padding::all(12.0),
            ..Default::default()
        };
        for (parent_w, frame_x, frame_y, frame_w) in
            [(390.0, 21.0, 564.0, 348.0), (320.0, 21.0, 586.0, 278.0)]
        {
            let parent = Rect::new(0.0, 0.0, parent_w, 844.0);
            let child = Rect::new(0.0, 0.0, frame_w, 360.0);
            let frame = Rect::new(frame_x, frame_y, frame_w, 360.0);
            let visible = intersect_iframe_viewport(child, frame, parent);
            let trigger = Rect::new(8.0, 37.0, frame_w - 16.0, 40.0);
            let pos = compute_position(trigger, floating, visible, 1.0, &opts);
            assert_eq!(pos.side, Side::Bottom);
            assert_eq!(pos.y, 83.0);
            assert!(
                pos.y + pos.available_height <= visible.y + visible.height - 12.0 + 1e-6,
                "parent_w={parent_w}"
            );
            // Top pad (8) + label/gap (~34) + Daily (44) + Weekly (44) + bottom pad (8).
            assert!(pos.available_height >= 138.0, "parent_w={parent_w}");
            assert!(frame_y + pos.y + 130.0 <= 844.0, "parent_w={parent_w}");
        }
    }
}
