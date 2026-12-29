//! Scoped Dioxus theme presentation (`ThemeScope`) and portal context bridging.

use super::{
    presentation::{Density, MotionPolicy, PresentationPreset},
    presets::{builtin_themes, find_theme, find_variant_in, paper_theme},
    resolve::{ResolvedTheme, ThemeError, resolve_theme, resolve_variant},
    spec::ThemeSpec,
    storage::{ThemePreferences, ThemeStorage, load_browser_preferences},
};
use crate::{attributes::merge, motion::theme_transition::ThemeMode, surface::SurfaceStyle};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Reactive theme state provided by [`ThemeScope`] and [`AppearanceProvider`](crate::ui::AppearanceProvider).
#[derive(Clone, Copy)]
pub struct ThemeContext {
    /// Active resolved theme tokens, contrast checks, and diagnostics.
    pub resolved: Memo<ResolvedTheme>,
    /// Active compact theme preferences for this scope.
    pub preferences: Memo<ThemePreferences>,
    /// Effective colour mode (`Light` or `Dark`).
    pub mode: Memo<ThemeMode>,
    /// Available themes registered in this scope (built-in plus caller-provided).
    pub themes: Memo<Vec<ThemeSpec>>,
    /// Active theme family identifier (e.g. `"paper"`, `"rose-pine"`, or a custom theme id).
    pub active_theme_id: Memo<String>,
    /// Callback invoked when controls inside this scope update preferences.
    pub update_preferences: Callback<ThemePreferences>,
    /// Effective theme presentation snapshot for bridging across top-layer portals.
    pub presentation: Memo<ThemeScopePresentation>,
    /// Effective layout density for this scope.
    pub density: Memo<Density>,
    /// Effective motion policy for this scope.
    pub motion: Memo<MotionPolicy>,
    /// Effective control surface geometry override for this scope.
    pub surface: Memo<Option<SurfaceStyle>>,
}

impl std::fmt::Debug for ThemeContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ThemeContext")
            .field("active_theme_id", &self.active_theme_id.peek())
            .field("mode", &self.mode.peek())
            .field("density", &self.density.peek())
            .field("motion", &self.motion.peek())
            .field("surface", &self.surface.peek())
            .finish_non_exhaustive()
    }
}

/// Effective presentation payload carried across portals (such as `ToastViewport`).
#[derive(Clone, Debug, PartialEq)]
pub struct ThemeScopePresentation {
    /// Effective luminance mode (`Light` or `Dark`).
    pub mode: ThemeMode,
    /// Effective theme family identifier.
    pub theme_id: String,
    /// Effective resolved variant identifier.
    pub variant_id: String,
    /// Effective clamped contrast value in `0.0..=100.0`.
    pub contrast: f64,
    /// Pre-formatted inline CSS custom property declarations.
    pub inline_style: String,
    /// Effective layout density for this scope.
    pub density: Density,
    /// Effective motion policy for this scope.
    pub motion: MotionPolicy,
    /// Effective control surface geometry override for this scope.
    pub surface: Option<SurfaceStyle>,
}

/// Returns the nearest enclosing [`ThemeContext`], if any.
#[must_use]
pub fn use_theme() -> Option<ThemeContext> {
    try_consume_context::<ThemeContext>()
}

/// Returns the nearest enclosing [`ThemeScopePresentation`] snapshot for portal bridging.
#[must_use]
pub fn use_theme_scope_presentation() -> Option<ThemeScopePresentation> {
    use_theme().map(|ctx| (ctx.presentation)())
}

/// Computes a safe fallback [`ResolvedTheme`] using Paper defaults.
pub(crate) fn fallback_resolved(mode: ThemeMode, contrast: f64) -> ResolvedTheme {
    let clamped = if contrast.is_finite() {
        contrast.clamp(0.0, 100.0)
    } else {
        60.0
    };
    let spec = paper_theme();
    match resolve_theme(&spec, mode, clamped) {
        Ok(resolved) => resolved,
        Err(_) => ResolvedTheme::empty_fallback(mode, clamped),
    }
}

