//! Divides a region into panels whose relative sizes can be adjusted with a separator.
//!
//! Hand-ports the layout and ARIA Window Splitter mechanics of `react-resizable-panels`
//! (`v4.12.4`), which has no Dioxus primitive.
//!
//! Upstream's duplicate `direction` and `variant` props on [`ResizablePanelGroup`] are
//! consolidated into [`ResizableOrientation`] via `orientation`.

use super::scroll_area::{ScrollArea, ScrollAreaVariant, ScrollBar, ScrollOrientation};
use crate::{
    attributes::{merge, style},
    motion::{
        BROWSER, MorphCategory,
        browser::dom::{self, Listener, Resizes},
        use_behaviour, use_morph,
    },
};
use dioxus::{core::AttributeValue, prelude::*};
use dioxus_primitives::dioxus_attributes::attributes;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{FocusOptions, HtmlElement, PointerEvent};

const DEFAULT_MIN_SIZE: &str = "15%";
const DEFAULT_MAX_SIZE: &str = "85%";
const DEFAULT_COLLAPSED_SIZE: &str = "0%";
const KEYBOARD_STEP_PCT: f64 = 5.0;
const KEYBOARD_LARGE_STEP_PCT: f64 = 15.0;

/// Axis along which panels inside a [`ResizablePanelGroup`] are arranged.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ResizableOrientation {
    /// Panels sit side by side; separators are vertically oriented.
    #[default]
    Horizontal,
    /// Panels stack top to bottom; separators are horizontally oriented.
    Vertical,
}

impl ResizableOrientation {
    fn group_class(self, dragging: bool) -> &'static str {
        match (self, dragging) {
            (Self::Horizontal, false) => "v-resizable",
            (Self::Horizontal, true) => "v-resizable -dragging",
            (Self::Vertical, false) => "v-resizable -v",
            (Self::Vertical, true) => "v-resizable -v -dragging",
        }
    }

    fn flex_direction(self) -> &'static str {
        match self {
            Self::Horizontal => "row",
            Self::Vertical => "column",
        }
    }

    fn group_touch_action(self) -> &'static str {
        match self {
            Self::Horizontal => "pan-y",
            Self::Vertical => "pan-x",
        }
    }

    fn separator_aria_orientation(self) -> &'static str {
        match self {
            Self::Horizontal => "vertical",
            Self::Vertical => "horizontal",
        }
    }

    fn drag_cursor(self) -> &'static str {
        let use_ew_ns = dom::window()
            .and_then(|w| js_sys::Reflect::get(&w, &JsValue::from_str("navigator")).ok())
            .and_then(|nav| js_sys::Reflect::get(&nav, &JsValue::from_str("userAgent")).ok())
            .and_then(|ua| ua.as_string())
            .is_some_and(|ua| ua.contains("Chrome") || ua.contains("Firefox"));
        match (self, use_ew_ns) {
            (Self::Horizontal, true) => "ew-resize",
            (Self::Horizontal, false) => "col-resize",
            (Self::Vertical, true) => "ns-resize",
            (Self::Vertical, false) => "row-resize",
        }
    }
}

const CURSOR_STYLE_ID: &str = "cojeev-resizable-cursor";

fn set_global_cursor(orientation: Option<ResizableOrientation>) {
    if !BROWSER {
        return;
    }
    let Some(doc) = dom::document() else {
        return;
    };
    let existing = doc.get_element_by_id(CURSOR_STYLE_ID);
    match orientation {
        Some(orient) => {
            let css = format!(
                "*, *:hover {{ cursor: {} !important; }}",
                orient.drag_cursor()
            );
            if let Some(style_el) = existing {
                style_el.set_text_content(Some(&css));
            } else if let Ok(style_el) = doc.create_element("style") {
                let _ = style_el.set_attribute("id", CURSOR_STYLE_ID);
                style_el.set_text_content(Some(&css));
                if let Some(head) = doc.head() {
                    let _ = head.append_child(&style_el);
                }
            }
        }
        None => {
            if let Some(style_el) = existing {
                style_el.remove();
            }
        }
    }
}

/// Source of a resize request, governing collapsible snapping behaviour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResizeTrigger {
    /// Pointer drag on a handle.
    Pointer,
    /// Arrow key, `Home`, `End`, or `Enter` press on a handle.
    Keyboard,
    /// Programmatic or initial layout validation (overrides disabled panels).
    Imperative,
}

/// Resolved percentage constraints for one panel within a group.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PanelConstraints {
    /// Preferred initial size in percent, if specified.
    pub default_size: Option<f64>,
    /// Minimum expanded size in percent.
    pub min_size: f64,
    /// Maximum expanded size in percent.
    pub max_size: f64,
    /// Whether the panel may collapse to `collapsed_size`.
    pub collapsible: bool,
    /// Size in percent when collapsed.
    pub collapsed_size: f64,
    /// Whether user drags and keyboard shortcuts skip resizing this panel.
    pub disabled: bool,
}

impl Default for PanelConstraints {
    fn default() -> Self {
        Self {
            default_size: None,
            min_size: 15.0,
            max_size: 85.0,
            collapsible: false,
            collapsed_size: 0.0,
            disabled: false,
        }
    }
}

/// ARIA numeric bounds exposed by a separator handle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SeparatorAriaValues {
    /// Minimum reachable percentage of the preceding panel.
    pub value_min: f64,
    /// Maximum reachable percentage of the preceding panel.
    pub value_max: f64,
    /// Current percentage of the preceding panel.
    pub value_now: f64,
}

/// Rounds a percentage to three decimal places, normalizing `-0.0` to `0.0`.
pub fn round3(value: f64) -> f64 {
    if !value.is_finite() {
        return 0.0;
    }
    let rounded = (value * 1000.0).round() / 1000.0;
    if rounded == 0.0 { 0.0 } else { rounded }
}

/// Compares two percentages after rounding to three decimal places.
pub fn fuzzy_eq(a: f64, b: f64, eps: f64) -> bool {
    (round3(a) - round3(b)).abs() <= eps
}

/// Three-way comparison after rounding to three decimal places.
pub fn fuzzy_cmp(a: f64, b: f64) -> i8 {
    if fuzzy_eq(a, b, 0.0) {
        0
    } else if a > b {
        1
    } else {
        -1
    }
}

