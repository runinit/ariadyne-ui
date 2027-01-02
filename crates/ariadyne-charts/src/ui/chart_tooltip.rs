//! Shared controlled tooltip rendered inside a chart's plot bounds.
//!
//! Coordinates and bounds are local to the enclosing chart plot. The tooltip keeps its visible
//! rows bounded without adding a scrollbar; overflow series remain in assistive text.
//!
//! Ported from `upstream/registry/cojeev/ui/chart-tooltip.tsx`. The `className` prop is forwarded
//! through `attributes` and `valueFormatter` is `Option<Callback<f64, String>>`, defaulting to an
//! en-US locale-style number formatter matching `Number.prototype.toLocaleString()`.

use std::cmp::Ordering;

use crate::attributes::attributes;
use dioxus::prelude::*;

use crate::{
    attributes::{merge, style},
    motion::{BROWSER, use_behaviour, use_choreography},
    ui::{
        Card,
        chart_geometry::{ChartRole, PlotPoint, chart_role_var, format_coord, tooltip_position},
    },
};

#[cfg(target_arch = "wasm32")]
use crate::motion::{
    animation::Transition,
    browser::{
        dom::{self, StyleExt},
        lane::LiveLane,
    },
    choreography,
};
#[cfg(target_arch = "wasm32")]
use std::{cell::Cell, rc::Rc};

/// Presentation mode controlling how [`ChartTooltip`] orders and summarizes series rows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChartTooltipPresentation {
    /// Compare series in their original order.
    #[default]
    Compare,
    /// Show the known subtotal above the series rows.
    Summary,
    /// Rank series from highest to lowest value, placing missing values last.
    Ranked,
}

impl ChartTooltipPresentation {
    /// Returns the `data-presentation` attribute value matching upstream.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Compare => "compare",
            Self::Summary => "summary",
            Self::Ranked => "ranked",
        }
    }
}

/// One series entry displayed inside a [`ChartTooltip`].
#[derive(Clone, Debug, PartialEq)]
pub struct ChartTooltipItem {
    /// Human-readable label for the series.
    pub label: String,
    /// Observed numeric value, or `None` when missing.
    pub value: Option<f64>,
    /// Optional explicit chart role; defaults to cycling through `CHART_ROLES`.
    pub role: Option<ChartRole>,
}

impl ChartTooltipItem {
    /// Creates a tooltip item with the given label and optional numeric value.
    pub fn new(label: impl Into<String>, value: Option<f64>) -> Self {
        Self {
            label: label.into(),
            value,
            role: None,
        }
    }

    /// Assigns an explicit [`ChartRole`] to this entry.
    pub fn with_role(mut self, role: ChartRole) -> Self {
        self.role = Some(role);
        self
    }
}

/// Active point payload displayed by a [`ChartTooltip`].
#[derive(Clone, Debug, PartialEq)]
pub struct ChartTooltipData {
    /// Point or category heading shown at the top of the tooltip.
    pub label: String,
    /// Series observations for this point.
    pub items: Vec<ChartTooltipItem>,
}

impl ChartTooltipData {
    /// Creates an active tooltip payload for a point label and its series items.
    pub fn new(label: impl Into<String>, items: Vec<ChartTooltipItem>) -> Self {
        Self {
            label: label.into(),
            items,
        }
    }
}

/// Local width and height of the plot area containing a [`ChartTooltip`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChartTooltipBounds {
    /// Plot width in CSS pixels.
    pub width: f64,
    /// Plot height in CSS pixels.
    pub height: f64,
}

impl Default for ChartTooltipBounds {
    fn default() -> Self {
        Self {
            width: 320.0,
            height: 280.0,
        }
    }
}

