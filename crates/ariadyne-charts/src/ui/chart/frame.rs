//! Shared plot layout, inspection, and legend controls.

use std::{
    f64::consts::{FRAC_PI_2, TAU},
    rc::Rc,
};

use crate::attributes::attributes;
use dioxus::prelude::*;

use super::{CHART_TABLE_PAGE_SIZE, ChartContainer, ChartDataTable, table_row_page, use_chart_id};
use crate::{
    Slot,
    attributes::merge,
    motion::{
        Channels, Surface,
        browser::dom::{self, StyleExt},
        use_behaviour, use_choreography,
    },
    ui::{
        Button, ButtonSize, ButtonVariant, Card, CardContent, CardDescription, CardFooter,
        CardHeader, CardTitle, ChartPoint, ChartRole, ChartSeries, ChartTooltip,
        ChartTooltipBounds, ChartTooltipData, ChartTooltipItem, MotionPresence, MotionSurface,
        PlotPoint, PresencePreset, chart_geometry::use_chart_motion, chart_role, chart_role_var,
        chart_tooltip::format_tooltip_value,
    },
};
use ariadyne_foundation::hooks::set_if_changed;

/// Which part of a dataset a legend button controls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChartLegendMode {
    /// Toggle a complete series.
    #[default]
    Series,
    /// Toggle an individual observation.
    Points,
}

/// How pointer movement selects a visible observation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChartInteraction {
    /// Nearest sample along the horizontal axis.
    #[default]
    X,
    /// Containing horizontal band along the vertical axis.
    Y,
    /// Containing vertical band along the horizontal axis.
    Columns,
    /// Nearest spoke starting at twelve o'clock.
    Radar,
    /// Marks select themselves using the plot's inspect callback.
    Shape,
}

/// Reading layout independent of plot geometry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChartAppearance {
    /// Prioritize the interactive plot.
    #[default]
    Analysis,
    /// Include a source measure.
    Brief,
    /// Keep exact values visible alongside the plot.
    Ledger,
}

impl ChartAppearance {
    fn token(self) -> &'static str {
        match self {
            Self::Analysis => "analysis",
            Self::Brief => "brief",
            Self::Ledger => "ledger",
        }
    }
}

/// A source measure independent of the current legend selection.
#[derive(Clone, PartialEq)]
pub struct ChartSummary {
    /// Measure name.
    pub label: String,
    /// Formatted value or custom content.
    pub value: Element,
    /// Optional context for the measure.
    pub detail: Option<String>,
}

impl ChartSummary {
    /// Creates a summary measure with a label and rendered value.
    #[must_use]
    pub fn new(label: impl Into<String>, value: Element) -> Self {
        Self {
            label: label.into(),
            value,
            detail: None,
        }
    }

