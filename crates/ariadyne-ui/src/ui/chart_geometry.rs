//! Shared chart scales, SVG path geometry, tooltip placement, and tween timing ported from
//! `upstream/registry/cojeev/lib/chart-geometry.ts` and `upstream/registry/cojeev/lib/use-chart-motion.ts`.

use std::{collections::BTreeMap, f64::consts::PI};

use dioxus::prelude::*;

use crate::motion::{
    animation::Transition,
    choreography::{duration, ease},
    use_choreography,
};

pub use crate::theme::{CHART_ROLES, ChartRole};

/// Resolves an optional explicit role or cycles through [`CHART_ROLES`] by series index.
#[must_use]
pub fn chart_role(role: Option<ChartRole>, index: usize) -> ChartRole {
    role.unwrap_or(CHART_ROLES[index % CHART_ROLES.len()])
}

/// Resolves an optional explicit role or cycles through [`CHART_ROLES`], returning its CSS variable.
#[must_use]
pub fn chart_role_var(role: Option<ChartRole>, index: usize) -> &'static str {
    chart_role(role, index).css_var()
}

/// Metadata describing one plotted series.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChartSeries {
    /// Lookup key in each [`ChartPoint`]'s values map.
    pub key: String,
    /// Human-readable label shown in legends, tooltips, and tables.
    pub label: String,
    /// Optional explicit chart role.
    pub role: Option<ChartRole>,
}

impl ChartSeries {
    /// Builds a series descriptor with an optional explicit chart role.
    #[must_use]
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            role: None,
        }
    }

    /// Assigns an explicit [`ChartRole`] to this series.
    #[must_use]
    pub fn with_role(mut self, role: ChartRole) -> Self {
        self.role = Some(role);
        self
    }
}

/// One labeled row of observations keyed by series key.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartPoint {
    /// Axis or category label for this observation.
    pub label: String,
    /// Series observations; missing or non-finite entries stay missing.
    pub values: BTreeMap<String, Option<f64>>,
}

impl ChartPoint {
    /// Constructs a point from a label and `(series_key, value)` pairs.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        values: impl IntoIterator<Item = (impl Into<String>, Option<f64>)>,
    ) -> Self {
        Self {
            label: label.into(),
            values: values.into_iter().map(|(k, v)| (k.into(), v)).collect(),
        }
    }

    /// Reads a finite observation for `key`, or `None` if missing or non-finite.
    #[must_use]
    pub fn finite(&self, key: &str) -> Option<f64> {
        self.values
            .get(key)
            .copied()
            .flatten()
            .and_then(finite_value)
    }
}

/// One labeled slice used by pie and radial charts.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartSlice {
    /// Slice label.
    pub label: String,
    /// Optional numeric amount; negative and non-finite amounts clamp to zero in pie angles.
    pub value: Option<f64>,
    /// Optional explicit chart role.
    pub role: Option<ChartRole>,
}

impl ChartSlice {
    /// Creates a labeled slice with an optional numeric value and default role cycling.
    #[must_use]
    pub fn new(label: impl Into<String>, value: Option<f64>) -> Self {
        Self {
            label: label.into(),
            value,
            role: None,
        }
    }

    /// Assigns an explicit [`ChartRole`] to this slice.
    #[must_use]
    pub const fn with_role(mut self, role: ChartRole) -> Self {
        self.role = Some(role);
        self
    }
}

/// 2D SVG plot coordinate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlotPoint {
    /// Horizontal coordinate.
    pub x: f64,
    /// Vertical coordinate.
    pub y: f64,
}

/// Interpolation mode for Cartesian lines and areas.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChartCurve {
    /// Straight segments between observations.
    #[default]
    Linear,
    /// Horizontal cubic Bézier interpolation.
    Smooth,
    /// Step-then-vertical segments.
    Step,
}

/// Normalized observation row matching [`clean_chart_data`].
#[derive(Clone, Debug, PartialEq)]
pub struct CleanedPoint {
    /// Observation label.
    pub label: String,
    /// Series-ordered values; missing or non-finite entries remain `None`.
    pub values: Vec<Option<f64>>,
}

