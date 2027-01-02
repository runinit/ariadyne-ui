//! Scoped Dioxus theme presentation (`ThemeScope`) and portal context bridging.

use super::{
    presentation::{Density, MotionPolicy, PresentationPreset, ResolvedPresentation},
    presets::{builtin_themes, builtin_themes_slice, find_theme, find_variant_in},
    resolve::{ResolvedTheme, ThemeError, resolve_theme, resolve_variant},
    spec::ThemeSpec,
    storage::{ThemePreferences, ThemeStorage, load_browser_preferences},
};
use crate::attributes::attributes;
use crate::{attributes::merge, motion::theme_transition::ThemeMode, surface::SurfaceStyle};
use dioxus::prelude::*;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[derive(Clone, Debug, PartialEq, Eq)]
enum ResolveFingerprint {
    Ok {
        variant_id: String,
        mode: ThemeMode,
        contrast_bits: u64,
        style_hash: u64,
    },
    Err(String),
}

fn hash_inline_style(style: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    style.hash(&mut hasher);
    hasher.finish()
}

/// Reactive theme state provided by [`ThemeScope`] and `AppearanceProvider`.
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
#[doc(hidden)]
#[allow(missing_docs)]
pub fn fallback_resolved(mode: ThemeMode, contrast: f64) -> ResolvedTheme {
    let clamped = if contrast.is_finite() {
        contrast.clamp(0.0, 100.0)
    } else {
        60.0
    };
    let Some(spec) = find_theme(builtin_themes_slice(), "paper") else {
        return ResolvedTheme::empty_fallback(mode, clamped);
    };
    match resolve_theme(spec, mode, clamped) {
        Ok(resolved) => resolved,
        Err(_) => ResolvedTheme::empty_fallback(mode, clamped),
    }
}

/// Resolves `(theme_id, resolved_result)` from available themes, preferences, and overrides.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn resolve_effective(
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
    let Some(paper) = find_theme(builtin_themes_slice(), "paper") else {
        return (
            "paper".to_string(),
            Ok(ResolvedTheme::empty_fallback(mode, contrast)),
        );
    };
    (paper.id.clone(), resolve_theme(paper, mode, contrast))
}

#[cfg(target_arch = "wasm32")]
#[doc(hidden)]
#[allow(missing_docs)]
pub fn dispatch_palette_events() {
    if let Some(window) = web_sys::window() {
        for name in ["v-palette", "cojeev:appearancechange"] {
            if let Ok(event) = web_sys::Event::new(name) {
                let _ = window.dispatch_event(&event);
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[doc(hidden)]
#[allow(missing_docs)]
pub fn dispatch_palette_events() {}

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
    let mut storage_loaded = use_hook(|| CopyValue::new(false));
    let storage_for_effect = storage.clone();
    use_effect(move || {
        if *storage_loaded.peek() {
            return;
        }
        storage_loaded.set(true);
        if let Some(loaded) = load_browser_preferences(&storage_for_effect) {
            local_override.set(Some(loaded));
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

    let axes = use_memo(move || {
        let local_pref = preferences().or_else(&*local_override);
        let parent_axes = parent.map(|ctx| ResolvedPresentation {
            density: (ctx.density)(),
            motion: (ctx.motion)(),
            surface: (ctx.surface)(),
        });
        ResolvedPresentation::resolve_presentation_axes(
            density(),
            motion(),
            surface(),
            preset(),
            local_pref.as_ref(),
            parent_axes,
        )
    });
    let effective_density = use_memo(move || axes().density);
    let effective_motion = use_memo(move || axes().motion);
    let effective_surface = use_memo(move || axes().surface);

    let effective_prefs = use_memo(move || {
        if let Some(controlled) = preferences() {
            return controlled;
        }
        let saved = local_override();
        let inherited = saved.is_none();
        let mut next = saved
            .or_else(|| parent.map(|ctx| (ctx.preferences)()))
            .unwrap_or_default();
        next.contrast = contrast().unwrap_or(next.contrast);
        next.mode = mode().or(next.mode);
        if inherited {
            if let Some(explicit) = theme() {
                next.light_variant = explicit.light.id;
                next.dark_variant = explicit.dark.id;
            } else if let Some(id) = theme_id() {
                if let Some(spec) = find_theme(&effective_themes(), &id) {
                    next.light_variant.clone_from(&spec.light.id);
                    next.dark_variant.clone_from(&spec.dark.id);
                } else {
                    next = ThemePreferences {
                        mode: next.mode,
                        ..ThemePreferences::for_theme(&id, next.contrast)
                    };
                }
            }
            if let Some(ctx) = parent {
                next.density = (ctx.density)();
                next.motion = (ctx.motion)();
            }
        }
        next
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

    let mut last_notified = use_hook(|| CopyValue::new(None::<ResolveFingerprint>));
    use_effect(move || {
        let (_, result) = resolution();
        let fingerprint = match &result {
            Ok(ok) => ResolveFingerprint::Ok {
                variant_id: ok.variant_id.clone(),
                mode: ok.mode,
                contrast_bits: ok.contrast.to_bits(),
                style_hash: hash_inline_style(ok.inline_style()),
            },
            Err(err) => ResolveFingerprint::Err(err.to_string()),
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
        local_override.set(Some(next));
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