    /// Attaches optional context displayed beside the summary measure.
    #[must_use]
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

/// The measured coordinate system and visible rows supplied to a plot renderer.
#[derive(Clone, PartialEq)]
pub struct ChartPlotState {
    /// SVG viewport width.
    pub width: f64,
    /// SVG viewport height.
    pub height: f64,
    /// Left plot boundary.
    pub left: f64,
    /// Right plot boundary.
    pub right: f64,
    /// Top plot boundary.
    pub top: f64,
    /// Bottom plot boundary.
    pub bottom: f64,
    /// Visible observations in source order.
    pub data: Vec<ChartPoint>,
    /// Visible series with resolved chart roles.
    pub series: Vec<ChartSeries>,
    /// Resolved chart roles in visible point order for point legends.
    pub point_roles: Vec<ChartRole>,
    /// Inspected index into the visible data.
    pub active: Option<usize>,
    /// Stable prefix for SVG definitions.
    pub id: String,
    /// Selects a visible observation, clamping to the available range.
    pub inspect: Callback<usize>,
}

/// Shared plot inputs with inspection updates scoped to the marks that need them.
#[derive(Clone, PartialEq)]
pub(crate) struct ReactiveChartPlotState {
    /// SVG viewport width.
    pub(crate) width: f64,
    /// SVG viewport height.
    pub(crate) height: f64,
    /// Left plot boundary.
    pub(crate) left: f64,
    /// Right plot boundary.
    pub(crate) right: f64,
    /// Top plot boundary.
    pub(crate) top: f64,
    /// Bottom plot boundary.
    pub(crate) bottom: f64,
    /// Visible observations in source order.
    pub(crate) data: Rc<Vec<ChartPoint>>,
    /// Visible series with resolved chart roles.
    pub(crate) series: Rc<Vec<ChartSeries>>,
    /// Resolved chart roles in visible point order for point legends.
    pub(crate) point_roles: Rc<Vec<ChartRole>>,
    /// Inspected index into the visible data.
    pub(crate) active: Signal<Option<usize>>,
    /// Stable prefix for SVG definitions.
    pub(crate) id: String,
    /// Selects a visible observation, clamping to the available range.
    pub(crate) inspect: Callback<usize>,
}

const HEIGHT: f64 = 300.0;
const TOP: f64 = 24.0;
const BOTTOM: f64 = HEIGHT - 42.0;

#[derive(Clone, Copy)]
struct Layout {
    width: f64,
    left: f64,
    right: f64,
    count: usize,
    interaction: ChartInteraction,
}

impl Layout {
    fn index(self, p: PlotPoint) -> Option<usize> {
        if self.count == 0 {
            return None;
        }
        let count = self.count as f64;
        let fraction = (p.x - self.left) / (self.right - self.left);
        let index = match self.interaction {
            ChartInteraction::X => (fraction * (count - 1.0)).round(),
            ChartInteraction::Columns => (fraction * count).floor(),
            ChartInteraction::Y => ((p.y - TOP) / (BOTTOM - TOP) * count).floor(),
            ChartInteraction::Radar => {
                let angle =
                    ((p.y - HEIGHT / 2.0).atan2(p.x - self.width / 2.0) + FRAC_PI_2 + TAU) % TAU;
                (angle / TAU * count).round() % count
            }
            ChartInteraction::Shape => return None,
        };
        Some((index as usize).min(self.count.saturating_sub(1)))
    }
}

fn use_plot_width() -> (crate::motion::Mount, f64) {
    let mut width = use_signal(|| 640.0);
    let update = use_callback(move |pixels: i32| {
        let next = f64::from(pixels.max(64));
        if pixels > 0 && *width.peek() != next {
            width.set(next);
        }
    });
    let mount = use_behaviour(move |el| {
        let node = el.clone();
        let measure = move || update.call(node.client_width());
        measure();
        let observer = dom::Resizes::new(move |_| measure());
        if let Some(observer) = &observer {
            observer.observe(&el);
        }
        observer
    });
    (mount, width())
}

fn use_frame_entry() -> crate::motion::Mount {
    let timing = use_chart_motion();
    use_behaviour(move |el| {
        let initial = Channels {
            opacity: 0.0,
            y: 6.0,
            ..Channels::SHOWN
        };
        let timing = *timing.peek();
        let surface = Surface::new(
            &el,
            if timing.quiet {
                Channels::SHOWN
            } else {
                initial
            },
            initial,
            Channels::SHOWN,
        );
        if !timing.quiet {
            el.style_to("transform", "translateY(var(--presence-y,0px))");
            surface.to(Channels::SHOWN, timing.transition, move || {
                el.style_to("transform", "")
            });
        }
        surface
    })
}

// Keep the outgoing plot mounted but inert until its fade ends. The next branch
// mounts only then, so the plot never occupies two rows during a transition.
fn use_plot_transition(has_values: bool) -> (bool, crate::motion::Mount) {
    let timing = use_choreography();
    let mut shown = use_signal(|| has_values);
    let mut surface = use_hook(|| CopyValue::new(None::<Surface>));
    let mut initial = use_hook(|| CopyValue::new(true));
    let hidden = Channels {
        opacity: 0.0,
        ..Channels::SHOWN
    };
    let mount = use_behaviour(move |el| {
        let from = if initial.replace(false) || timing.peek().quiet {
            Channels::SHOWN
        } else {
            hidden
        };
        let next = Surface::new(&el, from, hidden, hidden);
        next.show(&timing.peek(), 0.0);
        surface.set(Some(next));
    });
    let switch = use_callback(move |next| shown.set(next));
    use_effect(use_reactive((&has_values,), move |(target,)| {
        let timing = timing();
        let guard = surface.peek();
        if let Some(surface) = guard.as_ref() {
            if shown() == target {
                surface.show(&timing, 0.0);
            } else {
                surface.to(hidden, timing.transition, move || switch.call(target));
            }
        } else if shown() != target {
            switch.call(target);
        }
    }));
    (shown(), mount)
}

#[component]
fn ChartTableSection(
    id: String,
    caption: String,
    data: Rc<Vec<ChartPoint>>,
    series: Rc<Vec<ChartSeries>>,
    expanded: bool,
) -> Element {
    let mut table_page = use_signal(|| 0_usize);
    let requested = table_page();
    let (rows, page, total_pages, total_rows) =
        table_row_page(&data, &series, requested, CHART_TABLE_PAGE_SIZE);
    use_effect(use_reactive((&requested, &page), move |(req, clamped)| {
        if req != clamped {
            set_if_changed(table_page, clamped);
        }
    }));
    let range = (total_rows > CHART_TABLE_PAGE_SIZE).then(|| {
        let start = page * CHART_TABLE_PAGE_SIZE;
        let end = start + rows.len();
        format!(
            "rows {}–{end} of {total_rows}, page {} of {total_pages}",
            start + 1,
            page + 1
        )
    });
    let caption = match &range {
        Some(range) => format!("{caption} ({range})"),
        None => caption,
    };
    rsx! {
        div { id: "{id}-data", class: expanded.then_some("v-chart-frame__table"),
            ChartDataTable { data: rows, caption, visually_hidden: !expanded }
            if let Some(range) = range {
                div {
                    "data-slot": "chart-table-pagination",
                    class: if expanded { "v-chart-frame__footer" } else { "v-sr" },
                    Button {
                        variant: ButtonVariant::Ghost, size: ButtonSize::Sm,
                        disabled: page == 0,
                        onclick: move |_| table_page.set(page.saturating_sub(1)),
                        "Previous"
                    }
                    span { aria_live: "polite", aria_atomic: "true", "{range}" }
                    Button {
                        variant: ButtonVariant::Ghost, size: ButtonSize::Sm,
                        disabled: page + 1 == total_pages,
                        onclick: move |_| table_page.set(page + 1),
                        "Next"
                    }
                }
            }
        }
    }
}

#[component]
fn LegendItem(item: ChartSeries, pressed: bool, toggle: Callback<String>) -> Element {
    let key = item.key;
    let color = chart_role_var(item.role, 0);
    rsx! {
        MotionSurface {
            preset: PresencePreset::Fade,
            aria_pressed: "{pressed}", class: "v-chart-legend__item",
            r#as: move |slot: Slot| {
                let key = key.clone();
                rsx! {
                    Button {
                        variant: ButtonVariant::Ghost, size: ButtonSize::Sm,
                        attributes: slot.attributes,
                        onclick: move |_| toggle.call(key.clone()),
                        {slot.children}
                    }
                }
            },
            span { class: "v-chart-key", style: "background: {color}", "aria-hidden": "true" }
            "{item.label}"
        }
    }
}

