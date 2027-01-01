//! Chart primitives and the shared interactive frame.
//!
//! The frame's render prop is `plot`. Point role overrides travel in `point_roles`
//! alongside numeric rows. Ring segments additionally accept the neutral track role.

mod frame;
pub use frame::*;

use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

use crate::{
    attributes::{merge, style},
    motion::{MorphCategory, geometry::fixed, use_morph},
    ui::{
        ChartPoint, ChartSeries, Label, Select, SelectContent, SelectItem, SelectTrigger,
        SelectValue, Table, TableBody, TableCaption, TableCell, TableContainer, TableHead,
        TableHeader, TableRow, finite_value,
    },
};

fn use_chart_id() -> String {
    crate::id::use_instance_id("cojeev-chart")
}

/// One selectable dataset and its display name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChartDatasetOption {
    /// Controlled selection key.
    pub value: String,
    /// Text displayed by the trigger and menu.
    pub label: String,
}

impl ChartDatasetOption {
    /// Creates a dataset option pairing a selection key with its display label.
    #[must_use]
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
        }
    }
}

/// Labelled selector shared by the chart examples.
#[component]
pub fn ChartDatasetSelect(
    value: String,
    on_value_change: Callback<String>,
    options: Vec<ChartDatasetOption>,
    #[props(default = "Sample data".to_string(), into)] label: String,
    #[props(default)] disabled: ReadSignal<bool>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let id = use_chart_id();
    let selected = options
        .iter()
        .find(|item| item.value == value)
        .map(|item| item.label.clone());
    let base = attributes!(div {
        class: "v-chart-control"
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            Label { id: "{id}-label", r#for: "{id}", "{label}" }
            Select { value: Some(value), disabled,
                on_value_change: move |next: Option<String>| {
                    if let Some(next) = next { on_value_change.call(next); }
                },
                SelectTrigger { id: "{id}", aria_labelledby: "{id}-label",
                    SelectValue { {selected} }
                }
                SelectContent {
                    for item in options {
                        SelectItem { key: "{item.value}", value: item.value.clone(), "{item.label}" }
                    }
                }
            }
        }
    }
}

/// Bar fill or missing-value treatment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChartBarVariant {
    /// Inherit the card watermark color.
    #[default]
    Default,
    /// Solid ink.
    Ink,
    /// Dashed empty outline.
    Dash,
    /// Solid series-1 accent fill.
    Pink,
}

/// A single observation in a compact chart or companion table.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChartDatum {
    /// Category name.
    pub label: String,
    /// Observed amount, distinct from a missing observation.
    pub value: Option<f64>,
    /// Optional annotation in the table.
    pub note: Option<String>,
    /// Bar treatment for observed values.
    pub variant: ChartBarVariant,
}

impl ChartDatum {
    fn description(&self) -> String {
        let amount = self
            .value
            .map_or_else(|| "missing".to_string(), |v| v.to_string());
        format!("{}: {amount}", self.label)
    }

    /// Creates a plain observation with no annotation.
    #[must_use]
    pub fn new(label: impl Into<String>, value: Option<f64>) -> Self {
        Self {
            label: label.into(),
            value,
            ..Self::default()
        }
    }

    /// Attaches an optional annotation displayed in companion data tables.
    #[must_use]
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Sets the bar fill or missing-value treatment.
    #[must_use]
    pub const fn with_variant(mut self, variant: ChartBarVariant) -> Self {
        self.variant = variant;
        self
    }
}

/// Compact bar chart with an optional accessible table or custom bars.
#[component]
pub fn Chart(
    data: Option<Vec<ChartDatum>>,
    max: Option<f64>,
    #[props(default = true)] show_table: bool,
    #[props(default = "Chart data".to_string(), into)] caption: String,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let rows = data.as_deref().unwrap_or_default();
    let ceiling = max.unwrap_or_else(|| {
        rows.iter()
            .filter_map(|row| row.value.and_then(finite_value))
            .fold(1.0, f64::max)
    });
    let base = attributes!(div {
        "data-slot": "chart", "data-part": "root", class: "v-bars",
        aria_label: data.as_ref().map(|_| caption.clone()), role: data.as_ref().map(|_| "img"),
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            if let Some(content) = children {
                {content}
            } else {
                for (index, row) in rows.iter().enumerate() {
                    ChartBar {
                        key: "{index}", value: row.value.unwrap_or_default(), max: ceiling,
                        variant: if row.value.is_none() { ChartBarVariant::Dash } else { row.variant },
                        role: "img",
                        aria_label: row.description(), title: row.description(),
                    }
                }
            }
        }
        if let Some(rows) = data.filter(|_| show_table) {
            ChartDataTable { data: rows, caption }
        }
    }
}