/// Formats a numeric value using en-US grouping and up to three fractional digits, matching the
/// default `value.toLocaleString()` behavior in Chromium.
pub(crate) fn format_tooltip_value(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_string();
    }
    if value.is_infinite() {
        return if value.is_sign_negative() {
            "-∞".to_string()
        } else {
            "∞".to_string()
        };
    }
    let negative = value.is_sign_negative() && value != 0.0;
    let abs = value.abs();
    // Round to 3 decimal places to match JS en-US default maximumFractionDigits: 3.
    let rounded = (abs * 1000.0).round() / 1000.0;
    let raw = format!("{rounded:.3}");
    let (int_part, frac_part) = match raw.split_once('.') {
        Some((i, f)) => {
            let trimmed = f.trim_end_matches('0');
            (i, trimmed)
        }
        None => (raw.as_str(), ""),
    };
    let mut grouped = String::with_capacity(int_part.len() + int_part.len() / 3);
    for (idx, ch) in int_part.chars().enumerate() {
        if idx > 0 && (int_part.len() - idx).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    let mut out = String::with_capacity(grouped.len() + frac_part.len() + 2);
    if negative && (grouped != "0" || !frac_part.is_empty()) {
        out.push('-');
    }
    out.push_str(&grouped);
    if !frac_part.is_empty() {
        out.push('.');
        out.push_str(frac_part);
    }
    out
}

/// Computes the maximum number of visible rows that fit inside the plot height.
pub(crate) fn tooltip_row_limit(
    bounds_height: f64,
    presentation: ChartTooltipPresentation,
) -> usize {
    let summary_offset = if presentation == ChartTooltipPresentation::Summary {
        52.0
    } else {
        0.0
    };
    let raw = ((bounds_height - 80.0 - summary_offset) / 32.0).floor();
    if !raw.is_finite() || raw <= 0.0 {
        0
    } else {
        (raw as usize).min(6)
    }
}

/// Returns rows paired with their original index, sorted descending by value in `Ranked` mode.
pub(crate) fn indexed_rows(
    items: &[ChartTooltipItem],
    presentation: ChartTooltipPresentation,
) -> Vec<(usize, &ChartTooltipItem)> {
    let mut rows: Vec<(usize, &ChartTooltipItem)> = items.iter().enumerate().collect();
    if presentation == ChartTooltipPresentation::Ranked {
        rows.sort_by(|a, b| match (a.1.value, b.1.value) {
            (None, None) => Ordering::Equal,
            (None, Some(_)) => Ordering::Greater,
            (Some(_), None) => Ordering::Less,
            (Some(av), Some(bv)) => bv.partial_cmp(&av).unwrap_or(Ordering::Equal),
        });
    }
    rows
}

/// Counts observed values and sums them without treating missing entries as zero.
pub(crate) fn known_subtotal(rows: &[(usize, &ChartTooltipItem)]) -> (usize, f64) {
    let mut count = 0usize;
    let mut sum = 0.0_f64;
    for (_, item) in rows {
        if let Some(value) = item.value {
            count += 1;
            sum += value;
        }
    }
    (count, sum)
}

/// Formats a zero-padded rank label (`01`, `02`, ...) matching upstream.
pub(crate) fn format_rank(index: usize) -> String {
    format!("{:02}", index + 1)
}

/// Computes the clamped tooltip box width and maximum height inside `bounds`.
pub(crate) fn tooltip_dimensions(bounds: ChartTooltipBounds) -> (f64, f64) {
    let width = 220.0_f64.min((bounds.width - 16.0).max(1.0));
    let max_height = (bounds.height - 16.0).max(1.0);
    (width, max_height)
}

#[cfg(target_arch = "wasm32")]
struct TooltipMotion {
    el: web_sys::HtmlElement,
    x: LiveLane,
    y: LiveLane,
    opacity: LiveLane,
    scale: LiveLane,
    cur_x: Rc<Cell<f64>>,
    cur_y: Rc<Cell<f64>>,
    cur_scale: Rc<Cell<f64>>,
    exit_gen: Rc<Cell<u64>>,
}

#[cfg(target_arch = "wasm32")]
fn paint_tooltip_transform(el: &web_sys::HtmlElement, x: f64, y: f64, scale: f64) {
    let tx = format_coord(x);
    let ty = format_coord(y);
    let value = if (scale - 1.0).abs() <= 1e-4 {
        format!("translateX({tx}px) translateY({ty}px)")
    } else {
        format!("translateX({tx}px) translateY({ty}px) scale({scale})")
    };
    el.style_to("transform", &value);
}

