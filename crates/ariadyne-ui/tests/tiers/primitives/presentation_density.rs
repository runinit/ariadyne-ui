//! SSR tests for independent density, motion policy, and surface presentation scopes.

use crate::common;

use ariadyne_ui::{
    surface::SurfaceStyle,
    theme::{
        Density, MotionPolicy, PresentationPreset, ThemeMode, ThemePreferences, ThemeScope,
        paper_theme, rose_pine_theme, tide_theme,
    },
};
#[cfg(feature = "overlays")]
use ariadyne_ui::{
    theme::{ThemeStorage, use_theme},
    ui::{AppearanceProvider, Button, Toast, ToastProvider, ToastViewport},
};
use dioxus::prelude::*;

fn extract_tag_attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!(r#"{name}=""#);
    let start = tag.find(&needle)? + needle.len();
    let end = tag[start..].find('"')? + start;
    Some(&tag[start..end])
}

fn extract_start_tag_by_id<'a>(html: &'a str, id: &str) -> &'a str {
    let needle = format!(r#"id="{id}""#);
    let pos = html
        .find(&needle)
        .unwrap_or_else(|| panic!("missing element with {needle} in {html}"));
    let start = html[..pos]
        .rfind('<')
        .unwrap_or_else(|| panic!("missing '<' before {needle}"));
    let end = html[pos..]
        .find('>')
        .unwrap_or_else(|| panic!("missing '>' after {needle}"))
        + pos;
    &html[start..=end]
}

#[test]
fn theme_scope_resolves_props_preset_preferences_parent_and_defaults_in_order() {
    let html = common::render(|| {
        let preferences = ThemePreferences {
            density: Density::Compact,
            motion: MotionPolicy::Reduced,
            ..ThemePreferences::default()
        };
        let preset = PresentationPreset::default()
            .with_density(Density::Standard)
            .with_motion(MotionPolicy::Subtle);
        rsx! {
            ThemeScope {
                id: "defaults",
                ThemeScope {
                    id: "preferred",
                    preferences: Some(preferences.clone()),
                    ThemeScope { id: "inherited", mode: Some(ThemeMode::Dark), "Inherited" }
                    ThemeScope {
                        id: "reset",
                        preferences: Some(ThemePreferences::default()),
                        "Local defaults"
                    }
                    ThemeScope {
                        id: "preset",
                        preferences: Some(preferences.clone()),
                        preset: Some(preset),
                        "Preset"
                    }
                    ThemeScope {
                        id: "explicit",
                        preferences: Some(preferences),
                        preset: Some(preset),
                        density: Some(Density::Compact),
                        motion: Some(MotionPolicy::Full),
                        "Explicit"
                    }
                }
            }
        }
    });
    for (id, density, motion) in [
        ("defaults", "standard", "inherit"),
        ("preferred", "compact", "reduced"),
        ("inherited", "compact", "reduced"),
        ("reset", "standard", "inherit"),
        ("preset", "standard", "subtle"),
        ("explicit", "compact", "full"),
    ] {
        let tag = extract_start_tag_by_id(&html, id);
        assert_eq!(extract_tag_attr(tag, "data-density"), Some(density), "{id}");
        assert_eq!(
            extract_tag_attr(tag, "data-motion-policy"),
            Some(motion),
            "{id}"
        );
    }
}

