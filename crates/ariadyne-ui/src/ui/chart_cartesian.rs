//! Shared Cartesian chart renderer (area, bar, line) ported from
//! `upstream/registry/cojeev/lib/chart-cartesian.tsx`.

use dioxus::prelude::*;

use crate::ui::{
    chart::{ChartAppearance, ChartFrame, ChartInteraction, ChartPlotState, ChartSummary},
    chart_geometry::{
        ChartCurve, ChartPoint, ChartSeries, PlotPoint, area_path, chart_domain, chart_role_var,
        format_coord, line_path, scale_value, stack_chart_data,
    },
    chart_mark_motion::{
        AnimatedChartBar, AnimatedChartCircle, AnimatedChartGroup, AnimatedChartLine,
        AnimatedChartPath,
    },
    chart_tooltip::format_tooltip_value,
};

/// Plot geometry rendered by [`CartesianChart`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CartesianChartKind {
    /// Filled series drawn beneath a line stroke.
    Area,
    /// Grouped, stacked, or horizontal bars.
    Bar,
    /// Line strokes with linear, smooth, or step interpolation.
    Line,
}

/// Formats an axis tick like JavaScript `Number(value.toPrecision(2)).toLocaleString()`.
pub(crate) fn format_tick(value: f64) -> String {
    if !value.is_finite() {
        return format_tooltip_value(value);
    }
    if value == 0.0 {
        return "0".to_string();
    }
    let abs = value.abs();
    let exp = abs.log10().floor() as i32;
    let shift = 1 - exp;
    let rounded_abs = if shift.abs() > 300 {
        format!("{abs:.1e}").parse::<f64>().unwrap_or(abs)
    } else if shift >= 0 {
        let scale = 10_f64.powi(shift);
        (abs * scale + 0.5).floor() / scale
    } else {
        let scale = 10_f64.powi(-shift);
        (abs / scale + 0.5).floor() * scale
    };
    let signed = if value.is_sign_negative() && rounded_abs != 0.0 {
        -rounded_abs
    } else {
        rounded_abs
    };
    format_tooltip_value(signed)
}

/// Truncates an SVG axis label to `max_units` UTF-16 code units, matching JavaScript
/// `label.length > max ? `${label.slice(0, max - 1)}…` : label`.
pub(crate) fn truncate_chart_label(label: &str, max_units: usize) -> String {
    if label.encode_utf16().count() <= max_units {
        return label.to_string();
    }
    let keep = max_units.saturating_sub(1);
    let mut units = 0;
    let mut out = String::new();
    for ch in label.chars() {
        let len = ch.len_utf16();
        if units + len > keep {
            break;
        }
        out.push(ch);
        units += len;
    }
    out.push('…');
    out
}

