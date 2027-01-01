//! Components, one module per upstream `registry/cojeev/ui` file.

#[cfg(feature = "charts")]
mod area_chart;
#[cfg(feature = "charts")]
mod bar_chart;
#[cfg(feature = "charts")]
mod chart;
#[cfg(feature = "charts")]
mod chart_cartesian;
#[cfg(feature = "charts")]
mod chart_circular;
#[cfg(feature = "charts")]
mod chart_geometry;
#[cfg(feature = "charts")]
mod chart_mark_motion;
#[cfg(feature = "charts")]
mod chart_tooltip;
#[cfg(feature = "webgl")]
mod contour_field;
#[cfg(feature = "webgl")]
mod dither_sculpture;
#[cfg(any(
    feature = "organisms",
    feature = "overlays",
    feature = "charts",
    feature = "effects",
    feature = "webgl"
))]
#[allow(unused_imports)]
pub(crate) use crate::event_helpers;
#[cfg(feature = "webgl")]
mod flow_sculpture;
#[cfg(feature = "webgl")]
mod glass_sculpture;
#[cfg(feature = "webgl")]
mod glyph_sculpture;
#[cfg(feature = "webgl")]
mod ink_sculpture;
#[cfg(feature = "charts")]
mod line_chart;
#[cfg(feature = "webgl")]
pub mod living_shader;
#[cfg(feature = "webgl")]
mod particle_sculpture;
#[cfg(feature = "charts")]
mod pie_chart;
#[cfg(feature = "webgl")]
mod pigment_field;
#[cfg(feature = "webgl")]
mod portal_field;
#[cfg(feature = "webgl")]
mod preview;
#[cfg(feature = "charts")]
mod radar_chart;
#[cfg(feature = "charts")]
mod radial_chart;
#[cfg(feature = "webgl")]
pub mod sculpture_core;
#[cfg(feature = "webgl")]
mod sculpture_orbit;
#[cfg(feature = "webgl")]
mod sculpture_renderer;
#[cfg(feature = "webgl")]
mod shape_scene;
#[cfg(feature = "webgl")]
pub mod svg_extrude;

pub use crate::surface::{
    ContentClearance, ControlRadius, Corner, CornerSpec, PhysicalCorners, PhysicalCuts,
    SurfaceRole, SurfaceStyle, SurfaceTreatment, resolve_surface,
};
pub use crate::theme::{
    CHART_ROLES, ChartRole, Density, ExecutionTone, MarketRole, MotionPolicy, PresentationPreset,
    ResolvedPresentation, ResolvedTheme, Rgb, Rgba, RoleOverrides, ThemeContext, ThemeError,
    ThemePreferences, ThemeScope, ThemeScopePresentation, ThemeScopeProps, ThemeSpec, ThemeStorage,
    ThemeVariant, builtin_themes, find_theme, paper_theme, resolve_theme, resolve_variant,
    rose_pine_moon_theme, rose_pine_theme, use_theme, use_theme_scope_presentation,
};
#[cfg(feature = "charts")]
pub use area_chart::{AreaChart, AreaChartProps, AreaChartVariant};
#[cfg(feature = "effects")]
pub use ariadyne_effects::ui::*;
#[cfg(feature = "organisms")]
pub use ariadyne_organisms::ui::*;
#[cfg(feature = "overlays")]
pub use ariadyne_overlays::ui::*;
#[cfg(feature = "primitives")]
pub use ariadyne_primitives::ui::*;
#[cfg(feature = "charts")]
pub use bar_chart::{BarChart, BarChartProps, BarChartVariant};
#[cfg(feature = "charts")]
pub use chart::{
    Chart, ChartAppearance, ChartAxis, ChartAxisProps, ChartBar, ChartBarProps, ChartBarVariant,
    ChartContainer, ChartContainerProps, ChartDataTable, ChartDataTableProps, ChartDatasetOption,
    ChartDatasetSelect, ChartDatasetSelectProps, ChartDatum, ChartFrame, ChartFrameProps,
    ChartInteraction, ChartLegendMode, ChartLine, ChartLinePath, ChartLinePathProps,
    ChartLinePathVariant, ChartLineProps, ChartPlotState, ChartProps, ChartRankedLabel,
    ChartRankedLabelProps, ChartRankedRow, ChartRankedRowProps, ChartRankedValue,
    ChartRankedValueProps, ChartRing, ChartRingCenter, ChartRingCenterProps, ChartRingProps,
    ChartRingRole, ChartRingSegment, ChartSummary,
};
#[cfg(feature = "charts")]
pub use chart_geometry::{
    ChartCurve, ChartPoint, ChartSeries, ChartSlice, CleanedPoint, PieAngle, PlotPoint,
    StackedSegment, arc_path, area_path, chart_domain, chart_role, chart_role_var, clamp,
    clean_chart_data, finite_value, line_path, pie_angles, polar_point, radar_path, scale_value,
    stack_chart_data, tooltip_position,
};
#[cfg(feature = "charts")]
pub use chart_tooltip::{
    ChartTooltip, ChartTooltipBounds, ChartTooltipData, ChartTooltipItem, ChartTooltipPresentation,
    ChartTooltipProps,
};
#[cfg(feature = "webgl")]
pub use contour_field::*;
#[cfg(feature = "webgl")]
pub use dither_sculpture::*;
#[cfg(feature = "webgl")]
pub use flow_sculpture::*;
#[cfg(feature = "webgl")]
pub use glass_sculpture::*;
#[cfg(feature = "webgl")]
pub use glyph_sculpture::*;
#[cfg(feature = "webgl")]
pub use ink_sculpture::*;
#[cfg(feature = "charts")]
pub use line_chart::{LineChart, LineChartProps, LineChartVariant};
#[cfg(feature = "webgl")]
pub use living_shader::FieldTone;
#[cfg(feature = "webgl")]
pub use particle_sculpture::*;
#[cfg(feature = "charts")]
pub use pie_chart::{PieChart, PieChartProps, PieChartVariant};
#[cfg(feature = "webgl")]
pub use pigment_field::*;
#[cfg(feature = "webgl")]
pub use portal_field::*;
#[cfg(feature = "webgl")]
pub use preview::*;
#[cfg(feature = "charts")]
pub use radar_chart::{RadarChart, RadarChartProps, RadarChartVariant};
#[cfg(feature = "charts")]
pub use radial_chart::{RadialChart, RadialChartProps, RadialChartVariant};
#[cfg(feature = "webgl")]
pub use sculpture_orbit::*;
#[cfg(feature = "webgl")]
pub use shape_scene::*;