/// One stacked segment produced by [`stack_chart_data`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StackedSegment {
    /// Baseline value along the stack axis.
    pub start: f64,
    /// Ending value along the stack axis.
    pub end: f64,
    /// Original finite value.
    pub value: f64,
}

/// Computed angular interval for one slice in [`pie_angles`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PieAngle {
    /// Original slice index.
    pub index: usize,
    /// Clamped non-negative numeric value.
    pub value: f64,
    /// Start angle in radians (starts at `-PI / 2`).
    pub start: f64,
    /// End angle in radians.
    pub end: f64,
    /// Sum of all clamped slice values.
    pub total: f64,
}

/// Motion timing for chart dimensions, which tween instead of overshooting with springs.
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)]
pub(crate) struct ChartMotion {
    /// True when motion is disabled or reduced.
    pub quiet: bool,
    /// Shared choreography transition.
    pub transition: Transition,
    /// Non-overshooting tween transition for data geometry.
    pub geometry_transition: Transition,
}

/// Filters non-finite numbers to `None`.
#[must_use]
pub fn finite_value(value: f64) -> Option<f64> {
    value.is_finite().then_some(value)
}

/// Clamps `value` into `[low, high]`, substituting `low` for non-finite inputs.
#[must_use]
pub fn clamp(value: f64, low: f64, high: f64) -> f64 {
    if value.is_finite() {
        value.clamp(low, high)
    } else {
        low
    }
}

pub(crate) use crate::motion::geometry::format_coord;

/// Maps observations onto series order without converting missing values to zero.
pub fn clean_chart_data(data: &[ChartPoint], series: &[ChartSeries]) -> Vec<CleanedPoint> {
    data.iter()
        .map(|point| CleanedPoint {
            label: point.label.clone(),
            values: series.iter().map(|item| point.finite(&item.key)).collect(),
        })
        .collect()
}

/// Computes a padded finite domain covering all values (or positive/negative stacks).
/// Zero-only and empty datasets fall back to `[0.0, 1.0]`.
pub fn chart_domain(data: &[ChartPoint], series: &[ChartSeries], stacked: bool) -> (f64, f64) {
    let mut low = 0.0_f64;
    let mut high = 0.0_f64;
    for point in data {
        if stacked {
            let mut neg = 0.0_f64;
            let mut pos = 0.0_f64;
            for item in series {
                let v = point.finite(&item.key).unwrap_or(0.0);
                if v < 0.0 {
                    neg += v;
                } else {
                    pos += v;
                }
            }
            low = low.min(neg);
            high = high.max(pos);
        } else {
            for item in series {
                let v = point.finite(&item.key).unwrap_or(0.0);
                low = low.min(v);
                high = high.max(v);
            }
        }
    }
    if low == high {
        return (0.0, 1.0);
    }
    let padding = (high - low) * 0.08;
    (
        if low < 0.0 { low - padding } else { 0.0 },
        if high > 0.0 { high + padding } else { 0.0 },
    )
}

/// Linearly maps `value` from `domain` onto `[start, end]`, returning `start` for degenerate domains.
pub fn scale_value(value: f64, domain: (f64, f64), start: f64, end: f64) -> f64 {
    let span = domain.1 - domain.0;
    if span > 0.0 && span.is_finite() {
        start + ((value - domain.0) / span) * (end - start)
    } else {
        start
    }
}

/// Stacks positive and negative observations independently per row.
pub fn stack_chart_data(
    data: &[ChartPoint],
    series: &[ChartSeries],
) -> Vec<Vec<Option<StackedSegment>>> {
    data.iter()
        .map(|point| {
            let mut positive = 0.0_f64;
            let mut negative = 0.0_f64;
            series
                .iter()
                .map(|item| {
                    let value = point.finite(&item.key)?;
                    let start = if value >= 0.0 { positive } else { negative };
                    let end = start + value;
                    if value >= 0.0 {
                        positive = end;
                    } else {
                        negative = end;
                    }
                    Some(StackedSegment { start, end, value })
                })
                .collect()
        })
        .collect()
}

