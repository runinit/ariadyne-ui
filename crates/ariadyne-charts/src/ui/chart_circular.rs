//! Shared circular chart renderer (pie, donut, radial) ported from
//! `upstream/registry/cojeev/lib/chart-circular.tsx`.

use std::{
    f64::consts::{FRAC_PI_2, PI, TAU},
    rc::Rc,
};

use dioxus::prelude::*;

use crate::{
    motion::geometry::js_round,
    ui::{
        chart::{
            ChartAppearance, ChartFrameReactive, ChartInteraction, ChartLegendMode, ChartSummary,
            ReactiveChartPlotState,
        },
        chart_geometry::{
            ChartPoint, ChartSeries, ChartSlice, arc_path, chart_role_var, clamp, format_coord,
            pie_angles,
        },
        chart_mark_motion::{AnimatedChartGroup, AnimatedChartPath},
        chart_tooltip::format_tooltip_value,
    },
};

/// Plot geometry rendered by [`CircularChart`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CircularChartKind {
    /// Proportional pie wedges or donut ring.
    Pie,
    /// Concentric radial progress rings (full circle or semicircle).
    Radial,
}

#[derive(Clone, Copy, PartialEq)]
struct CircularOptions {
    kind: CircularChartKind,
    donut: bool,
    semicircle: bool,
    ceiling: f64,
}

#[derive(Clone, PartialEq)]
struct PieWedgeGeometry {
    index: usize,
    key: String,
    rest_path: String,
    selected_path: String,
    color: &'static str,
}

#[derive(Clone, PartialEq)]
struct RadialRingGeometry {
    index: usize,
    key: String,
    track: String,
    fill: String,
    color: &'static str,
    pct_text: String,
}

#[derive(PartialEq)]
struct CircularGeometry {
    cx_s: String,
    cy_s: String,
    outer_s: String,
    inner_mask_s: String,
    pie_center_y: String,
    pie_label_y: String,
    radial_center_y: String,
    radial_label_y: String,
    total: f64,
    slice_count_text: String,
    wedges: Vec<PieWedgeGeometry>,
    rings: Vec<RadialRingGeometry>,
}

fn build_circular_geometry(
    data: &[ChartPoint],
    point_roles: &[crate::ui::ChartRole],
    width: f64,
    height: f64,
    options: CircularOptions,
) -> CircularGeometry {
    let slices: Vec<ChartSlice> = data
        .iter()
        .enumerate()
        .map(|(index, point)| ChartSlice {
            label: point.label.clone(),
            value: point.finite("value"),
            role: point_roles.get(index).copied(),
        })
        .collect();
    let cx = width / 2.0;
    let cy = if options.semicircle {
        height * 0.7
    } else {
        height / 2.0
    };
    let outer = (width / 2.0 - 16.0)
        .min(if options.semicircle { 150.0 } else { 124.0 })
        .max(1.0);
    let total: f64 = slices
        .iter()
        .map(|item| item.value.unwrap_or(0.0).max(0.0))
        .sum();
    let mut wedges = Vec::new();
    let mut rings = Vec::new();
    if options.kind == CircularChartKind::Pie {
        let angles = pie_angles(&slices);
        let inner = if options.donut { outer * 0.64 } else { 0.0 };
        let gap_angle = if slices.len() > 1 { 0.022 } else { 0.0 };
        for (index, arc) in angles.into_iter().enumerate() {
            if arc.value <= 0.0 {
                continue;
            }
            let Some(slice) = slices.get(index) else {
                continue;
            };
            let end = arc.start.max(arc.end - gap_angle);
            wedges.push(PieWedgeGeometry {
                index,
                key: format!("{}-{index}", slice.label),
                rest_path: arc_path(cx, cy, outer - 3.0, inner, arc.start, end),
                selected_path: arc_path(cx, cy, outer, inner, arc.start, end),
                color: chart_role_var(slice.role, index),
            });
        }
    } else {
        let band = 18.0_f64.min(outer / (slices.len() + 1).max(2) as f64 * 0.72);
        let gap = band * 0.35;
        let start = if options.semicircle { -PI } else { -FRAC_PI_2 };
        let sweep = if options.semicircle { PI } else { TAU };
        for (index, slice) in slices.iter().enumerate() {
            let radius = band.max(outer - index as f64 * (band + gap));
            let inner = (radius - band).max(0.0);
            let progress = clamp(slice.value.unwrap_or(0.0) / options.ceiling, 0.0, 1.0);
            let pct = js_round(progress * 100.0) as i64;
            rings.push(RadialRingGeometry {
                index,
                key: format!("{}-{index}", slice.label),
                track: arc_path(cx, cy, radius, inner, start, start + sweep),
                fill: arc_path(cx, cy, radius, inner, start, start + sweep * progress),
                color: chart_role_var(slice.role, index),
                pct_text: format!("{pct}%"),
            });
        }
    }
    CircularGeometry {
        cx_s: format_coord(cx),
        cy_s: format_coord(cy),
        outer_s: format_coord(outer),
        inner_mask_s: format_coord(outer * 0.62),
        pie_center_y: format_coord(cy + 2.0),
        pie_label_y: format_coord(cy + 24.0),
        radial_center_y: format_coord(cy + if options.semicircle { -6.0 } else { 2.0 }),
        radial_label_y: format_coord(cy + if options.semicircle { 17.0 } else { 24.0 }),
        total,
        slice_count_text: slices.len().to_string(),
        wedges,
        rings,
    }
}

