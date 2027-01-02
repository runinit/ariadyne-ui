//! Theme palette and contrast preferences with a reusable controls panel and header menu.
//!
//! Exports [`AppearanceControls`], [`AppearanceMenu`], and [`AppearanceProvider`].
//!
//! Powered directly by [`crate::theme`] data-driven [`ThemeSpec`] / [`ThemePreferences`] types,
//! supporting the six built-in Cojeev palettes, Rosé Pine (Dawn / Main / Moon), and arbitrary
//! caller-supplied custom themes.

use super::{
    Align, AnimatedIcon, Button, ButtonSize, ButtonVariant, ItemAdornmentValue, Label, Popover,
    PopoverContent, PopoverTrigger, ScrollAreaList, Select, SelectContent, SelectItem,
    SelectTrigger, SelectValue, Shape, ShapeName, Slider, SliderRange, SliderThumbLabel, Tooltip,
    TooltipContent, TooltipProvider, TooltipTrigger, icons,
};
use crate::attributes::attributes;
use crate::{
    attributes::{Slot, merge},
    motion::{geometry::js_round, theme_transition::ThemeMode},
    surface::SurfaceStyle,
    theme::{
        Density, MotionPolicy, PresentationPreset, ResolvedPresentation, ThemeContext,
        ThemePreferences, ThemeScopePresentation, ThemeSpec, ThemeStorage, builtin_themes,
        fallback_resolved, find_theme, load_browser_preferences, resolve_effective,
        save_browser_preferences, use_theme,
    },
};
use dioxus::prelude::*;

const SWATCH_SHAPES: [ShapeName; 4] = [
    ShapeName::PebbleSoft,
    ShapeName::CloverSoft,
    ShapeName::ScallopedSquare,
    ShapeName::Petal7,
];