/// Shared Cartesian plot wrapper around [`ChartFrame`].
#[component]
pub(crate) fn CartesianChart(
    kind: CartesianChartKind,
    variant: String,
    data: Vec<ChartPoint>,
    series: Vec<ChartSeries>,
    #[props(default = "Chart".to_string())] caption: String,
    description: Option<String>,
    #[props(default = true)] show_table: bool,
    #[props(default)] table_visible: bool,
    value_formatter: Option<Callback<f64, String>>,
    #[props(default = "No observations to plot.".to_string())] empty_message: String,
    appearance: Option<ChartAppearance>,
    summary: Option<ChartSummary>,
    #[props(extends = GlobalAttributes, extends = figure)] attributes: Vec<Attribute>,
) -> Element {
    let stacked = variant == "stacked";
    let horizontal = kind == CartesianChartKind::Bar && variant == "horizontal";
    let curve = match variant.as_str() {
        "smooth" => ChartCurve::Smooth,
        "step" => ChartCurve::Step,
        _ => ChartCurve::Linear,
    };
    let interaction = if horizontal {
        ChartInteraction::Y
    } else if kind == CartesianChartKind::Bar {
        ChartInteraction::Columns
    } else {
        ChartInteraction::X
    };

    let mut plot_cfg = use_hook(|| CopyValue::new((kind, stacked, horizontal, curve)));
    plot_cfg.set((kind, stacked, horizontal, curve));

    let plot = use_callback(move |plot: ChartPlotState| {
        let (kind, stacked, horizontal, curve) = *plot_cfg.peek();
        let ChartPlotState {
            data,
            series,
            left,
            right,
            top,
            bottom,
            active,
            id,
            inspect,
            ..
        } = plot;
        let domain = chart_domain(&data, &series, stacked);
        let y = |value: f64| scale_value(value, domain, bottom, top);
        let x_value = |value: f64| scale_value(value, domain, left, right);
        let x = |index: usize| {
            if data.len() == 1 {
                (left + right) / 2.0
            } else {
                left + index as f64 / data.len().saturating_sub(1).max(1) as f64 * (right - left)
            }
        };
        let ticks: [f64; 5] =
            std::array::from_fn(|index| domain.0 + (domain.1 - domain.0) * (index as f64) / 4.0);
        let stacks = stack_chart_data(&data, &series);
        let count_f = data.len().max(1) as f64;
        let row = (bottom - top) / count_f;
        let column = (right - left) / count_f;
        let slots = ((right - left) / 65.0).floor().max(2.0);
        let label_every = ((data.len() as f64) / slots).ceil().max(1.0) as usize;

        let active_idx = active.unwrap_or(0);
        let cursor = if horizontal {
            let cy = top + row * (active_idx as f64 + 0.5);
            (left, right, cy, cy)
        } else {
            let cx = if kind == CartesianChartKind::Bar {
                left + column * (active_idx as f64 + 0.5)
            } else {
                x(active_idx)
            };
            (cx, cx, top, bottom)
        };

        let clip_id = format!("{id}-plot-clip");
        let clip_url = format!("url(#{clip_id})");
        let clip_x = format_coord(left - 5.0);
        let clip_y = format_coord(top - 5.0);
        let clip_w = format_coord(right - left + 10.0);
        let clip_h = format_coord(bottom - top + 10.0);
        let left_s = format_coord(left);
        let right_s = format_coord(right);
        let top_s = format_coord(top);
        let bottom_s = format_coord(bottom);
        let tick_y_axis = format_coord(bottom + 24.0);
        let label_x_axis = format_coord(bottom + 26.0);
        let left_label_x = format_coord(left - 10.0);
        let last_index = data.len().saturating_sub(1);

        rsx! {
            defs {
                clipPath { id: "{clip_id}",
                    rect { x: "{clip_x}", y: "{clip_y}", width: "{clip_w}", height: "{clip_h}" }
                }
                for (index, item) in series.iter().enumerate() {
                    linearGradient {
                        key: "{item.key}",
                        id: "{id}-fill-{index}",
                        x1: "0",
                        y1: "0",
                        x2: "0",
                        y2: "1",
                        stop {
                            offset: "0%",
                            "stop-color": chart_role_var(item.role, index),
                            "stop-opacity": ".58",
                        }
                        stop {
                            offset: "100%",
                            "stop-color": chart_role_var(item.role, index),
                            "stop-opacity": ".05",
                        }
                    }
                }
            }
            g { class: "v-chart-grid", "aria-hidden": "true",
                for (index, tick) in ticks.iter().copied().enumerate() {
                    if horizontal {
                        g { key: "{index}",
                            line {
                                x1: "{format_coord(x_value(tick))}",
                                x2: "{format_coord(x_value(tick))}",
                                y1: "{top_s}",
                                y2: "{bottom_s}",
                            }
                            text {
                                x: "{format_coord(x_value(tick))}",
                                y: "{tick_y_axis}",
                                "text-anchor": "middle",
                                "{format_tick(tick)}"
                            }
                        }
                    } else {
                        g { key: "{index}",
                            line {
                                x1: "{left_s}",
                                x2: "{right_s}",
                                y1: "{format_coord(y(tick))}",
                                y2: "{format_coord(y(tick))}",
                            }
                            text {
                                x: "{left_label_x}",
                                y: "{format_coord(y(tick) + 4.0)}",
                                "text-anchor": "end",
                                "{format_tick(tick)}"
                            }
                        }
                    }
                }
            }
            g { class: "v-chart-axis", "aria-hidden": "true",
                for (index, point) in data.iter().enumerate() {
                    if horizontal {
                        text {
                            key: "{index}",
                            x: "{left_label_x}",
                            y: "{format_coord(top + row * (index as f64 + 0.5) + 4.0)}",
                            "text-anchor": "end",
                            "{truncate_chart_label(&point.label, 12)}"
                        }
                    } else if index % label_every == 0 || index == last_index {
                        {
                            let axis_x = format_coord(if kind == CartesianChartKind::Bar {
                                left + column * (index as f64 + 0.5)
                            } else {
                                x(index)
                            });
                            let anchor = if kind == CartesianChartKind::Bar {
                                "middle"
                            } else if index == 0 {
                                "start"
                            } else if index == last_index {
                                "end"
                            } else {
                                "middle"
                            };
                            rsx! {
                                text {
                                    key: "{index}",
                                    x: "{axis_x}",
                                    y: "{label_x_axis}",
                                    "text-anchor": anchor,
                                    "{truncate_chart_label(&point.label, 12)}"
                                }
                            }
                        }
                    }
                }
            }
            g { "clip-path": "{clip_url}",
                if active.is_some() {
                    AnimatedChartLine {
                        x1: cursor.0,
                        x2: cursor.1,
                        y1: cursor.2,
                        y2: cursor.3,
                    }
                }
                for (series_index, item) in series.iter().enumerate() {
                    {
                        let color = chart_role_var(item.role, series_index);
                        let points: Vec<Option<PlotPoint>> = data
                            .iter()
                            .enumerate()
                            .map(|(index, point)| {
                                let value = point.finite(&item.key)?;
                                let stacked_end = stacks
                                    .get(index)
                                    .and_then(|s| s.get(series_index))
                                    .copied()
                                    .flatten()
                                    .map_or(value, |seg| seg.end);
                                Some(PlotPoint {
                                    x: x(index),
                                    y: y(if stacked { stacked_end } else { value }),
                                })
                            })
                            .collect();
                        let bottoms: Vec<Option<PlotPoint>> = data
                            .iter()
                            .enumerate()
                            .map(|(index, point)| {
                                point.finite(&item.key)?;
                                let stacked_start = stacks
                                    .get(index)
                                    .and_then(|s| s.get(series_index))
                                    .copied()
                                    .flatten()
                                    .map_or(0.0, |seg| seg.start);
                                Some(PlotPoint {
                                    x: x(index),
                                    y: y(if stacked { stacked_start } else { 0.0 }),
                                })
                            })
                            .collect();
                        let path = line_path(&points, curve);
                        let fill = area_path(&points, &bottoms, curve);
                        let fill_url = format!("url(#{id}-fill-{series_index})");
                        rsx! {
                            AnimatedChartGroup {
                                key: "{item.key}",
                                opacity: 1.0,
                                use_scale_box: false,
                                if kind == CartesianChartKind::Bar {
                                    for (index, point) in data.iter().enumerate() {
                                        if let Some(value) = point.finite(&item.key) {
                                            {
                                                let seg = stacks
                                                    .get(index)
                                                    .and_then(|s| s.get(series_index))
                                                    .copied()
                                                    .flatten();
                                                let start = if stacked {
                                                    seg.map_or(0.0, |s| s.start)
                                                } else {
                                                    0.0
                                                };
                                                let end = if stacked {
                                                    seg.map_or(value, |s| s.end)
                                                } else {
                                                    value
                                                };
                                                let band = (if horizontal { row } else { column }) * 0.72;
                                                let thickness = if stacked {
                                                    band
                                                } else {
                                                    band / series.len().max(1) as f64
                                                };
                                                let offset = if stacked {
                                                    0.0
                                                } else {
                                                    series_index as f64 * thickness
                                                };
                                                let (bx, by, bw, bh) = if horizontal {
                                                    let a = x_value(start);
                                                    let b = x_value(end);
                                                    (
                                                        a.min(b),
                                                        top + row * index as f64 + row * 0.14 + offset,
                                                        (b - a).abs(),
                                                        (thickness - if stacked { 0.0 } else { 3.0 }).max(1.0),
                                                    )
                                                } else {
                                                    let a = y(start);
                                                    let b = y(end);
                                                    (
                                                        left + column * index as f64 + column * 0.14 + offset,
                                                        a.min(b),
                                                        (thickness - if stacked { 0.0 } else { 3.0 }).max(1.0),
                                                        (b - a).abs(),
                                                    )
                                                };
                                                let opacity = if active.is_none() || active == Some(index) {
                                                    1.0
                                                } else {
                                                    0.48
                                                };
                                                let bar_rx = if stacked { "2" } else { "5" };
                                                rsx! {
                                                    AnimatedChartBar {
                                                        key: "{point.label}-{index}",
                                                        x: bx,
                                                        y: by,
                                                        width: bw,
                                                        height: bh,
                                                        start_y: y(start),
                                                        horizontal,
                                                        opacity,
                                                        fill: color.to_string(),
                                                        rx: bar_rx,
                                                        onpointerenter: move |_| inspect.call(index),
                                                    }
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    if kind == CartesianChartKind::Area && !fill.is_empty() {
                                        AnimatedChartPath {
                                            d: fill,
                                            fill: fill_url,
                                            animate_path_length: false,
                                            initial_opacity: Some(0.0),
                                            opacity: 1.0,
                                            use_scale_box: false,
                                        }
                                    }
                                    if !path.is_empty() {
                                        AnimatedChartPath {
                                            d: path,
                                            fill: "none".to_string(),
                                            stroke: Some(color.to_string()),
                                            stroke_width: Some("2.5"),
                                            stroke_linecap: Some("round"),
                                            stroke_linejoin: Some("round"),
                                            animate_path_length: true,
                                            opacity: 1.0,
                                            use_scale_box: false,
                                        }
                                    }
                                    for (index, point) in points.iter().copied().enumerate() {
                                        if let Some(point) = point.filter(|_| data.len() == 1 || active == Some(index)) {
                                            AnimatedChartCircle {
                                                key: "{data[index].label}-{index}",
                                                cx: point.x,
                                                cy: point.y,
                                                r: if active == Some(index) { 5.0 } else { 3.0 },
                                                fill: color.to_string(),
                                                stroke: "var(--card)",
                                                stroke_width: "2",
                                                use_scale_box: true,
                                                initial_scale: Some(0.0),
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    });

    rsx! {
        ChartFrame {
            data,
            series,
            caption,
            description,
            show_table,
            table_visible,
            value_formatter,
            interaction,
            empty_message,
            appearance,
            summary,
            plot,
            attributes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_tick_matches_js_two_significant_digits() {
        assert_eq!(format_tick(0.0), "0");
        assert_eq!(format_tick(-0.0), "0");
        assert_eq!(format_tick(5.0), "5");
        assert_eq!(format_tick(100.0), "100");
        assert_eq!(format_tick(1234.0), "1,200");
        assert_eq!(format_tick(0.01234), "0.012");
        assert_eq!(format_tick(0.15), "0.15");
        assert_eq!(format_tick(0.00012), "0");
        assert_eq!(format_tick(40.5), "41");
        assert_eq!(format_tick(-40.5), "-41");
        assert_eq!(format_tick(94.5), "95");
        assert_eq!(format_tick(405.0), "410");
        assert_eq!(format_tick(99.5), "100");
        assert_eq!(format_tick(f64::NAN), "NaN");
    }

    #[test]
    fn truncate_chart_label_preserves_short_and_ellipsizes_long_utf8() {
        assert_eq!(truncate_chart_label("Mon", 12), "Mon");
        assert_eq!(truncate_chart_label("123456789012", 12), "123456789012");
        assert_eq!(truncate_chart_label("1234567890123", 12), "12345678901…");
        assert_eq!(truncate_chart_label("Connection!", 11), "Connection!");
        assert_eq!(truncate_chart_label("Connections!", 11), "Connection…");
        assert_eq!(truncate_chart_label("überprüfung!", 11), "überprüfun…");
        assert_eq!(truncate_chart_label("😀abcdefghijk", 12), "😀abcdefghi…");
        assert_eq!(truncate_chart_label("😀😀😀😀😀😀x", 12), "😀😀😀😀😀…");
    }
}