/// Responsive composition with an inspectable SVG, legend, live status and source table.
#[component]
pub fn ChartFrame(
    data: Vec<ChartPoint>,
    series: Vec<ChartSeries>,
    #[props(default = "Chart".to_string())] caption: String,
    description: Option<String>,
    #[props(default = true)] show_table: bool,
    #[props(default)] table_visible: bool,
    value_formatter: Option<Callback<f64, String>>,
    #[props(default)] legend_mode: ChartLegendMode,
    #[props(default)] interaction: ChartInteraction,
    #[props(default = "No observations to plot.".to_string())] empty_message: String,
    appearance: Option<ChartAppearance>,
    summary: Option<ChartSummary>,
    /// Optional source-order slice roles for point legends.
    #[props(default)]
    point_roles: Vec<Option<ChartRole>>,
    /// Renders SVG marks in the measured coordinate system.
    plot: Callback<ChartPlotState, Element>,
    #[props(extends = GlobalAttributes, extends = figure)] attributes: Vec<Attribute>,
) -> Element {
    let render_plot = use_callback(move |state: ReactiveChartPlotState| {
        rsx! { ChartPlotSlot { state, plot } }
    });
    rsx! {
        ChartFrameReactive {
            data: Rc::new(data), series, caption, description, show_table, table_visible,
            value_formatter, legend_mode, interaction, empty_message, appearance, summary,
            point_roles, plot: render_plot, attributes,
        }
    }
}

