//! Components, one module per upstream `registry/cojeev/ui` file.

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
#[cfg(feature = "webgl")]
pub mod living_shader;
#[cfg(feature = "webgl")]
mod particle_sculpture;
#[cfg(feature = "webgl")]
mod pigment_field;
#[cfg(feature = "webgl")]
mod portal_field;
#[cfg(feature = "webgl")]
mod preview;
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
pub use ariadyne_charts::ui::*;
#[cfg(feature = "effects")]
pub use ariadyne_effects::ui::*;
#[cfg(feature = "organisms")]
pub use ariadyne_organisms::ui::*;
#[cfg(feature = "overlays")]
pub use ariadyne_overlays::ui::*;
#[cfg(feature = "primitives")]
pub use ariadyne_primitives::ui::*;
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
#[cfg(feature = "webgl")]
pub use living_shader::FieldTone;
#[cfg(feature = "webgl")]
pub use particle_sculpture::*;
#[cfg(feature = "webgl")]
pub use pigment_field::*;
#[cfg(feature = "webgl")]
pub use portal_field::*;
#[cfg(feature = "webgl")]
pub use preview::*;
#[cfg(feature = "webgl")]
pub use sculpture_orbit::*;
#[cfg(feature = "webgl")]
pub use shape_scene::*;
