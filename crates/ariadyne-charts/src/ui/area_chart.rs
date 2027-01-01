//! Filled Cartesian series with linear, stepped or stacked geometry.

use dioxus::prelude::*;

use super::{
    ChartAppearance, ChartPoint, ChartSeries, ChartSummary,
    chart_cartesian::{CartesianChart, CartesianChartKind},
};

/// How the chart joins observations and positions each series.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AreaChartVariant {
    /// Connect adjacent values with straight lines.
    #[default]
    Linear,
    /// Hold each value until the next observation.
    Step,
    /// Fill the band between successive cumulative totals.
    Stacked,
}

impl AreaChartVariant {
    /// Geometry token used by the Cartesian renderer.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Linear => "linear",
            Self::Step => "step",
            Self::Stacked => "stacked",
        }
    }
}

/// Plot filled series with a keyboard inspector and an optional data table.
#[component]
pub fn AreaChart(
    data: Vec<ChartPoint>,
    series: Vec<ChartSeries>,
    #[props(default)] variant: AreaChartVariant,
    #[props(default = "Area chart".to_string())] caption: String,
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
            kind: CartesianChartKind::Area,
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