/// A clamped bar with a minimum visible height.
#[component]
pub fn ChartBar(
    value: f64,
    #[props(default = 100.0)] max: f64,
    #[props(default)] variant: ChartBarVariant,
    #[props(extends = GlobalAttributes, extends = i)] attributes: Vec<Attribute>,
) -> Element {
    let percent = if max > 0.0 && max.is_finite() && value.is_finite() {
        (value / max * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };
    let mut base = attributes!(i {
        "data-slot": "chart-bar", "data-part": "item",
        "data-missing": (variant == ChartBarVariant::Dash).then_some(""),
        class: match variant {
            ChartBarVariant::Default => "",
            ChartBarVariant::Ink => "-ink",
            ChartBarVariant::Dash => "-dash",
            ChartBarVariant::Pink => "-pink",
        },
    });
    base.push(style("--p", format!("{percent}%")));
    rsx! { i { ..merge(vec![base, attributes]) } }
}

/// Labelled SVG with custom paths and an optional table of observations.
#[component]
pub fn ChartLine(
    data: Option<Vec<ChartDatum>>,
    #[props(default = true)] show_table: bool,
    #[props(default = "Line chart data".to_string(), into)] caption: String,
    #[props(extends = SvgAttributes, extends = svg)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let id = use_chart_id();
    let title_id = id.clone();
    let title_caption = caption.clone();
    let mut title_el = use_hook(|| CopyValue::new(None::<web_sys::Element>));
    let on_mount = move |event: MountedEvent| {
        #[cfg(target_arch = "wasm32")]
        if crate::motion::BROWSER
            && let Some(svg) = event.data().downcast::<web_sys::Element>()
            && let Some(title) = crate::motion::browser::dom::svg("title", &[("id", &title_id)])
        {
            let el: web_sys::Element = title.into();
            el.set_text_content(Some(&title_caption));
            let _ = svg.insert_before(&el, svg.first_child().as_ref());
            title_el.set(Some(el));
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (&event, &title_id, &title_caption, &mut title_el);
    };
    use_effect(use_reactive((&caption,), move |(next,)| {
        #[cfg(target_arch = "wasm32")]
        if let Some(el) = title_el.peek().as_ref() {
            el.set_text_content(Some(&next));
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (&next, &title_el);
    }));
    let base = attributes!(svg {
        "data-slot": "chart-line", "data-part": "root", class: "v-line",
        view_box: "0 0 300 100", role: "img", "aria-labelledby": "{id}",
        onmounted: on_mount,
    });
    rsx! {
        svg { ..merge(vec![base, attributes]),
            if !crate::motion::BROWSER {
                title { id: "{id}", "{caption}" }
            }
            {children}
        }
        if let Some(rows) = data.filter(|_| show_table) {
            ChartDataTable { data: rows, caption }
        }
    }
}

/// Stroke treatment in a compact line chart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChartLinePathVariant {
    /// Observed history.
    #[default]
    Hist,
    /// Projected continuation.
    Next,
    /// Dashed guide.
    Cross,
}

/// One caller-supplied SVG path in a compact line chart.
#[component]
pub fn ChartLinePath(
    #[props(default)] variant: ChartLinePathVariant,
    #[props(extends = SvgAttributes, extends = path)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(path {
        "data-slot": "chart-line-path",
        class: match variant {
            ChartLinePathVariant::Hist => "-hist",
            ChartLinePathVariant::Next => "-next",
            ChartLinePathVariant::Cross => "-cross",
        },
    });
    rsx! { path { ..merge(vec![base, attributes]) } }
}

