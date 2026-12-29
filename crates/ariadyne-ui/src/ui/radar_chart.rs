//! Radar profiles on a shared scale, with open runs for missing observations.

use std::f64::consts::{FRAC_PI_2, TAU};

use dioxus::prelude::*;

use super::{
    ChartAppearance, ChartFrame, ChartInteraction, ChartPlotState, ChartPoint, ChartSeries,
    ChartSummary,
    chart_cartesian::truncate_chart_label,
    chart_geometry::format_coord,
    chart_mark_motion::{AnimatedChartCircle, AnimatedChartGroup, AnimatedChartPath},
    chart_role_var, polar_point, radar_path,
};

/// Shape of the radar profiles and their reference grid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RadarChartVariant {
    /// Connect observations with straight segments.
    #[default]
    Polygon,
    /// Round the corners of complete profiles.
    Rounded,
    /// Draw straight profiles against concentric circles.
    Grid,
}

/// Compare series across three or more categories on a common radial scale.
#[component]
pub fn RadarChart(
    data: Vec<ChartPoint>,
    series: Vec<ChartSeries>,
    #[props(default)] variant: RadarChartVariant,
    #[props(default = "Radar chart".to_string())] caption: String,
    description: Option<String>,
    /// Positive upper bound shared by all axes. Defaults to the largest visible value or one.
    max: Option<f64>,
    #[props(default = true)] show_table: bool,
    #[props(default)] table_visible: bool,
    value_formatter: Option<Callback<f64, String>>,
    #[props(default = "No observations to plot.".to_string())] empty_message: String,
    appearance: Option<ChartAppearance>,
    summary: Option<ChartSummary>,
    #[props(extends = GlobalAttributes, extends = figure)] attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        ChartFrame {
            data, series, caption, description, show_table, table_visible, value_formatter,
            empty_message, appearance, summary, attributes,
            interaction: ChartInteraction::Radar,
            plot: move |state: ChartPlotState| radar_plot(state, variant, max),
        }
    }
}

fn radar_plot(state: ChartPlotState, variant: RadarChartVariant, max: Option<f64>) -> Element {
    let ChartPlotState {
        width,
        height,
        data,
        series,
        active,
        inspect,
        ..
    } = state;
    let (cx, cy) = (width / 2.0, height / 2.0);
    let (cx_s, cy_s) = (format_coord(cx), format_coord(cy));
    if data.len() < 3 {
        return rsx! {
            text { x: "{cx_s}", y: "{cy_s}", "text-anchor": "middle", class: "v-chart-note",
                "Add at least three categories."
            }
        };
    }

    let ceiling = max
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or_else(|| {
            data.iter()
                .flat_map(|point| {
                    series
                        .iter()
                        .filter_map(move |item| point.finite(&item.key))
                })
                .fold(1.0, f64::max)
        });
    let radius = (cx - 72.0).clamp(1.0, 108.0);
    let angles = (0..data.len())
        .map(|i| i as f64 / data.len() as f64 * TAU - FRAC_PI_2)
        .collect::<Vec<_>>();
    let ring = |level: f64| {
        let vertices = angles
            .iter()
            .map(|&angle| Some(polar_point(cx, cy, radius * level, angle)))
            .collect::<Vec<_>>();
        radar_path(&vertices, false)
    };
    let spokes = angles
        .iter()
        .map(|&angle| polar_point(cx, cy, radius, angle));
    let labels = data.iter().zip(&angles).map(|(point, &angle)| {
        let pos = polar_point(cx, cy, radius + 16.0, angle);
        let anchor = if (pos.x - cx).abs() < 2.0 {
            "middle"
        } else if pos.x < cx {
            "end"
        } else {
            "start"
        };
        (
            format_coord(pos.x),
            format_coord(pos.y + 4.0),
            anchor,
            truncate_chart_label(&point.label, 11),
        )
    });
    rsx! {
        g { class: "v-chart-grid", "aria-hidden": "true",
            for level in [0.25, 0.5, 0.75, 1.0] {
                if variant == RadarChartVariant::Grid {
                    circle { key: "{level}", cx: "{cx_s}", cy: "{cy_s}", r: format_coord(radius * level), fill: "none" }
                } else {
                    path { key: "{level}", d: ring(level), fill: "none" }
                }
            }
            for (i, end) in spokes.enumerate() {
                line { key: "{i}", x1: "{cx_s}", x2: format_coord(end.x), y1: "{cy_s}", y2: format_coord(end.y) }
            }
        }
        g { class: "v-chart-axis", "aria-hidden": "true",
            for (i, (x, y, anchor, label)) in labels.enumerate() {
                text { key: "{i}", x: "{x}", y: "{y}", "text-anchor": "{anchor}", "{label}" }
            }
        }
        for (index, item) in series.iter().enumerate() {
            {
                let color = chart_role_var(item.role, index);
                let points = data.iter().zip(&angles).map(|(point, &angle)| {
                    let value = point.finite(&item.key)?;
                    Some(polar_point(cx, cy, radius * (value / ceiling).clamp(0.0, 1.0), angle))
                }).collect::<Vec<_>>();
                let incomplete = points.iter().any(Option::is_none);
                let d = radar_path(&points, variant == RadarChartVariant::Rounded);
                rsx! {
                    AnimatedChartGroup {
                        key: "{item.key}",
                        opacity: 1.0,
                        initial_scale: Some(0.94),
                        use_scale_box: true,
                        AnimatedChartPath {
                            d,
                            fill: if incomplete { "none".to_string() } else { color.to_string() },
                            fill_opacity: Some(".18"),
                            stroke: Some(color.to_string()),
                            stroke_width: Some("2"),
                            animate_path_length: false,
                            opacity: 1.0,
                            use_scale_box: false,
                        }
                        for (point_index, point) in points.iter().enumerate() {
                            if let Some(point) = point {
                                AnimatedChartCircle {
                                    key: "{data[point_index].label}-{point_index}",
                                    data_slot: Some("chart-point"),
                                    cx: point.x,
                                    cy: point.y,
                                    r: if active == Some(point_index) { 5.0 } else { 2.5 },
                                    fill: color.to_string(),
                                    stroke: "var(--card)",
                                    stroke_width: "1.5",
                                    use_scale_box: false,
                                    initial_r: Some(0.0),
                                    onpointerenter: move |_| inspect.call(point_index),
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