/// Formats a percentage cleanly without trailing `.0` or `-0`.
pub fn fmt_num(value: f64) -> String {
    let rounded = round3(value);
    if (rounded - rounded.trunc()).abs() < 1e-9 {
        format!("{}", rounded as i64)
    } else {
        let s = format!("{rounded:.3}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Parses a size string (`"35%"`, `"120px"`, or plain percentage `"35"`) into a percentage.
///
/// Pixel lengths require a strictly positive `group_size_px`; otherwise `None` is returned.
pub fn parse_size_pct(spec: Option<&str>, group_size_px: f64) -> Option<f64> {
    let trimmed = spec?.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(pct) = trimmed.strip_suffix('%') {
        let v = pct.trim().parse::<f64>().ok()?;
        return v.is_finite().then_some(v.clamp(0.0, 100.0));
    }
    if let Some(px) = trimmed.strip_suffix("px") {
        let v = px.trim().parse::<f64>().ok()?;
        if !v.is_finite() || group_size_px <= 0.0 {
            return None;
        }
        return Some((v / group_size_px * 100.0).clamp(0.0, 100.0));
    }
    let v = trimmed.parse::<f64>().ok()?;
    v.is_finite().then_some(v.clamp(0.0, 100.0))
}

/// Clamps a candidate panel size against `constraints`, snapping collapsible panels at the midpoint.
pub fn resize_panel(
    prev_size: f64,
    size: f64,
    constraints: PanelConstraints,
    override_disabled: bool,
) -> f64 {
    if constraints.disabled && !override_disabled {
        return prev_size;
    }
    let mut out = size;
    if fuzzy_cmp(out, constraints.min_size) < 0 {
        if constraints.collapsible {
            let midpoint = (constraints.collapsed_size + constraints.min_size) / 2.0;
            out = if fuzzy_cmp(out, midpoint) < 0 {
                constraints.collapsed_size
            } else {
                constraints.min_size
            };
        } else {
            out = constraints.min_size;
        }
    }
    round3(out.min(constraints.max_size))
}

/// Normalizes a layout so panels sum to 100% and satisfy every panel's constraints.
pub fn validate_layout(layout: &[f64], constraints: &[PanelConstraints]) -> Vec<f64> {
    if layout.is_empty() || layout.len() != constraints.len() {
        return layout.to_vec();
    }
    let mut next = layout.to_vec();
    let total: f64 = next.iter().sum();
    if !fuzzy_eq(total, 100.0, 0.0) && total > 0.0 {
        for slot in &mut next {
            *slot *= 100.0 / total;
        }
    }
    let mut delta = 0.0;
    for i in 0..constraints.len() {
        let prev = layout[i];
        let curr = next[i];
        let clamped = resize_panel(prev, curr, constraints[i], true);
        if (curr - clamped).abs() > f64::EPSILON {
            delta += curr - clamped;
            next[i] = clamped;
        }
    }
    if !fuzzy_eq(delta, 0.0, 0.0) {
        for i in 0..constraints.len() {
            let curr = next[i];
            let candidate = curr + delta;
            let clamped = resize_panel(curr, candidate, constraints[i], true);
            if (curr - clamped).abs() > f64::EPSILON {
                delta -= clamped - curr;
                next[i] = clamped;
                if fuzzy_eq(delta, 0.0, 0.0) {
                    break;
                }
            }
        }
    }
    next.into_iter().map(round3).collect()
}

/// Computes the initial validated layout from panel constraints and optional defaults.
pub fn compute_initial_layout(constraints: &[PanelConstraints]) -> Vec<f64> {
    if constraints.is_empty() {
        return Vec::new();
    }
    let mut specified_sum = 0.0;
    let mut unspecified = 0usize;
    for c in constraints {
        match c.default_size {
            Some(s) if s.is_finite() => specified_sum += s,
            _ => unspecified += 1,
        }
    }
    let even = if unspecified > 0 {
        ((100.0 - specified_sum).max(0.0)) / (unspecified as f64)
    } else {
        0.0
    };
    let raw: Vec<f64> = constraints
        .iter()
        .map(|c| c.default_size.filter(|s| s.is_finite()).unwrap_or(even))
        .collect();
    let total: f64 = raw.iter().sum();
    if total <= 0.0 {
        let eq = 100.0 / (constraints.len() as f64);
        return validate_layout(&vec![eq; constraints.len()], constraints);
    }
    validate_layout(&raw, constraints)
}

/// Adjusts `initial_layout` by `delta` percentage points across `pivot_indices`,
/// cascading through sibling panels when a panel hits its min/max limit.
pub fn adjust_layout_by_delta(
    initial_layout: &[f64],
    constraints: &[PanelConstraints],
    pivot_indices: (usize, usize),
    prev_layout: &[f64],
    raw_delta: f64,
    trigger: ResizeTrigger,
) -> Vec<f64> {
    let n = constraints.len();
    if n < 2 || initial_layout.len() != n || prev_layout.len() != n || fuzzy_eq(raw_delta, 0.0, 0.0)
    {
        return initial_layout.to_vec();
    }
    let (first_pivot, second_pivot) = pivot_indices;
    if first_pivot >= n || second_pivot >= n {
        return prev_layout.to_vec();
    }

    let mut delta = raw_delta;
    let override_disabled = trigger == ResizeTrigger::Imperative;
    let mut next = initial_layout.to_vec();

    // Handle collapsible jumping for keyboard vs midpoint snapping for pointer drags.
    match trigger {
        ResizeTrigger::Keyboard => {
            let expand_idx = if delta < 0.0 {
                second_pivot
            } else {
                first_pivot
            };
            let expand_c = constraints[expand_idx];
            if expand_c.collapsible {
                let size = initial_layout[expand_idx];
                if fuzzy_eq(size, expand_c.collapsed_size, 0.0) {
                    let jump = expand_c.min_size - size;
                    if fuzzy_cmp(jump, delta.abs()) > 0 {
                        delta = if delta < 0.0 { -jump } else { jump };
                    }
                }
            }
            let shrink_idx = if delta < 0.0 {
                first_pivot
            } else {
                second_pivot
            };
            let shrink_c = constraints[shrink_idx];
            if shrink_c.collapsible {
                let size = initial_layout[shrink_idx];
                if fuzzy_eq(size, shrink_c.min_size, 0.0) {
                    let jump = size - shrink_c.collapsed_size;
                    if fuzzy_cmp(jump, delta.abs()) > 0 {
                        delta = if delta < 0.0 { -jump } else { jump };
                    }
                }
            }
        }
        ResizeTrigger::Pointer | ResizeTrigger::Imperative => {
            let expand_idx = if delta < 0.0 {
                second_pivot
            } else {
                first_pivot
            };
            let expand_c = constraints[expand_idx];
            let size = initial_layout[expand_idx];
            if expand_c.collapsible && fuzzy_cmp(size, expand_c.min_size) < 0 {
                let span = expand_c.min_size - expand_c.collapsed_size;
                if delta > 0.0 {
                    let half = span / 2.0;
                    if fuzzy_cmp(size + delta, expand_c.min_size) < 0 {
                        delta = if fuzzy_cmp(delta, half) <= 0 {
                            0.0
                        } else {
                            span
                        };
                    }
                } else {
                    let threshold = 100.0 - span / 2.0;
                    if fuzzy_cmp(size - delta, expand_c.min_size) < 0 {
                        delta = if fuzzy_cmp(100.0 + delta, threshold) > 0 {
                            0.0
                        } else {
                            -span
                        };
                    }
                }
            }
        }
    }

    // Limit delta by total expansion headroom on the growing side.
    {
        let step: isize = if delta < 0.0 { 1 } else { -1 };
        let mut idx = if delta < 0.0 {
            second_pivot as isize
        } else {
            first_pivot as isize
        };
        let mut max_growth = 0.0;
        while idx >= 0 && (idx as usize) < n {
            let ui = idx as usize;
            let curr = initial_layout[ui];
            let grown = resize_panel(curr, 100.0, constraints[ui], override_disabled);
            max_growth += grown - curr;
            idx += step;
        }
        let clamped_abs = delta.abs().min(max_growth.abs());
        delta = if delta < 0.0 {
            -clamped_abs
        } else {
            clamped_abs
        };
    }

    // Shrink panels on the contracting side, cascading away from the separator.
    let mut delta_applied = 0.0_f64;
    {
        let mut idx = if delta < 0.0 {
            first_pivot as isize
        } else {
            second_pivot as isize
        };
        while idx >= 0 && (idx as usize) < n {
            let ui = idx as usize;
            let remaining = delta.abs() - delta_applied.abs();
            let curr = initial_layout[ui];
            let candidate = curr - remaining;
            let shrunk = resize_panel(curr, candidate, constraints[ui], override_disabled);
            if !fuzzy_eq(curr, shrunk, 0.0) {
                delta_applied += curr - shrunk;
                next[ui] = shrunk;
                if round3(delta_applied) >= round3(delta.abs()) {
                    break;
                }
            }
            idx += if delta < 0.0 { -1 } else { 1 };
        }
    }

    if prev_layout
        .iter()
        .zip(next.iter())
        .all(|(a, b)| fuzzy_eq(*a, *b, 0.0))
    {
        return prev_layout.to_vec();
    }

    // Grow panels on the expanding side, redistributing overflow if capped.
    {
        let expand_idx = if delta < 0.0 {
            second_pivot
        } else {
            first_pivot
        };
        let curr = initial_layout[expand_idx];
        let target = curr + delta_applied;
        let grown = resize_panel(curr, target, constraints[expand_idx], override_disabled);
        next[expand_idx] = grown;
        if !fuzzy_eq(grown, target, 0.0) {
            let mut leftover = target - grown;
            let mut idx = expand_idx as isize;
            while idx >= 0 && (idx as usize) < n {
                let ui = idx as usize;
                let base = next[ui];
                let updated =
                    resize_panel(base, base + leftover, constraints[ui], override_disabled);
                if !fuzzy_eq(base, updated, 0.0) {
                    leftover -= updated - base;
                    next[ui] = updated;
                    if fuzzy_eq(leftover, 0.0, 0.0) {
                        break;
                    }
                }
                idx += if delta > 0.0 { -1 } else { 1 };
            }
        }
    }

    let total: f64 = next.iter().sum();
    if !fuzzy_eq(total, 100.0, 0.1) {
        return prev_layout.to_vec();
    }
    next.into_iter().map(round3).collect()
}

/// Computes `aria-valuemin`, `aria-valuemax`, and `aria-valuenow` for the separator
/// preceding panel `panel_index + 1`.
pub fn separator_aria_values(
    layout: &[f64],
    constraints: &[PanelConstraints],
    panel_index: usize,
) -> SeparatorAriaValues {
    let Some(&now) = layout.get(panel_index) else {
        return SeparatorAriaValues {
            value_min: 0.0,
            value_max: 100.0,
            value_now: 0.0,
        };
    };
    let Some(&c) = constraints.get(panel_index) else {
        return SeparatorAriaValues {
            value_min: 0.0,
            value_max: 100.0,
            value_now: round3(now),
        };
    };
    if panel_index + 1 >= layout.len() {
        let min = if c.collapsible {
            c.collapsed_size
        } else {
            c.min_size
        };
        return SeparatorAriaValues {
            value_min: round3(min),
            value_max: round3(c.max_size),
            value_now: round3(now),
        };
    }
    let min_target = if c.collapsible {
        c.collapsed_size
    } else {
        c.min_size
    };
    let pivot = (panel_index, panel_index + 1);
    let min_layout = validate_layout(
        &adjust_layout_by_delta(
            layout,
            constraints,
            pivot,
            layout,
            min_target - now,
            ResizeTrigger::Imperative,
        ),
        constraints,
    );
    let max_layout = validate_layout(
        &adjust_layout_by_delta(
            layout,
            constraints,
            pivot,
            layout,
            c.max_size - now,
            ResizeTrigger::Imperative,
        ),
        constraints,
    );
    SeparatorAriaValues {
        value_min: round3(min_layout[panel_index]),
        value_max: round3(max_layout[panel_index]),
        value_now: round3(now),
    }
}

#[derive(Clone, Debug)]
struct PanelEntry {
    id: String,
    default_size: Option<String>,
    min_size: Option<String>,
    max_size: Option<String>,
    collapsible: bool,
    collapsed_size: Option<String>,
    disabled: bool,
}

impl PanelEntry {
    fn resolve(&self, group_size_px: f64) -> PanelConstraints {
        let min_size = parse_size_pct(self.min_size.as_deref(), group_size_px).unwrap_or(0.0);
        let max_size = parse_size_pct(self.max_size.as_deref(), group_size_px).unwrap_or(100.0);
        let max_size = max_size.max(min_size);
        let collapsed_size =
            parse_size_pct(self.collapsed_size.as_deref(), group_size_px).unwrap_or(0.0);
        PanelConstraints {
            default_size: parse_size_pct(self.default_size.as_deref(), group_size_px),
            min_size,
            max_size,
            collapsible: self.collapsible,
            collapsed_size: collapsed_size.min(min_size),
            disabled: self.disabled,
        }
    }
}

#[derive(Clone, Debug)]
struct HandleEntry {
    id: String,
    disabled: bool,
}

#[derive(Default)]
struct GroupRegistry {
    panels: Vec<PanelEntry>,
    handles: Vec<HandleEntry>,
    /// Last expanded percentage per panel id for `Enter` collapse/expand toggling.
    expanded_sizes: Vec<(String, f64)>,
    /// Cached order of `(is_panel, id)` from DOM measurement to match dynamic insertions.
    dom_panel_ids: Vec<String>,
    dom_handle_ids: Vec<String>,
    /// Handle id -> preceding panel id in DOM order.
    handle_prev_panel: Vec<(String, String)>,
}

impl GroupRegistry {
    fn upsert_panel(&mut self, entry: PanelEntry) {
        if let Some(existing) = self.panels.iter_mut().find(|p| p.id == entry.id) {
            *existing = entry;
        } else {
            self.panels.push(entry);
        }
    }

    fn remove_panel(&mut self, id: &str) {
        self.panels.retain(|p| p.id != id);
        self.dom_panel_ids.retain(|pid| pid != id);
        self.expanded_sizes.retain(|(pid, _)| pid != id);
    }

    fn upsert_handle(&mut self, entry: HandleEntry) {
        if let Some(existing) = self.handles.iter_mut().find(|h| h.id == entry.id) {
            *existing = entry;
        } else {
            self.handles.push(entry);
        }
    }

    fn remove_handle(&mut self, id: &str) {
        self.handles.retain(|h| h.id != id);
        self.dom_handle_ids.retain(|hid| hid != id);
        self.handle_prev_panel.retain(|(hid, _)| hid != id);
    }

    fn ordered_panels(&self) -> Vec<PanelEntry> {
        if self.dom_panel_ids.is_empty() {
            return self.panels.clone();
        }
        let mut out = Vec::with_capacity(self.panels.len());
        for id in &self.dom_panel_ids {
            if let Some(p) = self.panels.iter().find(|p| p.id == *id) {
                out.push(p.clone());
            }
        }
        for p in &self.panels {
            if !out.iter().any(|existing| existing.id == p.id) {
                out.push(p.clone());
            }
        }
        out
    }

    fn ordered_handle_ids(&self) -> Vec<String> {
        if self.dom_handle_ids.is_empty() {
            return self.handles.iter().map(|h| h.id.clone()).collect();
        }
        let mut out = Vec::with_capacity(self.handles.len());
        for id in &self.dom_handle_ids {
            if self.handles.iter().any(|h| h.id == *id) {
                out.push(id.clone());
            }
        }
        for h in &self.handles {
            if !out.iter().any(|existing| existing == &h.id) {
                out.push(h.id.clone());
            }
        }
        out
    }

    fn panel_index_for_handle(&self, handle_id: &str) -> Option<usize> {
        let panels = self.ordered_panels();
        if let Some((_, prev_id)) = self
            .handle_prev_panel
            .iter()
            .find(|(hid, _)| hid == handle_id)
        {
            return panels.iter().position(|p| p.id == *prev_id);
        }
        let handle_idx = self
            .ordered_handle_ids()
            .iter()
            .position(|h| h == handle_id)?;
        (handle_idx < panels.len()).then_some(handle_idx)
    }

    fn expanded_size(&self, panel_id: &str) -> Option<f64> {
        self.expanded_sizes
            .iter()
            .find(|(id, _)| id == panel_id)
            .map(|(_, size)| *size)
    }

    fn set_expanded_size(&mut self, panel_id: &str, size: f64) {
        if let Some((_, slot)) = self
            .expanded_sizes
            .iter_mut()
            .find(|(id, _)| id == panel_id)
        {
            *slot = size;
        } else {
            self.expanded_sizes.push((panel_id.to_string(), size));
        }
    }
}

#[derive(Clone, Copy)]
struct ResizableContext {
    orientation: ReadSignal<ResizableOrientation>,
    group_disabled: ReadSignal<bool>,
    registry: Signal<Rc<RefCell<GroupRegistry>>>,
    layout: Signal<Vec<f64>>,
    layout_ids: Signal<Vec<String>>,
    group_size_px: Signal<f64>,
    group_el: Signal<Option<HtmlElement>>,
    dragging: Signal<bool>,
    version: Signal<u64>,
    on_layout_change: Option<EventHandler<Vec<f64>>>,
}

impl ResizableContext {
    fn sync_from_dom(mut self) {
        if !BROWSER {
            return;
        }
        let Some(el) = self.group_el.peek().clone() else {
            return;
        };
        let orientation = *self.orientation.peek();
        let Ok(children) =
            el.query_selector_all(":scope > [data-panel], :scope > [data-separator]")
        else {
            return;
        };
        let mut dom_panel_ids = Vec::new();
        let mut dom_handle_ids = Vec::new();
        let mut handle_prev_panel = Vec::new();
        let mut last_panel_id: Option<String> = None;
        let mut panel_sum_px = 0.0;

        for i in 0..children.length() {
            let Some(node) = children.get(i) else {
                continue;
            };
            let Ok(child) = node.dyn_into::<HtmlElement>() else {
                continue;
            };
            let id = child.id();
            if child.has_attribute("data-panel") {
                let rect = child.get_bounding_client_rect();
                panel_sum_px += match orientation {
                    ResizableOrientation::Horizontal => rect.width(),
                    ResizableOrientation::Vertical => rect.height(),
                };
                if !id.is_empty() {
                    last_panel_id = Some(id.clone());
                    dom_panel_ids.push(id);
                }
            } else if child.has_attribute("data-separator") && !id.is_empty() {
                dom_handle_ids.push(id.clone());
                if let Some(prev) = &last_panel_id {
                    handle_prev_panel.push((id, prev.clone()));
                }
            }
        }

        let reg_rc = self.registry.peek().clone();
        let (ordered, prev_ids) = {
            let mut reg = reg_rc.borrow_mut();
            reg.dom_panel_ids = dom_panel_ids;
            reg.dom_handle_ids = dom_handle_ids;
            reg.handle_prev_panel = handle_prev_panel;
            let ordered = reg.ordered_panels();
            let prev_ids = self.layout_ids.peek().clone();
            (ordered, prev_ids)
        };

        let next_ids: Vec<String> = ordered.iter().map(|p| p.id.clone()).collect();
        let prev_size = *self.group_size_px.peek();
        if panel_sum_px > 0.0 && (panel_sum_px - prev_size).abs() > 0.25 {
            self.group_size_px.set(panel_sum_px);
        }
        let effective_px = if panel_sum_px > 0.0 {
            panel_sum_px
        } else {
            prev_size
        };
        let constraints: Vec<PanelConstraints> =
            ordered.iter().map(|p| p.resolve(effective_px)).collect();

        let next_layout = if next_ids != prev_ids || self.layout.peek().len() != next_ids.len() {
            compute_initial_layout(&constraints)
        } else {
            validate_layout(&self.layout.peek(), &constraints)
        };

        if *self.layout_ids.peek() != next_ids {
            self.layout_ids.set(next_ids);
        }
        if *self.layout.peek() != next_layout {
            self.layout.set(next_layout);
        }
        let _ = self.version.try_write().map(|mut v| *v = v.wrapping_add(1));
    }

    fn measure_group_size_px(&self) -> f64 {
        let Some(el) = self.group_el.peek().clone() else {
            return *self.group_size_px.peek();
        };
        let orientation = *self.orientation.peek();
        let Ok(panels) = el.query_selector_all(":scope > [data-panel]") else {
            return *self.group_size_px.peek();
        };
        let mut sum = 0.0;
        for i in 0..panels.length() {
            let Some(node) = panels.get(i) else {
                continue;
            };
            if let Ok(panel) = node.dyn_into::<HtmlElement>() {
                let rect = panel.get_bounding_client_rect();
                sum += match orientation {
                    ResizableOrientation::Horizontal => rect.width(),
                    ResizableOrientation::Vertical => rect.height(),
                };
            }
        }
        if sum > 0.0 {
            sum
        } else {
            *self.group_size_px.peek()
        }
    }

    fn current_constraints(&self) -> (Vec<PanelEntry>, Vec<PanelConstraints>, Vec<f64>) {
        let reg_rc = self.registry.peek().clone();
        let panels = reg_rc.borrow().ordered_panels();
        let size_px = self.measure_group_size_px();
        let constraints: Vec<PanelConstraints> =
            panels.iter().map(|p| p.resolve(size_px)).collect();
        let current = self.layout.peek().clone();
        let layout = if current.len() == constraints.len() {
            current
        } else {
            compute_initial_layout(&constraints)
        };
        (panels, constraints, layout)
    }

    fn apply_layout(mut self, next: Vec<f64>, ids: Vec<String>) {
        if *self.layout.peek() == next && *self.layout_ids.peek() == ids {
            return;
        }
        self.layout_ids.set(ids);
        self.layout.set(next.clone());
        let _ = self.version.try_write().map(|mut v| *v = v.wrapping_add(1));
        if let Some(cb) = &self.on_layout_change {
            cb.call(next);
        }
    }

    fn resize_by_handle(self, handle_id: &str, delta_pct: f64, trigger: ResizeTrigger) {
        let reg_rc = self.registry.peek().clone();
        let Some(panel_idx) = reg_rc.borrow().panel_index_for_handle(handle_id) else {
            return;
        };
        let (panels, constraints, layout) = self.current_constraints();
        if panel_idx + 1 >= panels.len() {
            return;
        }
        let ids: Vec<String> = panels.iter().map(|p| p.id.clone()).collect();
        let next = adjust_layout_by_delta(
            &layout,
            &constraints,
            (panel_idx, panel_idx + 1),
            &layout,
            delta_pct,
            trigger,
        );
        self.apply_layout(next, ids);
    }

    fn toggle_collapse_by_handle(self, handle_id: &str) {
        let reg_rc = self.registry.peek().clone();
        let Some(panel_idx) = reg_rc.borrow().panel_index_for_handle(handle_id) else {
            return;
        };
        let (panels, constraints, layout) = self.current_constraints();
        if panel_idx + 1 >= panels.len() {
            return;
        }
        let c = constraints[panel_idx];
        if !c.collapsible {
            return;
        }
        let panel_id = &panels[panel_idx].id;
        let current = layout[panel_idx];
        let target = if fuzzy_eq(current, c.collapsed_size, 0.0) {
            reg_rc
                .borrow()
                .expanded_size(panel_id)
                .unwrap_or(c.min_size)
        } else {
            reg_rc.borrow_mut().set_expanded_size(panel_id, current);
            c.collapsed_size
        };
        let ids: Vec<String> = panels.iter().map(|p| p.id.clone()).collect();
        let next = adjust_layout_by_delta(
            &layout,
            &constraints,
            (panel_idx, panel_idx + 1),
            &layout,
            target - current,
            ResizeTrigger::Keyboard,
        );
        self.apply_layout(next, ids);
    }

    fn reset_by_handle(self, handle_id: &str) {
        let reg_rc = self.registry.peek().clone();
        let Some(panel_idx) = reg_rc.borrow().panel_index_for_handle(handle_id) else {
            return;
        };
        let (panels, constraints, layout) = self.current_constraints();
        if panel_idx + 1 >= panels.len() {
            return;
        }
        let c = constraints[panel_idx];
        let Some(default_size) = c.default_size else {
            return;
        };
        let ids: Vec<String> = panels.iter().map(|p| p.id.clone()).collect();
        let next = adjust_layout_by_delta(
            &layout,
            &constraints,
            (panel_idx, panel_idx + 1),
            &layout,
            default_size - layout[panel_idx],
            ResizeTrigger::Imperative,
        );
        self.apply_layout(next, ids);
    }

    fn focus_adjacent_handle(self, current_id: &str, backwards: bool) {
        if !BROWSER {
            return;
        }
        let reg_rc = self.registry.peek().clone();
        let enabled_ids: Vec<String> = {
            let reg = reg_rc.borrow();
            reg.ordered_handle_ids()
                .into_iter()
                .filter(|id| {
                    reg.handles
                        .iter()
                        .find(|h| h.id == *id)
                        .is_some_and(|h| !h.disabled)
                })
                .collect()
        };
        if enabled_ids.len() < 2 {
            return;
        }
        let Some(pos) = enabled_ids.iter().position(|id| id == current_id) else {
            return;
        };
        let next_pos = if backwards {
            if pos == 0 {
                enabled_ids.len() - 1
            } else {
                pos - 1
            }
        } else {
            (pos + 1) % enabled_ids.len()
        };
        if let Some(target) = dom::document()
            .and_then(|d| d.get_element_by_id(&enabled_ids[next_pos]))
            .and_then(|e| e.dyn_into::<HtmlElement>().ok())
        {
            let opts = FocusOptions::new();
            opts.set_prevent_scroll(true);
            let _ = target.focus_with_options(&opts);
        }
    }

    fn panel_flex_grow(&self, panel_id: &str, default_size: Option<&str>) -> String {
        let _ = (self.version)();
        let ids = self.layout_ids.read();
        let layout = self.layout.read();
        if let Some(idx) = ids.iter().position(|id| id == panel_id)
            && let Some(&pct) = layout.get(idx)
        {
            return fmt_num(pct);
        }
        drop(ids);
        drop(layout);
        if let Some(parsed) = parse_size_pct(default_size, *self.group_size_px.peek()) {
            return fmt_num(parsed);
        }
        "1".to_string()
    }

    fn separator_info(&self, handle_id: &str) -> (Option<String>, SeparatorAriaValues) {
        let _ = (self.version)();
        let reg_rc = self.registry.peek().clone();
        let reg = reg_rc.borrow();
        let panels = reg.ordered_panels();
        let Some(idx) = reg.panel_index_for_handle(handle_id) else {
            return (
                None,
                SeparatorAriaValues {
                    value_min: 0.0,
                    value_max: 100.0,
                    value_now: 0.0,
                },
            );
        };
        let controls = panels.get(idx).map(|p| p.id.clone());
        let size_px = *self.group_size_px.peek();
        let constraints: Vec<PanelConstraints> =
            panels.iter().map(|p| p.resolve(size_px)).collect();
        // During single-pass SSR the following panel has not registered yet; avoid normalizing
        // the lone preceding panel to 100%.
        if idx + 1 >= panels.len() {
            let c = constraints[idx];
            let value_min = if c.collapsible {
                c.collapsed_size
            } else {
                c.min_size
            };
            let value_now = c
                .default_size
                .unwrap_or(value_min)
                .clamp(value_min, c.max_size);
            return (
                controls,
                SeparatorAriaValues {
                    value_min: round3(value_min),
                    value_max: round3(c.max_size),
                    value_now: round3(value_now),
                },
            );
        }
        let ids = self.layout_ids.read();
        let layout_sig = self.layout.read();
        let layout = if *ids == panels.iter().map(|p| p.id.clone()).collect::<Vec<_>>()
            && layout_sig.len() == constraints.len()
        {
            layout_sig.clone()
        } else {
            compute_initial_layout(&constraints)
        };
        let values = separator_aria_values(&layout, &constraints, idx);
        (controls, values)
    }
}

fn find_attr_text(attrs: &[Attribute], name: &str) -> Option<String> {
    attrs.iter().find_map(|attr| match &attr.value {
        AttributeValue::Text(text) if attr.name == name => Some(text.clone()),
        _ => None,
    })
}

/// Container that lays out [`ResizablePanel`] children separated by [`ResizableHandle`]s.
#[component]
pub fn ResizablePanelGroup(
    /// Layout axis: horizontal (side by side) or vertical (stacked).
    #[props(default)]
    orientation: ReadSignal<ResizableOrientation>,
    /// Optional explicit DOM id for the panel group.
    #[props(default)]
    id: Option<String>,
    /// Disables resizing across all handles in this group.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Called whenever user interaction updates panel percentages.
    #[props(default)]
    on_layout_change: Option<EventHandler<Vec<f64>>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let generated_id = crate::id::use_instance_id("cojeev-resizable-group");
    let group_id = find_attr_text(&attributes, "id")
        .or(id)
        .unwrap_or(generated_id);
    let registry = use_signal(|| Rc::new(RefCell::new(GroupRegistry::default())));
    let layout = use_signal(Vec::<f64>::new);
    let layout_ids = use_signal(Vec::<String>::new);
    let group_size_px = use_signal(|| 0.0_f64);
    let mut group_el = use_signal(|| None::<HtmlElement>);
    let dragging = use_signal(|| false);
    let version = use_signal(|| 0u64);

    let ctx = ResizableContext {
        orientation,
        group_disabled: disabled,
        registry,
        layout,
        layout_ids,
        group_size_px,
        group_el,
        dragging,
        version,
        on_layout_change,
    };
    use_context_provider(|| ctx);

    let morph = use_morph(MorphCategory::Cards);
    let on_resize = use_callback(move |()| ctx.sync_from_dom());
    let resize_guard = use_behaviour(move |el: HtmlElement| {
        let observer = Resizes::new(move |_| on_resize.call(()));
        if let Some(obs) = &observer {
            obs.observe(&el);
        }
        observer
    });

    use_effect(move || {
        let _ = orientation();
        let _ = group_el();
        ctx.sync_from_dom();
    });

    let current_orientation = orientation();
    let is_dragging = dragging();
    let mut base = attributes!(div {
        id: group_id.clone(),
        class: current_orientation.group_class(is_dragging),
        "data-group": "true",
        "data-slot": "resizable",
        "data-part": "root",
        "data-resizable": "",
        "data-testid": group_id,
        onmounted: move |evt| {
            if let Some(el) = evt
                .data()
                .downcast::<web_sys::Element>()
                .and_then(|e| e.clone().dyn_into::<HtmlElement>().ok())
            {
                group_el.set(Some(el));
                ctx.sync_from_dom();
            }
            morph.call(evt.clone());
            resize_guard.call(evt);
        },
    });
    base.push(style("width", "100%"));
    base.push(style("height", "var(--h,240px)"));
    base.push(style("overflow", "hidden"));
    base.push(style("display", "flex"));
    base.push(style(
        "flex-direction",
        current_orientation.flex_direction(),
    ));
    base.push(style("flex-wrap", "nowrap"));
    base.push(style(
        "touch-action",
        current_orientation.group_touch_action(),
    ));

    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// One resizable pane inside a [`ResizablePanelGroup`].
#[component]
pub fn ResizablePanel(
    /// Optional explicit DOM id referenced by `aria-controls` on the adjacent handle.
    #[props(default)]
    id: Option<String>,
    /// Initial size such as `"35%"` or `"160px"`.
    #[props(default)]
    default_size: Option<String>,
    /// Minimum expanded size (defaults to `"15%"`).
    #[props(default)]
    min_size: Option<String>,
    /// Maximum expanded size (defaults to `"85%"`).
    #[props(default)]
    max_size: Option<String>,
    /// Enables collapsing to `collapsed_size` on `Enter` or drag past midpoint.
    #[props(default)]
    collapsible: bool,
    /// Size when collapsed (defaults to `"0%"`).
    #[props(default)]
    collapsed_size: Option<String>,
    /// Prevents user resizing of this panel.
    #[props(default)]
    disabled: ReadSignal<bool>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let ctx = use_context::<ResizableContext>();
    let generated_id = crate::id::use_instance_id("cojeev-resizable-panel");
    let panel_id = find_attr_text(&attributes, "id")
        .or(id)
        .unwrap_or(generated_id);
    let resolved_min = min_size.unwrap_or_else(|| DEFAULT_MIN_SIZE.to_string());
    let resolved_max = max_size.unwrap_or_else(|| DEFAULT_MAX_SIZE.to_string());
    let resolved_collapsed = collapsed_size.unwrap_or_else(|| DEFAULT_COLLAPSED_SIZE.to_string());
    let viewport_label = find_attr_text(&attributes, "aria-label")
        .unwrap_or_else(|| "Resizable panel content".to_string());

    let entry = PanelEntry {
        id: panel_id.clone(),
        default_size: default_size.clone(),
        min_size: Some(resolved_min),
        max_size: Some(resolved_max),
        collapsible,
        collapsed_size: Some(resolved_collapsed),
        disabled: disabled(),
    };

    // Register synchronously during first render so SSR handles see preceding panels.
    use_hook({
        let reg_rc = ctx.registry.peek().clone();
        let entry = entry.clone();
        move || {
            reg_rc.borrow_mut().upsert_panel(entry);
        }
    });

    // Keep registration synchronized if constraints or disabled change.
    let panel_id_for_drop = panel_id.clone();
    let reg_for_drop = ctx.registry.peek().clone();
    let mut ver_for_drop = ctx.version;
    use_drop(move || {
        reg_for_drop.borrow_mut().remove_panel(&panel_id_for_drop);
        let _ = ver_for_drop.try_write().map(|mut v| *v = v.wrapping_add(1));
    });

    use_effect({
        let mut entry = entry.clone();
        move || {
            entry.disabled = disabled();
            ctx.registry.peek().borrow_mut().upsert_panel(entry.clone());
            ctx.sync_from_dom();
        }
    });

    let flex_grow = ctx.panel_flex_grow(&panel_id, default_size.as_deref());
    let orientation = (ctx.orientation)();

    let mut outer_base = attributes!(div {
        id: panel_id.clone(),
        "data-panel": "true",
        "data-slot": "resizable-panel",
        "data-part": "content",
        "data-testid": panel_id,
        "data-disabled": disabled().then_some("true"),
    });
    outer_base.push(style("min-height", "0"));
    outer_base.push(style("max-height", "100%"));
    outer_base.push(style("height", "auto"));
    outer_base.push(style("min-width", "0"));
    outer_base.push(style("max-width", "100%"));
    outer_base.push(style("width", "auto"));
    outer_base.push(style("border", "none"));
    outer_base.push(style("border-width", "0"));
    outer_base.push(style("padding", "0"));
    outer_base.push(style("margin", "0"));
    outer_base.push(style("display", "flex"));
    outer_base.push(style("flex-basis", "0"));
    outer_base.push(style("flex-shrink", "1"));
    outer_base.push(style("overflow", "visible"));
    outer_base.push(style("flex-grow", flex_grow));

    let inner_style = format!(
        "max-height:100%;max-width:100%;flex-grow:1;overflow:auto;touch-action:{};",
        orientation.group_touch_action()
    );
    let viewport_attrs = vec![Attribute::new("aria-label", viewport_label, None, false)];
    let viewport_wrapper = use_callback(|vp: Element| {
        rsx! {
            {vp}
            ScrollBar { orientation: ScrollOrientation::Horizontal }
        }
    });

    rsx! {
        div { ..merge(vec![outer_base, attributes]),
            div {
                class: "v-resizable__pane min-w-0 overflow-hidden",
                style: "{inner_style}",
                ScrollArea {
                    variant: ScrollAreaVariant::Plain,
                    class: "v-resizable__scroll",
                    viewport_attributes: viewport_attrs,
                    viewport_wrapper,
                    {children}
                }
            }
        }
    }
}

struct ActiveDrag {
    handle_el: HtmlElement,
    pointer_id: i32,
    _move_listener: Listener,
    _up_listener: Listener,
    _cancel_listener: Listener,
}

impl Drop for ActiveDrag {
    fn drop(&mut self) {
        let _ = self.handle_el.release_pointer_capture(self.pointer_id);
        set_global_cursor(None);
    }
}

struct HandleListeners {
    _pointerdown: Listener,
    active_drag: Rc<RefCell<Option<ActiveDrag>>>,
}

impl Drop for HandleListeners {
    fn drop(&mut self) {
        self.active_drag.borrow_mut().take();
        set_global_cursor(None);
    }
}

/// Interactive separator handle that resizes the two adjacent [`ResizablePanel`]s.
#[component]
pub fn ResizableHandle(
    /// Optional explicit DOM id for the separator.
    #[props(default)]
    id: Option<String>,
    /// Shows the visual grip indicator when `true`.
    #[props(default = true)]
    with_handle: bool,
    /// Disables pointer and keyboard resizing on this handle.
    #[props(default)]
    disabled: ReadSignal<bool>,
    /// Disables double-clicking the handle to reset the preceding panel to its `default_size`.
    #[props(default)]
    disable_double_click: bool,
    /// Optional keyboard handler invoked alongside the handle's built-in resize keys.
    #[props(default)]
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    /// Optional focus handler invoked when the handle receives focus.
    #[props(default)]
    onfocus: Option<EventHandler<FocusEvent>>,
    /// Optional blur handler invoked when the handle loses focus.
    #[props(default)]
    onblur: Option<EventHandler<FocusEvent>>,
    /// Optional double-click handler invoked alongside default reset behaviour.
    #[props(default)]
    ondoubleclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let ctx = use_context::<ResizableContext>();
    let generated_id = crate::id::use_instance_id("cojeev-resizable-handle");
    let handle_id = find_attr_text(&attributes, "id")
        .or(id)
        .unwrap_or(generated_id);
    let mut hovered = use_signal(|| false);
    let mut focused = use_signal(|| false);
    let mut active = use_signal(|| false);

    let entry = HandleEntry {
        id: handle_id.clone(),
        disabled: disabled(),
    };
    use_hook({
        let reg_rc = ctx.registry.peek().clone();
        let entry = entry.clone();
        move || {
            reg_rc.borrow_mut().upsert_handle(entry);
        }
    });

    let handle_id_for_drop = handle_id.clone();
    let reg_for_drop = ctx.registry.peek().clone();
    let mut ver_for_drop = ctx.version;
    let mut ctx_dragging_drop = ctx.dragging;
    use_drop(move || {
        reg_for_drop.borrow_mut().remove_handle(&handle_id_for_drop);
        let _ = ver_for_drop.try_write().map(|mut v| *v = v.wrapping_add(1));
        if *active.peek() {
            let _ = ctx_dragging_drop.try_write().map(|mut d| *d = false);
        }
    });

    use_effect({
        let mut entry = entry.clone();
        move || {
            entry.disabled = disabled();
            ctx.registry
                .peek()
                .borrow_mut()
                .upsert_handle(entry.clone());
            ctx.sync_from_dom();
        }
    });

    let on_drag_start = use_callback(move |()| {
        let mut ctx_dragging = ctx.dragging;
        let _ = ctx_dragging.try_write().map(|mut d| *d = true);
        let _ = active.try_write().map(|mut a| *a = true);
    });
    let on_drag_layout = use_callback(move |(next, ids): (Vec<f64>, Vec<String>)| {
        ctx.apply_layout(next, ids);
    });
    let on_drag_end = use_callback(move |()| {
        let mut ctx_dragging = ctx.dragging;
        let _ = ctx_dragging.try_write().map(|mut d| *d = false);
        let _ = active.try_write().map(|mut a| *a = false);
    });

    let handle_id_for_drag = handle_id.clone();
    let drag_behaviour = use_behaviour(move |el: HtmlElement| {
        let active_drag: Rc<RefCell<Option<ActiveDrag>>> = Rc::new(RefCell::new(None));
        let active_drag_down = active_drag.clone();
        let el_for_down = el.clone();
        let handle_id = handle_id_for_drag.clone();

        let pointerdown = dom::listen_active(&el, "pointerdown", move |evt: PointerEvent| {
            if evt.default_prevented() {
                return;
            }
            if evt.pointer_type() == "mouse" && evt.button() > 0 {
                return;
            }
            let reg_rc = ctx.registry.peek().clone();
            if *disabled.peek() || *ctx.group_disabled.peek() {
                return;
            }
            let Some(panel_idx) = reg_rc.borrow().panel_index_for_handle(&handle_id) else {
                return;
            };
            let (panels, constraints, initial_layout) = ctx.current_constraints();
            if panel_idx + 1 >= panels.len() {
                return;
            }
            let panel_ids: Vec<String> = panels.iter().map(|p| p.id.clone()).collect();
            let group_size_px = ctx.measure_group_size_px();
            if group_size_px <= 0.0 {
                return;
            }
            let orientation = *ctx.orientation.peek();
            let (start_x, start_y) = dom::position(&evt);
            let pointer_id = evt.pointer_id();
            evt.prevent_default();

            let opts = FocusOptions::new();
            opts.set_prevent_scroll(true);
            let _ =
                js_sys::Reflect::set(&opts, &JsValue::from_str("focusVisible"), &JsValue::FALSE);
            let _ = el_for_down.focus_with_options(&opts);
            let _ = el_for_down.set_pointer_capture(pointer_id);

            set_global_cursor(Some(orientation));

            on_drag_start.call(());

            let Some(win) = dom::window() else {
                return;
            };
            let prev_layout = Rc::new(RefCell::new(initial_layout.clone()));
            let prev_layout_move = prev_layout.clone();
            let constraints_move = constraints.clone();
            let initial_move = initial_layout.clone();
            let panel_ids_move = panel_ids.clone();

            let move_listener = dom::listen(&win, "pointermove", move |move_evt: PointerEvent| {
                if *disabled.peek()
                    || *ctx.group_disabled.peek()
                    || move_evt.pointer_id() != pointer_id
                {
                    return;
                }
                let (x, y) = dom::position(&move_evt);
                let delta_px = match orientation {
                    ResizableOrientation::Horizontal => x - start_x,
                    ResizableOrientation::Vertical => y - start_y,
                };
                let delta_pct = (delta_px / group_size_px) * 100.0;
                let next = {
                    let prev = prev_layout_move.borrow();
                    adjust_layout_by_delta(
                        &initial_move,
                        &constraints_move,
                        (panel_idx, panel_idx + 1),
                        &prev,
                        delta_pct,
                        ResizeTrigger::Pointer,
                    )
                };
                *prev_layout_move.borrow_mut() = next.clone();
                on_drag_layout.call((next, panel_ids_move.clone()));
            });

            let finish_up = {
                let active_drag_up = active_drag_down.clone();
                Rc::new(move |end_evt: PointerEvent| {
                    if end_evt.pointer_id() != pointer_id {
                        return;
                    }
                    on_drag_end.call(());
                    active_drag_up.borrow_mut().take();
                })
            };
            let finish_cancel = finish_up.clone();
            let up_listener = dom::listen(&win, "pointerup", move |e: PointerEvent| finish_up(e));
            let cancel_listener = dom::listen(&win, "pointercancel", move |e: PointerEvent| {
                finish_cancel(e)
            });

            active_drag_down.borrow_mut().replace(ActiveDrag {
                handle_el: el_for_down.clone(),
                pointer_id,
                _move_listener: move_listener,
                _up_listener: up_listener,
                _cancel_listener: cancel_listener,
            });
        });

        HandleListeners {
            _pointerdown: pointerdown,
            active_drag,
        }
    });

    let is_disabled = disabled() || (ctx.group_disabled)();
    let orientation = (ctx.orientation)();
    let (controls_id, aria_values) = ctx.separator_info(&handle_id);

    let separator_state = if is_disabled {
        "disabled"
    } else if active() {
        "active"
    } else if focused() {
        "focus"
    } else if hovered() {
        "hover"
    } else {
        "inactive"
    };

    let handle_id_key = handle_id.clone();
    let handle_id_dbl = handle_id.clone();
    let mut base = attributes!(div {
        id: handle_id.clone(),
        role: "separator",
        class: "v-resizable__handle grid place-items-center touch-none shrink-0 basis-2",
        "data-slot": "resizable-handle",
        "data-part": "thumb",
        "data-separator": separator_state,
        "data-testid": handle_id,
        "data-with-handle": with_handle.then_some("true"),
        "aria-controls": (!is_disabled).then_some(controls_id).flatten(),
        "aria-disabled": is_disabled.then_some("true"),
        "aria-orientation": orientation.separator_aria_orientation(),
        "aria-valuemin": (!is_disabled).then(|| fmt_num(aria_values.value_min)),
        "aria-valuemax": (!is_disabled).then(|| fmt_num(aria_values.value_max)),
        "aria-valuenow": (!is_disabled).then(|| fmt_num(aria_values.value_now)),
        tabindex: (!is_disabled).then_some("0"),
        onmounted: drag_behaviour,
        onpointerenter: move |_| {
            let _ = hovered.try_write().map(|mut h| *h = true);
            if !*disabled.peek() && !*ctx.group_disabled.peek() {
                set_global_cursor(Some(*ctx.orientation.peek()));
            }
        },
        onpointerleave: move |_| {
            let _ = hovered.try_write().map(|mut h| *h = false);
            if !*active.peek() {
                set_global_cursor(None);
            }
        },
        onfocus: move |evt| {
            let _ = focused.try_write().map(|mut f| *f = true);
            if let Some(cb) = &onfocus {
                cb.call(evt);
            }
        },
        onblur: move |evt| {
            let _ = focused.try_write().map(|mut f| *f = false);
            if let Some(cb) = &onblur {
                cb.call(evt);
            }
        },
        ondoubleclick: move |evt: MouseEvent| {
            if *disabled.peek() || *ctx.group_disabled.peek() { return; }
            if let Some(cb) = &ondoubleclick {
                cb.call(evt.clone());
            }
            if !super::event_helpers::is_mouse_default_prevented(&evt) && !disable_double_click {
                ctx.reset_by_handle(&handle_id_dbl);
            }
        },
        onkeydown: move |evt: KeyboardEvent| {
            if *disabled.peek() || *ctx.group_disabled.peek() { return; }
            if let Some(cb) = &onkeydown {
                cb.call(evt.clone());
            }
            if super::event_helpers::is_key_default_prevented(&evt) {
                return;
            }
            let mods = evt.modifiers();
            if mods.ctrl() || mods.meta() || mods.alt() {
                return;
            }
            let step = if mods.shift() {
                KEYBOARD_LARGE_STEP_PCT
            } else {
                KEYBOARD_STEP_PCT
            };
            let current_orientation = *ctx.orientation.peek();
            match evt.key() {
                Key::ArrowLeft => {
                    evt.prevent_default();
                    if current_orientation == ResizableOrientation::Horizontal {
                        ctx.resize_by_handle(&handle_id_key, -step, ResizeTrigger::Keyboard);
                    }
                }
                Key::ArrowRight => {
                    evt.prevent_default();
                    if current_orientation == ResizableOrientation::Horizontal {
                        ctx.resize_by_handle(&handle_id_key, step, ResizeTrigger::Keyboard);
                    }
                }
                Key::ArrowUp => {
                    evt.prevent_default();
                    if current_orientation == ResizableOrientation::Vertical {
                        ctx.resize_by_handle(&handle_id_key, -step, ResizeTrigger::Keyboard);
                    }
                }
                Key::ArrowDown => {
                    evt.prevent_default();
                    if current_orientation == ResizableOrientation::Vertical {
                        ctx.resize_by_handle(&handle_id_key, step, ResizeTrigger::Keyboard);
                    }
                }
                Key::Home => {
                    evt.prevent_default();
                    ctx.resize_by_handle(&handle_id_key, -100.0, ResizeTrigger::Keyboard);
                }
                Key::End => {
                    evt.prevent_default();
                    ctx.resize_by_handle(&handle_id_key, 100.0, ResizeTrigger::Keyboard);
                }
                Key::Enter => {
                    evt.prevent_default();
                    ctx.toggle_collapse_by_handle(&handle_id_key);
                }
                Key::F6 => {
                    evt.prevent_default();
                    ctx.focus_adjacent_handle(&handle_id_key, mods.shift());
                }
                _ => {}
            }
        },
    });
    base.push(style("flex-basis", "auto"));
    base.push(style("flex-grow", "0"));
    base.push(style("flex-shrink", "0"));
    base.push(style("touch-action", "none"));
    if is_disabled {
        base.push(style("cursor", "not-allowed"));
    }

    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pct(min: f64, max: f64) -> PanelConstraints {
        PanelConstraints {
            default_size: None,
            min_size: min,
            max_size: max,
            collapsible: false,
            collapsed_size: 0.0,
            disabled: false,
        }
    }

    #[test]
    fn parses_percentage_pixel_and_bare_sizes() {
        assert_eq!(parse_size_pct(Some("35%"), 400.0), Some(35.0));
        assert_eq!(parse_size_pct(Some("100px"), 400.0), Some(25.0));
        assert_eq!(parse_size_pct(Some("100px"), 0.0), None);
        assert_eq!(parse_size_pct(Some("42.5"), 400.0), Some(42.5));
        assert_eq!(parse_size_pct(Some("150%"), 400.0), Some(100.0));
        assert_eq!(parse_size_pct(Some("-5%"), 400.0), Some(0.0));
        assert_eq!(parse_size_pct(None, 400.0), None);
        assert_eq!(parse_size_pct(Some(""), 400.0), None);
    }

    #[test]
    fn formats_numbers_without_trailing_zero_or_negative_zero() {
        assert_eq!(fmt_num(35.0), "35");
        assert_eq!(fmt_num(-0.0), "0");
        assert_eq!(fmt_num(33.3333), "33.333");
        assert_eq!(fmt_num(12.5), "12.5");
    }

    #[test]
    fn computes_initial_layout_defaults_and_even_split() {
        let equal = compute_initial_layout(&[pct(10.0, 90.0), pct(10.0, 90.0)]);
        assert_eq!(equal, vec![50.0, 50.0]);

        let mixed = compute_initial_layout(&[
            PanelConstraints {
                default_size: Some(30.0),
                ..pct(10.0, 90.0)
            },
            pct(10.0, 90.0),
            pct(10.0, 90.0),
        ]);
        assert_eq!(mixed, vec![30.0, 35.0, 35.0]);
    }

    #[test]
    fn validates_and_redistributes_non_100_or_out_of_bounds_layout() {
        let constraints = [pct(20.0, 80.0), pct(25.0, 80.0)];
        let normalized = validate_layout(&[10.0, 90.0], &constraints);
        assert_eq!(normalized, vec![20.0, 80.0]);

        let scaled = validate_layout(&[10.0, 10.0], &constraints);
        assert_eq!(scaled, vec![50.0, 50.0]);
    }

    #[test]
    fn adjusts_layout_with_min_max_clamping_and_three_panel_cascade() {
        let two = [pct(20.0, 85.0), pct(25.0, 85.0)];
        let right = adjust_layout_by_delta(
            &[35.0, 65.0],
            &two,
            (0, 1),
            &[35.0, 65.0],
            50.0,
            ResizeTrigger::Pointer,
        );
        assert_eq!(right, vec![75.0, 25.0]);

        let left = adjust_layout_by_delta(
            &[35.0, 65.0],
            &two,
            (0, 1),
            &[35.0, 65.0],
            -50.0,
            ResizeTrigger::Pointer,
        );
        assert_eq!(left, vec![20.0, 80.0]);

        // Dragging separator 0 right cascades past panel 1's min into panel 2.
        let three = [pct(10.0, 90.0), pct(20.0, 90.0), pct(20.0, 90.0)];
        let cascaded = adjust_layout_by_delta(
            &[30.0, 30.0, 40.0],
            &three,
            (0, 1),
            &[30.0, 30.0, 40.0],
            20.0,
            ResizeTrigger::Pointer,
        );
        assert_eq!(cascaded, vec![50.0, 20.0, 30.0]);
    }

    #[test]
    fn collapsible_snaps_on_pointer_and_jumps_on_keyboard() {
        let constraints = [
            PanelConstraints {
                default_size: Some(25.0),
                min_size: 20.0,
                max_size: 60.0,
                collapsible: true,
                collapsed_size: 0.0,
                disabled: false,
            },
            pct(20.0, 100.0),
        ];

        // Keyboard shrink from minSize jumps straight to collapsedSize.
        let collapsed = adjust_layout_by_delta(
            &[20.0, 80.0],
            &constraints,
            (0, 1),
            &[20.0, 80.0],
            -5.0,
            ResizeTrigger::Keyboard,
        );
        assert_eq!(collapsed, vec![0.0, 100.0]);

        // Keyboard expand from collapsedSize jumps straight to minSize.
        let expanded = adjust_layout_by_delta(
            &[0.0, 100.0],
            &constraints,
            (0, 1),
            &[0.0, 100.0],
            5.0,
            ResizeTrigger::Keyboard,
        );
        assert_eq!(expanded, vec![20.0, 80.0]);

        // Pointer drag halfway doesn't expand; past midpoint snaps to minSize.
        let stayed = adjust_layout_by_delta(
            &[0.0, 100.0],
            &constraints,
            (0, 1),
            &[0.0, 100.0],
            8.0,
            ResizeTrigger::Pointer,
        );
        assert_eq!(stayed, vec![0.0, 100.0]);

        let snapped = adjust_layout_by_delta(
            &[0.0, 100.0],
            &constraints,
            (0, 1),
            &[0.0, 100.0],
            12.0,
            ResizeTrigger::Pointer,
        );
        assert_eq!(snapped, vec![20.0, 80.0]);
    }

    #[test]
    fn disabled_panel_blocks_user_resize_but_allows_imperative() {
        let constraints = [
            PanelConstraints {
                disabled: true,
                ..pct(20.0, 80.0)
            },
            pct(20.0, 80.0),
        ];
        let blocked = adjust_layout_by_delta(
            &[30.0, 70.0],
            &constraints,
            (0, 1),
            &[30.0, 70.0],
            15.0,
            ResizeTrigger::Pointer,
        );
        assert_eq!(blocked, vec![30.0, 70.0]);

        let forced = adjust_layout_by_delta(
            &[30.0, 70.0],
            &constraints,
            (0, 1),
            &[30.0, 70.0],
            15.0,
            ResizeTrigger::Imperative,
        );
        assert_eq!(forced, vec![45.0, 55.0]);
    }

    #[test]
    fn computes_separator_aria_values_with_neighbor_limits() {
        let constraints = [pct(20.0, 85.0), pct(25.0, 85.0)];
        let aria = separator_aria_values(&[35.0, 65.0], &constraints, 0);
        assert_eq!(aria.value_min, 20.0);
        assert_eq!(aria.value_max, 75.0);
        assert_eq!(aria.value_now, 35.0);

        let collapsible = [
            PanelConstraints {
                collapsible: true,
                collapsed_size: 4.0,
                ..pct(20.0, 85.0)
            },
            pct(25.0, 100.0),
        ];
        let aria_c = separator_aria_values(&[35.0, 65.0], &collapsible, 0);
        assert_eq!(aria_c.value_min, 4.0);
        assert_eq!(aria_c.value_max, 75.0);
        assert_eq!(aria_c.value_now, 35.0);
    }
}