/// Shared circular plot wrapper around [`ChartFrameReactive`].
#[component]
pub(crate) fn CircularChart(
    kind: CircularChartKind,
    variant: String,
    #[props(default = 100.0)] max: f64,
    data: Vec<ChartSlice>,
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
    let points: Vec<ChartPoint> = data
        .iter()
        .map(|item| ChartPoint::new(item.label.clone(), [("value", item.value)]))
        .collect();
    let point_roles = data.iter().map(|item| item.role).collect();
    let series = vec![ChartSeries::new(
        "value",
        if kind == CircularChartKind::Radial {
            "Progress"
        } else {
            "Amount"
        },
    )];
    let options = CircularOptions {
        kind,
        donut: variant == "donut",
        semicircle: variant == "semicircle",
        ceiling: if max.is_finite() && max > 0.0 {
            max
        } else {
            100.0
        },
    };
    let options = use_memo(use_reactive(&options, |options| options));
    let plot = use_callback(move |state: ReactiveChartPlotState| {
        rsx! { CircularPlotView { state, options, value_formatter } }
    });

    rsx! {
        ChartFrameReactive {
            data: Rc::new(points),
            series,
            caption,
            description,
            show_table,
            table_visible,
            value_formatter,
            legend_mode: ChartLegendMode::Points,
            interaction: ChartInteraction::Shape,
            empty_message,
            appearance,
            summary,
            point_roles,
            plot,
            attributes,
        }
    }
}

#[component]
fn CircularPlotView(
    state: ReactiveChartPlotState,
    options: Memo<CircularOptions>,
    value_formatter: Option<Callback<f64, String>>,
) -> Element {
    let ReactiveChartPlotState {
        data,
        point_roles,
        width,
        height,
        active,
        inspect,
        ..
    } = state;
    let opts = options();
    let geometry = use_memo(use_reactive(
        (&data, &point_roles, &width, &height, &opts),
        |(data, point_roles, width, height, opts)| {
            build_circular_geometry(&data, &point_roles, width, height, opts)
        },
    ));
    let active = active();
    let geom = geometry.read();
    let radial_primary = match active {
        None => geom.slice_count_text.as_str(),
        Some(index) => geom
            .rings
            .get(index)
            .map_or("0%", |ring| ring.pct_text.as_str()),
    };
    let radial_secondary = if active.is_none() {
        "Measures"
    } else {
        "of target"
    };
    let pie_total_text = if opts.donut && geom.total > 0.0 {
        value_formatter.map_or_else(|| format_tooltip_value(geom.total), |f| f.call(geom.total))
    } else if geom.total > 0.0 {
        format_tooltip_value(geom.total)
    } else {
        "—".to_string()
    };
    let pie_total_label = if geom.total > 0.0 {
        "Total"
    } else {
        "No positive values"
    };

    rsx! {
        if opts.kind == CircularChartKind::Pie {
            circle { cx: "{geom.cx_s}", cy: "{geom.cy_s}", r: "{geom.outer_s}", fill: "var(--v-beige)" }
            {geom.wedges.iter().map(|wedge| {
                let index = wedge.index;
                let selected = active == Some(index);
                let path = if selected {
                    wedge.selected_path.clone()
                } else {
                    wedge.rest_path.clone()
                };
                let opacity = if active.is_none() || selected { 1.0 } else { 0.5 };
                rsx! {
                    AnimatedChartPath {
                        key: "{wedge.key}",
                        d: path,
                        fill: wedge.color.to_string(),
                        stroke: Some("var(--card)".to_string()),
                        stroke_width: Some("2"),
                        animate_path_length: false,
                        initial_opacity: Some(0.0),
                        opacity,
                        initial_scale: Some(0.94),
                        use_scale_box: true,
                        onpointerenter: move |_| inspect.call(index),
                    }
                }
            })}
            if opts.donut {
                circle { cx: "{geom.cx_s}", cy: "{geom.cy_s}", r: "{geom.inner_mask_s}", fill: "var(--card)" }
            }
            if opts.donut || geom.total <= 0.0 {
                g { class: "v-chart-center", "aria-hidden": "true",
                    text { x: "{geom.cx_s}", y: "{geom.pie_center_y}", "text-anchor": "middle", "{pie_total_text}" }
                    text { class: "v-chart-center__label", x: "{geom.cx_s}", y: "{geom.pie_label_y}", "text-anchor": "middle", "{pie_total_label}" }
                }
            }
        } else {
            {geom.rings.iter().map(|ring| {
                let index = ring.index;
                let opacity = if active.is_none() || active == Some(index) {
                    1.0
                } else {
                    0.45
                };
                rsx! {
                    AnimatedChartGroup {
                        key: "{ring.key}",
                        opacity,
                        use_scale_box: false,
                        onpointerenter: move |_| inspect.call(index),
                        path { d: "{ring.track}", fill: "var(--v-beige)" }
                        if !ring.fill.is_empty() {
                            AnimatedChartPath {
                                d: ring.fill.clone(),
                                fill: ring.color.to_string(),
                                animate_path_length: false,
                                initial_opacity: Some(0.0),
                                opacity: 1.0,
                                use_scale_box: false,
                            }
                        }
                    }
                }
            })}
            g { class: "v-chart-center", "aria-hidden": "true",
                text { x: "{geom.cx_s}", y: "{geom.radial_center_y}", "text-anchor": "middle", "{radial_primary}" }
                text { class: "v-chart-center__label", x: "{geom.cx_s}", y: "{geom.radial_label_y}", "text-anchor": "middle", "{radial_secondary}" }
            }
        }
    }
}