/// Figure grouping chart content with its description.
#[component]
pub fn ChartContainer(
    #[props(extends = GlobalAttributes, extends = figure)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(figure { "data-slot": "chart-container" });
    rsx! { figure { ..merge(vec![base, attributes]), {children} } }
}

/// Labels along the horizontal axis.
#[component]
pub fn ChartAxis(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base =
        attributes!(div { "data-slot": "chart-axis", class: "v-axis", "data-part": "label", });
    rsx! { div { ..merge(vec![base, attributes]), {children} } }
}

/// Content centred over the ring.
#[component]
pub fn ChartRingCenter(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div { "data-slot": "chart-ring-center", class: "v-ring__c" });
    rsx! { div { ..merge(vec![base, attributes]), {children} } }
}

/// One ranked observation.
#[component]
pub fn ChartRankedRow(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div { "data-slot": "chart-ranked-row", class: "v-prow" });
    rsx! { div { ..merge(vec![base, attributes]), {children} } }
}

/// Flexible label and supporting content in a ranked row.
#[component]
pub fn ChartRankedLabel(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div { "data-slot": "chart-ranked-label", class: "v-prow__lab" });
    rsx! { div { ..merge(vec![base, attributes]), {children} } }
}

/// Numeric value in a ranked row.
#[component]
pub fn ChartRankedValue(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span { "data-slot": "chart-ranked-value", class: "v-prow__val" });
    rsx! { span { ..merge(vec![base, attributes]), {children} } }
}

/// Ring chart role palette including the neutral track.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChartRingRole {
    /// Categorical series 1 (`--chart-1`).
    #[default]
    Series1,
    /// Categorical series 2 (`--chart-2`).
    Series2,
    /// Categorical series 3 (`--chart-3`).
    Series3,
    /// Categorical series 4 (`--chart-4`).
    Series4,
    /// Categorical series 5 (`--chart-5`).
    Series5,
    /// Positive / favourable semantic series (`--chart-positive`).
    Positive,
    /// Negative / unfavourable semantic series (`--chart-negative`).
    Negative,
    /// Neutral / baseline semantic series (`--chart-neutral`).
    Neutral,
    /// Neutral track segment (`--v-beige`).
    Track,
}

impl ChartRingRole {
    /// Returns the CSS `var(...)` expression referencing this ring segment's token.
    #[must_use]
    pub const fn css_var(self) -> &'static str {
        match self {
            Self::Series1 => "var(--chart-1)",
            Self::Series2 => "var(--chart-2)",
            Self::Series3 => "var(--chart-3)",
            Self::Series4 => "var(--chart-4)",
            Self::Series5 => "var(--chart-5)",
            Self::Positive => "var(--chart-positive)",
            Self::Negative => "var(--chart-negative)",
            Self::Neutral => "var(--chart-neutral)",
            Self::Track => "var(--v-beige)",
        }
    }

    pub(crate) const fn token(self) -> &'static str {
        match self {
            Self::Series1 => "series-1",
            Self::Series2 => "series-2",
            Self::Series3 => "series-3",
            Self::Series4 => "series-4",
            Self::Series5 => "series-5",
            Self::Positive => "positive",
            Self::Negative => "negative",
            Self::Neutral => "neutral",
            Self::Track => "track",
        }
    }
}

impl From<crate::theme::ChartRole> for ChartRingRole {
    fn from(role: crate::theme::ChartRole) -> Self {
        match role {
            crate::theme::ChartRole::Series1 => Self::Series1,
            crate::theme::ChartRole::Series2 => Self::Series2,
            crate::theme::ChartRole::Series3 => Self::Series3,
            crate::theme::ChartRole::Series4 => Self::Series4,
            crate::theme::ChartRole::Series5 => Self::Series5,
            crate::theme::ChartRole::Positive => Self::Positive,
            crate::theme::ChartRole::Negative => Self::Negative,
            crate::theme::ChartRole::Neutral => Self::Neutral,
        }
    }
}

