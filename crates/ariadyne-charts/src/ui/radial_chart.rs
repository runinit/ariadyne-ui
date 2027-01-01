//! Concentric radial progress chart ported from
//! `upstream/registry/cojeev/ui/radial-chart.tsx`.

use dioxus::prelude::*;

use crate::ui::{
    chart::{ChartAppearance, ChartSummary},
    chart_circular::{CircularChart, CircularChartKind},
    chart_geometry::ChartSlice,
};

/// Arc geometry for [`RadialChart`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RadialChartVariant {
    /// Complete concentric rings spanning 360 degrees.
    #[default]
    Full,
    /// Upper half-circle rings spanning 180 degrees.
    Semicircle,
}

impl RadialChartVariant {
    /// Returns the upstream variant token (`"full"` or `"semicircle"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Semicircle => "semicircle",
        }
    }
}

/// Concentric radial progress chart rendered through the shared circular plot frame.
#[component]
pub fn RadialChart(
    data: Vec<ChartSlice>,
    #[props(default)] variant: RadialChartVariant,
    #[props(default = 100.0)] max: f64,
    #[props(default = "Radial chart".to_string())] caption: String,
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
        CircularChart {
            kind: CircularChartKind::Radial,
            variant: variant.as_str().to_string(),
            max,
            data,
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
