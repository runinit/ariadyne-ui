//! Shared circular chart renderer (pie, donut, radial) ported from
//! `upstream/registry/cojeev/lib/chart-circular.tsx`.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use dioxus::prelude::*;

use crate::{
    motion::geometry::js_round,
    ui::{
        chart::{
            ChartAppearance, ChartFrame, ChartInteraction, ChartLegendMode, ChartPlotState,
            ChartSummary,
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

/// Shared circular plot wrapper around [`ChartFrame`].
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
    let donut = variant == "donut";
    let semicircle = variant == "semicircle";
    let ceiling = if max.is_finite() && max > 0.0 {
        max
    } else {
        100.0
    };

    let mut plot_cfg = use_hook(|| CopyValue::new((kind, donut, semicircle, ceiling)));
    plot_cfg.set((kind, donut, semicircle, ceiling));

    let plot = use_callback(move |plot: ChartPlotState| {
        let (kind, donut, semicircle, ceiling) = *plot_cfg.peek();
        let ChartPlotState {
            data,
            point_roles,
            width,
            height,
            active,
            inspect,
            ..
        } = plot;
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
        let cy = if semicircle {
            height * 0.7
        } else {
            height / 2.0
        };
        let outer = (width / 2.0 - 16.0)
            .min(if semicircle { 150.0 } else { 124.0 })
            .max(1.0);
        let total: f64 = slices
            .iter()
            .map(|item| item.value.unwrap_or(0.0).max(0.0))
            .sum();
        let angles = if kind == CircularChartKind::Pie {
            pie_angles(&slices)
        } else {
            Vec::new()
        };
        let band = 18.0_f64.min(outer / (slices.len() + 1).max(2) as f64 * 0.72);
        let gap = band * 0.35;
        let cx_s = format_coord(cx);
        let cy_s = format_coord(cy);
        let outer_s = format_coord(outer);
        let inner_mask_s = format_coord(outer * 0.62);
        let radial_primary = match active {
            None => slices.len().to_string(),
            Some(index) => {
                let value = slices.get(index).and_then(|s| s.value).unwrap_or(0.0);
                let pct = js_round(clamp(value / ceiling, 0.0, 1.0) * 100.0) as i64;
                format!("{pct}%")
            }
        };
        let radial_secondary = if active.is_none() {
            "Measures"
        } else {
            "of target"
        };
        let pie_center_y = format_coord(cy + 2.0);
        let pie_label_y = format_coord(cy + 24.0);
        let radial_center_y = format_coord(cy + if semicircle { -6.0 } else { 2.0 });
        let radial_label_y = format_coord(cy + if semicircle { 17.0 } else { 24.0 });

        rsx! {
            if kind == CircularChartKind::Pie {
                circle { cx: "{cx_s}", cy: "{cy_s}", r: "{outer_s}", fill: "var(--v-beige)" }
                for (index, arc) in angles.iter().copied().enumerate() {
                    if arc.value > 0.0 {
                        {
                            let selected = active == Some(index);
                            let radius = outer - if selected { 0.0 } else { 3.0 };
                            let inner = if donut { outer * 0.64 } else { 0.0 };
                            let end = arc.start.max(arc.end - if slices.len() > 1 { 0.022 } else { 0.0 });
                            let path = arc_path(cx, cy, radius, inner, arc.start, end);
                            let color = chart_role_var(slices[index].role, index);
                            let opacity = if active.is_none() || selected { 1.0 } else { 0.5 };
                            rsx! {
                                AnimatedChartPath {
                                    key: "{slices[index].label}-{index}",
                                    d: path,
                                    fill: color.to_string(),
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
                        }
                    }
                }
                if donut {
                    circle { cx: "{cx_s}", cy: "{cy_s}", r: "{inner_mask_s}", fill: "var(--card)" }
                }
                if donut || total <= 0.0 {
                    {
                        let pie_total_text = if donut && total > 0.0 {
                            value_formatter
                                .map_or_else(|| format_tooltip_value(total), |f| f.call(total))
                        } else if total > 0.0 {
                            format_tooltip_value(total)
                        } else {
                            "—".to_string()
                        };
                        let pie_total_label = if total > 0.0 {
                            "Total"
                        } else {
                            "No positive values"
                        };
                        rsx! {
                            g { class: "v-chart-center", "aria-hidden": "true",
                                text { x: "{cx_s}", y: "{pie_center_y}", "text-anchor": "middle", "{pie_total_text}" }
                                text { class: "v-chart-center__label", x: "{cx_s}", y: "{pie_label_y}", "text-anchor": "middle", "{pie_total_label}" }
                            }
                        }
                    }
                }
            } else {
                for (index, slice) in slices.iter().enumerate() {
                    {
                        let radius = band.max(outer - index as f64 * (band + gap));
                        let inner = (radius - band).max(0.0);
                        let start = if semicircle { -PI } else { -FRAC_PI_2 };
                        let sweep = if semicircle { PI } else { TAU };
                        let progress = clamp(slice.value.unwrap_or(0.0) / ceiling, 0.0, 1.0);
                        let track = arc_path(cx, cy, radius, inner, start, start + sweep);
                        let fill = arc_path(cx, cy, radius, inner, start, start + sweep * progress);
                        let color = chart_role_var(slice.role, index);
                        let opacity = if active.is_none() || active == Some(index) {
                            1.0
                        } else {
                            0.45
                        };
                        rsx! {
                            AnimatedChartGroup {
                                key: "{slice.label}-{index}",
                                opacity,
                                use_scale_box: false,
                                onpointerenter: move |_| inspect.call(index),
                                path { d: "{track}", fill: "var(--v-beige)" }
                                if !fill.is_empty() {
                                    AnimatedChartPath {
                                        d: fill,
                                        fill: color.to_string(),
                                        animate_path_length: false,
                                        initial_opacity: Some(0.0),
                                        opacity: 1.0,
                                        use_scale_box: false,
                                    }
                                }
                            }
                        }
                    }
                }
                g { class: "v-chart-center", "aria-hidden": "true",
                    text { x: "{cx_s}", y: "{radial_center_y}", "text-anchor": "middle", "{radial_primary}" }
                    text { class: "v-chart-center__label", x: "{cx_s}", y: "{radial_label_y}", "text-anchor": "middle", "{radial_secondary}" }
                }
            }
        }
    });

    rsx! {
        ChartFrame {
            data: points,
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
