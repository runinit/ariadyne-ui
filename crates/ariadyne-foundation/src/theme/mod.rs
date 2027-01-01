//! Checked colour math, data-driven themes, WCAG 2.2 role resolution, versioned persistence,
//! and scoped Dioxus presentation.
//!
//! Applications construct complete [`ThemeSpec`] / [`ThemeVariant`] values using checked [`Rgb`]
//! parsing without modifying any built-in enum, resolve them via [`resolve_theme`] or
//! [`resolve_variant`], and apply them to isolated subtrees via [`ThemeScope`].

mod color;
mod portable;
mod presentation;
mod preset_selection;
mod presets;
mod resolve;
mod scope;
mod spec;
mod storage;

pub use crate::motion::theme_transition::ThemeMode;
pub use color::{ColorParseError, Rgb, Rgba, composited_contrast_ratio};
pub use portable::{
    PORTABLE_THEME_VERSION, PortableThemeError, PortableThemePreset, export_theme_css,
};
pub use presentation::{Density, MotionPolicy, PresentationPreset, ResolvedPresentation};
pub use preset_selection::{PresetSelection, use_persisted_preset};
pub use presets::{
    ROSE_PINE_ATTRIBUTION, ROSE_PINE_DAWN_SOURCE, ROSE_PINE_MAIN_SOURCE, ROSE_PINE_MOON_SOURCE,
    RosePineSource, builtin_themes, clay_theme, find_theme, find_variant_in, graphite_theme,
    grove_theme, orchid_theme, paper_theme, rose_pine_dawn_variant, rose_pine_main_variant,
    rose_pine_moon_theme, rose_pine_moon_variant, rose_pine_theme, tide_theme,
};
pub use resolve::{
    ActionPair, BENTO_HINT_OPACITY, ContrastBackground, ContrastCheck, ContrastDiagnostic,
    ResolvedTheme, ThemeError, ThemeRole, WCAG_BOUNDARY_MIN, WCAG_TEXT_MIN, resolve_theme,
    resolve_variant,
};
pub use scope::{
    ThemeContext, ThemeScope, ThemeScopePresentation, ThemeScopeProps, use_theme,
    use_theme_scope_presentation,
};
#[doc(hidden)]
pub use scope::{fallback_resolved, resolve_effective};
pub use spec::{
    CHART_ROLES, ChartPaletteSpec, ChartRole, ExecutionTone, MarketRole, RoleOverrides,
    SemanticSeeds, StructureColors, ThemeAccents, ThemeId, ThemeSpec, ThemeSurfaces, ThemeVariant,
};
pub use storage::{
    LEGACY_APPEARANCE_STORAGE_KEY, StorageError, THEME_PREFERENCES_VERSION, THEME_STORAGE_KEY,
    ThemePreferences, ThemeStorage, load_browser_preferences, save_browser_preferences,
};