/// Builds an SVG path string across optional points, breaking the path across `None` gaps.
pub fn line_path(points: &[Option<PlotPoint>], curve: ChartCurve) -> String {
    let mut previous: Option<PlotPoint> = None;
    let mut path = String::new();
    for &point in points {
        let Some(point) = point else {
            previous = None;
            continue;
        };
        match previous {
            None => {
                path.push('M');
                path.push_str(&format_coord(point.x));
                path.push(',');
                path.push_str(&format_coord(point.y));
            }
            Some(_) if curve == ChartCurve::Step => {
                path.push('H');
                path.push_str(&format_coord(point.x));
                path.push('V');
                path.push_str(&format_coord(point.y));
            }
            Some(prev) if curve == ChartCurve::Smooth => {
                let mid = (prev.x + point.x) / 2.0;
                path.push('C');
                path.push_str(&format_coord(mid));
                path.push(',');
                path.push_str(&format_coord(prev.y));
                path.push(' ');
                path.push_str(&format_coord(mid));
                path.push(',');
                path.push_str(&format_coord(point.y));
                path.push(' ');
                path.push_str(&format_coord(point.x));
                path.push(',');
                path.push_str(&format_coord(point.y));
            }
            Some(_) => {
                path.push('L');
                path.push_str(&format_coord(point.x));
                path.push(',');
                path.push_str(&format_coord(point.y));
            }
        }
        previous = Some(point);
    }
    path
}

/// Builds closed SVG area segments between `top` and `bottom` baselines, splitting across gaps.
pub fn area_path(
    top: &[Option<PlotPoint>],
    bottom: &[Option<PlotPoint>],
    curve: ChartCurve,
) -> String {
    let mut path = String::new();
    let mut start = 0;
    while start < top.len() {
        while start < top.len()
            && (top[start].is_none() || bottom.get(start).copied().flatten().is_none())
        {
            start += 1;
        }
        let mut end = start;
        while end < top.len() && top[end].is_some() && bottom.get(end).copied().flatten().is_some()
        {
            end += 1;
        }
        if end > start {
            path.push_str(&line_path(&top[start..end], curve));
            let rev_bottom: Vec<Option<PlotPoint>> =
                bottom[start..end].iter().copied().rev().collect();
            let lower = line_path(&rev_bottom, curve);
            if let Some(rest) = lower.strip_prefix('M') {
                path.push('L');
                path.push_str(rest);
            } else {
                path.push_str(&lower);
            }
            path.push('Z');
        }
        start = end + 1;
    }
    path
}

/// Converts polar `(radius, angle)` coordinates around `(cx, cy)` to SVG coordinates.
pub fn polar_point(cx: f64, cy: f64, radius: f64, angle: f64) -> PlotPoint {
    PlotPoint {
        x: cx + angle.cos() * radius,
        y: cy + angle.sin() * radius,
    }
}

/// Builds an SVG wedge or ring-arc path. Uses two half-arcs so exact full circles render cleanly.
pub fn arc_path(cx: f64, cy: f64, outer: f64, inner: f64, start: f64, end: f64) -> String {
    let sweep = clamp(end - start, 0.0, PI * 2.0);
    if sweep <= 0.0 || outer <= 0.0 {
        return String::new();
    }
    let mid = start + sweep / 2.0;
    let finish = start + sweep;
    let a = polar_point(cx, cy, outer, start);
    let b = polar_point(cx, cy, outer, mid);
    let c = polar_point(cx, cy, outer, finish);
    let outer_path = format!(
        "M{},{}A{},{} 0 0 1 {},{}A{},{} 0 0 1 {},{}",
        format_coord(a.x),
        format_coord(a.y),
        format_coord(outer),
        format_coord(outer),
        format_coord(b.x),
        format_coord(b.y),
        format_coord(outer),
        format_coord(outer),
        format_coord(c.x),
        format_coord(c.y),
    );
    if inner <= 0.0 {
        return format!("{outer_path}L{},{}Z", format_coord(cx), format_coord(cy));
    }
    let d = polar_point(cx, cy, inner, finish);
    let e = polar_point(cx, cy, inner, mid);
    let f = polar_point(cx, cy, inner, start);
    format!(
        "{outer_path}L{},{}A{},{} 0 0 0 {},{}A{},{} 0 0 0 {},{}Z",
        format_coord(d.x),
        format_coord(d.y),
        format_coord(inner),
        format_coord(inner),
        format_coord(e.x),
        format_coord(e.y),
        format_coord(inner),
        format_coord(inner),
        format_coord(f.x),
        format_coord(f.y),
    )
}

