//! Ariadyne UI for Dioxus — a Rust/Dioxus port of [Cojeev UI](https://github.com/luv-jeri/cojeev-ui).
//!
//! Render [`AriadyneStyles`] once near the root, import common types from [`prelude`], use any
//! component from [`ui`], or compose minimal-feature workflow shells from [`blocks`].

pub use ariadyne_foundation::{
    AsChild, Controlled, Slot, form_state, hooks, motion, position, surface, theme,
};
#[cfg(feature = "primitives")]
pub use ariadyne_primitives::blocks;
mod styles;
pub mod ui;

pub use styles::{AriadyneRoot, AriadyneStyles};

/// Common crate-level types, theme helpers, block module, and stylesheet component for quick imports.
pub mod prelude {
    #[cfg(feature = "primitives")]
    pub use crate::blocks;
    pub use crate::form_state::{
        FieldState, FormFieldSpec, FormHandle, FormState, FormSubmitOutcome, focus_first_invalid,
        use_form_state,
    };
    pub use crate::hooks::{
        ClipboardHandle, ClipboardStatus, PressHoldHandle, PressHoldState, use_clipboard,
        use_media_query, use_press_hold,
    };
    pub use crate::position::{Align, Padding, Side, Sticky};
    pub use crate::styles::{AriadyneRoot, AriadyneStyles};
    pub use crate::surface::{
        ContentClearance, ControlRadius, Corner, CornerSpec, PhysicalCorners, PhysicalCuts,
        SurfaceRole, SurfaceStyle, SurfaceTreatment, resolve_surface,
    };
    pub use crate::theme::{
        ChartRole, ColorParseError, Density, ExecutionTone, MarketRole, MotionPolicy,
        PORTABLE_THEME_VERSION, PortableThemeError, PortableThemePreset, PresentationPreset,
        PresetSelection, ResolvedPresentation, ResolvedTheme, Rgb, Rgba, RoleOverrides,
        ThemeAccents, ThemeContext, ThemeError, ThemeId, ThemeMode, ThemePreferences, ThemeScope,
        ThemeScopePresentation, ThemeSpec, ThemeStorage, ThemeSurfaces, ThemeVariant,
        export_theme_css, use_persisted_preset, use_theme, use_theme_scope_presentation,
    };
    #[cfg(feature = "overlays")]
    pub use crate::ui::ToastLifetime;
    #[cfg(feature = "primitives")]
    pub use crate::ui::{
        BottomNav, BottomNavItem, CalendarSelection, ChangeDirection, ChangeIndicator, Container,
        ContainerSize, Direction, Grid, GridStackBelow, HoldButton, Inline, LayoutAlign,
        LayoutJustify, NumericAlign, NumericText, NumericTone, SliderRange, Space, Stack, Toolbar,
        ToolbarButton, ToolbarGroup, ToolbarOrientation, ToolbarSeparator, ToolbarToggle,
    };
    pub use crate::{AsChild, Controlled, Slot};
}
