//! Adjusts one or more numeric values by moving labeled thumbs along a track.
//!
//! Uses the shared resettable state hook with a custom track instead of wrapping
//! `dioxus_primitives::slider`, because the primitive emits a `<div role="group">` with
//! `<button>` thumbs limited to 1–2 values and omits Radix's `<span>` DOM structure,
//! `minStepsBetweenThumbs`, RTL/inversion math, `Home`/`End`/`PageUp`/`PageDown` navigation,
//! thumb edge-offset transforms, and hidden `<input>` form controls.

use crate::{
    Controlled,
    attributes::merge,
    controlled::use_controlled_resettable,
    motion::{
        BROWSER,
        animation::Transition,
        browser::{
            dom::{self, ElementExt, Resizes},
            lane::LiveLane,
        },
        choreography::spring::RESPONSIVE,
        shapes::push_short,
        use_behaviour, use_choreography, use_motion_visibility,
    },
    ui::{
        Direction,
        event_helpers::{is_key_default_prevented, is_pointer_default_prevented},
        progress::organic_line_path,
        resolve_direction, use_direction,
    },
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::dioxus_attributes::attributes;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use wasm_bindgen::JsCast;
use web_sys::{FocusOptions, HtmlElement};

/// Fill colour variant of a [`Slider`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SliderVariant {
    /// Standard pink filled rail with ink thumb (pink in dark mode).
    #[default]
    Default,
    /// Explicit pink filled rail.
    Pink,
}

impl SliderVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "v-slider",
            Self::Pink => "v-slider -pink",
        }
    }
}

/// Visual geometry of a [`Slider`] track.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SliderAppearance {
    /// Filled organic pill contour that flexes with travel speed.
    #[default]
    Organic,
    /// Thin organic stroke track.
    Line,
    /// Dashed organic stroke track.
    Segmented,
    /// Elastic strand whose waist narrows as the selected span stretches.
    Rubber,
}

impl SliderAppearance {
    fn name(self) -> &'static str {
        match self {
            Self::Organic => "organic",
            Self::Line => "line",
            Self::Segmented => "segmented",
            Self::Rubber => "rubber",
        }
    }
}

/// Axis along which a [`Slider`] moves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SliderOrientation {
    /// Left-to-right (or right-to-left in RTL) horizontal track.
    #[default]
    Horizontal,
    /// Bottom-to-top (or top-to-bottom when inverted) vertical track.
    Vertical,
}

impl SliderOrientation {
    fn name(self) -> &'static str {
        match self {
            Self::Horizontal => "horizontal",
            Self::Vertical => "vertical",
        }
    }
}

/// Inclusive bounds and step size for a [`Slider`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderRange {
    min: f64,
    max: f64,
    step: f64,
}

impl SliderRange {
    /// Orders the endpoints, replacing non-finite bounds with 0 and 100 respectively.
    #[must_use]
    pub fn new(min: f64, max: f64) -> Self {
        let (min, max) = normalize_bounds(min, max);
        Self {
            min,
            max,
            step: 1.0,
        }
    }

    /// Sets the increment. A non-positive or non-finite step falls back to 1.
    #[must_use]
    pub fn with_step(self, step: f64) -> Self {
        let step = if step.is_finite() && step > 0.0 {
            step
        } else {
            1.0
        };
        Self { step, ..self }
    }

    /// Lowest selectable value.
    #[must_use]
    pub const fn min(self) -> f64 {
        self.min
    }

    /// Highest selectable value.
    #[must_use]
    pub const fn max(self) -> f64 {
        self.max
    }

    /// Increment relative to the lower bound.
    #[must_use]
    pub const fn step(self) -> f64 {
        self.step
    }
}

impl Default for SliderRange {
    fn default() -> Self {
        Self::new(0.0, 100.0)
    }
}

impl From<std::ops::RangeInclusive<f64>> for SliderRange {
    fn from(bounds: std::ops::RangeInclusive<f64>) -> Self {
        let (min, max) = bounds.into_inner();
        Self::new(min, max)
    }
}

/// Accessible label source for each thumb of a [`Slider`].
#[derive(Clone, PartialEq)]
pub enum SliderThumbLabel {
    /// Shared label text applied to every thumb.
    Text(String),
    /// Per-thumb label callback receiving the zero-based thumb index.
    ByIndex(Callback<usize, String>),
}

impl SliderThumbLabel {
    /// Shared text label for all thumbs.
    pub fn text(label: impl Into<String>) -> Self {
        Self::Text(label.into())
    }

    /// Callback producing a label for each thumb index.
    pub fn by_index(callback: impl FnMut(usize) -> String + 'static) -> Self {
        Self::ByIndex(Callback::new(callback))
    }

    fn resolve(&self, index: usize) -> String {
        match self {
            Self::Text(s) => s.clone(),
            Self::ByIndex(cb) => cb.call(index),
        }
    }
}

impl From<&str> for SliderThumbLabel {
    fn from(value: &str) -> Self {
        Self::Text(value.to_string())
    }
}

impl From<String> for SliderThumbLabel {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<Callback<usize, String>> for SliderThumbLabel {
    fn from(value: Callback<usize, String>) -> Self {
        Self::ByIndex(value)
    }
}

/// Ratios of the available rail height for the `rubber` slider strand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SliderRubberProfile {
    /// Ratio at the narrowed waist between attachments.
    pub center: f64,
    /// Ratio at the rounded attachment ends.
    pub attachment: f64,
}

fn normalize_bounds(min: f64, max: f64) -> (f64, f64) {
    let lo = if min.is_finite() { min } else { 0.0 };
    let hi = if max.is_finite() { max } else { 100.0 };
    if lo > hi { (hi, lo) } else { (lo, hi) }
}

fn clamp_finite(value: f64, min: f64, max: f64) -> f64 {
    let (min, max) = normalize_bounds(min, max);
    if value.is_finite() {
        value.clamp(min, max)
    } else {
        min
    }
}

fn fmt_num(value: f64) -> String {
    let mut out = String::new();
    push_short(&mut out, value);
    if out == "-0" {
        out.clear();
        out.push('0');
    }
    out
}

/// Ratios of the available rail height; value extent, not speed, stretches the gum.
pub(crate) fn slider_rubber_profile(extent: f64) -> SliderRubberProfile {
    let stretch = clamp_finite(extent, 0.0, 1.0);
    SliderRubberProfile {
        center: 0.08 + 0.7 * (1.0 - stretch).powi(2),
        attachment: 0.82,
    }
}

/// Elastic filled strand SVG path for the `rubber` slider appearance.
pub(crate) fn slider_rubber_path(width: f64, height: f64, extent: f64, velocity: f64) -> String {
    let w = if width.is_finite() {
        width.max(0.0)
    } else {
        0.0
    };
    let h = if height.is_finite() {
        height.max(0.0)
    } else {
        0.0
    };
    if w == 0.0 || h == 0.0 {
        return "M0 0Z".to_string();
    }
    let profile = slider_rubber_profile(extent);
    let r = (h * profile.attachment / 2.0).min(w / 2.0);
    let waist = (h * profile.center / 2.0).min(r);
    let cy = h / 2.0;
    let middle = w / 2.0;
    let bend = clamp_finite(velocity, -1.0, 1.0) * waist * 0.18;
    let k = 0.552_284_75;
    let shoulder = (w * 0.22).min(r * 2.5);
    let top = cy - waist + bend;
    let bottom = cy + waist + bend;
    format!(
        "M{} {}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} 0 {} 0 {}C0 {} {} {} {} {}Z",
        fmt_num(r),
        fmt_num(cy - r),
        fmt_num(r + shoulder),
        fmt_num(cy - r),
        fmt_num(middle - shoulder / 2.0),
        fmt_num(top),
        fmt_num(middle),
        fmt_num(top),
        fmt_num(middle + shoulder / 2.0),
        fmt_num(top),
        fmt_num(w - r - shoulder),
        fmt_num(cy - r),
        fmt_num(w - r),
        fmt_num(cy - r),
        fmt_num(w - r + r * k),
        fmt_num(cy - r),
        fmt_num(w),
        fmt_num(cy - r * k),
        fmt_num(w),
        fmt_num(cy),
        fmt_num(w),
        fmt_num(cy + r * k),
        fmt_num(w - r + r * k),
        fmt_num(cy + r),
        fmt_num(w - r),
        fmt_num(cy + r),
        fmt_num(w - r - shoulder),
        fmt_num(cy + r),
        fmt_num(middle + shoulder / 2.0),
        fmt_num(bottom),
        fmt_num(middle),
        fmt_num(bottom),
        fmt_num(middle - shoulder / 2.0),
        fmt_num(bottom),
        fmt_num(r + shoulder),
        fmt_num(cy + r),
        fmt_num(r),
        fmt_num(cy + r),
        fmt_num(r - r * k),
        fmt_num(cy + r),
        fmt_num(cy + r * k),
        fmt_num(cy),
        fmt_num(cy - r * k),
        fmt_num(r - r * k),
        fmt_num(cy - r),
        fmt_num(r),
        fmt_num(cy - r),
    )
}