#[cfg(target_arch = "wasm32")]
impl TooltipMotion {
    fn new(
        el: web_sys::HtmlElement,
        init_x: f64,
        init_y: f64,
        quiet: bool,
        enter: Transition,
    ) -> Self {
        let initial_scale = if quiet { 1.0 } else { 0.97 };
        let cur_x = Rc::new(Cell::new(init_x));
        let cur_y = Rc::new(Cell::new(init_y));
        let cur_scale = Rc::new(Cell::new(initial_scale));

        el.style_to("opacity", "1");
        paint_tooltip_transform(&el, init_x, init_y, initial_scale);

        let x = {
            let el = el.clone();
            let cx = Rc::clone(&cur_x);
            let cy = Rc::clone(&cur_y);
            let cs = Rc::clone(&cur_scale);
            LiveLane::new(init_x, move |val| {
                cx.set(val);
                paint_tooltip_transform(&el, val, cy.get(), cs.get());
            })
        };
        let y = {
            let el = el.clone();
            let cx = Rc::clone(&cur_x);
            let cy = Rc::clone(&cur_y);
            let cs = Rc::clone(&cur_scale);
            LiveLane::new(init_y, move |val| {
                cy.set(val);
                paint_tooltip_transform(&el, cx.get(), val, cs.get());
            })
        };
        let scale = {
            let el = el.clone();
            let cx = Rc::clone(&cur_x);
            let cy = Rc::clone(&cur_y);
            let cs = Rc::clone(&cur_scale);
            LiveLane::new(initial_scale, move |val| {
                cs.set(val);
                paint_tooltip_transform(&el, cx.get(), cy.get(), val);
            })
        };
        let opacity = {
            let el = el.clone();
            LiveLane::new(1.0, move |val| {
                el.style_to("opacity", &val.to_string());
            })
        };

        if !quiet {
            scale.to(1.0, enter, || {});
        }

        Self {
            el,
            x,
            y,
            opacity,
            scale,
            cur_x,
            cur_y,
            cur_scale,
            exit_gen: Rc::new(Cell::new(0)),
        }
    }
}

#[cfg(target_arch = "wasm32")]
struct TooltipObserver {
    _resizes: Option<dom::Resizes>,
}

#[cfg(not(target_arch = "wasm32"))]
struct TooltipObserver;

/// A controlled tooltip shared by every chart; coordinates are local to its plot.
#[component]
pub fn ChartTooltip(
    /// Optional DOM id for `aria-describedby` linking.
    id: Option<String>,
    /// Active point data. When `None`, the tooltip exits and unmounts cleanly.
    active: Option<ChartTooltipData>,
    /// Pointer or anchor coordinates local to the plot.
    #[props(default = PlotPoint { x: 0.0, y: 0.0 })]
    position: PlotPoint,
    /// Bounding dimensions of the enclosing plot area.
    #[props(default)]
    bounds: ChartTooltipBounds,
    /// Custom formatter for numeric series values and subtotals.
    value_formatter: Option<Callback<f64, String>>,
    /// Compare original series, show their known subtotal, or rank them by value.
    #[props(default)]
    presentation: ChartTooltipPresentation,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let timing = use_choreography();
    let cached = use_signal(|| active.clone());
    let mut mounted = use_signal(|| active.is_some());
    let on_exited = use_callback(move |()| {
        let _ = mounted.try_write().map(|mut m| *m = false);
    });

    let open = active.is_some();
    let quiet = !BROWSER || timing.peek().quiet;
    let next_cached = active.clone();
    use_effect(use_reactive(
        (&next_cached, &quiet),
        move |(data, quiet)| {
            if let Some(data) = data {
                ariadyne_foundation::hooks::set_if_changed(cached, Some(data));
                ariadyne_foundation::hooks::set_if_changed(mounted, true);
            } else if quiet {
                ariadyne_foundation::hooks::set_if_changed(mounted, false);
            }
        },
    ));

    let is_mounted = open || (!quiet && mounted());
    if !is_mounted {
        return rsx! {};
    }
    let payload = match active {
        Some(data) => data,
        None => {
            let Some(data) = cached() else {
                return rsx! {};
            };
            data
        }
    };

    rsx! {
        ChartTooltipSurface {
            id,
            open,
            active: payload,
            position,
            bounds,
            value_formatter,
            presentation,
            attributes,
            on_exited,
        }
    }
}