#[cfg(target_arch = "wasm32")]
mod browser {
    use crate::{
        motion::{
            browser::dom::{self, ElementExt, Listener, StyleExt, ThemeObserver},
            theme_transition::ThemeMode,
        },
        theme::{LEGACY_APPEARANCE_STORAGE_KEY, MotionPolicy, THEME_STORAGE_KEY},
    };
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
    };
    use web_sys::{Event, StorageEvent};

    pub(super) const SETTINGS_EVENT: &str = "ariadyne:theme-settings";

    pub(super) fn read_document_mode() -> ThemeMode {
        dom::root()
            .and_then(|root| root.get_attribute("data-mode"))
            .and_then(|mode| ThemeMode::parse(&mode))
            .unwrap_or(ThemeMode::Light)
    }

    pub(super) fn dispatch_settings_event() {
        if let (Some(window), Ok(event)) = (dom::window(), Event::new(SETTINGS_EVENT)) {
            let _ = window.dispatch_event(&event);
        }
    }

    pub(super) fn dispatch_palette_events() {
        if let Some(window) = dom::window() {
            for name in ["v-palette", "cojeev:appearancechange"] {
                if let Ok(event) = Event::new(name) {
                    let _ = window.dispatch_event(&event);
                }
            }
        }
    }

    pub(super) fn subscribe_mode(
        on_mode: impl FnMut(ThemeMode) + 'static,
    ) -> Option<ThemeObserver> {
        let root = dom::root()?;
        let last = Cell::new(read_document_mode());
        let on_mode = std::cell::RefCell::new(on_mode);
        let obs_root = root.clone();
        Some(ThemeObserver::new(root.as_ref(), move || {
            let next = obs_root
                .get_attribute("data-mode")
                .and_then(|mode| ThemeMode::parse(&mode))
                .unwrap_or(ThemeMode::Light);
            if next != last.get() {
                last.set(next);
                if let Ok(mut cb) = on_mode.try_borrow_mut() {
                    cb(next);
                }
            }
        }))
    }

    pub(super) fn subscribe_storage(
        storage_key: String,
        on_change: impl FnMut() + 'static,
    ) -> Vec<Listener> {
        let Some(window) = dom::window() else {
            return Vec::new();
        };
        let cb = Rc::new(RefCell::new(on_change));
        let settings_cb = Rc::clone(&cb);
        let settings_listener = dom::listen::<Event>(&window, SETTINGS_EVENT, move |_| {
            settings_cb.borrow_mut()();
        });
        let storage_cb = Rc::clone(&cb);
        let storage_listener = dom::listen::<StorageEvent>(&window, "storage", move |event| {
            let key = event.key();
            if key.is_none()
                || key.as_deref() == Some(storage_key.as_str())
                || key.as_deref() == Some(THEME_STORAGE_KEY)
                || key.as_deref() == Some(LEGACY_APPEARANCE_STORAGE_KEY)
            {
                storage_cb.borrow_mut()();
            }
        });
        vec![settings_listener, storage_listener]
    }

    type SavedAttrs = Vec<(&'static str, Option<String>)>;

    fn restore_attr(root: &web_sys::HtmlElement, name: &str, value: Option<&str>) {
        if let Some(value) = value {
            root.attr(name, value);
        } else {
            let _ = root.remove_attribute(name);
        }
    }

    pub(super) struct RootStyleGuard {
        previous: Rc<RefCell<Vec<(&'static str, String)>>>,
        previous_attrs: Rc<RefCell<SavedAttrs>>,
    }

    impl RootStyleGuard {
        pub(super) fn new() -> Self {
            Self {
                previous: Rc::new(RefCell::new(Vec::new())),
                previous_attrs: Rc::new(RefCell::new(Vec::new())),
            }
        }

        pub(super) fn apply(
            &self,
            theme_id: &str,
            variant_id: &str,
            contrast: f64,
            vars: &[(&'static str, String)],
            density: Option<&str>,
            motion: Option<MotionPolicy>,
        ) {
            let Some(root) = dom::root() else {
                return;
            };
            let mut prev = self.previous.borrow_mut();
            for (name, value) in vars {
                if !prev.iter().any(|(existing, _)| *existing == *name) {
                    prev.push((*name, root.inline(name)));
                }
                root.style_to(name, value);
            }
            drop(prev);
            let mut attrs = self.previous_attrs.borrow_mut();
            for (name, value) in [
                ("data-density", density),
                ("data-motion-policy", motion.map(MotionPolicy::as_str)),
                ("data-flow", motion.and_then(MotionPolicy::data_flow_attr)),
                (
                    "data-motion",
                    motion.and_then(MotionPolicy::data_motion_attr),
                ),
            ] {
                let saved = attrs.iter().position(|(existing, _)| *existing == name);
                if let Some(value) = value {
                    if saved.is_none() {
                        attrs.push((name, root.get_attribute(name)));
                    }
                    root.attr(name, value);
                } else if let Some(index) = saved {
                    restore_attr(&root, name, attrs.swap_remove(index).1.as_deref());
                }
            }
            drop(attrs);
            let _ = root.set_attribute("data-palette", theme_id);
            let _ = root.set_attribute("data-variant", variant_id);
            let _ = root.set_attribute("data-contrast", &contrast.to_string());
            dispatch_palette_events();
        }
    }

    impl Drop for RootStyleGuard {
        fn drop(&mut self) {
            if let Some(root) = dom::root() {
                for (name, value) in self.previous.borrow().iter() {
                    root.style_to(name, value);
                }
                for (name, value) in self.previous_attrs.borrow().iter() {
                    restore_attr(&root, name, value.as_deref());
                }
                let _ = root.remove_attribute("data-palette");
                let _ = root.remove_attribute("data-variant");
                let _ = root.remove_attribute("data-contrast");
            }
            dispatch_palette_events();
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod browser {
    use crate::motion::theme_transition::ThemeMode;

    pub(super) fn read_document_mode() -> ThemeMode {
        ThemeMode::Light
    }

    pub(super) fn dispatch_settings_event() {}

    pub(super) struct RootStyleGuard;

    impl RootStyleGuard {
        pub(super) fn new() -> Self {
            Self
        }

        pub(super) fn apply(
            &self,
            _theme_id: &str,
            _variant_id: &str,
            _contrast: f64,
            _vars: &[(&'static str, String)],
            _density: Option<&str>,
            _motion: Option<super::MotionPolicy>,
        ) {
        }
    }
}

/// Applies resolved theme tokens to `document.documentElement` and provides the root
/// [`ThemeContext`] without adding an extra DOM wrapper element.
#[component]
pub fn AppearanceProvider(
    /// Optional custom or replacement themes appended to [`builtin_themes`].
    #[props(default)]
    themes: ReadSignal<Vec<ThemeSpec>>,
    /// Persistence backend policy (defaults to [`ThemeStorage::BrowserLocal`]).
    #[props(default)]
    storage: ThemeStorage,
    /// Optional initial preferences before storage hydration runs.
    #[props(default)]
    initial: Option<ThemePreferences>,
    /// Optional controlled preferences overriding local and stored preferences.
    #[props(default)]
    preferences: ReadSignal<Option<ThemePreferences>>,
    /// Optional controlled light/dark mode override.
    #[props(default)]
    mode: ReadSignal<Option<ThemeMode>>,
    /// Optional presentation axes overriding preferences, below individual props.
    #[props(default)]
    preset: ReadSignal<Option<PresentationPreset>>,
    /// Optional layout density override.
    #[props(default)]
    density: ReadSignal<Option<Density>>,
    /// Optional motion policy override.
    #[props(default)]
    motion: ReadSignal<Option<MotionPolicy>>,
    /// Optional control surface geometry override.
    #[props(default)]
    surface: ReadSignal<Option<SurfaceStyle>>,
    children: Element,
) -> Element {
    let has_initial = initial.is_some();
    let mut local_prefs = use_signal(move || initial.clone().unwrap_or_default());
    let mut doc_mode = use_signal(browser::read_document_mode);
    let root_guard = use_hook(|| CopyValue::new(browser::RootStyleGuard::new()));

    // Keep storage key owned for post-mount hydration and cross-tab listeners.
    let storage_for_load = storage.clone();
    let mut loaded_once = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        if *loaded_once.peek() {
            return;
        }
        loaded_once.set(true);
        if !has_initial
            && preferences.peek().is_none()
            && let Some(loaded) = load_browser_preferences(&storage_for_load)
        {
            local_prefs.set(loaded);
        }
    });

    #[cfg(target_arch = "wasm32")]
    {
        let _mode_observer = use_hook(move || {
            CopyValue::new(browser::subscribe_mode(move |next| {
                if doc_mode.try_read().is_ok_and(|cur| *cur != next) {
                    let _ = doc_mode.try_write().map(|mut cur| *cur = next);
                }
            }))
        });
        let storage_for_sub = storage.clone();
        let storage_key = match &storage {
            ThemeStorage::CustomKey(k) => k.clone(),
            _ => crate::theme::THEME_STORAGE_KEY.to_string(),
        };
        let _storage_listeners = use_hook(move || {
            if matches!(storage_for_sub, ThemeStorage::None) {
                return CopyValue::new(Vec::new());
            }
            CopyValue::new(browser::subscribe_storage(storage_key, move || {
                if preferences.peek().is_some() {
                    return;
                }
                if let Some(next) = load_browser_preferences(&storage_for_sub)
                    && local_prefs.try_read().is_ok_and(|cur| *cur != next)
                {
                    let _ = local_prefs.try_write().map(|mut cur| *cur = next);
                }
            }))
        });
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = &mut doc_mode;

    let effective_themes = use_memo(move || {
        let mut list = builtin_themes();
        for custom in themes() {
            if let Some(existing) = list.iter_mut().find(|item| item.id == custom.id) {
                *existing = custom;
            } else {
                list.push(custom);
            }
        }
        list
    });

    let effective_prefs = use_memo(move || preferences().unwrap_or_else(&*local_prefs));
    let effective_mode = use_memo(move || {
        mode()
            .or_else(|| preferences().and_then(|p| p.mode))
            .unwrap_or_else(&*doc_mode)
    });
    let axes = use_memo(move || {
        ResolvedPresentation::resolve_presentation_axes(
            density(),
            motion(),
            *surface.read(),
            preset(),
            Some(&effective_prefs()),
            None,
        )
    });
    let effective_density = use_memo(move || axes().density);
    let effective_motion = use_memo(move || axes().motion);
    let effective_surface = use_memo(move || axes().surface);

    let resolution = use_memo(move || {
        let available = effective_themes();
        let prefs = effective_prefs();
        let active_mode = effective_mode();
        resolve_effective(None, None, &available, &prefs, active_mode, None)
    });

    let active_theme_id = use_memo(move || resolution().0);
    let resolved = use_memo(move || {
        let (_, result) = resolution();
        result.unwrap_or_else(|_| fallback_resolved(effective_mode(), effective_prefs().contrast))
    });

    // Apply tokens to `<html>` synchronously on mode/preference updates (before View Transitions capture).
    use_effect(move || {
        let current = resolved();
        let theme_id = active_theme_id();
        let current_density = effective_density();
        let current_motion = effective_motion();
        let current_preset = preset().unwrap_or_default();
        let density_attr = (density().is_some()
            || current_preset.density.is_some()
            || current_density != Density::Standard)
            .then(|| current_density.as_str());
        let motion_attr = (motion().is_some()
            || current_preset.motion.is_some()
            || current_motion != MotionPolicy::Inherit)
            .then_some(current_motion);
        root_guard.read().apply(
            &theme_id,
            &current.variant_id,
            current.contrast,
            current.css_vars(),
            density_attr,
            motion_attr,
        );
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
        save_browser_preferences(&storage_for_save, &next);
        local_prefs.set(next);
        if !matches!(storage_for_save, ThemeStorage::None) {
            browser::dispatch_settings_event();
        }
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

    rsx! { {children} }
}

/// Interactive controls for choosing a colour theme (built-in, Rosé Pine, or custom) and tuning
/// reading contrast.
#[component]
pub fn AppearanceControls(
    /// Controlled preferences. When omitted, reads and updates the nearest [`ThemeContext`].
    #[props(default)]
    value: Option<ThemePreferences>,
    /// Called whenever the user picks a theme, adjusts contrast, or resets appearance.
    #[props(default)]
    on_value_change: Option<Callback<ThemePreferences>>,
    /// Optional explicit theme list overriding the nearest [`ThemeContext`] list.
    #[props(default)]
    themes: Option<Vec<ThemeSpec>>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
) -> Element {
    let ctx = use_theme();
    let mut standalone = use_signal(ThemePreferences::default);
    let base_id = crate::id::use_instance_id("cojeev-appearance");
    let palette_id = format!("{base_id}-palette");
    let contrast_id = format!("{base_id}-contrast");

    let available = themes
        .or_else(|| ctx.map(|c| (c.themes)()))
        .unwrap_or_else(builtin_themes);
    let active_mode = ctx.map(|c| (c.mode)()).unwrap_or(ThemeMode::Light);
    let controlled = value.is_some();
    let prefs = match value {
        Some(v) => v,
        None => ctx.map(|c| (c.preferences)()).unwrap_or_else(&*standalone),
    };
    let clamped_contrast = if prefs.contrast.is_finite() {
        prefs.contrast.clamp(0.0, 100.0)
    } else {
        60.0
    };
    let active_id = prefs.theme_id();
    let active_theme = find_theme(&available, &active_id)
        .or_else(|| available.first())
        .cloned();
    let (theme_slug, theme_name, theme_desc, swatches, attribution) = match &active_theme {
        Some(spec) => (
            spec.id.clone(),
            spec.name.clone(),
            spec.description.clone(),
            spec.swatches(active_mode).map(|c| c.to_hex()),
            spec.attribution.clone(),
        ),
        None => (
            "paper".to_string(),
            "Paper".to_string(),
            "Warm paper, crisp ink".to_string(),
            [
                "#f0a4cc".to_string(),
                "#a8bc75".to_string(),
                "#95bae8".to_string(),
                "#f1d369".to_string(),
            ],
            None,
        ),
    };
    let contrast_pct = js_round(clamped_contrast) as i64;

    let mut update = move |next: ThemePreferences| {
        let normalized = ThemePreferences {
            contrast: if next.contrast.is_finite() {
                next.contrast.clamp(0.0, 100.0)
            } else {
                60.0
            },
            ..next
        };
        if !controlled {
            if let Some(c) = ctx {
                c.update_preferences.call(normalized.clone());
            } else {
                standalone.set(normalized.clone());
            }
        }
        if let Some(cb) = on_value_change {
            cb.call(normalized);
        }
    };

    let base = attributes!(div {
        class: "v-appearance",
        "data-slot": "appearance-controls",
    });
    let merged = merge(vec![base, attributes]);

    let select_slug = theme_slug.clone();
    let select_items = available.clone();
    let prefs_mode = prefs.mode;
    let prefs_density = prefs.density;
    let prefs_motion = prefs.motion;
    let prefs_for_slider = prefs.clone();

    rsx! {
        div { ..merged,
            div { class: "v-appearance__heading",
                strong { "Make it comfortable." }
                p { "Choose a palette. Tune how clearly text and edges stand out." }
            }
            div { class: "v-appearance__field",
                Label { r#for: "{palette_id}", "Colour palette" }
                Select {
                    value: Some(select_slug.clone()),
                    on_value_change: move |next_id: Option<String>| {
                        let Some(next_id) = next_id else { return; };
                        let mut next = ThemePreferences::for_theme(&next_id, clamped_contrast);
                        next.mode = prefs_mode;
                        next.density = prefs_density;
                        next.motion = prefs_motion;
                        update(next);
                    },
                    SelectTrigger { id: "{palette_id}",
                        SelectValue { "{theme_name}" }
                    }
                    SelectContent {
                        for spec in &select_items {
                            SelectItem {
                                key: "{spec.id}",
                                value: spec.id.clone(),
                                adornment: Some(ItemAdornmentValue::None),
                                "{spec.name}"
                            }
                        }
                    }
                }
                div { class: "v-appearance__swatches", "aria-hidden": "true",
                    for (i, color) in swatches.iter().enumerate() {
                        Shape {
                            key: "{theme_slug}-{i}",
                            name: SWATCH_SHAPES[i],
                            style: "color:{color};--c:{color}",
                        }
                    }
                }
                p { class: "v-appearance__description", "{theme_desc}" }
                if let Some(attr) = attribution.as_deref().filter(|s| s.contains("Rosé Pine")) {
                    p { class: "v-appearance__description", "{attr}" }
                }
            }
            div { class: "v-appearance__field",
                div { class: "v-appearance__label",
                    Label { id: "{contrast_id}", "Contrast" }
                    output {
                        "{contrast_pct}"
                        "%"
                    }
                }
                Slider {
                    aria_labelledby: "{contrast_id}",
                    thumb_label: SliderThumbLabel::text("Contrast"),
                    range: SliderRange::default().with_step(5.0),
                    value: vec![clamped_contrast],
                    on_value_change: move |values: Vec<f64>| {
                        let contrast = values.first().copied().unwrap_or(clamped_contrast);
                        update(ThemePreferences {
                            contrast,
                            ..prefs_for_slider.clone()
                        });
                    },
                }
                div { class: "v-appearance__ends",
                    span { "Comfortable" }
                    span { "Strong" }
                }
            }
            div { class: "v-appearance__sample",
                strong { "A little colour. A clear thought." }
                p { "Readable labels, distinct panels, and room to focus." }
                span { "Selected item" }
            }
            Button {
                variant: ButtonVariant::Secondary,
                size: ButtonSize::Sm,
                onclick: move |_| update(ThemePreferences::default()),
                AnimatedIcon { icon: icons::REFRESH_CW }
                "Reset appearance"
            }
        }
    }
}

/// Toolbar button that opens [`AppearanceControls`] inside a scrollable popover with a tooltip.
#[component]
pub fn AppearanceMenu(
    /// Renders an icon-only circular trigger button.
    #[props(default)]
    compact: bool,
    /// Collapses the text label below `640px`.
    #[props(default)]
    responsive: bool,
    /// Additional CSS classes applied to the trigger button.
    #[props(default, into)]
    class: Option<String>,
    /// Optional explicit theme list forwarded to [`AppearanceControls`].
    #[props(default)]
    themes: Option<Vec<ThemeSpec>>,
) -> Element {
    let trigger_class = match class {
        Some(extra) if !extra.is_empty() => format!("v-appearance-trigger {extra}"),
        _ => "v-appearance-trigger".to_string(),
    };
    let compact_attr = if compact { "true" } else { "false" };
    let responsive_attr = if responsive { "true" } else { "false" };

    rsx! {
        TooltipProvider {
            Popover {
                Tooltip {
                    TooltipTrigger {
                        r#as: move |tooltip_slot: Slot| {
                            let tc = trigger_class.clone();
                            rsx! {
                                PopoverTrigger {
                                    r#as: move |popover_slot: Slot| {
                                        let tc = tc.clone();
                                        let merged = merge(vec![
                                            attributes!(button {
                                                class: tc,
                                                aria_label: "Colours and contrast",
                                                title: "Colour and contrast",
                                                "data-compact": compact_attr,
                                                "data-responsive": responsive_attr,
                                                "data-morph": "both",
                                                "data-tier": "pill",
                                                "data-lobes": "3",
                                                "data-depth": ".008",
                                                "data-asym": ".05",
                                            }),
                                            popover_slot.attributes,
                                        ]);
                                        rsx! {
                                            Button {
                                                variant: ButtonVariant::Ghost,
                                                size: ButtonSize::Sm,
                                                attributes: merged,
                                                {popover_slot.children}
                                            }
                                        }
                                    },
                                    attributes: tooltip_slot.attributes,
                                    {tooltip_slot.children}
                                }
                            }
                        },
                        svg {
                            "data-slot": "appearance-palette-icon",
                            "viewBox": "0 0 24 24",
                            width: "22",
                            height: "22",
                            fill: "none",
                            "aria-hidden": "true",
                            "focusable": "false",
                            path {
                                d: "M12 3C6.8 3 3 6.7 3 11.5C3 16.7 6.7 21 11.8 21C13.4 21 14.3 20.2 14.3 19C14.3 18.1 13.5 17.6 13.5 16.7C13.5 15.7 14.3 15 15.4 15H17C19.6 15 21 13.4 21 11.2C21 6.6 17.1 3 12 3Z",
                                stroke: "currentColor",
                                "stroke-width": "1.65",
                                "stroke-linejoin": "round",
                            }
                            circle { cx: "7.2", cy: "10.5", r: "1.35", fill: "currentColor" }
                            circle { cx: "10.2", cy: "6.9", r: "1.35", fill: "currentColor" }
                            circle { cx: "15", cy: "7.3", r: "1.35", fill: "currentColor" }
                            circle { cx: "17.6", cy: "10.7", r: "1.35", fill: "currentColor" }
                        }
                        if !compact {
                            span { class: "v-appearance-trigger__label", "Colours" }
                        }
                    }
                    TooltipContent { "Colour and contrast" }
                }
                PopoverContent {
                    class: "v-appearance-popover",
                    align: Align::End,
                    aria_label: "Colours and contrast",
                    ScrollAreaList {
                        max_height: "min(620px, calc(var(--radix-popover-content-available-height, 80dvh) - 48px))",
                        AppearanceControls { themes }
                    }
                }
            }
        }
    }
}
