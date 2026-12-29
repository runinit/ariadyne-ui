//! Ariadyne UI for Dioxus — a Rust/Dioxus port of [Cojeev UI](https://github.com/luv-jeri/cojeev-ui).
//!
//! Render [`AriadyneStyles`] once near the root, then use any component from [`ui`].

mod attributes;
pub mod motion;
pub mod position;
mod styles;
pub mod surface;
pub mod theme;
pub mod ui;

pub use attributes::{AsChild, Slot};
pub use styles::AriadyneStyles;

/// Common crate-level types and stylesheet component for quick imports.
pub mod prelude {
    pub use crate::attributes::{AsChild, Slot};
    pub use crate::position::{Align, Padding, Side, Sticky};
    pub use crate::styles::AriadyneStyles;
    pub use crate::surface::{
        ContentClearance, ControlRadius, Corner, CornerSpec, PhysicalCorners, PhysicalCuts,
        SurfaceStyle, SurfaceTreatment,
    };
    pub use crate::theme::{
        ChartRole, Density, MotionPolicy, PresentationPreset, ResolvedPresentation, ResolvedTheme,
        Rgb, Rgba, ThemeContext, ThemeError, ThemePreferences, ThemeScope, ThemeSpec, ThemeStorage,
        ThemeVariant, use_theme,
    };
}