#[component]
fn ChartPlotSlot(
    state: ReactiveChartPlotState,
    plot: Callback<ChartPlotState, Element>,
) -> Element {
    let active = state.active;
    plot.call(ChartPlotState {
        width: state.width,
        height: state.height,
        left: state.left,
        right: state.right,
        top: state.top,
        bottom: state.bottom,
        data: (*state.data).clone(),
        series: (*state.series).clone(),
        point_roles: (*state.point_roles).clone(),
        active: active(),
        id: state.id,
        inspect: state.inspect,
    })
}

/// Shares the measured plot and source table while keeping inspection reactive in leaf components.
#[component]
pub(crate) fn ChartFrameReactive(
    data: Rc<Vec<ChartPoint>>,
    series: Vec<ChartSeries>,
    caption: String,
    description: Option<String>,
    show_table: bool,
    table_visible: bool,
    value_formatter: Option<Callback<f64, String>>,
    #[props(default)] legend_mode: ChartLegendMode,
    interaction: ChartInteraction,
    empty_message: String,
    appearance: Option<ChartAppearance>,
    summary: Option<ChartSummary>,
    #[props(default)] point_roles: Vec<Option<ChartRole>>,
    plot: Callback<ReactiveChartPlotState, Element>,
    #[props(extends = GlobalAttributes, extends = figure)] attributes: Vec<Attribute>,
) -> Element {
    let id = use_chart_id();
    let entry = use_frame_entry();
    let (measure, width) = use_plot_width();
    let active = use_signal(|| None::<usize>);
    let keyboard = use_signal(|| false);
    let pointer = use_signal(|| PlotPoint { x: 80.0, y: 60.0 });
    let mut hidden = use_signal(Vec::<String>::new);
    let table = use_signal(|| (table_visible, table_visible));
    use_effect(use_reactive(&table_visible, move |visible| {
        if table.peek().0 != visible {
            set_if_changed(table, (visible, visible));
        }
    }));
    let ledger = appearance == Some(ChartAppearance::Ledger);
    let (tracked_prop, open_state) = table();
    let table_open = if tracked_prop == table_visible {
        open_state
    } else {
        table_visible
    };
    let expanded = show_table && (ledger || table_open);
    let points = legend_mode == ChartLegendMode::Points;
    let mut series = series;
    for (i, item) in series.iter_mut().enumerate() {
        item.role = Some(chart_role(item.role, i));
    }
    let legend = if points {
        data.iter()
            .enumerate()
            .map(|(i, row)| {
                let role = chart_role(point_roles.get(i).copied().flatten(), i);
                ChartSeries::new(format!("point-{i}"), &row.label).with_role(role)
            })
            .collect::<Vec<_>>()
    } else {
        series.clone()
    };
    let excluded = hidden();
    let toggle = use_callback(move |key: String| {
        let mut keys = hidden.write();
        if keys.contains(&key) {
            keys.retain(|k| k != &key);
        } else {
            keys.push(key);
        }
        set_if_changed(active, None);
    });
    let source_count = data.len();
    let source = data;
    let source_series = Rc::new(series);
    let (data, series, roles) = if points {
        let (rows, roles) = source
            .iter()
            .zip(&legend)
            .filter(|(_, item)| !excluded.contains(&item.key))
            .map(|(row, item)| (row.clone(), item.role.unwrap_or_default()))
            .unzip::<_, _, Vec<_>, Vec<_>>();
        (Rc::new(rows), source_series.clone(), roles)
    } else if excluded.is_empty() {
        (source.clone(), source_series.clone(), Vec::new())
    } else {
        let visible = source_series
            .iter()
            .filter(|item| !excluded.contains(&item.key))
            .cloned()
            .collect();
        (source.clone(), Rc::new(visible), Vec::new())
    };
    let has_values = series
        .iter()
        .any(|item| data.iter().any(|p| p.finite(&item.key).is_some()));
    let (show_plot, fade) = use_plot_transition(has_values);
    let count = data.len();
    let left = if interaction == ChartInteraction::Y {
        (width * 0.27).min(100.0)
    } else {
        42.0
    };
    let right = width - 18.0;
    let inspect = use_callback(move |index: usize| {
        let next = Some(index.min(count.saturating_sub(1)));
        set_if_changed(active, next);
    });
    let state = ReactiveChartPlotState {
        width,
        height: HEIGHT,
        left,
        right,
        top: TOP,
        bottom: BOTTOM,
        data,
        series,
        point_roles: Rc::new(roles),
        active,
        id: id.clone(),
        inspect,
    };
    // Small tables retain the complete source. Paged tables follow the legend selection.
    let (table_data, table_series) =
        if source_count.saturating_mul(source_series.len()) > CHART_TABLE_PAGE_SIZE {
            (state.data.clone(), state.series.clone())
        } else {
            (source, source_series)
        };
    let mut marks = use_hook(|| CopyValue::new(rsx! {}));
    if has_values && show_plot {
        marks.set(plot.call(state.clone()));
    }
    let leaving = show_plot && !has_values;
    let summary = summary.unwrap_or_else(|| ChartSummary {
        label: "Source observations".into(),
        value: rsx! { "{source_count}" },
        detail: Some("Includes rows with missing values.".into()),
    });
    let description = description.filter(|s| !s.is_empty());
    let base = attributes!(figure {
        class: "v-chart-frame", "data-appearance": appearance.map(ChartAppearance::token),
        "data-table-visible": "{expanded}", aria_labelledby: "{id}-title",
        aria_describedby: description.as_ref().map(|_| format!("{id}-description")),
    });
    rsx! {
        ChartContainer { attributes: merge(vec![base, attributes]),
            div { onmounted: entry,
                Card {
                    CardHeader { class: "v-chart-frame__header",
                        CardTitle { id: "{id}-title", "{caption}" }
                        if let Some(text) = description {
                            CardDescription { id: "{id}-description", "{text}" }
                        }
                    }
                    if appearance == Some(ChartAppearance::Brief) {
                        div { class: "v-chart-summary",
                            span { "{summary.label}" }
                            strong { {summary.value} }
                            if let Some(detail) = summary.detail.filter(|s| !s.is_empty()) { p { "{detail}" } }
                            span { class: "v-chart-summary__scope", "Source measure · not filtered by the legend" }
                        }
                    }
                    CardContent { class: "v-chart-frame__content",
                        div { class: "v-chart-legend", role: "group", aria_label: "{caption} visible data",
                            MotionPresence { present: true,
                                for item in &legend {
                                    LegendItem { key: "{item.key}", item: item.clone(), pressed: !excluded.contains(&item.key), toggle }
                                }
                            }
                        }
                        div { class: "v-chart-plot", "data-slot": "chart-plot", style: "height:300px",
                            onmounted: measure, onpointerleave: move |_| { set_if_changed(active, None); },
                            if show_plot {
                                ChartSvgHost {
                                    state: state.clone(), interaction, caption: caption.clone(),
                                    leaving, fade, keyboard, pointer,
                                    {marks.peek().clone()}
                                }
                            } else {
                                div { class: "v-chart-empty", onmounted: fade,
                                    span { class: "v-chart-key", "aria-hidden": "true" }
                                    if excluded.is_empty() { "{empty_message}" } else { "Choose a legend item to show its data." }
                                }
                            }
                            ChartInspectionOverlay { state, keyboard, pointer, value_formatter }
                        }
                    }
                    CardFooter { class: "v-chart-frame__footer",
                        span { "Hover to explore · Arrow keys to inspect" }
                        if show_table && !ledger {
                            Button {
                                variant: ButtonVariant::Ghost, size: ButtonSize::Sm,
                                aria_expanded: "{expanded}", aria_controls: "{id}-data",
                                onclick: move |_| { set_if_changed(table, (table_visible, !expanded)); },
                                if expanded { "Hide data" } else { "Show data" }
                            }
                        }
                    }
                    if show_table {
                        ChartTableSection { id, caption, data: table_data, series: table_series, expanded }
                    }
                }
            }
        }
    }
}