/// Signed screen-space velocity accounting for orientation, reading direction, and inversion.
pub(crate) fn slider_screen_velocity(
    velocity: f64,
    orientation: SliderOrientation,
    dir: Direction,
    inverted: bool,
) -> f64 {
    let axis = match orientation {
        SliderOrientation::Vertical => -1.0,
        SliderOrientation::Horizontal => match dir {
            Direction::Rtl => -1.0,
            Direction::Ltr => 1.0,
        },
    };
    clamp_finite(velocity, -1.0, 1.0) * axis * if inverted { -1.0 } else { 1.0 }
}

/// Thumb contour in a `24 × 24` viewBox stretching only along the signed travel axis.
pub(crate) fn slider_thumb_path(orientation: SliderOrientation, velocity: f64) -> String {
    let motion = clamp_finite(velocity, -1.0, 1.0);
    let travel = motion.abs();
    let along = 9.5 + travel * 2.3;
    let across = 9.5 - travel * 0.85;
    let is_h = orientation == SliderOrientation::Horizontal;
    let cx = 12.0 + if is_h { motion * 0.65 } else { 0.0 };
    let cy = 12.0 + if is_h { 0.0 } else { motion * 0.65 };
    let rx = if is_h { along } else { across };
    let ry = if is_h { across } else { along };
    let k = 0.552_284_75;
    format!(
        "M{} {}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} {} {} {} {}Z",
        fmt_num(cx + rx),
        fmt_num(cy),
        fmt_num(cx + rx),
        fmt_num(cy + ry * k),
        fmt_num(cx + rx * k),
        fmt_num(cy + ry),
        fmt_num(cx),
        fmt_num(cy + ry),
        fmt_num(cx - rx * k),
        fmt_num(cy + ry),
        fmt_num(cx - rx),
        fmt_num(cy + ry * k),
        fmt_num(cx - rx),
        fmt_num(cy),
        fmt_num(cx - rx),
        fmt_num(cy - ry * k),
        fmt_num(cx - rx * k),
        fmt_num(cy - ry),
        fmt_num(cx),
        fmt_num(cy - ry),
        fmt_num(cx + rx * k),
        fmt_num(cy - ry),
        fmt_num(cx + rx),
        fmt_num(cy - ry * k),
        fmt_num(cx + rx),
        fmt_num(cy),
    )
}

/// Filled organic capsule contour that stays quiet at rest and bends during value travel.
pub(crate) fn slider_rail_path(width: f64, height: f64, velocity: f64) -> String {
    let w = if width.is_finite() {
        width.max(0.0)
    } else {
        0.0
    };
    let h = if height.is_finite() {
        height.max(0.0)
    } else {
        0.0
    };
    if w == 0.0 || h == 0.0 {
        return "M0 0Z".to_string();
    }
    let direction = clamp_finite(velocity, -1.0, 1.0);
    let r = (h * 0.39).min(w / 2.0);
    let cy = h / 2.0;
    let bend = direction * h * 0.12;
    let tail = (w * 0.18).min(h * 2.4);
    let k = 0.552_284_75;
    format!(
        "M{} {}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} {} {} {} {}C{} {} 0 {} 0 {}C0 {} {} {} {} {}Z",
        fmt_num(r),
        fmt_num(cy - r),
        fmt_num(w * 0.3),
        fmt_num(cy - r + bend),
        fmt_num(w - tail),
        fmt_num(cy - r - bend),
        fmt_num(w - r),
        fmt_num(cy - r),
        fmt_num(w - r + r * k),
        fmt_num(cy - r),
        fmt_num(w),
        fmt_num(cy - r + r * k),
        fmt_num(w),
        fmt_num(cy),
        fmt_num(w),
        fmt_num(cy + r - r * k),
        fmt_num(w - r + r * k),
        fmt_num(cy + r),
        fmt_num(w - r),
        fmt_num(cy + r),
        fmt_num(w - tail),
        fmt_num(cy + r + bend),
        fmt_num(w * 0.3),
        fmt_num(cy + r - bend),
        fmt_num(r),
        fmt_num(cy + r),
        fmt_num(r - r * k),
        fmt_num(cy + r),
        fmt_num(cy + r - r * k),
        fmt_num(cy),
        fmt_num(cy - r + r * k),
        fmt_num(r - r * k),
        fmt_num(cy - r),
        fmt_num(r),
        fmt_num(cy - r),
    )
}

fn get_decimal_count(value: f64) -> usize {
    if !value.is_finite() {
        return 0;
    }
    let s = format!("{value}");
    if let Some((coeff, exp)) = s.split_once('e').or_else(|| s.split_once('E')) {
        let dec_len = coeff.split_once('.').map_or(0, |(_, d)| d.len());
        let exp_num = exp.parse::<isize>().unwrap_or(0);
        return (dec_len as isize - exp_num).max(0) as usize;
    }
    s.split_once('.').map_or(0, |(_, d)| d.len())
}

fn step_decimal_count(min: f64, step: f64) -> usize {
    get_decimal_count(min).max(get_decimal_count(step))
}

fn round_value(value: f64, decimal_count: usize) -> f64 {
    if decimal_count > 100 {
        return value;
    }
    let rounder = 10f64.powi(decimal_count as i32);
    let scaled = value * rounder;
    if scaled.is_finite() {
        scaled.round() / rounder
    } else {
        value
    }
}

fn snap_value_to_step(raw_value: f64, min: f64, max: f64, step: f64) -> f64 {
    let steps = ((raw_value - min) / step).round();
    let snapped = steps * step + min;
    let value = if snapped.is_finite() {
        round_value(snapped, step_decimal_count(min, step))
    } else {
        raw_value
    };
    clamp_finite(value, min, max)
}

fn linear_scale(input: (f64, f64), output: (f64, f64), value: f64) -> f64 {
    if input.0 == input.1 || output.0 == output.1 {
        return output.0;
    }
    let ratio = (output.1 - output.0) / (input.1 - input.0);
    output.0 + ratio * (value - input.0)
}

fn convert_value_to_percentage(value: f64, min: f64, max: f64) -> f64 {
    let max_steps = max - min;
    if !max_steps.is_finite() || max_steps == 0.0 {
        return 0.0;
    }
    let percent_per_step = 100.0 / max_steps;
    let percentage = percent_per_step * (value - min);
    clamp_finite(percentage, 0.0, 100.0)
}

fn get_next_sorted_values(prev: &[f64], next_value: f64, at_index: usize) -> Vec<f64> {
    let mut next = prev.to_vec();
    if let Some(slot) = next.get_mut(at_index) {
        *slot = next_value;
    }
    next.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    next
}

fn get_closest_value_index(values: &[f64], next_value: f64) -> usize {
    if values.len() <= 1 {
        return 0;
    }
    let mut best_index = 0;
    let mut best_distance = (values[0] - next_value).abs();
    for (i, &val) in values.iter().enumerate().skip(1) {
        let d = (val - next_value).abs();
        if d < best_distance {
            best_distance = d;
            best_index = i;
        }
    }
    best_index
}

