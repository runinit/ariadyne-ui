//! Proportional pie and donut chart wrapper over [`CircularChart`].

use dioxus::prelude::*;

use crate::ui::{
    chart::{ChartAppearance, ChartSummary},
    chart_circular::{CircularChart, CircularChartKind},
    chart_geometry::ChartSlice,
};

/// Visual geometry of a [`PieChart`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PieChartVariant {
    /// Solid proportional wedges from the center.
    #[default]
    Pie,
    /// Ring wedges with a masked center showing the total.
    Donut,
}

impl PieChartVariant {
    /// Returns the upstream string token for this variant.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pie => "pie",
            Self::Donut => "donut",
        }
    }
}

/// Proportional pie or donut chart with legend toggles, keyboard inspection and a data table.
#[component]
pub fn PieChart(
    /// Slices to plot. Negative and non-finite amounts clamp to zero.
    data: Vec<ChartSlice>,
    /// Solid pie wedges or donut ring.
    #[props(default)]
    variant: PieChartVariant,
    /// Accessible title for the chart frame and data table.
    #[props(default = "Pie chart".to_string())]
    caption: String,
    /// Optional supporting sentence under the title.
    description: Option<String>,
    /// Include the source observations table (toggleable or ledger-visible).
    #[props(default = true)]
    show_table: bool,
    /// Initial visibility of the source observations table.
    #[props(default)]
    table_visible: bool,
    /// Optional formatter for tooltip values and the donut center total.
    value_formatter: Option<Callback<f64, String>>,
    /// Message shown when no finite values can be plotted.
    #[props(default = "No observations to plot.".to_string())]
    empty_message: String,
    /// Reading layout independent of plot geometry.
    appearance: Option<ChartAppearance>,
    /// Optional source measure shown in [`ChartAppearance::Brief`].
    summary: Option<ChartSummary>,
    /// Additional attributes forwarded to the root `<figure>`.
    #[props(extends = GlobalAttributes, extends = figure)]
    attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        CircularChart {
            kind: CircularChartKind::Pie,
            variant: variant.as_str().to_string(),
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