/// Resolves `(theme_id, resolved_result)` from available themes, preferences, and overrides.
pub(crate) fn resolve_effective(
    explicit_theme: Option<&ThemeSpec>,
    explicit_theme_id: Option<&str>,
    available: &[ThemeSpec],
    prefs: &ThemePreferences,
    mode: ThemeMode,
    contrast_override: Option<f64>,
) -> (String, Result<ResolvedTheme, ThemeError>) {
    let contrast = contrast_override.unwrap_or(prefs.contrast);
    if let Some(spec) = explicit_theme {
        let variant = spec.variant_for(mode, Some(prefs.variant_id(mode)));
        return (spec.id.clone(), resolve_variant(variant, contrast));
    }
    if let Some(id) = explicit_theme_id
        && let Some(spec) = find_theme(available, id)
    {
        return (id.to_string(), resolve_theme(spec, mode, contrast));
    }
    let variant_id = prefs.variant_id(mode);
    if let Some((spec, variant)) = find_variant_in(available, variant_id) {
        return (spec.id.clone(), resolve_variant(variant, contrast));
    }
    let pref_theme_id = prefs.theme_id();
    if let Some(spec) = find_theme(available, &pref_theme_id) {
        return (spec.id.clone(), resolve_theme(spec, mode, contrast));
    }
    let paper = paper_theme();
    (paper.id.clone(), resolve_theme(&paper, mode, contrast))
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn dispatch_palette_events() {
    if let Some(window) = web_sys::window() {
        for name in ["v-palette", "cojeev:appearancechange"] {
            if let Ok(event) = web_sys::Event::new(name) {
                let _ = window.dispatch_event(&event);
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn dispatch_palette_events() {}

/// Resolves theme tokens for a subtree without affecting sibling scopes or remounting children.
///
/// Emits `data-slot="theme-scope"`, `data-theme`, `data-variant`, `data-mode`, `data-contrast`,
/// `data-density`, `data-motion-policy`, optional `data-flow`/`data-motion`, and resolved CSS
/// custom properties (plus any surface geometry override) on its container element.
#[component]
pub fn ThemeScope(
    /// Optional explicit custom or built-in [`ThemeSpec`] applied to this scope.
    #[props(default)]
    theme: ReadSignal<Option<ThemeSpec>>,
    /// Optional built-in or registered theme id applied to this scope.
    #[props(default)]
    theme_id: ReadSignal<Option<String>>,
    /// Optional light/dark mode override for this scope.
    #[props(default)]
    mode: ReadSignal<Option<ThemeMode>>,
    /// Optional contrast override (`0.0..=100.0`) for this scope.
    #[props(default)]
    contrast: ReadSignal<Option<f64>>,
    /// Optional controlled [`ThemePreferences`] override.
    #[props(default)]
    preferences: ReadSignal<Option<ThemePreferences>>,
    /// Optional combined presentation preset; explicit `density`/`motion`/`surface` props override it per axis.
    #[props(default)]
    preset: ReadSignal<Option<PresentationPreset>>,
    /// Optional layout density override for this scope.
    #[props(default)]
    density: ReadSignal<Option<Density>>,
    /// Optional motion policy override for this scope.
    #[props(default)]
    motion: ReadSignal<Option<MotionPolicy>>,
    /// Optional control surface geometry override for this scope.
    #[props(default)]
    surface: ReadSignal<Option<SurfaceStyle>>,
    /// Additional custom themes made visible to pickers inside this scope.
    #[props(default)]
    extra_themes: ReadSignal<Vec<ThemeSpec>>,
    /// Persistence backend for local scope preferences (defaults to opt-out [`ThemeStorage::None`]).
    #[props(default = ThemeStorage::None)]
    storage: ThemeStorage,
    /// Called whenever this scope resolves (or rejects an unsafe explicit override).
    #[props(default)]
    on_resolve: Option<Callback<Result<ResolvedTheme, ThemeError>>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    // Cache the enclosing parent context on mount; calling `try_consume_context` on later
    // renders would resolve this `ThemeScope`'s own provided `ThemeContext` and self-borrow.
    let parent = use_hook(use_theme);
    let mut local_override = use_signal(|| None::<ThemePreferences>);
    let mut local_prefs = use_signal(move || {
        parent
            .map(|ctx| ctx.preferences.peek().clone())
            .unwrap_or_default()
    });
    let mut storage_loaded = use_hook(|| CopyValue::new(false));
    let storage_for_effect = storage.clone();
    use_effect(move || {
        if *storage_loaded.peek() {
            return;
        }
        storage_loaded.set(true);
        if let Some(loaded) = load_browser_preferences(&storage_for_effect) {
            local_override.set(Some(loaded.clone()));
            local_prefs.set(loaded);
        }
    });

    let effective_themes = use_memo(move || {
        let mut list = parent
            .map(|ctx| (ctx.themes)())
            .unwrap_or_else(builtin_themes);
        for extra in extra_themes() {
            if let Some(existing) = list.iter_mut().find(|item| item.id == extra.id) {
                *existing = extra;
            } else {
                list.push(extra);
            }
        }
        if let Some(explicit) = theme() {
            if let Some(existing) = list.iter_mut().find(|item| item.id == explicit.id) {
                *existing = explicit;
            } else {
                list.push(explicit);
            }
        }
        list
    });

    let effective_mode = use_memo(move || {
        mode()
            .or_else(|| preferences().and_then(|p| p.mode))
            .or_else(|| local_override().and_then(|p| p.mode))
            .or_else(|| parent.map(|ctx| (ctx.mode)()))
            .unwrap_or(ThemeMode::Light)
    });

    let effective_prefs = use_memo(move || {
        if let Some(controlled) = preferences() {
            controlled
        } else if let Some(saved) = local_override() {
            let mut next = saved;
            if let Some(c) = contrast() {
                next.contrast = c;
            }
            if let Some(m) = mode() {
                next.mode = Some(m);
            }
            next
        } else if let Some(explicit) = theme() {
            let base = parent
                .map(|ctx| (ctx.preferences)())
                .unwrap_or_else(&*local_prefs);
            let c = contrast().unwrap_or(base.contrast);
            ThemePreferences {
                version: base.version,
                light_variant: explicit.light.id.clone(),
                dark_variant: explicit.dark.id.clone(),
                contrast: c,
                mode: mode().or(base.mode),
                density: base.density,
                motion: base.motion,
            }
        } else if let Some(id) = theme_id() {
            let base = parent
                .map(|ctx| (ctx.preferences)())
                .unwrap_or_else(&*local_prefs);
            let c = contrast().unwrap_or(base.contrast);
            let available = effective_themes();
            if let Some(spec) = find_theme(&available, &id) {
                ThemePreferences {
                    version: base.version,
                    light_variant: spec.light.id.clone(),
                    dark_variant: spec.dark.id.clone(),
                    contrast: c,
                    mode: mode().or(base.mode),
                    density: base.density,
                    motion: base.motion,
                }
            } else {
                let mut next = ThemePreferences::for_theme(&id, c);
                next.mode = mode().or(base.mode);
                next
            }
        } else if let Some(parent_ctx) = parent {
            let mut inherited = (parent_ctx.preferences)();
            if let Some(c) = contrast() {
                inherited.contrast = c;
            }
            if let Some(m) = mode() {
                inherited.mode = Some(m);
            }
            inherited
        } else {
            let mut next = local_prefs();
            if let Some(c) = contrast() {
                next.contrast = c;
            }
            if let Some(m) = mode() {
                next.mode = Some(m);
            }
            next
        }
    });

    let effective_density = use_memo(move || {
        density()
            .or_else(|| preset().and_then(|p| p.density))
            .or_else(|| parent.map(|ctx| (ctx.density)()))
            .unwrap_or(Density::Standard)
    });

    let effective_motion = use_memo(move || {
        motion()
            .or_else(|| preset().and_then(|p| p.motion))
            .or_else(|| parent.map(|ctx| (ctx.motion)()))
            .unwrap_or(MotionPolicy::Inherit)
    });

    let effective_surface = use_memo(move || {
        surface()
            .or_else(|| preset().and_then(|p| p.surface))
            .or_else(|| parent.and_then(|ctx| (ctx.surface)()))
    });

    let resolution = use_memo(move || {
        let explicit_theme = theme();
        let explicit_id = theme_id();
        let available = effective_themes();
        let prefs = effective_prefs();
        let active_mode = effective_mode();
        let contrast_ov = contrast();
        resolve_effective(
            explicit_theme.as_ref(),
            explicit_id.as_deref(),
            &available,
            &prefs,
            active_mode,
            contrast_ov,
        )
    });

    let active_theme_id = use_memo(move || resolution().0);
    let resolved = use_memo(move || {
        let (_, result) = resolution();
        match result {
            Ok(ok) => ok,
            Err(_) => {
                if let Some(parent_ctx) = parent {
                    (parent_ctx.resolved)()
                } else {
                    fallback_resolved(effective_mode(), effective_prefs().contrast)
                }
            }
        }
    });

    let mut last_notified = use_hook(|| CopyValue::new(None::<Result<String, String>>));
    use_effect(move || {
        let (_, result) = resolution();
        let fingerprint = match &result {
            Ok(ok) => Ok(format!("{}|{}", ok.variant_id, ok.inline_style())),
            Err(err) => Err(err.to_string()),
        };
        if last_notified.peek().as_ref() != Some(&fingerprint) {
            let is_initial = last_notified.peek().is_none();
            last_notified.set(Some(fingerprint));
            if let Some(cb) = on_resolve {
                cb.call(result);
            }
            if !is_initial {
                dispatch_palette_events();
            }
        }
    });

    let presentation = use_memo(move || {
        let current = resolved();
        ThemeScopePresentation {
            mode: current.mode,
            theme_id: active_theme_id(),
            variant_id: current.variant_id.clone(),
            contrast: current.contrast,
            inline_style: current.inline_style().to_string(),
            density: effective_density(),
            motion: effective_motion(),
            surface: effective_surface(),
        }
    });

    let storage_for_save = storage;
    let update_preferences = use_callback(move |next: ThemePreferences| {
        crate::theme::storage::save_browser_preferences(&storage_for_save, &next);
        local_override.set(Some(next.clone()));
        local_prefs.set(next);
    });

    use_context_provider(|| ThemeContext {
        resolved,
        preferences: effective_prefs,
        mode: effective_mode,
        themes: effective_themes,
        active_theme_id,
        update_preferences,
        presentation,
        density: effective_density,
        motion: effective_motion,
        surface: effective_surface,
    });

    let current = resolved();
    let theme_attr = active_theme_id();
    let mode_attr = current.mode.as_str();
    let contrast_attr = current.contrast.to_string();
    let current_density = effective_density();
    let current_motion = effective_motion();
    let current_surface = effective_surface();
    let mut style_attr = current.inline_style().to_string();
    if let Some(surface) = current_surface {
        style_attr.push_str(&surface.inline_style());
    }
    let base = attributes!(div {
        "data-slot": "theme-scope",
        "data-theme": theme_attr,
        "data-variant": current.variant_id,
        "data-mode": mode_attr,
        "data-contrast": contrast_attr,
        "data-density": current_density.as_str(),
        "data-motion-policy": current_motion.as_str(),
        "data-flow": current_motion.data_flow_attr(),
        "data-motion": current_motion.data_motion_attr(),
        style: style_attr,
    });
    let merged = merge(vec![base, attributes]);

    rsx! {
        div { ..merged,
            {children}
        }
    }
}