fn get_thumb_in_bounds_offset(width: f64, left: f64, direction: f64) -> f64 {
    let half_width = width / 2.0;
    let offset = linear_scale((0.0, 50.0), (0.0, half_width), left);
    (half_width - offset * direction) * direction
}

fn has_min_steps_between_values(values: &[f64], min_steps_between_values: f64) -> bool {
    if min_steps_between_values > 0.0 && values.len() > 1 {
        let mut actual_min = f64::INFINITY;
        for pair in values.windows(2) {
            actual_min = actual_min.min(pair[1] - pair[0]);
        }
        return actual_min >= min_steps_between_values;
    }
    true
}

fn get_next_step_value(value: f64, min: f64, step: f64, direction: f64, multiplier: f64) -> f64 {
    let decimal_count = step_decimal_count(min, step);
    let steps_from_min = (value - min) / step;
    if !steps_from_min.is_finite() {
        return value;
    }
    let nearest_steps = steps_from_min.round();
    let is_aligned =
        round_value(nearest_steps * step + min, decimal_count) == round_value(value, decimal_count);
    let next_steps = if is_aligned {
        nearest_steps + multiplier * direction
    } else if direction > 0.0 {
        steps_from_min.ceil()
    } else {
        steps_from_min.floor()
    };
    let next = next_steps * step + min;
    if next.is_finite() {
        round_value(next, decimal_count)
    } else {
        value
    }
}

fn compute_selected_span(values: &[f64], min: f64, max: f64) -> f64 {
    if max > min && !values.is_empty() {
        let lo = if values.len() > 1 {
            values.iter().copied().fold(f64::INFINITY, f64::min)
        } else {
            min
        };
        let hi = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        (hi - lo) / (max - min)
    } else {
        0.0
    }
}

fn is_back_key(key: &Key, horizontal: bool, start_from_default: bool) -> bool {
    match (horizontal, start_from_default) {
        // from-left or from-bottom
        (true, true) | (false, true) => matches!(
            key,
            Key::Home | Key::PageDown | Key::ArrowDown | Key::ArrowLeft
        ),
        // from-right
        (true, false) => matches!(
            key,
            Key::Home | Key::PageDown | Key::ArrowDown | Key::ArrowRight
        ),
        // from-top
        (false, false) => matches!(
            key,
            Key::Home | Key::PageDown | Key::ArrowUp | Key::ArrowLeft
        ),
    }
}

fn attr_text(attrs: &[Attribute], name: &str) -> Option<String> {
    attrs.iter().rev().find_map(|a| {
        if a.name != name {
            return None;
        }
        match &a.value {
            AttributeValue::Text(t) => Some(t.clone()),
            AttributeValue::Bool(b) => Some(b.to_string()),
            _ => None,
        }
    })
}

fn rail_path_for(
    appearance: SliderAppearance,
    length: f64,
    thickness: f64,
    extent: f64,
    energy: f64,
    filled: bool,
) -> String {
    match appearance {
        SliderAppearance::Rubber => {
            if filled {
                slider_rubber_path(length, thickness, extent, energy)
            } else {
                slider_rail_path(length, thickness.min(4.0), 0.0)
            }
        }
        SliderAppearance::Organic => {
            slider_rail_path(length, thickness, if filled { energy } else { 0.0 })
        }
        SliderAppearance::Line | SliderAppearance::Segmented => {
            organic_line_path(length, thickness, 1.0, if filled { energy } else { 0.0 })
        }
    }
}

fn format_num(value: f64) -> String {
    if value == 0.0 {
        "0".to_string()
    } else {
        format!("{value}")
    }
}

#[derive(Clone, Copy)]
struct RailConfig {
    appearance: SliderAppearance,
    vertical: bool,
    filled: bool,
}

struct RailNode {
    svg: web_sys::Element,
    path: Option<web_sys::Element>,
    width: Cell<f64>,
    height: Cell<f64>,
    config: Cell<RailConfig>,
}

impl RailNode {
    fn paint(&self, extent: f64, energy: f64) {
        let w = self.width.get();
        let h = self.height.get();
        let cfg = self.config.get();
        self.svg.attr("viewBox", &format!("0 0 {w} {h}"));
        if let Some(path) = &self.path {
            let (length, thickness) = if cfg.vertical { (h, w) } else { (w, h) };
            let d = rail_path_for(
                cfg.appearance,
                length,
                thickness,
                extent,
                energy,
                cfg.filled,
            );
            path.attr("d", &d);
            if cfg.vertical {
                path.attr("transform", "matrix(0 1 1 0 0 0)");
            } else {
                let _ = path.remove_attribute("transform");
            }
        }
    }
}

struct SliderPaintState {
    track_rail: RefCell<Option<Rc<RailNode>>>,
    range_rail: RefCell<Option<Rc<RailNode>>>,
    thumb_paths: RefCell<Vec<Option<web_sys::Element>>>,
    extent: Cell<f64>,
    energy: Cell<f64>,
    moving_index: Cell<usize>,
    orientation: Cell<SliderOrientation>,
}

impl SliderPaintState {
    fn paint_rails(&self) {
        let extent = self.extent.get();
        let energy = self.energy.get();
        if let Some(rail) = self.track_rail.borrow().as_ref() {
            rail.paint(extent, energy);
        }
        if let Some(rail) = self.range_rail.borrow().as_ref() {
            rail.paint(extent, energy);
        }
    }

    fn paint_thumbs(&self) {
        let orientation = self.orientation.get();
        let moving = self.moving_index.get();
        let energy = self.energy.get();
        let rest_d = slider_thumb_path(orientation, 0.0);
        let moving_d = if energy == 0.0 {
            None
        } else {
            Some(slider_thumb_path(orientation, energy))
        };
        for (i, slot) in self.thumb_paths.borrow().iter().enumerate() {
            if let Some(path) = slot {
                let d = if i == moving {
                    moving_d.as_deref().unwrap_or(&rest_d)
                } else {
                    &rest_d
                };
                path.attr("d", d);
            }
        }
    }

    fn paint_all(&self) {
        self.paint_rails();
        self.paint_thumbs();
    }
}

struct RailMountGuard {
    _resize: Option<Resizes>,
    node: Rc<RailNode>,
    slot: &'static str,
    paint: Rc<SliderPaintState>,
}

impl Drop for RailMountGuard {
    fn drop(&mut self) {
        let target = match self.slot {
            "track" => &self.paint.track_rail,
            _ => &self.paint.range_rail,
        };
        if target
            .borrow()
            .as_ref()
            .is_some_and(|current| Rc::ptr_eq(current, &self.node))
        {
            *target.borrow_mut() = None;
        }
    }
}

struct ThumbSizeGuard {
    _resize: Option<Resizes>,
}

struct ThumbCleanup {
    els: Rc<RefCell<Vec<Option<HtmlElement>>>>,
    paths: Rc<SliderPaintState>,
    guards: Rc<RefCell<Vec<Option<ThumbSizeGuard>>>>,
}

impl Drop for ThumbCleanup {
    fn drop(&mut self) {
        self.guards.borrow_mut().clear();
        self.els.borrow_mut().clear();
        self.paths.thumb_paths.borrow_mut().clear();
    }
}

struct EnergyGuard {
    lane: Option<LiveLane>,
}

impl Drop for EnergyGuard {
    fn drop(&mut self) {
        if let Some(lane) = &self.lane {
            lane.stop();
        }
    }
}

struct ClearSignalOnDrop<T: 'static>(Signal<Option<T>>);

impl<T: 'static> Drop for ClearSignalOnDrop<T> {
    fn drop(&mut self) {
        let _ = self.0.try_write().map(|mut s| *s = None);
    }
}