#[component]
fn ChartTooltipSurface(
    id: Option<String>,
    open: bool,
    active: ChartTooltipData,
    position: PlotPoint,
    bounds: ChartTooltipBounds,
    value_formatter: Option<Callback<f64, String>>,
    presentation: ChartTooltipPresentation,
    attributes: Vec<Attribute>,
    on_exited: Callback<()>,
) -> Element {
    let timing = use_choreography();
    let mut measured = use_signal(|| (220.0_f64, 100.0_f64));
    let on_measure = use_callback(move |(width, height): (f64, f64)| {
        let current = *measured.peek();
        if (width - current.0).abs() > 0.5 || (height - current.1).abs() > 0.5 {
            measured.set((width, height));
        }
    });

    let (tip_w, tip_h) = measured();
    let target = tooltip_position(
        position.x,
        position.y,
        bounds.width,
        bounds.height,
        tip_w.min(bounds.width - 16.0),
        tip_h,
    );
    let (width_px, max_height_px) = tooltip_dimensions(bounds);

    #[cfg(target_arch = "wasm32")]
    let mut motion_state = use_hook(|| CopyValue::new(None::<TooltipMotion>));
    #[cfg(target_arch = "wasm32")]
    let init_target = use_hook(|| CopyValue::new(target));

    let mount = use_behaviour(move |_el| {
        #[cfg(target_arch = "wasm32")]
        {
            if !BROWSER {
                return TooltipObserver { _resizes: None };
            }
            let measure = {
                let el = _el.clone();
                move || {
                    on_measure.call((el.offset_width() as f64, el.offset_height() as f64));
                }
            };
            measure();
            let observer = dom::Resizes::new(move |_| measure());
            if let Some(ref obs) = observer {
                obs.observe(&_el);
            }
            let current = *timing.peek();
            let start = *init_target.peek();
            motion_state.set(Some(TooltipMotion::new(
                _el.clone(),
                start.x,
                start.y,
                current.quiet,
                current.transition,
            )));
            TooltipObserver { _resizes: observer }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (BROWSER, on_measure);
            TooltipObserver
        }
    });

    use_effect(use_reactive(
        (&open, &target.x, &target.y),
        move |(is_open, tx, ty)| {
            let current = timing();
            #[cfg(target_arch = "wasm32")]
            {
                let state = motion_state.peek();
                let Some(m) = state.as_ref() else {
                    if !is_open {
                        on_exited.call(());
                    }
                    return;
                };
                if is_open {
                    m.exit_gen.set(m.exit_gen.get().wrapping_add(1));
                    let move_tr = if current.quiet {
                        Transition::INSTANT
                    } else {
                        Transition::tween(choreography::duration::QUICK, choreography::ease::ENTER)
                    };
                    let body_tr = if current.quiet {
                        Transition::INSTANT
                    } else {
                        current.transition
                    };
                    m.x.to(tx, move_tr, || {});
                    m.y.to(ty, move_tr, || {});
                    m.opacity.to(1.0, body_tr.native(), || {});
                    m.scale.to(1.0, body_tr, || {});
                } else if current.quiet {
                    m.exit_gen.set(m.exit_gen.get().wrapping_add(1));
                    m.opacity.jump(0.0);
                    m.scale.jump(1.0);
                    on_exited.call(());
                } else {
                    let generation = m.exit_gen.get().wrapping_add(1);
                    m.exit_gen.set(generation);
                    let exit_gen = Rc::clone(&m.exit_gen);
                    let remaining = Rc::new(Cell::new(2u8));
                    let finish = {
                        let exit_gen = Rc::clone(&exit_gen);
                        let remaining = Rc::clone(&remaining);
                        move || {
                            if exit_gen.get() != generation {
                                return;
                            }
                            let left = remaining.get().saturating_sub(1);
                            remaining.set(left);
                            if left == 0 {
                                on_exited.call(());
                            }
                        }
                    };
                    let finish_scale = {
                        let exit_gen = Rc::clone(&exit_gen);
                        let remaining = Rc::clone(&remaining);
                        move || {
                            if exit_gen.get() != generation {
                                return;
                            }
                            let left = remaining.get().saturating_sub(1);
                            remaining.set(left);
                            if left == 0 {
                                on_exited.call(());
                            }
                        }
                    };
                    let _ = &m.el;
                    let _ = (&m.cur_x, &m.cur_y, &m.cur_scale);
                    m.opacity.to(0.0, current.transition.native(), finish);
                    m.scale.to(0.98, current.transition, finish_scale);
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            {
                let _ = (tx, ty, current.quiet);
                if !is_open {
                    on_exited.call(());
                }
            }
        },
    ));

    let rows = indexed_rows(&active.items, presentation);
    let (known_count, subtotal) = known_subtotal(&rows);
    let row_limit = tooltip_row_limit(bounds.height, presentation);
    let visible_count = row_limit.min(rows.len());
    let visible_rows = &rows[..visible_count];
    let remaining = &rows[visible_count..];

    let format_value = |value: f64| match value_formatter {
        Some(ref formatter) => formatter.call(value),
        None => format_tooltip_value(value),
    };

    let mut base = attributes!(div {
        id: id,
        role: "tooltip",
        class: "v-chart-tooltip",
        "data-slot": "chart-tooltip",
        "data-presentation": presentation.as_str(),
        onmounted: move |event| mount.call(event),
    });
    base.push(style("width", format!("{}px", format_coord(width_px))));
    base.push(style(
        "max-height",
        format!("{}px", format_coord(max_height_px)),
    ));
    // On wasm32, freeze initial transform so VDOM diffing doesn't overwrite live `TooltipMotion`
    // spring lanes between renders.
    let initial_transform = use_hook(|| {
        format!(
            "translateX({}px) translateY({}px)",
            format_coord(target.x),
            format_coord(target.y)
        )
    });
    let transform_css = if BROWSER {
        initial_transform
    } else {
        format!(
            "translateX({}px) translateY({}px)",
            format_coord(target.x),
            format_coord(target.y)
        )
    };
    base.push(style("transform", transform_css));

    let remaining_text = remaining
        .iter()
        .map(|(_, item)| {
            let formatted = match item.value {
                None => "No observation".to_string(),
                Some(v) => format_value(v),
            };
            format!("{}: {formatted}", item.label)
        })
        .collect::<Vec<_>>()
        .join("; ");

    rsx! {
        div {
            ..merge(vec![base, attributes]),
            Card {
                class: "v-chart-tooltip__card",
                "data-morph": "none",
                div { class: "v-chart-tooltip__label", "{active.label}" }
                if presentation == ChartTooltipPresentation::Summary {
                    div { class: "v-chart-tooltip__total",
                        span {
                            if known_count == rows.len() { "Total" } else { "Known subtotal" }
                        }
                        strong {
                            if known_count > 0 { "{format_value(subtotal)}" } else { "Not observed" }
                        }
                    }
                }
                for (index, (orig_index, item)) in visible_rows.iter().enumerate() {
                    div {
                        key: "{item.label}-{orig_index}",
                        class: "v-chart-tooltip__row",
                        if presentation == ChartTooltipPresentation::Ranked {
                            span {
                                class: "v-chart-tooltip__rank",
                                "aria-label": "Rank {index + 1}",
                                "{format_rank(index)}"
                            }
                        }
                        {
                            let color = chart_role_var(item.role, *orig_index);
                            rsx! {
                                span {
                                    class: "v-chart-key",
                                    background: "{color}",
                                    "aria-hidden": "true",
                                }
                            }
                        }
                        span { "{item.label}" }
                        strong {
                            if let Some(v) = item.value {
                                "{format_value(v)}"
                            } else {
                                "No observation"
                            }
                        }
                    }
                }
                if !remaining.is_empty() {
                    span {
                        class: "v-chart-tooltip__empty",
                        "aria-hidden": "true",
                        "+"
                        "{remaining.len()}"
                        " more series"
                    }
                    span { class: "sr-only", "{remaining_text}" }
                }
                if rows.is_empty() {
                    span { class: "v-chart-tooltip__empty", "No observations for this point." }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_numbers_with_grouping_and_three_decimal_places() {
        assert_eq!(format_tooltip_value(0.0), "0");
        assert_eq!(format_tooltip_value(-0.0), "0");
        assert_eq!(format_tooltip_value(18.0), "18");
        assert_eq!(format_tooltip_value(1234.0), "1,234");
        assert_eq!(format_tooltip_value(-1234567.0), "-1,234,567");
        assert_eq!(format_tooltip_value(1234.5), "1,234.5");
        assert_eq!(format_tooltip_value(1234.5678), "1,234.568");
        assert_eq!(format_tooltip_value(f64::NAN), "NaN");
        assert_eq!(format_tooltip_value(f64::INFINITY), "∞");
        assert_eq!(format_tooltip_value(f64::NEG_INFINITY), "-∞");
    }

    #[test]
    fn row_limit_respects_bounds_and_summary_offset() {
        assert_eq!(
            tooltip_row_limit(280.0, ChartTooltipPresentation::Compare),
            6
        );
        assert_eq!(
            tooltip_row_limit(280.0, ChartTooltipPresentation::Summary),
            4
        );
        assert_eq!(
            tooltip_row_limit(180.0, ChartTooltipPresentation::Compare),
            3
        );
        assert_eq!(
            tooltip_row_limit(180.0, ChartTooltipPresentation::Summary),
            1
        );
        assert_eq!(
            tooltip_row_limit(60.0, ChartTooltipPresentation::Compare),
            0
        );
        assert_eq!(
            tooltip_row_limit(400.0, ChartTooltipPresentation::Compare),
            6
        );
        assert_eq!(
            tooltip_row_limit(f64::NAN, ChartTooltipPresentation::Compare),
            0
        );
    }

    #[test]
    fn ranked_rows_sort_descending_with_missing_last() {
        let items = vec![
            ChartTooltipItem::new("Low", Some(10.0)),
            ChartTooltipItem::new("Missing", None),
            ChartTooltipItem::new("High", Some(42.0)),
            ChartTooltipItem::new("Mid", Some(24.0)),
        ];
        let compare = indexed_rows(&items, ChartTooltipPresentation::Compare);
        assert_eq!(
            compare
                .iter()
                .map(|(_, i)| i.label.as_str())
                .collect::<Vec<_>>(),
            vec!["Low", "Missing", "High", "Mid"]
        );
        let ranked = indexed_rows(&items, ChartTooltipPresentation::Ranked);
        assert_eq!(
            ranked
                .iter()
                .map(|(orig, i)| (*orig, i.label.as_str()))
                .collect::<Vec<_>>(),
            vec![(2, "High"), (3, "Mid"), (0, "Low"), (1, "Missing")]
        );
        assert_eq!(known_subtotal(&ranked), (3, 76.0));
        assert_eq!(format_rank(0), "01");
        assert_eq!(format_rank(9), "10");
    }

    #[test]
    fn tooltip_dimensions_clamp_to_at_least_one_pixel() {
        assert_eq!(
            tooltip_dimensions(ChartTooltipBounds {
                width: 320.0,
                height: 280.0,
            }),
            (220.0, 264.0)
        );
        assert_eq!(
            tooltip_dimensions(ChartTooltipBounds {
                width: 180.0,
                height: 120.0,
            }),
            (164.0, 104.0)
        );
        assert_eq!(
            tooltip_dimensions(ChartTooltipBounds {
                width: 8.0,
                height: 10.0,
            }),
            (1.0, 1.0)
        );
    }
}
