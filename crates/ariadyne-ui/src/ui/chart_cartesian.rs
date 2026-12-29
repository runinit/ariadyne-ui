//! Shared Cartesian chart renderer (area, bar, line) ported from
//! `upstream/registry/cojeev/lib/chart-cartesian.tsx`.

use std::rc::Rc;

use dioxus::prelude::*;

use crate::ui::{
    chart::{
        ChartAppearance, ChartFrameReactive, ChartInteraction, ChartSummary, ReactiveChartPlotState,
    },
    chart_geometry::{
        ChartCurve, ChartPoint, ChartSeries, PlotPoint, StackedSegment, area_path, chart_domain,
        chart_role_var, format_coord, line_path, scale_value, stack_chart_data,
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

/// Shared Cartesian plot wrapper around [`ChartFrameReactive`].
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

    let options = CartesianOptions {
        kind,
        stacked,
        horizontal,
        curve,
    };
    let options = use_memo(use_reactive(&options, |options| options));
    let plot = use_callback(move |state: ReactiveChartPlotState| {
        rsx! { CartesianPlotView { state, options } }
    });

    rsx! {
        ChartFrameReactive {
            data: Rc::new(data),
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

#[derive(Clone, Copy, PartialEq)]
struct CartesianOptions {
    kind: CartesianChartKind,
    stacked: bool,
    horizontal: bool,
    curve: ChartCurve,
}

#[derive(Clone, Copy, PartialEq)]
struct PlotLayout {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
    count: usize,
}

impl PlotLayout {
    fn x(self, index: usize) -> f64 {
        if self.count == 1 {
            (self.left + self.right) / 2.0
        } else {
            self.left
                + index as f64 / self.count.saturating_sub(1).max(1) as f64
                    * (self.right - self.left)
        }
    }

    fn row(self) -> f64 {
        (self.bottom - self.top) / self.count.max(1) as f64
    }

    fn column(self) -> f64 {
        (self.right - self.left) / self.count.max(1) as f64
    }
}

#[derive(PartialEq)]
struct BarRect {
    index: usize,
    key: String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    start_y: f64,
}

enum SeriesGeometry {
    Bars(Rc<[BarRect]>),
    Trace {
        points: Rc<[Option<PlotPoint>]>,
        line: String,
        area: Option<String>,
    },
}

struct CartesianGeometry {
    domain: (f64, f64),
    ticks: [f64; 5],
    marks: Vec<SeriesGeometry>,
}

fn build_cartesian_geometry(
    data: &[ChartPoint],
    series: &[ChartSeries],
    layout: PlotLayout,
    options: CartesianOptions,
) -> CartesianGeometry {
    #[cfg(test)]
    tests::GEOMETRY_BUILDS.with(|count| count.set(count.get() + 1));
    let CartesianOptions {
        kind,
        stacked,
        horizontal,
        curve,
    } = options;
    let PlotLayout {
        left,
        right,
        top,
        bottom,
        ..
    } = layout;
    let domain = chart_domain(data, series, stacked);
    let ticks = std::array::from_fn(|index| domain.0 + (domain.1 - domain.0) * index as f64 / 4.0);
    let y = |value: f64| scale_value(value, domain, bottom, top);
    let stacks = stacked.then(|| stack_chart_data(data, series));
    let mut marks = Vec::with_capacity(series.len());
    for (series_index, item) in series.iter().enumerate() {
        let segment = |index: usize| {
            if let Some(stacks) = &stacks {
                stacks[index][series_index]
            } else {
                let value = data[index].finite(&item.key)?;
                Some(StackedSegment {
                    start: 0.0,
                    end: value,
                    value,
                })
            }
        };
        if kind == CartesianChartKind::Bar {
            let row = layout.row();
            let column = layout.column();
            let band = (if horizontal { row } else { column }) * 0.72;
            let thickness = if stacked {
                band
            } else {
                band / series.len() as f64
            };
            let offset = if stacked {
                0.0
            } else {
                series_index as f64 * thickness
            };
            let size = (thickness - if stacked { 0.0 } else { 3.0 }).max(1.0);
            let bars = data
                .iter()
                .enumerate()
                .filter_map(|(index, point)| {
                    let seg = segment(index)?;
                    let start_y = y(seg.start);
                    let (x, y, width, height) = if horizontal {
                        let a = scale_value(seg.start, domain, left, right);
                        let b = scale_value(seg.end, domain, left, right);
                        (
                            a.min(b),
                            top + row * index as f64 + row * 0.14 + offset,
                            (b - a).abs(),
                            size,
                        )
                    } else {
                        let end_y = y(seg.end);
                        (
                            left + column * index as f64 + column * 0.14 + offset,
                            start_y.min(end_y),
                            size,
                            (end_y - start_y).abs(),
                        )
                    };
                    Some(BarRect {
                        index,
                        key: format!("{}-{index}", point.label),
                        x,
                        y,
                        width,
                        height,
                        start_y,
                    })
                })
                .collect();
            marks.push(SeriesGeometry::Bars(bars));
            continue;
        }
        let mut points = Vec::with_capacity(data.len());
        let mut bottoms =
            (kind == CartesianChartKind::Area).then(|| Vec::with_capacity(data.len()));
        for index in 0..data.len() {
            let seg = segment(index);
            let x = layout.x(index);
            points.push(seg.map(|s| PlotPoint { x, y: y(s.end) }));
            if let Some(bottoms) = &mut bottoms {
                bottoms.push(seg.map(|s| PlotPoint { x, y: y(s.start) }));
            }
        }
        #[cfg(test)]
        tests::LINE_BUILDS.with(|count| count.set(count.get() + 1));
        let line = line_path(&points, curve);
        let area = bottoms.map(|bottoms| {
            #[cfg(test)]
            tests::AREA_BUILDS.with(|count| count.set(count.get() + 1));
            area_path(&points, &bottoms, curve)
        });
        marks.push(SeriesGeometry::Trace {
            points: points.into(),
            line,
            area,
        });
    }
    CartesianGeometry {
        domain,
        ticks,
        marks,
    }
}

#[component]
fn CartesianPlotView(state: ReactiveChartPlotState, options: Memo<CartesianOptions>) -> Element {
    let ReactiveChartPlotState {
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
    } = state;
    #[cfg(test)]
    tests::ACTIVE.with(|slot| slot.set(Some(active)));
    let options = options();
    let CartesianOptions {
        kind,
        horizontal,
        stacked,
        ..
    } = options;
    let layout = PlotLayout {
        left,
        right,
        top,
        bottom,
        count: data.len(),
    };
    let CartesianGeometry {
        domain,
        ticks,
        marks,
    } = build_cartesian_geometry(&data, &series, layout, options);
    let y = |value: f64| scale_value(value, domain, bottom, top);
    let x_value = |value: f64| scale_value(value, domain, left, right);
    let row = layout.row();
    let column = layout.column();
    let slots = ((right - left) / 65.0).floor().max(2.0);
    let label_every = ((data.len() as f64) / slots).ceil().max(1.0) as usize;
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
                            layout.x(index)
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
            CartesianCrosshair { active, layout, kind, horizontal }
            for (series_index, (item, mark)) in series.iter().zip(marks).enumerate() {
                {
                    let color = chart_role_var(item.role, series_index);
                    let content = match mark {
                        SeriesGeometry::Bars(bars) => rsx! {
                            CartesianBarSeries { bars, active, horizontal, stacked, color, inspect }
                        },
                        SeriesGeometry::Trace { points, line, area } => rsx! {
                            if let Some(fill) = area.filter(|fill| !fill.is_empty()) {
                                AnimatedChartPath {
                                    d: fill,
                                    fill: format!("url(#{id}-fill-{series_index})"),
                                    animate_path_length: false,
                                    initial_opacity: Some(0.0),
                                    opacity: 1.0,
                                    use_scale_box: false,
                                }
                            }
                            if !line.is_empty() {
                                AnimatedChartPath {
                                    d: line,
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
                            CartesianActiveDots { active, data: data.clone(), points, color }
                        },
                    };
                    rsx! {
                        AnimatedChartGroup {
                            key: "{item.key}",
                            opacity: 1.0,
                            use_scale_box: false,
                            {content}
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn CartesianCrosshair(
    active: Signal<Option<usize>>,
    layout: PlotLayout,
    kind: CartesianChartKind,
    horizontal: bool,
) -> Element {
    let Some(index) = active().filter(|&index| index < layout.count) else {
        return rsx! {};
    };
    let (x1, x2, y1, y2) = if horizontal {
        let cy = layout.top + layout.row() * (index as f64 + 0.5);
        (layout.left, layout.right, cy, cy)
    } else {
        let cx = if kind == CartesianChartKind::Bar {
            layout.left + layout.column() * (index as f64 + 0.5)
        } else {
            layout.x(index)
        };
        (cx, cx, layout.top, layout.bottom)
    };
    rsx! { AnimatedChartLine { x1, x2, y1, y2 } }
}

#[component]
fn CartesianActiveDots(
    active: Signal<Option<usize>>,
    data: Rc<Vec<ChartPoint>>,
    points: Rc<[Option<PlotPoint>]>,
    color: &'static str,
) -> Element {
    let active = active();
    let index = if points.len() == 1 {
        0
    } else if let Some(index) = active {
        index
    } else {
        return rsx! {};
    };
    let Some(Some(point)) = points.get(index) else {
        return rsx! {};
    };
    rsx! {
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

#[component]
fn CartesianBarSeries(
    bars: Rc<[BarRect]>,
    active: Signal<Option<usize>>,
    horizontal: bool,
    stacked: bool,
    color: &'static str,
    inspect: Callback<usize>,
) -> Element {
    let active = active();
    rsx! {
        for bar in bars.iter() {
            {
                let index = bar.index;
                let bar_key = bar.key.as_str();
                let opacity = if active.is_none() || active == Some(index) {
                    1.0
                } else {
                    0.48
                };
                let fill = color.to_string();
                let rx = if stacked { "2" } else { "5" };
                rsx! {
                    AnimatedChartBar {
                        key: "{bar_key}",
                        x: bar.x,
                        y: bar.y,
                        width: bar.width,
                        height: bar.height,
                        start_y: bar.start_y,
                        horizontal,
                        opacity,
                        fill,
                        rx,
                        onpointerenter: move |_| inspect.call(index),
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    thread_local! {
        pub(super) static GEOMETRY_BUILDS: Cell<usize> = const { Cell::new(0) };
        pub(super) static LINE_BUILDS: Cell<usize> = const { Cell::new(0) };
        pub(super) static AREA_BUILDS: Cell<usize> = const { Cell::new(0) };
        pub(super) static ACTIVE: Cell<Option<Signal<Option<usize>>>> = const { Cell::new(None) };
    }

    fn sample(kind: CartesianChartKind) -> Element {
        rsx! {
            CartesianChart {
                kind, variant: "linear",
                data: vec![
                    ChartPoint::new("Mon", [("a", Some(3.0))]),
                    ChartPoint::new("Tue", [("a", Some(7.0))]),
                ],
                series: vec![ChartSeries::new("a", "Read")],
            }
        }
    }

    #[test]
    fn inspection_updates_marks_without_rebuilding_geometry_or_unused_paths() {
        use CartesianChartKind::{Area, Bar, Line};

        for (kind, lines, areas) in [(Bar, 0, 0), (Line, 1, 0), (Area, 1, 1)] {
            GEOMETRY_BUILDS.set(0);
            LINE_BUILDS.set(0);
            AREA_BUILDS.set(0);
            let mut dom = VirtualDom::new_with_props(sample, kind);
            dom.rebuild_in_place();
            let mut active = ACTIVE.take().expect("mounted Cartesian plot");
            assert_eq!(GEOMETRY_BUILDS.get(), 1);
            for index in [Some(0), Some(1), None] {
                dom.in_runtime(|| active.set(index));
                dom.render_immediate(&mut dioxus::core::NoOpMutations);
                let html = dioxus_ssr::render(&dom);
                assert_eq!(html.contains("v-chart-crosshair"), index.is_some());
                let svg = html
                    .split('<')
                    .find(|tag| tag.contains(r#"data-slot="chart-svg""#))
                    .expect("chart SVG");
                assert_eq!(svg.contains("aria-describedby="), index.is_some());
                match kind {
                    Bar => assert_eq!(html.contains("opacity: 0.48"), index.is_some()),
                    Line | Area => assert_eq!(html.contains("<circle"), index.is_some()),
                }
                assert_eq!(GEOMETRY_BUILDS.get(), 1, "{kind:?}");
                assert_eq!(LINE_BUILDS.get(), lines, "{kind:?}");
                assert_eq!(AREA_BUILDS.get(), areas, "{kind:?}");
            }
        }
    }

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