/// Adjusts one or more numeric values by moving labeled thumbs along a track.
#[component]
pub fn Slider(
    /// Controlled thumb values.
    #[props(default, into)]
    value: Controlled<Vec<f64>>,
    /// Initial thumb values when uncontrolled.
    #[props(default = vec![50.0])]
    default_value: Vec<f64>,
    /// Called whenever thumb values change during dragging or keyboard navigation.
    #[props(default)]
    on_value_change: Callback<Vec<f64>>,
    /// Called when a drag ends or a keyboard step commits.
    #[props(default)]
    on_value_commit: Callback<Vec<f64>>,
    /// Bounds and increment. Accepts an inclusive range such as `0.0..=100.0`.
    #[props(default, into)]
    range: SliderRange,
    /// Minimum number of steps required between adjacent thumbs.
    #[props(default = 0.0)]
    min_steps_between_thumbs: f64,
    /// Axis of movement.
    #[props(default)]
    orientation: SliderOrientation,
    /// Reading direction override for horizontal sliders.
    #[props(default)]
    dir: Option<Direction>,
    /// Reverses the visual direction of values along the track.
    #[props(default)]
    inverted: bool,
    /// Prevents user interaction and renders the slider in its still disabled state.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Track fill colour variant.
    #[props(default)]
    variant: SliderVariant,
    /// Track contour geometry.
    #[props(default)]
    appearance: SliderAppearance,
    /// Accessible label or per-thumb callback applied to each thumb.
    #[props(default)]
    thumb_label: Option<SliderThumbLabel>,
    /// Form field name. Multi-thumb sliders append `[]` matching Radix form submission.
    #[props(default, into)]
    name: Option<String>,
    /// Associated `<form>` element id when rendered outside the form.
    #[props(default, into)]
    form: Option<String>,
    /// Optional caller handler invoked before internal pointer-down handling.
    #[props(default)]
    onpointerdown: Option<EventHandler<PointerEvent>>,
    /// Optional caller handler invoked before internal pointer-move handling.
    #[props(default)]
    onpointermove: Option<EventHandler<PointerEvent>>,
    /// Optional caller handler invoked before internal pointer-up handling.
    #[props(default)]
    onpointerup: Option<EventHandler<PointerEvent>>,
    /// Optional caller handler invoked before internal pointer-cancel handling.
    #[props(default)]
    onpointercancel: Option<EventHandler<PointerEvent>>,
    /// Optional caller handler invoked before internal lost-pointer-capture handling.
    #[props(default)]
    onlostpointercapture: Option<EventHandler<PointerEvent>>,
    /// Optional caller handler invoked before internal key-down handling.
    #[props(default)]
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    /// Additional attributes forwarded to the slider root `<span>`.
    #[props(extends = GlobalAttributes, extends = span)]
    attributes: Vec<Attribute>,
) -> Element {
    let SliderRange { min, max, step } = range;
    let uncontrolled = value.is_uncontrolled();
    let (values_sig, set_values, reset) =
        use_controlled_resettable(value, default_value, on_value_change);
    let values = values_sig();
    let vertical = orientation == SliderOrientation::Vertical;
    let show_dir = !vertical || dir.is_some();
    let dir = resolve_direction(dir, use_direction());
    let is_ltr = dir == Direction::Ltr;
    let start_from_default = if vertical {
        !inverted
    } else {
        (is_ltr && !inverted) || (!is_ltr && inverted)
    };
    let (start_edge, end_edge, thumb_direction) = if vertical {
        if start_from_default {
            ("bottom", "top", 1.0)
        } else {
            ("top", "bottom", -1.0)
        }
    } else if start_from_default {
        ("left", "right", 1.0)
    } else {
        ("right", "left", -1.0)
    };

    let choreography = use_choreography();
    let (watch_vis, stage) = use_motion_visibility();
    let still = choreography().quiet || !stage().enabled || !stage().in_view || disabled();

    let mut pressed = use_signal(|| false);
    let mut moving_index = use_signal(|| 0usize);
    let mut root_el = use_signal(|| None::<HtmlElement>);
    let reset_host = use_hook(|| ReadSignal::from(root_el));
    crate::form::use_form_reset(reset_host, form.clone(), reset);
    let mut track_el = use_signal(|| None::<HtmlElement>);
    let mut is_form_control = use_signal(|| form.is_some());
    let thumb_sizes = use_signal(Vec::<f64>::new);

    let active_index = use_hook(|| Rc::new(Cell::new(0usize)));
    let drag_active = use_hook(|| Rc::new(Cell::new(false)));
    let drag_pointer_id = use_hook(|| Rc::new(Cell::new(None::<i32>)));
    let drag_rect = use_hook(|| Rc::new(Cell::new(None::<(f64, f64, f64, f64)>)));
    let values_before_slide = use_hook(|| Rc::new(RefCell::new(Vec::<f64>::new())));
    let latest_values = use_hook(|| Rc::new(RefCell::new(values.clone())));
    *latest_values.borrow_mut() = values.clone();
    let previous_values = use_hook(|| Rc::new(RefCell::new(values.clone())));
    let thumb_els = use_hook(|| Rc::new(RefCell::new(Vec::<Option<HtmlElement>>::new())));
    let thumb_guards = use_hook(|| Rc::new(RefCell::new(Vec::<Option<ThumbSizeGuard>>::new())));

    let selected_span = compute_selected_span(&values, min, max);
    let paint = use_hook(|| {
        Rc::new(SliderPaintState {
            track_rail: RefCell::new(None),
            range_rail: RefCell::new(None),
            thumb_paths: RefCell::new(Vec::new()),
            extent: Cell::new(selected_span),
            energy: Cell::new(0.0),
            moving_index: Cell::new(0),
            orientation: Cell::new(orientation),
        })
    });
    let _thumb_cleanup = use_hook(|| {
        Rc::new(ThumbCleanup {
            els: thumb_els.clone(),
            paths: paint.clone(),
            guards: thumb_guards.clone(),
        })
    });

    // Keep live energy lane alive for the lifetime of the Slider.
    let energy_lane = use_hook(|| {
        let p = paint.clone();
        Rc::new(RefCell::new(EnergyGuard {
            lane: BROWSER.then(|| {
                LiveLane::new(0.0, move |e| {
                    p.energy.set(e);
                    p.paint_all();
                })
            }),
        }))
    });

    // Update config on rail/thumb paint nodes whenever appearance or orientation changes.
    paint.extent.set(selected_span);
    paint.orientation.set(orientation);
    {
        let cfg_track = RailConfig {
            appearance,
            vertical,
            filled: false,
        };
        let cfg_range = RailConfig {
            appearance,
            vertical,
            filled: true,
        };
        if let Some(node) = paint.track_rail.borrow().as_ref() {
            node.config.set(cfg_track);
        }
        if let Some(node) = paint.range_rail.borrow().as_ref() {
            node.config.set(cfg_range);
        }
    }

    // Repaint rails immediately when selected span, appearance, or orientation changes.
    use_effect(use_reactive((&selected_span, &appearance, &vertical), {
        let paint = paint.clone();
        move |(span, _, _)| {
            paint.extent.set(span);
            paint.paint_all();
        }
    }));

    // Policy/domain changes discard momentum; equal-value arrays do not.
    use_effect(use_reactive(
        (&still, &vertical, &dir, &inverted, &min, &max),
        {
            let energy_lane = energy_lane.clone();
            let paint = paint.clone();
            move |_| {
                if let Some(lane) = &energy_lane.borrow().lane {
                    lane.jump(0.0);
                } else {
                    paint.energy.set(0.0);
                    paint.paint_all();
                }
            }
        },
    ));

    // Trigger directional settling spring whenever values actually change.
    use_effect(use_reactive(
        (&values, &still, &orientation, &dir, &inverted, &min, &max),
        {
            let previous_values = previous_values.clone();
            let active_index = active_index.clone();
            let energy_lane = energy_lane.clone();
            let paint = paint.clone();
            move |(values, still, orientation, dir, inverted, min, max)| {
                let prev = previous_values.replace(values.clone());
                let changed: Vec<usize> = values
                    .iter()
                    .enumerate()
                    .filter_map(|(i, v)| (prev.get(i) != Some(v)).then_some(i))
                    .collect();
                if changed.is_empty() {
                    return;
                }
                let active = active_index.get();
                let index = if changed.contains(&active) {
                    active
                } else {
                    changed[0]
                };
                let delta = values
                    .get(index)
                    .zip(prev.get(index))
                    .map_or(0.0, |(cur, old)| cur - old);
                active_index.set(index);
                paint.moving_index.set(index);
                if *moving_index.peek() != index {
                    moving_index.set(index);
                }
                let Some(lane) = &energy_lane.borrow().lane else {
                    return;
                };
                if still || delta == 0.0 || max <= min {
                    lane.jump(0.0);
                    return;
                }
                let v =
                    slider_screen_velocity(delta / (max - min) * 5.0, orientation, dir, inverted);
                lane.set(v);
                let (stiffness, damping, mass) = RESPONSIVE;
                lane.to(0.0, Transition::spring(stiffness, damping, mass), || {});
            }
        },
    ));

    let focus_thumb = {
        let thumb_els = thumb_els.clone();
        move |index: usize, focus_visible: bool| {
            if !BROWSER {
                return;
            }
            if let Some(Some(el)) = thumb_els.borrow().get(index) {
                let options = FocusOptions::new();
                options.set_prevent_scroll(true);
                let _ = js_sys::Reflect::set(
                    &options,
                    &wasm_bindgen::JsValue::from_str("focusVisible"),
                    &wasm_bindgen::JsValue::from_bool(focus_visible),
                );
                let _ = el.focus_with_options(&options);
            }
        }
    };

    let update_values = {
        let latest_values = latest_values.clone();
        let active_index = active_index.clone();
        let focus_thumb = focus_thumb.clone();
        move |raw_value: f64, at_index: usize, commit: bool, focus_visible: bool| {
            let next_value = snap_value_to_step(raw_value, min, max, step);
            let prev = latest_values.borrow().clone();
            let next = get_next_sorted_values(&prev, next_value, at_index);
            if has_min_steps_between_values(&next, min_steps_between_thumbs * step) {
                let new_index = next
                    .iter()
                    .position(|v| *v == next_value)
                    .unwrap_or(at_index);
                active_index.set(new_index);
                if next != prev {
                    if uncontrolled {
                        *latest_values.borrow_mut() = next.clone();
                    }
                    focus_thumb(new_index, focus_visible);
                    set_values.call(next.clone());
                    if commit {
                        on_value_commit.call(next);
                    }
                }
            }
        }
    };

    let value_from_pointer = {
        let drag_rect = drag_rect.clone();
        move |client_x: f64, client_y: f64| -> Option<f64> {
            let rect = drag_rect.get().or_else(|| {
                let el = track_el.peek().clone().or_else(|| root_el.peek().clone())?;
                let r = el.get_bounding_client_rect();
                let tuple = (r.left(), r.top(), r.width(), r.height());
                drag_rect.set(Some(tuple));
                Some(tuple)
            })?;
            let (left, top, width, height) = rect;
            if vertical {
                let output = if start_from_default {
                    (max, min)
                } else {
                    (min, max)
                };
                Some(linear_scale((0.0, height), output, client_y - top))
            } else {
                let output = if start_from_default {
                    (min, max)
                } else {
                    (max, min)
                };
                Some(linear_scale((0.0, width), output, client_x - left))
            }
        }
    };

    let has_form_prop = form.is_some();
    let mount_root = use_behaviour(move |el| {
        root_el.set(Some(el.clone()));
        if BROWSER && !has_form_prop {
            let in_form = el.within("form").is_some();
            if *is_form_control.peek() != in_form {
                is_form_control.set(in_form);
            }
        }
        ClearSignalOnDrop(root_el)
    });

    let mount_track = use_behaviour(move |el| {
        track_el.set(Some(el));
        ClearSignalOnDrop(track_el)
    });

    let mount_rail = |slot: &'static str, filled: bool| {
        let paint = paint.clone();
        use_behaviour(move |el| {
            let svg: web_sys::Element = el.into();
            let path = svg.query_selector("path").ok().flatten();
            let rect = svg.get_bounding_client_rect();
            let (init_w, init_h) = if rect.width() > 0.0 || rect.height() > 0.0 {
                (rect.width(), rect.height())
            } else {
                (100.0, 20.0)
            };
            let node = Rc::new(RailNode {
                svg: svg.clone(),
                path,
                width: Cell::new(init_w),
                height: Cell::new(init_h),
                config: Cell::new(RailConfig {
                    appearance,
                    vertical,
                    filled,
                }),
            });
            let resize = if BROWSER {
                let node = node.clone();
                let svg_clone = svg.clone();
                let paint = paint.clone();
                Resizes::new(move |_| {
                    let box_rect = svg_clone.get_bounding_client_rect();
                    node.width.set(box_rect.width());
                    node.height.set(box_rect.height());
                    node.paint(paint.extent.get(), paint.energy.get());
                })
                .inspect(|observer| observer.observe(&svg))
            } else {
                None
            };
            if slot == "track" {
                *paint.track_rail.borrow_mut() = Some(node.clone());
            } else {
                *paint.range_rail.borrow_mut() = Some(node.clone());
            }
            node.paint(paint.extent.get(), paint.energy.get());
            RailMountGuard {
                _resize: resize,
                node,
                slot,
                paint: paint.clone(),
            }
        })
    };

    let mount_track_rail = mount_rail("track", false);
    let mount_range_rail = mount_rail("range", true);

    let onpointerdown = {
        let active_index = active_index.clone();
        let drag_active = drag_active.clone();
        let drag_pointer_id = drag_pointer_id.clone();
        let drag_rect = drag_rect.clone();
        let values_before_slide = values_before_slide.clone();
        let latest_values = latest_values.clone();
        let focus_thumb = focus_thumb.clone();
        let update_values = update_values.clone();
        let value_from_pointer = value_from_pointer.clone();
        move |event: PointerEvent| {
            if *disabled.peek() {
                return;
            }
            if let Some(cb) = &onpointerdown {
                cb.call(event.clone());
            }
            if is_pointer_default_prevented(&event) {
                return;
            }
            let data = event.data();
            let Some(pe) = data.downcast::<web_sys::PointerEvent>() else {
                return;
            };
            let target_thumb = pe
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                .and_then(|el| el.within("[data-thumb-index]"));
            if let Some(thumb) = &target_thumb
                && let Some(idx) = thumb
                    .get_attribute("data-thumb-index")
                    .and_then(|s| s.parse::<usize>().ok())
            {
                active_index.set(idx);
            }
            if pe.button() == 0 {
                pressed.set(true);
            }
            if let Some(root) = root_el.peek().as_ref() {
                let _ = root.set_pointer_capture(pe.pointer_id());
            }
            drag_pointer_id.set(Some(pe.pointer_id()));
            drag_active.set(true);
            drag_rect.set(None);
            *values_before_slide.borrow_mut() = latest_values.borrow().clone();
            event.prevent_default();
            if let Some(thumb) = target_thumb
                && let Some(idx) = thumb
                    .get_attribute("data-thumb-index")
                    .and_then(|s| s.parse::<usize>().ok())
            {
                focus_thumb(idx, false);
            } else {
                let (cx, cy) = dom::position(pe);
                if let Some(raw) = value_from_pointer(cx, cy) {
                    let closest = get_closest_value_index(&latest_values.borrow(), raw);
                    active_index.set(closest);
                    update_values(raw, closest, false, false);
                }
            }
        }
    };

    let onpointermove = {
        let active_index = active_index.clone();
        let drag_active = drag_active.clone();
        let drag_pointer_id = drag_pointer_id.clone();
        let update_values = update_values.clone();
        let value_from_pointer = value_from_pointer.clone();
        move |event: PointerEvent| {
            if *disabled.peek() {
                return;
            }
            if let Some(cb) = &onpointermove {
                cb.call(event.clone());
            }
            if is_pointer_default_prevented(&event) {
                return;
            }
            if !drag_active.get() {
                return;
            }
            let data = event.data();
            let Some(pe) = data.downcast::<web_sys::PointerEvent>() else {
                return;
            };
            if drag_pointer_id.get() != Some(pe.pointer_id()) {
                return;
            }
            let captured = root_el
                .peek()
                .as_ref()
                .is_some_and(|r| r.has_pointer_capture(pe.pointer_id()));
            if !captured {
                return;
            }
            let (cx, cy) = dom::position(pe);
            if let Some(raw) = value_from_pointer(cx, cy) {
                update_values(raw, active_index.get(), false, false);
            }
        }
    };

    let finish_pointer = {
        let drag_active = drag_active.clone();
        let drag_pointer_id = drag_pointer_id.clone();
        let drag_rect = drag_rect.clone();
        let values_before_slide = values_before_slide.clone();
        let latest_values = latest_values.clone();
        move |event: &PointerEvent, commit: bool| {
            let was_dragging = drag_active.replace(false);
            drag_rect.set(None);
            pressed.set(false);
            if let Some(pe) = event.data().downcast::<web_sys::PointerEvent>() {
                let pid = pe.pointer_id();
                if drag_pointer_id.get() == Some(pid) {
                    drag_pointer_id.set(None);
                }
                if let Some(root) = root_el.peek().as_ref()
                    && root.has_pointer_capture(pid)
                {
                    let _ = root.release_pointer_capture(pid);
                }
            }
            if commit && was_dragging {
                let current = latest_values.borrow().clone();
                if *values_before_slide.borrow() != current {
                    on_value_commit.call(current);
                }
            }
        }
    };

    let onpointerup = {
        let mut finish_pointer = finish_pointer.clone();
        move |event: PointerEvent| {
            if *disabled.peek() {
                return;
            }
            if let Some(cb) = &onpointerup {
                cb.call(event.clone());
            }
            if is_pointer_default_prevented(&event) {
                return;
            }
            finish_pointer(&event, true);
        }
    };

    let onpointercancel = {
        let mut finish_pointer = finish_pointer.clone();
        move |event: PointerEvent| {
            if *disabled.peek() {
                return;
            }
            if let Some(cb) = &onpointercancel {
                cb.call(event.clone());
            }
            if is_pointer_default_prevented(&event) {
                return;
            }
            finish_pointer(&event, false);
        }
    };

    let onlostpointercapture = {
        let mut finish_pointer = finish_pointer.clone();
        move |event: PointerEvent| {
            if *disabled.peek() {
                return;
            }
            if let Some(cb) = &onlostpointercapture {
                cb.call(event.clone());
            }
            if is_pointer_default_prevented(&event) {
                return;
            }
            finish_pointer(&event, false);
        }
    };

    let onkeydown = {
        let active_index = active_index.clone();
        let latest_values = latest_values.clone();
        let update_values = update_values.clone();
        move |event: KeyboardEvent| {
            if *disabled.peek() {
                return;
            }
            if let Some(cb) = &onkeydown {
                cb.call(event.clone());
            }
            if is_key_default_prevented(&event) {
                return;
            }
            let key = event.key();
            if key == Key::Home {
                update_values(min, 0, true, true);
                event.prevent_default();
            } else if key == Key::End {
                let last = latest_values.borrow().len().saturating_sub(1);
                update_values(max, last, true, true);
                event.prevent_default();
            } else if matches!(
                key,
                Key::PageUp
                    | Key::PageDown
                    | Key::ArrowUp
                    | Key::ArrowDown
                    | Key::ArrowLeft
                    | Key::ArrowRight
            ) {
                let step_dir = if is_back_key(&key, !vertical, start_from_default) {
                    -1.0
                } else {
                    1.0
                };
                let is_page = matches!(key, Key::PageUp | Key::PageDown);
                let is_skip = is_page || event.modifiers().shift();
                let multiplier = if is_skip { 10.0 } else { 1.0 };
                let at_index = active_index.get();
                let current_val = latest_values.borrow().get(at_index).copied();
                if let Some(current_val) = current_val {
                    let next = get_next_step_value(current_val, min, step, step_dir, multiplier);
                    update_values(next, at_index, true, true);
                }
                event.prevent_default();
            }
        }
    };

    let percentages: Vec<f64> = values
        .iter()
        .map(|&v| convert_value_to_percentage(v, min, max))
        .collect();
    let offset_start = if values.len() > 1 {
        percentages.iter().copied().fold(f64::INFINITY, f64::min)
    } else {
        0.0
    };
    let offset_end = if percentages.is_empty() {
        100.0
    } else {
        100.0
            - percentages
                .iter()
                .copied()
                .fold(f64::NEG_INFINITY, f64::max)
    };
    let range_style = format!("{start_edge}:{offset_start}%;{end_edge}:{offset_end}%");
    let thumb_transform_var = if vertical {
        "translateY(50%)"
    } else {
        "translateX(-50%)"
    };

    let caller_aria_label = attr_text(&attributes, "aria-label");
    let caller_aria_labelledby = attr_text(&attributes, "aria-labelledby");
    let caller_aria_describedby = attr_text(&attributes, "aria-describedby");
    let caller_aria_invalid = attr_text(&attributes, "aria-invalid");

    let dir_attr = show_dir.then_some(dir.as_str());
    let disabled = disabled();

    // Truncate stale thumb slots if the number of thumbs shrinks.
    if thumb_els.borrow().len() > values.len() {
        thumb_els.borrow_mut().truncate(values.len());
    }
    if paint.thumb_paths.borrow().len() > values.len() {
        paint.thumb_paths.borrow_mut().truncate(values.len());
    }
    if thumb_guards.borrow().len() > values.len() {
        thumb_guards.borrow_mut().truncate(values.len());
    }

    let mut base = attributes!(span {
        class: variant.class(),
        dir: dir_attr,
        "data-orientation": orientation.name(),
        "aria-disabled": if disabled { "true" } else { "false" },
        "data-disabled": disabled.then_some("true"),
        "data-slot": "slider",
        "data-part": "track",
        "data-range": (values.len() > 1 || vertical).then_some("true"),
        "data-appearance": appearance.name(),
        "data-motion": if still { "off" } else { "on" },
        "data-pressed": pressed().then_some("true"),
        onmounted: move |event: MountedEvent| {
            watch_vis.call(event.clone());
            mount_root.call(event);
        },
        onpointerdown: onpointerdown,
        onpointermove: onpointermove,
        onpointerup: onpointerup,
        onpointercancel: onpointercancel,
        onlostpointercapture: onlostpointercapture,
        onkeydown: onkeydown,
    });
    base.push(crate::attributes::style(
        "--radix-slider-thumb-transform",
        thumb_transform_var,
    ));

    let init_track_d = rail_path_for(appearance, 100.0, 20.0, selected_span, 0.0, false);
    let init_range_d = rail_path_for(appearance, 100.0, 20.0, selected_span, 0.0, true);
    let init_thumb_d = slider_thumb_path(orientation, 0.0);
    let paint_transform = vertical.then_some("matrix(0 1 1 0 0 0)");
    let sizes_snapshot = thumb_sizes();
    let multi = values.len() > 1;
    let form_control = is_form_control();
    let resolved_name = name
        .as_ref()
        .map(|n| if multi { format!("{n}[]") } else { n.clone() });

    rsx! {
        span { ..merge(vec![base, attributes]),
            span {
                "data-disabled": disabled.then_some("true"),
                "data-orientation": orientation.name(),
                "data-slot": "slider-track",
                onmounted: mount_track,
                svg {
                    class: "v-slider__paint",
                    view_box: "0 0 100 20",
                    preserve_aspect_ratio: "none",
                    "aria-hidden": "true",
                    onmounted: mount_track_rail,
                    path { d: "{init_track_d}", transform: paint_transform }
                }
                span {
                    "data-orientation": orientation.name(),
                    "data-disabled": disabled.then_some("true"),
                    "data-slot": "slider-range",
                    style: "{range_style}",
                    svg {
                        class: "v-slider__paint",
                        view_box: "0 0 100 20",
                        preserve_aspect_ratio: "none",
                        "aria-hidden": "true",
                        onmounted: mount_range_rail,
                        path { d: "{init_range_d}", transform: paint_transform }
                    }
                }
            }
            for (index , val) in values.iter().copied().enumerate() {
                {
                    let percent = percentages[index];
                    let thumb_size = sizes_snapshot.get(index).copied().unwrap_or(0.0);
                    let thumb_offset = if thumb_size > 0.0 {
                        get_thumb_in_bounds_offset(thumb_size, percent, thumb_direction)
                    } else {
                        0.0
                    };
                    let wrapper_style = format!(
                        "transform:var(--radix-slider-thumb-transform);position:absolute;{start_edge}:calc({percent}% + {thumb_offset}px)"
                    );
                    let resolved_label = match &thumb_label {
                        Some(label) => Some(label.resolve(index)),
                        None if multi => Some(format!("Value {}", index + 1)),
                        None => caller_aria_label.clone(),
                    };
                    let resolved_labelledby = if thumb_label.is_none() && !multi {
                        caller_aria_labelledby.clone()
                    } else {
                        None
                    };
                    let thumb_els_mount = thumb_els.clone();
                    let thumb_guards_mount = thumb_guards.clone();
                    let paint_mount = paint.clone();
                    let active_index_focus = active_index.clone();
                    let thumb_sizes_update = thumb_sizes;
                    let on_mount_thumb = move |event: MountedEvent| {
                        let Some(raw_el) = event.data().downcast::<web_sys::Element>().cloned()
                        else {
                            return;
                        };
                        let html_el: HtmlElement = raw_el.clone().unchecked_into();
                        {
                            let mut els = thumb_els_mount.borrow_mut();
                            if els.len() <= index {
                                els.resize(index + 1, None);
                            }
                            els[index] = Some(html_el);
                        }
                        if let Ok(Some(path)) = raw_el.query_selector("path") {
                            let mut paths = paint_mount.thumb_paths.borrow_mut();
                            if paths.len() <= index {
                                paths.resize(index + 1, None);
                            }
                            paths[index] = Some(path);
                        }
                        let measure = move |target: &web_sys::Element| {
                            let measured = target
                                .dyn_ref::<HtmlElement>()
                                .map(|el| {
                                    (if vertical {
                                        el.offset_height()
                                    } else {
                                        el.offset_width()
                                    }) as f64
                                })
                                .filter(|&v| v > 0.0)
                                .unwrap_or_else(|| {
                                    let r = target.get_bounding_client_rect();
                                    if vertical { r.height() } else { r.width() }
                                });
                            let mut ts = thumb_sizes_update;
                            let cur = ts.peek().get(index).copied().unwrap_or(0.0);
                            if (cur - measured).abs() > 0.01 {
                                let _ = ts.try_write().map(|mut next| {
                                    if next.len() <= index {
                                        next.resize(index + 1, 0.0);
                                    }
                                    next[index] = measured;
                                });
                            }
                        };
                        let resize = if BROWSER {
                            measure(&raw_el);
                            let el_clone = raw_el.clone();
                            Resizes::new(move |_| measure(&el_clone))
                                .inspect(|obs| obs.observe(&raw_el))
                        } else {
                            None
                        };
                        let mut guards = thumb_guards_mount.borrow_mut();
                        if guards.len() <= index {
                            guards.resize_with(index + 1, || None);
                        }
                        guards[index] = Some(ThumbSizeGuard { _resize: resize });
                    };
                    let val_text = format_num(val);
                    let min_text = format_num(min);
                    let max_text = format_num(max);
                    rsx! {
                        span {
                            key: "{index}",
                            style: "{wrapper_style}",
                            span {
                                role: "slider",
                                "aria-label": resolved_label,
                                "aria-labelledby": resolved_labelledby,
                                "aria-describedby": caller_aria_describedby.clone(),
                                "aria-invalid": caller_aria_invalid.clone(),
                                "aria-valuemin": "{min_text}",
                                "aria-valuenow": "{val_text}",
                                "aria-valuemax": "{max_text}",
                                "aria-orientation": orientation.name(),
                                "data-orientation": orientation.name(),
                                "data-disabled": disabled.then_some("true"),
                                tabindex: (!disabled).then_some("0"),
                                "data-slot": "slider-thumb",
                                "data-part": "thumb",
                                "data-thumb-index": "{index}",
                                "data-radix-collection-item": "",
                                onmounted: on_mount_thumb,
                                onfocus: move |_| {
                                    active_index_focus.set(index);
                                },
                                svg {
                                    class: "v-slider__thumb-paint",
                                    view_box: "0 0 24 24",
                                    "aria-hidden": "true",
                                    path { d: "{init_thumb_d}" }
                                }
                            }
                        }
                        if form_control {
                            input {
                                key: "input-{index}",
                                r#type: "hidden",
                                disabled,
                                name: resolved_name.clone(),
                                form: form.clone(),
                                value: "{val_text}",
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Outer layout container stacking a [`SliderRow`] and [`Slider`].
#[component]
pub fn SliderWrapper(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-sliderwrap",
        "data-slot": "slider-wrapper",
        "data-part": "root",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Header row aligning a slider label beside its [`SliderOutput`].
#[component]
pub fn SliderRow(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-sliderwrap__row",
        "data-slot": "slider-row",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Tabular numeric readout paired with a [`Slider`].
#[component]
pub fn SliderOutput(
    #[props(extends = GlobalAttributes, extends = output)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(output {
        "data-slot": "slider-output",
        "data-part": "indicator",
    });
    rsx! {
        output { ..merge(vec![base, attributes]), {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers(path: &str) -> Vec<f64> {
        let mut out = Vec::new();
        let bytes = path.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i].is_ascii_digit() || bytes[i] == b'-' || bytes[i] == b'.' {
                let start = i;
                i += 1;
                while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                    i += 1;
                }
                if let Ok(n) = path[start..i].parse::<f64>() {
                    out.push(n);
                }
            } else {
                i += 1;
            }
        }
        out
    }

    fn bounds(path: &str) -> (f64, f64) {
        let vals = numbers(path);
        let xs: Vec<f64> = vals.iter().copied().step_by(2).collect();
        let ys: Vec<f64> = vals.iter().copied().skip(1).step_by(2).collect();
        let min_x = xs.iter().copied().fold(f64::INFINITY, f64::min);
        let max_x = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let min_y = ys.iter().copied().fold(f64::INFINITY, f64::min);
        let max_y = ys.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        (max_x - min_x, max_y - min_y)
    }

    /// Ported from `upstream/tests/slider-geometry.test.ts`.
    #[test]
    fn slider_thumb_rests_as_a_rounded_near_circle() {
        let rest = slider_thumb_path(SliderOrientation::Horizontal, 0.0);
        let (width, height) = bounds(&rest);
        assert_eq!(rest.matches('C').count(), 4);
        assert!(
            (width - height).abs() < 0.1,
            "expected near circle, got {width} by {height}"
        );
        assert!(
            (18.0..=20.0).contains(&width),
            "expected a compact thumb, got {width}"
        );
    }

    /// Ported from `upstream/tests/slider-geometry.test.ts`.
    #[test]
    fn slider_thumb_stretches_only_along_signed_direction_of_travel() {
        let (rw, rh) = bounds(&slider_thumb_path(SliderOrientation::Horizontal, 1.0));
        let (uw, uh) = bounds(&slider_thumb_path(SliderOrientation::Vertical, 1.0));
        assert!(
            rw > rh + 3.0,
            "expected horizontal stretch, got {rw} by {rh}"
        );
        assert!(uh > uw + 3.0, "expected vertical stretch, got {uw} by {uh}");
    }

    /// Ported from `upstream/tests/slider-geometry.test.ts`.
    #[test]
    fn slider_rail_keeps_quiet_capsule_at_rest_and_bends_during_travel() {
        let rest = slider_rail_path(160.0, 14.0, 0.0);
        let moving = slider_rail_path(160.0, 14.0, 1.0);
        assert_eq!(rest.matches('C').count(), 6);
        assert_ne!(rest, moving);
        assert_eq!(slider_rail_path(f64::NAN, 14.0, 0.0), "M0 0Z");
    }

    /// Ported from `upstream/tests/slider-geometry.test.ts`.
    #[test]
    fn slider_travel_follows_screen_direction_across_orientation_rtl_and_inversion() {
        assert_eq!(
            slider_screen_velocity(0.4, SliderOrientation::Horizontal, Direction::Ltr, false),
            0.4
        );
        assert_eq!(
            slider_screen_velocity(0.4, SliderOrientation::Horizontal, Direction::Rtl, false),
            -0.4
        );
        assert_eq!(
            slider_screen_velocity(0.4, SliderOrientation::Horizontal, Direction::Ltr, true),
            -0.4
        );
        assert_eq!(
            slider_screen_velocity(0.4, SliderOrientation::Horizontal, Direction::Rtl, true),
            0.4
        );
        assert_eq!(
            slider_screen_velocity(0.4, SliderOrientation::Vertical, Direction::Ltr, false),
            -0.4
        );
        assert_eq!(
            slider_screen_velocity(0.4, SliderOrientation::Vertical, Direction::Rtl, true),
            0.4
        );
    }

    /// Ported from `upstream/tests/slider-geometry.test.ts`.
    #[test]
    fn rubber_strand_becomes_progressively_thinner_as_span_stretches() {
        let short = slider_rubber_profile(0.05);
        let half = slider_rubber_profile(0.5);
        let long = slider_rubber_profile(1.0);
        assert!(short.center > half.center && half.center > long.center);
        assert!(
            long.center <= short.center / 4.0,
            "Fully stretched gum must have a visibly thin waist"
        );
        assert!(
            long.attachment > long.center * 3.0,
            "Rounded attachment must remain visible"
        );
        assert_eq!(slider_rubber_profile(-1.0), slider_rubber_profile(0.0));
        assert_eq!(slider_rubber_profile(2.0), slider_rubber_profile(1.0));
        assert_eq!(slider_rubber_profile(f64::NAN), slider_rubber_profile(0.0));
    }

    /// Ported from `upstream/tests/slider-geometry.test.ts`.
    #[test]
    fn rubber_paint_remains_finite_and_bounded_at_zero_and_tiny_spans() {
        assert_eq!(slider_rubber_path(0.0, 24.0, 0.0, 0.0), "M0 0Z");
        for length in [0.01, 1.0, 8.0, 300.0] {
            for extent in [0.0, 0.5, 1.0] {
                let path = slider_rubber_path(length, 24.0, extent, 1.0);
                assert!(!path.contains("NaN") && !path.contains("Infinity"));
                assert!(path.ends_with('Z'));
                let (w, h) = bounds(&path);
                assert!(
                    w <= length + 0.01 && h <= 24.01,
                    "length={length} extent={extent} shape=({w}, {h})"
                );
            }
        }
    }

    #[test]
    fn ranges_normalize_bounds_and_steps() {
        let range = SliderRange::from(10.0..=2.0).with_step(0.25);
        assert_eq!((range.min(), range.max(), range.step()), (2.0, 10.0, 0.25));
        for invalid in [f64::NAN, f64::INFINITY, -1.0, 0.0] {
            assert_eq!(
                SliderRange::new(f64::NAN, f64::INFINITY).with_step(invalid),
                SliderRange::default()
            );
        }
    }

    #[test]
    fn inherits_direction_and_accepts_inclusive_ranges() {
        let mut dom = VirtualDom::new(|| {
            rsx! {
                crate::ui::DirectionProvider { dir: Direction::Rtl,
                    Slider { range: 2.0..=10.0, default_value: vec![5.0], name: "speed", form: "settings" }
                }
            }
        });
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        for part in [
            r#"dir="rtl""#,
            r#"aria-valuemin="2""#,
            r#"aria-valuemax="10""#,
            r#"name="speed""#,
        ] {
            assert!(html.contains(part), "{html}");
        }
    }

    #[test]
    fn inverted_and_non_finite_bounds_are_safe_to_clamp() {
        for (min, max, expected) in [
            (100.0, 0.0, (0.0, 100.0)),
            (f64::NAN, f64::INFINITY, (0.0, 100.0)),
            (f64::NEG_INFINITY, -5.0, (-5.0, 0.0)),
            (125.0, f64::NAN, (100.0, 125.0)),
            (5.0, 5.0, (5.0, 5.0)),
        ] {
            assert_eq!(normalize_bounds(min, max), expected);
            assert_eq!(clamp_finite(-200.0, min, max), expected.0);
            assert_eq!(clamp_finite(200.0, min, max), expected.1);
            assert_eq!(clamp_finite(f64::NAN, min, max), expected.0);
        }
    }

    #[test]
    fn stepping_and_snapping_keep_the_fractional_grid_origin() {
        let mut value = 0.25;
        for expected in [1.25, 2.25] {
            value = get_next_step_value(value, 0.25, 1.0, 1.0, 1.0);
            assert_eq!(value, expected);
            assert_eq!(snap_value_to_step(value, 0.25, 10.0, 1.0), expected);
            assert_eq!(snap_value_to_step(value - 0.3, 0.25, 10.0, 1.0), expected);
        }
        assert_eq!(get_next_step_value(value, 0.25, 1.0, -1.0, 1.0), 1.25);
        assert_eq!(snap_value_to_step(0.34, 0.25, 1.0, 0.1), 0.35);
        assert_eq!(snap_value_to_step(-1.0, 0.25, 1.0, 0.1), 0.25);
        assert_eq!(snap_value_to_step(5.0, 0.25, 1.0, 0.1), 1.0);
        assert_eq!(snap_value_to_step(1e-310, 0.0, 1.0, 1e-310), 1e-310);
        assert_eq!(snap_value_to_step(0.5, 0.0, 1.0, 1e-310), 0.5);
        assert_eq!(get_next_step_value(0.5, 0.0, 1e-310, 1.0, 1.0), 0.5);
        assert_eq!(round_value(f64::MAX, 2), f64::MAX);
    }

    #[test]
    fn radix_value_helpers_handle_sorting_steps_and_offsets() {
        assert_eq!(get_decimal_count(0.25), 2);
        assert_eq!(get_decimal_count(1.0), 0);
        assert_eq!(get_decimal_count(1e-4), 4);
        assert_eq!(
            get_next_sorted_values(&[20.0, 70.0], 80.0, 0),
            vec![70.0, 80.0]
        );
        assert!(has_min_steps_between_values(&[20.0, 70.0], 5.0));
        assert!(!has_min_steps_between_values(&[20.0, 24.0], 5.0));
        assert_eq!(get_closest_value_index(&[20.0, 70.0], 30.0), 0);
        assert_eq!(get_closest_value_index(&[20.0, 70.0], 60.0), 1);
        assert!((get_thumb_in_bounds_offset(28.0, 0.0, 1.0) - 14.0).abs() < 1e-12);
        assert!(get_thumb_in_bounds_offset(28.0, 50.0, 1.0).abs() < 1e-12);
        assert!((get_thumb_in_bounds_offset(28.0, 100.0, 1.0) + 14.0).abs() < 1e-12);
        assert!((get_thumb_in_bounds_offset(28.0, 0.0, -1.0) + 14.0).abs() < 1e-12);
        assert!((get_thumb_in_bounds_offset(28.0, 50.0, -1.0) + 28.0).abs() < 1e-12);
        assert!((get_thumb_in_bounds_offset(28.0, 100.0, -1.0) + 42.0).abs() < 1e-12);
        assert_eq!(get_next_step_value(20.0, 0.0, 5.0, 1.0, 1.0), 25.0);
        assert_eq!(get_next_step_value(20.0, 0.0, 5.0, -1.0, 2.0), 10.0);
        assert_eq!(get_next_step_value(22.0, 0.0, 5.0, 1.0, 1.0), 25.0);
        assert_eq!(get_next_step_value(22.0, 0.0, 5.0, -1.0, 1.0), 20.0);
    }
}
