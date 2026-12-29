//! Ariadyne UI for Dioxus — a Rust/Dioxus port of [Cojeev UI](https://github.com/luv-jeri/cojeev-ui).
//!
//! Render [`AriadyneStyles`] once near the root, import common types from [`prelude`], use any
//! component from [`ui`], or compose minimal-feature workflow shells from [`blocks`].

mod attributes;
#[cfg(feature = "primitives")]
pub mod blocks;
pub mod motion;
pub mod position;
mod styles;
pub mod surface;
pub mod theme;
pub mod ui;

pub use attributes::{AsChild, Slot};
pub use styles::AriadyneStyles;

/// Common crate-level types, theme helpers, block module, and stylesheet component for quick imports.
pub mod prelude {
    pub use crate::attributes::{AsChild, Slot};
    #[cfg(feature = "primitives")]
    pub use crate::blocks;
    pub use crate::position::{Align, Padding, Side, Sticky};
    pub use crate::styles::AriadyneStyles;
    pub use crate::surface::{
        ContentClearance, ControlRadius, Corner, CornerSpec, PhysicalCorners, PhysicalCuts,
        SurfaceRole, SurfaceStyle, SurfaceTreatment, resolve_surface,
    };
    pub use crate::theme::{
        ChartRole, ColorParseError, Density, ExecutionTone, MarketRole, MotionPolicy,
        PresentationPreset, ResolvedPresentation, ResolvedTheme, Rgb, Rgba, RoleOverrides,
        ThemeAccents, ThemeContext, ThemeError, ThemeId, ThemeMode, ThemePreferences, ThemeScope,
        ThemeScopePresentation, ThemeSpec, ThemeStorage, ThemeSurfaces, ThemeVariant, use_theme,
        use_theme_scope_presentation,
    };
    #[cfg(feature = "primitives")]
    pub use crate::ui::{ChangeDirection, ChangeIndicator, NumericAlign, NumericText, NumericTone};
}
