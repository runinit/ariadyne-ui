//! Line chart built on [`CartesianChart`], ported from `upstream/registry/cojeev/ui/line-chart.tsx`.
//!
//! Styling lives in `styles/chart.css` and `styles/chart.base.css` (upstream declares no separate
//! `line-chart.css`).

use dioxus::prelude::*;

use crate::ui::{
    chart::{ChartAppearance, ChartSummary},
    chart_cartesian::{CartesianChart, CartesianChartKind},
    chart_geometry::{ChartPoint, ChartSeries},
};

/// Interpolation variant for [`LineChart`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LineChartVariant {
    /// Straight segments between observations.
    #[default]
    Linear,
    /// Horizontal cubic Bézier interpolation.
    Smooth,
    /// Step-then-vertical segments.
    Step,
}

impl LineChartVariant {
    /// Returns the upstream variant token (`"linear"`, `"smooth"`, or `"step"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Smooth => "smooth",
            Self::Step => "step",
        }
    }
}

/// Cartesian line chart wrapping [`CartesianChart`] with `kind = Line`.
#[component]
pub fn LineChart(
    data: Vec<ChartPoint>,
    series: Vec<ChartSeries>,
    #[props(default)] variant: LineChartVariant,
    #[props(default = "Line chart".to_string())] caption: String,
    description: Option<String>,
    #[props(default = true)] show_table: bool,
    #[props(default)] table_visible: bool,
    value_formatter: Option<Callback<f64, String>>,
    #[props(default = "No observations to plot.".to_string())] empty_message: String,
    appearance: Option<ChartAppearance>,
    summary: Option<ChartSummary>,
    #[props(extends = GlobalAttributes, extends = figure)] attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        CartesianChart {
            kind: CartesianChartKind::Line,
            variant: variant.as_str().to_string(),
            data,
            series,
            caption,
            description,
            show_table,
            table_visible,
            value_formatter,
            empty_message,
            appearance,
            summary,
            attributes,
        }
    }
}