/// Computes cumulative pie slice angles starting at `-PI / 2`, ignoring invalid and negative values.
pub fn pie_angles(data: &[ChartSlice]) -> Vec<PieAngle> {
    let values: Vec<f64> = data
        .iter()
        .map(|item| item.value.and_then(finite_value).unwrap_or(0.0).max(0.0))
        .collect();
    let total: f64 = values.iter().sum();
    let mut angle = -PI / 2.0;
    values
        .into_iter()
        .enumerate()
        .map(|(index, value)| {
            let start = angle;
            if total > 0.0 {
                angle += (value / total) * PI * 2.0;
            }
            PieAngle {
                index,
                value,
                start,
                end: angle,
                total,
            }
        })
        .collect()
}

/// Builds a closed polygon or rounded quadratic radar path, or an open polyline across missing axes.
pub fn radar_path(points: &[Option<PlotPoint>], rounded: bool) -> String {
    if points.is_empty() {
        return String::new();
    }
    if let Some(missing) = points.iter().position(Option::is_none) {
        let mut rotated = Vec::with_capacity(points.len());
        rotated.extend_from_slice(&points[missing + 1..]);
        rotated.extend_from_slice(&points[..=missing]);
        return line_path(&rotated, ChartCurve::Linear);
    }
    let observed: Vec<PlotPoint> = points.iter().copied().flatten().collect();
    if !rounded {
        let mut closed: Vec<Option<PlotPoint>> = observed.iter().copied().map(Some).collect();
        closed.push(observed.first().copied());
        let mut path = line_path(&closed, ChartCurve::Linear);
        path.push('Z');
        return path;
    }
    let middle = |a: PlotPoint, b: PlotPoint| PlotPoint {
        x: (a.x + b.x) / 2.0,
        y: (a.y + b.y) / 2.0,
    };
    let Some(&last) = observed.last() else {
        return String::new();
    };
    let start = middle(last, observed[0]);
    let mut result = format!("M{},{}", format_coord(start.x), format_coord(start.y));
    for (index, &point) in observed.iter().enumerate() {
        let end = middle(point, observed[(index + 1) % observed.len()]);
        result.push('Q');
        result.push_str(&format_coord(point.x));
        result.push(',');
        result.push_str(&format_coord(point.y));
        result.push(' ');
        result.push_str(&format_coord(end.x));
        result.push(',');
        result.push_str(&format_coord(end.y));
    }
    result.push('Z');
    result
}

/// Positions a floating tooltip inside a plot area with 8px edge padding.
pub fn tooltip_position(
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    tip_width: f64,
    tip_height: f64,
) -> PlotPoint {
    let left = if x + 16.0 + tip_width <= width - 8.0 {
        x + 16.0
    } else {
        x - tip_width - 16.0
    };
    let top = if y + 12.0 + tip_height <= height - 8.0 {
        y + 12.0
    } else {
        y - tip_height - 12.0
    };
    PlotPoint {
        x: clamp(left, 8.0, (width - tip_width - 8.0).max(8.0)),
        y: clamp(top, 8.0, (height - tip_height - 8.0).max(8.0)),
    }
}

