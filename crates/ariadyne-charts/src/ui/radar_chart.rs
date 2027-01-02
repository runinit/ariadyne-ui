//! Radar profiles on a shared scale, with open runs for missing observations.

use std::{
    f64::consts::{FRAC_PI_2, TAU},
    rc::Rc,
};

use dioxus::prelude::*;

use super::{
    ChartAppearance, ChartInteraction, ChartPoint, ChartSeries, ChartSummary,
    chart::{ChartFrameReactive, ReactiveChartPlotState},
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

#[derive(Clone, Copy, PartialEq)]
struct RadarOptions {
    variant: RadarChartVariant,
    max: Option<f64>,
}

#[derive(PartialEq)]
struct RadarPointGeometry {
    index: usize,
    key: String,
    x: f64,
    y: f64,
}

#[derive(PartialEq)]
struct RadarSeriesGeometry {
    key: String,
    color: &'static str,
    path: String,
    incomplete: bool,
    points: Vec<RadarPointGeometry>,
}

#[derive(PartialEq)]
struct RadarGeometry {
    cx_s: String,
    cy_s: String,
    too_few: bool,
    ring_radii: [String; 4],
    ring_paths: [String; 4],
    spokes: Vec<(String, String)>,
    labels: Vec<(String, String, &'static str, String)>,
    series: Vec<RadarSeriesGeometry>,
}

fn build_radar_geometry(
    data: &[ChartPoint],
    series: &[ChartSeries],
    width: f64,
    height: f64,
    options: RadarOptions,
) -> RadarGeometry {
    let (cx, cy) = (width / 2.0, height / 2.0);
    let (cx_s, cy_s) = (format_coord(cx), format_coord(cy));
    if data.len() < 3 {
        return RadarGeometry {
            cx_s,
            cy_s,
            too_few: true,
            ring_radii: Default::default(),
            ring_paths: Default::default(),
            spokes: Vec::new(),
            labels: Vec::new(),
            series: Vec::new(),
        };
    }

    let ceiling = options.max.unwrap_or_else(|| {
        data.iter()
            .flat_map(|point| {
                series
                    .iter()
                    .filter_map(move |item| point.finite(&item.key))
            })
            .fold(1.0, f64::max)
    });
    let radius = (cx - 72.0).clamp(1.0, 108.0);
    let angles: Vec<f64> = (0..data.len())
        .map(|i| i as f64 / data.len() as f64 * TAU - FRAC_PI_2)
        .collect();
    let levels = [0.25, 0.5, 0.75, 1.0];
    let ring_radii = levels.map(|level| format_coord(radius * level));
    let ring_paths = levels.map(|level| {
        let vertices: Vec<_> = angles
            .iter()
            .map(|&angle| Some(polar_point(cx, cy, radius * level, angle)))
            .collect();
        radar_path(&vertices, false)
    });
    let spokes = angles
        .iter()
        .map(|&angle| {
            let end = polar_point(cx, cy, radius, angle);
            (format_coord(end.x), format_coord(end.y))
        })
        .collect();
    let labels = data
        .iter()
        .zip(&angles)
        .map(|(point, &angle)| {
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
        })
        .collect();
    let series_geom = series
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let color = chart_role_var(item.role, index);
            let raw_points: Vec<_> = data
                .iter()
                .zip(&angles)
                .map(|(point, &angle)| {
                    let value = point.finite(&item.key)?;
                    Some(polar_point(
                        cx,
                        cy,
                        radius * (value / ceiling).clamp(0.0, 1.0),
                        angle,
                    ))
                })
                .collect();
            let incomplete = raw_points.iter().any(Option::is_none);
            let path = radar_path(&raw_points, options.variant == RadarChartVariant::Rounded);
            let points = raw_points
                .into_iter()
                .enumerate()
                .filter_map(|(point_index, pt)| {
                    let pt = pt?;
                    let label = data.get(point_index).map_or("", |d| d.label.as_str());
                    Some(RadarPointGeometry {
                        index: point_index,
                        key: format!("{label}-{point_index}"),
                        x: pt.x,
                        y: pt.y,
                    })
                })
                .collect();
            RadarSeriesGeometry {
                key: item.key.clone(),
                color,
                path,
                incomplete,
                points,
            }
        })
        .collect();

    RadarGeometry {
        cx_s,
        cy_s,
        too_few: false,
        ring_radii,
        ring_paths,
        spokes,
        labels,
        series: series_geom,
    }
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
    let options = RadarOptions {
        variant,
        max: max.filter(|v| v.is_finite() && *v > 0.0),
    };
    let options = use_memo(use_reactive(&options, |options| options));
    let plot = use_callback(move |state: ReactiveChartPlotState| {
        rsx! { RadarPlotView { state, options } }
    });
    rsx! {
        ChartFrameReactive {
            data: Rc::new(data), series, caption, description, show_table, table_visible,
            value_formatter, empty_message, appearance, summary, attributes,
            interaction: ChartInteraction::Radar,
            plot,
        }
    }
}