#[cfg(feature = "overlays")]
#[test]
fn portaled_toast_carries_origin_axes_and_surface_into_an_unscoped_viewport() {
    let html = common::render(|| {
        rsx! {
            ToastProvider {
                ThemeScope {
                    mode: Some(ThemeMode::Dark),
                    density: Some(Density::Compact),
                    motion: Some(MotionPolicy::Reduced),
                    surface: Some(SurfaceStyle::cut_diagonal(8.0)),
                    Toast {
                        id: "portaled",
                        default_open: true,
                        Button { id: "toast-button", "Undo" }
                    }
                }
                ToastViewport {}
            }
        }
    });
    let toast = extract_start_tag_by_id(&html, "portaled");
    assert!(toast.starts_with("<li "));
    let (_, viewport) = html
        .split_once(r#"data-slot="toast-viewport""#)
        .expect("missing viewport");
    assert!(viewport.contains(toast));
    for (name, value) in [
        ("data-slot", "toast"),
        ("data-theme", "paper"),
        ("data-variant", "paper-dark"),
        ("data-mode", "dark"),
        ("data-contrast", "60"),
        ("data-density", "compact"),
        ("data-motion-policy", "reduced"),
        ("data-flow", "off"),
        ("data-motion", "off"),
    ] {
        assert_eq!(extract_tag_attr(toast, name), Some(value), "{name}");
    }
    let button = extract_start_tag_by_id(&html, "toast-button");
    for tag in [toast, button] {
        assert!(
            extract_tag_attr(tag, "style").is_some_and(|style| style.contains("--v-cut-se:8px;")),
            "{tag}"
        );
    }
}

#[cfg(feature = "overlays")]
#[test]
fn unscoped_toast_uses_the_viewport_surface_without_a_theme_override() {
    let html = common::render(|| {
        rsx! {
            ToastProvider {
                Toast {
                    id: "unscoped",
                    default_open: true,
                    Button { id: "viewport-button", "Undo" }
                }
                ThemeScope {
                    surface: Some(SurfaceStyle::cut_diagonal(6.0)),
                    ToastViewport {}
                }
            }
        }
    });
    let toast = extract_start_tag_by_id(&html, "unscoped");
    assert_eq!(extract_tag_attr(toast, "data-theme"), None);
    let button = extract_start_tag_by_id(&html, "viewport-button");
    assert!(
        extract_tag_attr(button, "style").is_some_and(|style| style.contains("--v-cut-se:6px;"))
    );
}

#[test]
fn theme_scope_emits_density_motion_and_surface_attributes() {
    fn app() -> Element {
        rsx! {
            ThemeScope {
                id: "reduced-scope",
                theme: Some(paper_theme()),
                mode: Some(ThemeMode::Light),
                contrast: Some(60.0),
                density: Some(Density::Compact),
                motion: Some(MotionPolicy::Reduced),
                surface: Some(SurfaceStyle::cut_diagonal(8.0)),
                span { "Reduced compact scope" }
            }
            ThemeScope {
                id: "subtle-scope",
                theme: Some(paper_theme()),
                motion: Some(MotionPolicy::Subtle),
                span { "Subtle scope" }
            }
        }
    }

    let html = common::render(app);
    let reduced = extract_start_tag_by_id(&html, "reduced-scope");
    assert_eq!(extract_tag_attr(reduced, "data-slot"), Some("theme-scope"));
    assert_eq!(extract_tag_attr(reduced, "data-density"), Some("compact"));
    assert_eq!(
        extract_tag_attr(reduced, "data-motion-policy"),
        Some("reduced")
    );
    assert_eq!(extract_tag_attr(reduced, "data-flow"), Some("off"));
    assert_eq!(extract_tag_attr(reduced, "data-motion"), Some("off"));
    let style = extract_tag_attr(reduced, "style").expect("missing inline style");
    assert!(
        style.contains("--v-canvas:"),
        "missing theme tokens: {style}"
    );
    assert!(
        style.contains("--v-control-radius:0px;"),
        "missing surface radius: {style}"
    );
    assert!(
        style.contains("--v-cut-se:8px;"),
        "missing surface cut: {style}"
    );

    let subtle = extract_start_tag_by_id(&html, "subtle-scope");
    assert_eq!(extract_tag_attr(subtle, "data-density"), Some("standard"));
    assert_eq!(
        extract_tag_attr(subtle, "data-motion-policy"),
        Some("subtle")
    );
    assert_eq!(extract_tag_attr(subtle, "data-flow"), Some("glide"));
    assert_eq!(extract_tag_attr(subtle, "data-motion"), None);
}

#[test]
fn nested_theme_scopes_override_each_axis_independently() {
    fn app() -> Element {
        rsx! {
            ThemeScope {
                id: "outer",
                theme: Some(paper_theme()),
                mode: Some(ThemeMode::Light),
                contrast: Some(60.0),
                density: Some(Density::Compact),
                motion: Some(MotionPolicy::Reduced),
                surface: Some(SurfaceStyle::cut_diagonal(8.0)),
                ThemeScope {
                    id: "inner-standard",
                    theme: Some(tide_theme()),
                    mode: Some(ThemeMode::Dark),
                    contrast: Some(75.0),
                    density: Some(Density::Standard),
                    span { "Inner Tide" }
                }
                ThemeScope {
                    id: "inner-motion",
                    theme: Some(rose_pine_theme()),
                    motion: Some(MotionPolicy::Subtle),
                    span { "Inner Rose Pine" }
                }
            }
        }
    }

    let html = common::render(app);
    let outer = extract_start_tag_by_id(&html, "outer");
    assert_eq!(extract_tag_attr(outer, "data-theme"), Some("paper"));
    assert_eq!(extract_tag_attr(outer, "data-density"), Some("compact"));
    assert_eq!(
        extract_tag_attr(outer, "data-motion-policy"),
        Some("reduced")
    );
    assert_eq!(extract_tag_attr(outer, "data-flow"), Some("off"));
    assert_eq!(extract_tag_attr(outer, "data-motion"), Some("off"));
    let outer_style = extract_tag_attr(outer, "style").expect("missing outer style");
    assert!(outer_style.contains("--v-cut-se:8px;"));

    let inner = extract_start_tag_by_id(&html, "inner-standard");
    assert_eq!(extract_tag_attr(inner, "data-theme"), Some("tide"));
    assert_eq!(extract_tag_attr(inner, "data-density"), Some("standard"));
    assert_eq!(
        extract_tag_attr(inner, "data-motion-policy"),
        Some("reduced")
    );
    assert_eq!(extract_tag_attr(inner, "data-flow"), Some("off"));
    assert_eq!(extract_tag_attr(inner, "data-motion"), Some("off"));
    let inner_style = extract_tag_attr(inner, "style").expect("missing inner style");
    assert!(inner_style.contains("--v-canvas:#101b24;"));
    assert!(inner_style.contains("--v-cut-se:8px;"));

    let inner_motion = extract_start_tag_by_id(&html, "inner-motion");
    assert_eq!(
        extract_tag_attr(inner_motion, "data-theme"),
        Some("rose-pine")
    );
    assert_eq!(
        extract_tag_attr(inner_motion, "data-density"),
        Some("compact")
    );
    assert_eq!(
        extract_tag_attr(inner_motion, "data-motion-policy"),
        Some("subtle")
    );
    assert_eq!(extract_tag_attr(inner_motion, "data-flow"), Some("glide"));
    assert_eq!(extract_tag_attr(inner_motion, "data-motion"), None);
}

#[cfg(feature = "overlays")]
#[component]
fn ContextProbe() -> Element {
    let Some(ctx) = use_theme() else {
        return rsx! { span { id: "context-probe-missing" } };
    };
    let presentation = (ctx.presentation)();
    rsx! {
        span {
            id: "context-probe",
            "data-density": (ctx.density)().as_str(),
            "data-motion-policy": (ctx.motion)().as_str(),
            "data-surface": if (ctx.surface)().is_some() { "some" } else { "none" },
            "data-presentation-density": presentation.density.as_str(),
            "data-presentation-motion": presentation.motion.as_str(),
            "data-presentation-surface": if presentation.surface.is_some() { "some" } else { "none" },
            "ok"
        }
    }
}

#[cfg(feature = "overlays")]
#[test]
fn appearance_provider_preset_overrides_preferences_below_explicit_props() {
    let html = common::render(|| {
        rsx! {
            AppearanceProvider {
                storage: ThemeStorage::None,
                preferences: Some(ThemePreferences::default()),
                preset: Some(PresentationPreset::default()
                    .with_density(Density::Compact)
                    .with_motion(MotionPolicy::Subtle)
                    .with_surface(SurfaceStyle::square())),
                motion: Some(MotionPolicy::Reduced),
                ContextProbe {}
            }
        }
    });
    let probe = extract_start_tag_by_id(&html, "context-probe");
    assert_eq!(extract_tag_attr(probe, "data-density"), Some("compact"));
    assert_eq!(
        extract_tag_attr(probe, "data-motion-policy"),
        Some("reduced")
    );
    assert_eq!(extract_tag_attr(probe, "data-surface"), Some("some"));
}

#[cfg(feature = "overlays")]
#[test]
fn appearance_provider_exposes_default_axes_without_wrapper_nodes() {
    fn app() -> Element {
        rsx! {
            AppearanceProvider {
                storage: ThemeStorage::None,
                ContextProbe {}
            }
        }
    }

    let html = common::render(app);
    let trimmed = html.trim();
    assert!(
        trimmed.starts_with("<span"),
        "provider must not add wrapper DOM: {trimmed}"
    );
    assert!(
        trimmed.ends_with("</span>"),
        "provider must not add wrapper DOM: {trimmed}"
    );
    let probe = extract_start_tag_by_id(trimmed, "context-probe");
    assert_eq!(extract_tag_attr(probe, "data-density"), Some("standard"));
    assert_eq!(
        extract_tag_attr(probe, "data-motion-policy"),
        Some("inherit")
    );
    assert_eq!(extract_tag_attr(probe, "data-surface"), Some("none"));
    assert_eq!(
        extract_tag_attr(probe, "data-presentation-density"),
        Some("standard")
    );
    assert_eq!(
        extract_tag_attr(probe, "data-presentation-motion"),
        Some("inherit")
    );
    assert_eq!(
        extract_tag_attr(probe, "data-presentation-surface"),
        Some("none")
    );
}

#[test]
fn theme_scope_preset_applies_unset_axes_and_explicit_props_override_per_axis() {
    fn app() -> Element {
        let preset = PresentationPreset::default()
            .with_density(Density::Compact)
            .with_motion(MotionPolicy::Subtle)
            .with_surface(SurfaceStyle::cut_diagonal(8.0));
        rsx! {
            ThemeScope {
                id: "preset-only",
                theme: Some(paper_theme()),
                preset: Some(preset),
                span { "Preset only" }
            }
            ThemeScope {
                id: "preset-override",
                theme: Some(paper_theme()),
                preset: Some(preset),
                density: Some(Density::Standard),
                motion: Some(MotionPolicy::Reduced),
                span { "Preset with explicit overrides" }
            }
        }
    }

    let html = common::render(app);
    let only = extract_start_tag_by_id(&html, "preset-only");
    assert_eq!(extract_tag_attr(only, "data-density"), Some("compact"));
    assert_eq!(extract_tag_attr(only, "data-motion-policy"), Some("subtle"));
    assert_eq!(extract_tag_attr(only, "data-flow"), Some("glide"));
    assert!(
        extract_tag_attr(only, "style")
            .expect("missing preset style")
            .contains("--v-cut-se:8px;")
    );

    let overridden = extract_start_tag_by_id(&html, "preset-override");
    assert_eq!(
        extract_tag_attr(overridden, "data-density"),
        Some("standard")
    );
    assert_eq!(
        extract_tag_attr(overridden, "data-motion-policy"),
        Some("reduced")
    );
    assert_eq!(extract_tag_attr(overridden, "data-flow"), Some("off"));
    assert_eq!(extract_tag_attr(overridden, "data-motion"), Some("off"));
    assert!(
        extract_tag_attr(overridden, "style")
            .expect("missing override style")
            .contains("--v-cut-se:8px;")
    );
}