/// Hook returning choreography settings plus a non-overshooting tween for chart dimensions.
#[allow(dead_code)]
pub(crate) fn use_chart_motion() -> Memo<ChartMotion> {
    let choreography = use_choreography();
    use_memo(move || {
        let current = choreography();
        #[cfg(target_arch = "wasm32")]
        let speed = crate::motion::browser::store::settings().flow.speed;
        #[cfg(not(target_arch = "wasm32"))]
        let speed = 1.0_f64;
        let tween_duration = if current.quiet {
            0.0
        } else {
            duration::ENTER / speed.max(0.01)
        };
        ChartMotion {
            quiet: current.quiet,
            transition: current.transition,
            geometry_transition: Transition::tween(tween_duration, ease::ENTER),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_series() -> Vec<ChartSeries> {
        vec![ChartSeries::new("a", "A"), ChartSeries::new("b", "B")]
    }

    #[test]
    fn chart_roles_cycle_and_resolve_semantic_tokens() {
        assert_eq!(
            CHART_ROLES,
            [
                ChartRole::Series1,
                ChartRole::Series2,
                ChartRole::Series3,
                ChartRole::Series4,
                ChartRole::Series5,
            ]
        );
        let expected_cycle = [
            (ChartRole::Series1, "var(--chart-1)"),
            (ChartRole::Series2, "var(--chart-2)"),
            (ChartRole::Series3, "var(--chart-3)"),
            (ChartRole::Series4, "var(--chart-4)"),
            (ChartRole::Series5, "var(--chart-5)"),
        ];
        for (index, (role, css)) in expected_cycle.into_iter().enumerate() {
            assert_eq!(chart_role(None, index), role);
            assert_eq!(chart_role_var(None, index), css);
            assert_eq!(chart_role(None, index + CHART_ROLES.len()), role);
            assert_eq!(chart_role_var(None, index + CHART_ROLES.len()), css);
        }
        for (role, css) in [
            (ChartRole::Positive, "var(--chart-positive)"),
            (ChartRole::Negative, "var(--chart-negative)"),
            (ChartRole::Neutral, "var(--chart-neutral)"),
        ] {
            assert_eq!(chart_role(Some(role), 0), role);
            assert_eq!(chart_role_var(Some(role), 0), css);
            assert_eq!(chart_role_var(Some(role), 3), css);
        }
    }

    #[test]
    fn missing_observations_remain_missing_while_zero_only_charts_have_a_finite_domain() {
        assert_eq!(finite_value(f64::NAN), None);
        assert_eq!(finite_value(f64::INFINITY), None);
        assert_eq!(finite_value(0.0), Some(0.0));

        let series = test_series();
        let data = vec![ChartPoint::new(
            "A",
            [("a", Some(f64::NAN)), ("b", Some(0.0))],
        )];
        assert_eq!(
            clean_chart_data(&data, &series),
            vec![CleanedPoint {
                label: "A".into(),
                values: vec![None, Some(0.0)],
            }]
        );
        assert_eq!(
            chart_domain(
                &[ChartPoint::new("A", [("a", Some(0.0)), ("b", None)])],
                &series,
                false,
            ),
            (0.0, 1.0)
        );
        assert_eq!(chart_domain(&[], &series, false), (0.0, 1.0));
    }

    #[test]
    fn diverging_stacks_preserve_positive_and_negative_totals_independently() {
        let series = test_series();
        let data = vec![
            ChartPoint::new("A", [("a", Some(4.0)), ("b", Some(-3.0))]),
            ChartPoint::new("B", [("a", Some(6.0)), ("b", Some(5.0))]),
        ];
        assert_eq!(
            stack_chart_data(&data, &series),
            vec![
                vec![
                    Some(StackedSegment {
                        start: 0.0,
                        end: 4.0,
                        value: 4.0,
                    }),
                    Some(StackedSegment {
                        start: 0.0,
                        end: -3.0,
                        value: -3.0,
                    }),
                ],
                vec![
                    Some(StackedSegment {
                        start: 0.0,
                        end: 6.0,
                        value: 6.0,
                    }),
                    Some(StackedSegment {
                        start: 6.0,
                        end: 11.0,
                        value: 5.0,
                    }),
                ],
            ]
        );
        let domain = chart_domain(&data, &series, true);
        assert!(domain.0 < -3.0);
        assert!(domain.1 > 11.0);
        assert_eq!(scale_value(5.0, (0.0, 10.0), 100.0, 0.0), 50.0);
    }

    #[test]
    fn line_gaps_and_area_gaps_remain_disconnected_across_interpolation_modes() {
        let points = vec![
            Some(PlotPoint { x: 0.0, y: 10.0 }),
            Some(PlotPoint { x: 10.0, y: 20.0 }),
            None,
            Some(PlotPoint { x: 30.0, y: 5.0 }),
        ];
        let bottom: Vec<Option<PlotPoint>> = points
            .iter()
            .map(|point| point.map(|p| PlotPoint { x: p.x, y: 30.0 }))
            .collect();
        for curve in [ChartCurve::Linear, ChartCurve::Smooth, ChartCurve::Step] {
            let line = line_path(&points, curve);
            assert_eq!(line.matches('M').count(), 2);
            assert!(!line.contains("NaN") && !line.contains("Infinity"));
            let fill = area_path(&points, &bottom, curve);
            assert_eq!(fill.matches('Z').count(), 2);
        }
        assert!(line_path(&points, ChartCurve::Step).contains("H10V20"));
        assert!(line_path(&points, ChartCurve::Smooth).contains('C'));
    }

    #[test]
    fn pie_geometry_ignores_invalid_and_negative_amounts_and_handles_exact_full_circles() {
        let arcs = pie_angles(&[
            ChartSlice {
                label: "A".into(),
                value: Some(10.0),
                role: None,
            },
            ChartSlice {
                label: "B".into(),
                value: None,
                role: None,
            },
            ChartSlice {
                label: "C".into(),
                value: Some(-3.0),
                role: None,
            },
            ChartSlice {
                label: "D".into(),
                value: Some(f64::NAN),
                role: None,
            },
        ]);
        assert_eq!(arcs[0].total, 10.0);
        assert!((arcs[0].end - arcs[0].start - PI * 2.0).abs() < 1e-12);
        assert_eq!(arcs[1].value, 0.0);
        let circle = arc_path(100.0, 100.0, 80.0, 40.0, 0.0, PI * 2.0);
        assert_eq!(circle.matches('A').count(), 4);
        assert!(circle.ends_with('Z'));
        assert_eq!(arc_path(0.0, 0.0, 50.0, 20.0, 0.0, 0.0), "");
        assert_eq!(
            pie_angles(&[ChartSlice {
                label: "zero".into(),
                value: Some(0.0),
                role: None,
            }])[0]
                .total,
            0.0
        );
    }

    #[test]
    fn radar_polygons_and_rounded_geometry_retain_finite_coordinates() {
        let points: Vec<Option<PlotPoint>> = (0..5)
            .map(|i| Some(polar_point(150.0, 150.0, 90.0, (i as f64 / 5.0) * PI * 2.0)))
            .collect();
        assert!(radar_path(&points, false).ends_with('Z'));
        let rounded = radar_path(&points, true);
        assert_eq!(rounded.matches('Q').count(), 5);
        assert_eq!(radar_path(&[], false), "");
        assert!(!rounded.contains("NaN") && !rounded.contains("Infinity"));
    }

    #[test]
    fn radar_missing_observations_create_unfilled_path_breaks_instead_of_zero_vertices() {
        let points = vec![
            Some(PlotPoint { x: 0.0, y: 12.0 }),
            Some(PlotPoint { x: 15.0, y: 0.0 }),
            None,
            Some(PlotPoint { x: -15.0, y: 0.0 }),
        ];
        for rounded in [false, true] {
            let d = radar_path(&points, rounded);
            assert!(!d.contains('Z') && !d.contains('Q'));
            assert!(!d.contains("NaN") && !d.contains("Infinity"));
            assert!(d.contains("L0,12"));
        }
        assert_eq!(radar_path(&[None, None], false), "");
    }

    #[test]
    fn tooltips_stay_inside_narrow_and_wide_plot_bounds_at_every_corner() {
        for width in [200.0, 390.0, 900.0] {
            for height in [180.0, 300.0] {
                for x in [-50.0, 0.0, width / 2.0, width + 50.0] {
                    for y in [-50.0, 0.0, height / 2.0, height + 50.0] {
                        let tip_width = 220.0_f64.min(width - 16.0);
                        let tip_height = 100.0;
                        let result = tooltip_position(x, y, width, height, tip_width, tip_height);
                        assert!(result.x >= 8.0 && result.x + tip_width <= width - 8.0);
                        assert!(result.y >= 8.0 && result.y + tip_height <= height - 8.0);
                    }
                }
            }
        }
    }
}