/// One positive share in a ring chart.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartRingSegment {
    /// Accessible segment name.
    pub label: String,
    /// Amount before normalization.
    pub value: f64,
    /// Stroke role token.
    pub role: ChartRingRole,
}

impl ChartRingSegment {
    /// Creates a ring segment with an accessible label, value, and colour role.
    #[must_use]
    pub fn new(label: impl Into<String>, value: f64, role: ChartRingRole) -> Self {
        Self {
            label: label.into(),
            value,
            role,
        }
    }
}

/// Proportional circular strokes with a centred total and optional table of shares.
#[component]
pub fn ChartRing(
    segments: Vec<ChartRingSegment>,
    #[props(default = 12.0)] stroke_width: f64,
    #[props(default = 6.0)] gap: f64,
    #[props(default, into)] unit: String,
    #[props(default = true)] show_table: bool,
    #[props(default)] draw: bool,
    #[props(default = "Ring chart".to_string(), into)] caption: String,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let mount = use_morph(MorphCategory::Surfaces);
    let clean: Vec<_> = segments
        .into_iter()
        .filter(|s| s.value.is_finite() && s.value > 0.0)
        .collect();
    let total: f64 = clean.iter().map(|s| s.value).sum();
    let width = finite_value(stroke_width).unwrap_or(12.0).clamp(1.0, 49.0);
    let gap = finite_value(gap).unwrap_or(6.0).max(0.0);
    let radius = 50.0 - width / 2.0;
    let circumference = std::f64::consts::TAU * radius;
    let total_text = if clean.is_empty() {
        "—".to_string()
    } else {
        fixed(total, usize::from(total.fract() != 0.0))
    };
    let detail = if show_table {
        "a data table follows".to_string()
    } else {
        clean
            .iter()
            .map(|s| format!("{}: {} {unit}", s.label, s.value))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let tokens = clean
        .iter()
        .map(|s| format!("{}:{}", s.role.token(), s.value))
        .collect::<Vec<_>>()
        .join(",");
    let arcs = clean.iter().scan(0.0, |previous, s| {
        let offset = 0.0 - *previous / total * circumference;
        *previous += s.value;
        let length = (circumference * s.value / total - gap).max(0.0);
        Some((s.role.css_var(), offset, length))
    });
    let rows = clean
        .iter()
        .map(|s| ChartDatum {
            note: Some(format!("{}%", (s.value / total * 100.0).round())),
            ..ChartDatum::new(&s.label, Some(s.value))
        })
        .collect::<Vec<_>>();
    let base = attributes!(div {
        onmounted: mount, "data-slot": "chart-ring", "data-part": "root",
        "data-empty": clean.is_empty().then_some(""), "data-segs": tokens,
        "data-sw": "{width}", class: if draw { "v-ring -draw" } else { "v-ring" },
    });
    rsx! {
        div { ..merge(vec![base, attributes]),
            if !clean.is_empty() {
                svg { view_box: "0 0 100 100", role: "img",
                    "aria-label": "{caption} — total {total_text} {unit}; {detail}",
                    circle { class: "-track", cx: "50", cy: "50", r: "{radius}", style: "--sw:{width}" }
                    for (index, (stroke, offset, length)) in arcs.enumerate() {
                        circle { key: "{index}", cx: "50", cy: "50", r: "{radius}",
                            stroke: "{stroke}", style: "--sw:{width}",
                            stroke_dasharray: "{length} {circumference}", stroke_dashoffset: "{offset}",
                        }
                    }
                }
            } else {
                p { class: "v-meta", "No data to plot." }
            }
            if let Some(center) = children {
                {center}
            } else {
                ChartRingCenter {
                    span { "data-total": "", class: "v-hero", "{total_text}" }
                    if !unit.is_empty() { span { class: "v-caption", "{unit}" } }
                }
            }
        }
        if show_table {
            ChartDataTable { caption: "{caption} — {unit}", data: rows }
        }
    }
}

/// Maximum observation rows mounted at once by a chart frame.
pub(crate) const CHART_TABLE_PAGE_SIZE: usize = 100;

/// Returns one page in point-major order, its zero-based index, page count and row count.
pub(crate) fn table_row_page(
    data: &[ChartPoint],
    series: &[ChartSeries],
    page: usize,
    page_size: usize,
) -> (Vec<ChartDatum>, usize, usize, usize) {
    let total_rows = data.len().saturating_mul(series.len());
    if total_rows == 0 || page_size == 0 {
        return (Vec::new(), 0, 0, total_rows);
    }
    let total_pages = total_rows.div_ceil(page_size);
    let page = page.min(total_pages - 1);
    let start = page * page_size;
    let end = start.saturating_add(page_size).min(total_rows);
    let rows = (start..end)
        .map(|index| {
            let point = &data[index / series.len()];
            let item = &series[index % series.len()];
            let label = if series.len() == 1 {
                point.label.clone()
            } else {
                format!("{} · {}", point.label, item.label)
            };
            ChartDatum::new(label, point.finite(&item.key))
        })
        .collect();
    (rows, page, total_pages, total_rows)
}

/// Semantic observation table, visually hidden unless explicitly expanded.
#[component]
pub fn ChartDataTable(
    data: Vec<ChartDatum>,
    #[props(default = "Chart data".to_string(), into)] caption: String,
    #[props(default = true)] visually_hidden: bool,
    #[props(extends = GlobalAttributes, extends = table)] attributes: Vec<Attribute>,
) -> Element {
    let notes = data
        .iter()
        .any(|row| row.value.is_none() || row.note.as_ref().is_some_and(|s| !s.is_empty()));
    let mut base = attributes!(table { "data-slot": "chart-data-table" });
    if visually_hidden {
        base.push(Attribute::new("class", "v-sr", None, false));
    }
    let content = rsx! {
        Table { attributes: merge(vec![base, attributes]),
            TableCaption { "{caption}" }
            TableHeader {
                TableRow {
                    TableHead { "Label" }
                    TableHead { numeric: true, "Value" }
                    if notes { TableHead { "Note" } }
                }
            }
            TableBody {
                for (index, row) in data.iter().enumerate() {
                    TableRow { key: "{index}",
                        TableCell { "{row.label}" }
                        TableCell { numeric: true,
                            if let Some(value) = row.value { "{value}" } else { "—" }
                        }
                        if notes {
                            TableCell {
                                if let Some(note) = &row.note { "{note}" }
                                else if row.value.is_none() { "Not observed" }
                            }
                        }
                    }
                }
            }
        }
    };
    if visually_hidden {
        content
    } else {
        rsx! { TableContainer { aria_label: "{caption} values", class: "v-chart-values", {content} } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_pages_split_series_in_source_order_and_clamp_when_data_shrinks() {
        let data = [
            ChartPoint::new("Mon", [("a", Some(0.0)), ("b", None)]),
            ChartPoint::new("Tue", [("a", Some(3.0)), ("b", Some(4.0))]),
        ];
        let series = [
            ChartSeries::new("a", "Read"),
            ChartSeries::new("b", "Write"),
        ];
        let (rows, page, pages, total) = table_row_page(&data, &series, 0, 3);
        assert_eq!((page, pages, total), (0, 2, 4));
        assert_eq!(
            rows,
            [
                ChartDatum::new("Mon · Read", Some(0.0)),
                ChartDatum::new("Mon · Write", None),
                ChartDatum::new("Tue · Read", Some(3.0)),
            ]
        );
        let (rows, page, pages, total) = table_row_page(&data, &series, usize::MAX, 3);
        assert_eq!((page, pages, total), (1, 2, 4));
        assert_eq!(rows, [ChartDatum::new("Tue · Write", Some(4.0))]);
        let (rows, page, pages, total) = table_row_page(&data, &series[..1], page, 3);
        assert_eq!((page, pages, total), (0, 1, 2));
        assert_eq!(rows[1], ChartDatum::new("Tue", Some(3.0)));
        assert_eq!(table_row_page(&data, &[], 1, 3), (vec![], 0, 0, 0));
        assert_eq!(table_row_page(&[], &series, 1, 3), (vec![], 0, 0, 0));
        assert_eq!(table_row_page(&data, &series, 1, 0), (vec![], 0, 0, 4));
    }
}
