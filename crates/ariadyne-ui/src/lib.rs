//! Ariadyne UI for Dioxus — a Rust/Dioxus port of [Cojeev UI](https://github.com/luv-jeri/cojeev-ui).
//!
//! Render [`AriadyneStyles`] once near the root, import common types from [`prelude`], use any
//! component from [`ui`], or compose minimal-feature workflow shells from [`blocks`].

pub(crate) use ariadyne_foundation::attributes;
#[cfg(feature = "primitives")]
pub mod blocks;
pub(crate) use ariadyne_foundation::controlled;
#[cfg(feature = "primitives")]
pub(crate) use ariadyne_foundation::event_helpers;
#[cfg(feature = "primitives")]
pub(crate) use ariadyne_foundation::form;
#[cfg(feature = "primitives")]
pub(crate) use ariadyne_foundation::id;
pub use ariadyne_foundation::{AsChild, Controlled, Slot, motion, position, surface, theme};
mod styles;
pub mod ui;

pub use styles::AriadyneStyles;

/// Common crate-level types, theme helpers, block module, and stylesheet component for quick imports.
pub mod prelude {
    pub use crate::Controlled;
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
        PresentationPreset, PresetSelection, ResolvedPresentation, ResolvedTheme, Rgb, Rgba,
        RoleOverrides, ThemeAccents, ThemeContext, ThemeError, ThemeId, ThemeMode,
        ThemePreferences, ThemeScope, ThemeScopePresentation, ThemeSpec, ThemeStorage,
        ThemeSurfaces, ThemeVariant, use_persisted_preset, use_theme, use_theme_scope_presentation,
    };
    #[cfg(feature = "overlays")]
    pub use crate::ui::ToastLifetime;
    #[cfg(feature = "primitives")]
    pub use crate::ui::{
        CalendarSelection, ChangeDirection, ChangeIndicator, Direction, NumericAlign, NumericText,
        NumericTone, SliderRange,
    };
}