#[component]
fn RadarPlotView(state: ReactiveChartPlotState, options: Memo<RadarOptions>) -> Element {
    let ReactiveChartPlotState {
        width,
        height,
        data,
        series,
        active,
        inspect,
        ..
    } = state;
    let opts = options();
    let geometry = use_memo(use_reactive(
        (&data, &series, &width, &height, &opts),
        |(data, series, width, height, opts)| {
            build_radar_geometry(&data, &series, width, height, opts)
        },
    ));
    let active = active();
    let geom = geometry.read();
    if geom.too_few {
        return rsx! {
            text { x: "{geom.cx_s}", y: "{geom.cy_s}", "text-anchor": "middle", class: "v-chart-note",
                "Add at least three categories."
            }
        };
    }

    rsx! {
        g { class: "v-chart-grid", "aria-hidden": "true",
            if opts.variant == RadarChartVariant::Grid {
                {geom.ring_radii.iter().enumerate().map(|(i, r)| {
                    rsx! { circle { key: "{i}", cx: "{geom.cx_s}", cy: "{geom.cy_s}", r: "{r}", fill: "none" } }
                })}
            } else {
                {geom.ring_paths.iter().enumerate().map(|(i, d)| {
                    rsx! { path { key: "{i}", d: "{d}", fill: "none" } }
                })}
            }
            {geom.spokes.iter().enumerate().map(|(i, (x2, y2))| {
                rsx! { line { key: "{i}", x1: "{geom.cx_s}", x2: "{x2}", y1: "{geom.cy_s}", y2: "{y2}" } }
            })}
        }
        g { class: "v-chart-axis", "aria-hidden": "true",
            {geom.labels.iter().enumerate().map(|(i, (x, y, anchor, label))| {
                rsx! { text { key: "{i}", x: "{x}", y: "{y}", "text-anchor": "{anchor}", "{label}" } }
            })}
        }
        {geom.series.iter().map(|item| {
            let color = item.color;
            rsx! {
                AnimatedChartGroup {
                    key: "{item.key}",
                    opacity: 1.0,
                    initial_scale: Some(0.94),
                    use_scale_box: true,
                    AnimatedChartPath {
                        d: item.path.clone(),
                        fill: if item.incomplete { "none".to_string() } else { color.to_string() },
                        fill_opacity: Some(".18"),
                        stroke: Some(color.to_string()),
                        stroke_width: Some("2"),
                        animate_path_length: false,
                        opacity: 1.0,
                        use_scale_box: false,
                    }
                    {item.points.iter().map(|pt| {
                        let point_index = pt.index;
                        rsx! {
                            AnimatedChartCircle {
                                key: "{pt.key}",
                                data_slot: Some("chart-point"),
                                cx: pt.x,
                                cy: pt.y,
                                r: if active == Some(point_index) { 5.0 } else { 2.5 },
                                fill: color.to_string(),
                                stroke: "var(--card)",
                                stroke_width: "1.5",
                                use_scale_box: false,
                                initial_r: Some(0.0),
                                onpointerenter: move |_| inspect.call(point_index),
                            }
                        }
                    })}
                }
            }
        })}
    }
}
