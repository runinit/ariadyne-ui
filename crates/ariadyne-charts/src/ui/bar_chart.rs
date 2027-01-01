//! Bar comparisons using the shared Cartesian chart frame.

use super::{
    ChartAppearance, ChartPoint, ChartSeries, ChartSummary,
    chart_cartesian::{CartesianChart, CartesianChartKind},
};
use dioxus::prelude::*;

/// How series are arranged within each category.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BarChartVariant {
    /// Place vertical bars side by side.
    #[default]
    Grouped,
    /// Stack contributions above and below zero.
    Stacked,
    /// Place categories on the vertical axis with bars extending sideways.
    Horizontal,
}

impl BarChartVariant {
    /// Geometry name understood by the Cartesian renderer.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Grouped => "grouped",
            Self::Stacked => "stacked",
            Self::Horizontal => "horizontal",
        }
    }
}

/// Compare observations across categories with an interactive legend and data table.
#[component]
pub fn BarChart(
    data: Vec<ChartPoint>,
    series: Vec<ChartSeries>,
    #[props(default)] variant: BarChartVariant,
    #[props(default = "Bar chart".to_string(), into)] caption: String,
    #[props(default, into)] description: Option<String>,
    #[props(default = true)] show_table: bool,
    #[props(default)] table_visible: bool,
    value_formatter: Option<Callback<f64, String>>,
    #[props(default = "No observations to plot.".to_string(), into)] empty_message: String,
    appearance: Option<ChartAppearance>,
    summary: Option<ChartSummary>,
    #[props(extends = GlobalAttributes, extends = figure)] attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        CartesianChart {
            kind: CartesianChartKind::Bar,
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