#[component]
fn ChartSvgHost(
    state: ReactiveChartPlotState,
    interaction: ChartInteraction,
    caption: String,
    leaving: bool,
    fade: crate::motion::Mount,
    keyboard: Signal<bool>,
    pointer: Signal<PlotPoint>,
    children: Element,
) -> Element {
    let ReactiveChartPlotState {
        width,
        left,
        right,
        id,
        active,
        inspect,
        ..
    } = state;
    let count = state.data.len();
    let layout = Layout {
        width,
        left,
        right,
        count,
        interaction,
    };
    let keydown = use_callback(move |event: KeyboardEvent| {
        let index = active.peek().unwrap_or_default();
        let last = count.saturating_sub(1);
        let next = match event.key() {
            Key::Escape => {
                set_if_changed(active, None);
                return;
            }
            Key::Home => 0,
            Key::End => last,
            Key::ArrowLeft | Key::ArrowUp => index.saturating_sub(1),
            Key::ArrowRight | Key::ArrowDown => (index + 1).min(last),
            _ => return,
        };
        event.prevent_default();
        set_if_changed(keyboard, true);
        inspect.call(next);
        set_if_changed(
            pointer,
            PlotPoint {
                x: left + (right - left) * (next as f64 + 0.5) / count.max(1) as f64,
                y: HEIGHT * 0.36,
            },
        );
    });
    let mut host = use_hook(|| CopyValue::new(None::<web_sys::Element>));
    let mut cached_rect = use_hook(|| CopyValue::new(None::<(f64, f64, f64, f64)>));
    let mut invalidate_guards =
        use_hook(|| CopyValue::new(None::<(Option<dom::Resizes>, Option<dom::Listener>)>));
    use_drop(move || {
        let _ = invalidate_guards.try_write().map(|mut slot| *slot = None);
    });
    let measure_rect = use_callback(move |()| {
        let next = host.peek().as_ref().and_then(|node| {
            let rect = node.get_bounding_client_rect();
            (rect.width() > 0.0 && rect.height() > 0.0)
                .then(|| (rect.left(), rect.top(), rect.width(), rect.height()))
        });
        let _ = cached_rect.try_write().map(|mut slot| *slot = next);
    });
    let track = use_callback(move |event: PointerEvent| {
        let data = event.data();
        let Some(native) = data.downcast::<web_sys::PointerEvent>() else {
            return;
        };
        let cached = *cached_rect.peek();
        let rect = cached.or_else(|| {
            let node = host.peek().clone()?;
            let r = node.get_bounding_client_rect();
            (r.width() > 0.0 && r.height() > 0.0).then(|| {
                let tuple = (r.left(), r.top(), r.width(), r.height());
                let _ = cached_rect.try_write().map(|mut slot| *slot = Some(tuple));
                tuple
            })
        });
        let Some((r_left, r_top, r_width, r_height)) = rect else {
            return;
        };
        let (x, y) = dom::position(native);
        let p = PlotPoint {
            x: (x - r_left) * width / r_width,
            y: (y - r_top) * HEIGHT / r_height,
        };
        set_if_changed(keyboard, false);
        set_if_changed(pointer, p);
        if let Some(index) = layout.index(p) {
            inspect.call(index);
        }
    });
    rsx! {
        svg {
            view_box: "0 0 {width} 300", role: "group",
            tabindex: if leaving { "-1" } else { "0" },
            "aria-hidden": leaving.then_some("true"),
            style: leaving.then_some("pointer-events:none"),
            "aria-label": "{caption}. Use arrow keys to inspect observations; Escape dismisses the tooltip.",
            "aria-describedby": active().filter(|&index| index < count).map(|_| format!("{id}-tooltip")),
            class: "v-chart-svg", "data-slot": "chart-svg",
            onmounted: move |event: MountedEvent| {
                let el = event.data().downcast::<web_sys::Element>().cloned();
                host.set(el.clone());
                cached_rect.set(None);
                let resize = el.as_ref().and_then(|node| {
                    let obs = dom::Resizes::new(move |_| {
                        let _ = cached_rect.try_write().map(|mut slot| *slot = None);
                    })?;
                    obs.observe(node);
                    Some(obs)
                });
                let scroll = dom::window().map(|win| {
                    dom::capture(&win, "scroll", move |_: web_sys::Event| {
                        let _ = cached_rect.try_write().map(|mut slot| *slot = None);
                    })
                });
                invalidate_guards.set(Some((resize, scroll)));
                fade.call(event);
            },
            onpointerenter: move |_| measure_rect.call(()),
            onfocus: move |_| {
                set_if_changed(keyboard, true);
                if active.peek().is_none() {
                    inspect.call(0);
                    set_if_changed(pointer, PlotPoint { x: left, y: TOP });
                }
            },
            onblur: move |_| {
                set_if_changed(keyboard, false);
                set_if_changed(active, None);
            },
            onkeydown: keydown, onpointermove: track,
            {children}
        }
    }
}

#[component]
fn ChartInspectionOverlay(
    state: ReactiveChartPlotState,
    keyboard: Signal<bool>,
    pointer: Signal<PlotPoint>,
    value_formatter: Option<Callback<f64, String>>,
) -> Element {
    let ReactiveChartPlotState {
        id,
        width,
        height,
        data,
        series,
        point_roles,
        active,
        ..
    } = state;
    let current = active().and_then(|index| data.get(index).map(|row| (index, row)));
    let tip = current.map(|(index, row)| {
        ChartTooltipData::new(
            &row.label,
            series
                .iter()
                .map(|item| ChartTooltipItem {
                    label: item.label.clone(),
                    value: row.finite(&item.key),
                    role: point_roles.get(index).copied().or(item.role),
                })
                .collect(),
        )
    });
    let status = tip.as_ref().filter(|_| keyboard()).map(|tip| {
        let values = tip
            .items
            .iter()
            .map(|item| {
                let text = item.value.map_or_else(
                    || "No observation".to_string(),
                    |v| {
                        value_formatter
                            .map_or_else(|| format_tooltip_value(v), |format| format.call(v))
                    },
                );
                format!("{}: {text}", item.label)
            })
            .collect::<Vec<_>>()
            .join(". ");
        format!("{}. {values}", tip.label)
    });
    rsx! {
        span { class: "v-sr", role: "status", aria_live: "polite", aria_atomic: "true", {status} }
        ChartTooltip {
            id: format!("{id}-tooltip"),
            active: tip,
            position: pointer(),
            bounds: ChartTooltipBounds { width, height },
            value_formatter,
        }
    }
}
