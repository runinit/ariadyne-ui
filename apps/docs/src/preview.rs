//! Interactive component preview studio with variant, size, radius, theme, viewport, and code controls.

use crate::{
    code_panel::CodePanel,
    examples::{self, ComponentGuide},
    motion_panel::DocsMotionPanel,
};
use ariadyne_ui::{
    Slot,
    theme::{Density, ThemeMode, ThemeScope},
    ui::{
        AmbientBackground, AmbientBackgroundVariant, AnimatedIcon, Button, ButtonSize,
        ButtonVariant, Card, CardSize, CardVariant, ControlRadius, CopyButton, DepthBackground,
        DepthBackgroundVariant, IconSize, Label, LabelSize, PatternBackground,
        PatternBackgroundVariant, Popover, PopoverContent, PopoverTrigger, Select, SelectContent,
        SelectItem, SelectTrigger, SelectValue, Tabs, TabsContent, TabsList, TabsTrigger, Tooltip,
        TooltipContent, TooltipTrigger, icons,
    },
};
use dioxus::prelude::*;

/// Active state passed into every live component example and Rust/RSX code generator.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct PreviewConfig {
    /// Active component variant (e.g. `"default"`, `"accent"`, `"outline"`).
    pub(crate) variant: String,
    /// Active size step (e.g. `"default"`, `"sm"`, `"lg"`).
    pub(crate) size: String,
    /// Optional corner radius override (`None` keeps component default).
    pub(crate) radius: Option<ControlRadius>,
    /// Optional tone/surface axis (e.g. `card` surface, `alert` tone, `badge` treatment).
    pub(crate) tone: String,
    /// Optional primary appearance axis (e.g. `field` surface, `progress` shape, `skeleton` effect).
    pub(crate) appearance: String,
    /// Optional secondary axis (e.g. `progress` surface, `checkbox` indicator mark).
    pub(crate) secondary: String,
    /// Incremented whenever the user clicks Reset to remount stateful examples.
    pub(crate) revision: u32,
}

impl PreviewConfig {
    /// Creates the default configuration for a component's guide.
    pub(crate) fn from_guide(guide: &ComponentGuide) -> Self {
        Self {
            variant: guide
                .variants
                .first()
                .copied()
                .unwrap_or("default")
                .to_string(),
            size: guide
                .sizes
                .first()
                .copied()
                .unwrap_or("default")
                .to_string(),
            radius: None,
            tone: guide
                .extra_controls
                .iter()
                .find(|c| c.key == "tone")
                .and_then(|c| c.options.first().copied())
                .unwrap_or("default")
                .to_string(),
            appearance: guide
                .extra_controls
                .iter()
                .find(|c| c.key == "appearance")
                .and_then(|c| c.options.first().copied())
                .unwrap_or("default")
                .to_string(),
            secondary: guide
                .extra_controls
                .iter()
                .find(|c| c.key == "secondary")
                .and_then(|c| c.options.first().copied())
                .unwrap_or("default")
                .to_string(),
            revision: 0,
        }
    }

    /// Returns a clone with a different variant, useful for variant comparison galleries.
    pub(crate) fn with_variant(&self, variant: &str) -> Self {
        let mut next = self.clone();
        next.variant = variant.to_string();
        next
    }

    /// Reads an extra axis value by key (`"tone"`, `"appearance"`, `"secondary"`).
    pub(crate) fn extra(&self, key: &str) -> &str {
        match key {
            "tone" => &self.tone,
            "appearance" => &self.appearance,
            "secondary" => &self.secondary,
            _ => "default",
        }
    }

    fn set_extra(&mut self, key: &str, value: String) {
        match key {
            "tone" => self.tone = value,
            "appearance" => self.appearance = value,
            "secondary" => self.secondary = value,
            _ => {}
        }
    }
}

fn radius_from_str(value: &str) -> Option<ControlRadius> {
    match value {
        "square" => Some(ControlRadius::Square),
        "soft" => Some(ControlRadius::Soft),
        "round" => Some(ControlRadius::Round),
        "pill" => Some(ControlRadius::Pill),
        _ => None,
    }
}

fn radius_to_str(value: Option<ControlRadius>) -> &'static str {
    match value {
        None => "default",
        Some(ControlRadius::Square) => "square",
        Some(ControlRadius::Soft) => "soft",
        Some(ControlRadius::Round) => "round",
        Some(ControlRadius::Pill) => "pill",
    }
}

fn radius_css_override(value: Option<ControlRadius>) -> Option<&'static str> {
    match value {
        None => None,
        Some(ControlRadius::Square) => Some("--v-control-radius:0px"),
        Some(ControlRadius::Soft) => Some("--v-control-radius:8px"),
        Some(ControlRadius::Round) => Some("--v-control-radius:20px"),
        Some(ControlRadius::Pill) => Some("--v-control-radius:999px"),
    }
}

fn option_label(value: &str) -> String {
    let mut chars = value.replace('-', " ").chars().collect::<Vec<_>>();
    if let Some(first) = chars.first_mut() {
        *first = first.to_ascii_uppercase();
    }
    chars.into_iter().collect()
}

#[component]
fn Picker(
    label: &'static str,
    value: String,
    options: &'static [&'static str],
    on_value_change: Callback<String>,
) -> Element {
    let id = format!("studio-{}", label.to_lowercase().replace(' ', "-"));
    rsx! {
        div { class: "docs-workbench-choice",
            Label { size: LabelSize::Sm, r#for: id.clone(), "{label}" }
            Select {
                value: Some(value.clone()),
                on_value_change: move |next| {
                    if let Some(value) = next {
                        on_value_change.call(value);
                    }
                },
                SelectTrigger { id, class: "-sm", aria_label: label,
                    SelectValue { "{option_label(&value)}" }
                }
                SelectContent {
                    for &opt in options {
                        SelectItem { key: "{opt}", value: opt, "{option_label(opt)}" }
                    }
                }
            }
        }
    }
}

const BACKGROUNDS: &[&str] = &[
    "plain",
    "dots",
    "grid",
    "contours",
    "weave",
    "pebbles",
    "sunwash",
    "folds",
    "sprouts",
    "pigment",
    "pollen",
    "depth-contour",
    "orbital",
    "ambient-drift",
    "ambient-orbit",
    "ambient-contour",
];

#[component]
fn Background(value: String) -> Element {
    use PatternBackgroundVariant as Pattern;
    let variant = match value.as_str() {
        "dots" => Pattern::Dots,
        "grid" => Pattern::Grid,
        "contours" => Pattern::Contours,
        "weave" => Pattern::Weave,
        "pebbles" => Pattern::Pebbles,
        "sunwash" => Pattern::Sunwash,
        "folds" => Pattern::Folds,
        "sprouts" => Pattern::Sprouts,
        "pigment" => {
            return rsx! {
                examples::PigmentBackground {}
            };
        }
        "pollen" | "depth-contour" | "orbital" => {
            let variant = match value.as_str() {
                "pollen" => DepthBackgroundVariant::Pollen,
                "orbital" => DepthBackgroundVariant::Orbital,
                _ => DepthBackgroundVariant::Contour,
            };
            return rsx! {
                DepthBackground {
                    variant,
                    density: 0.6,
                    intensity: 0.45,
                    seed: "preview",
                }
            };
        }
        "ambient-drift" | "ambient-orbit" | "ambient-contour" => {
            let variant = match value.as_str() {
                "ambient-drift" => AmbientBackgroundVariant::Drift,
                "ambient-orbit" => AmbientBackgroundVariant::Orbit,
                _ => AmbientBackgroundVariant::Contour,
            };
            return rsx! {
                AmbientBackground { variant }
            };
        }
        _ => return rsx! {},
    };
    rsx! {
        PatternBackground { variant, opacity: 0.12 }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct StageMode(pub Signal<String>);

/// Shared preview density state consumed by the preview stage and embedded frames.
#[derive(Clone, Copy)]
pub(crate) struct StageDensity(pub Signal<Density>);

/// Tracks whether the eager primary preview iframe has finished loading.
#[derive(Clone, Copy)]
pub(crate) struct PrimaryEmbedReady(pub Signal<bool>);

#[component]
pub(crate) fn ComponentPreview(name: String, guide: &'static ComponentGuide) -> Element {
    let mut config = use_signal(|| PreviewConfig::from_guide(guide));
    let mut tab = use_signal(|| "preview".to_string());
    let mut viewport = use_signal(|| "full".to_string());
    let mut theme = use_signal(|| "auto".to_string());
    let mut density = use_signal(|| Density::Standard);
    use_context_provider(|| StageMode(theme));
    use_context_provider(|| StageDensity(density));
    let mut primary_ready = use_signal(|| examples::is_inline(&name));
    use_context_provider(|| PrimaryEmbedReady(primary_ready));
    let default_bg =
        if name.ends_with("-background") || name == "pigment-field" || name == "contour-field" {
            "plain"
        } else {
            "dots"
        };
    let mut background = use_signal(|| default_bg.to_string());
    let mut bg_open = use_signal(|| false);
    let mut last_name = use_hook(|| CopyValue::new(name.clone()));
    let inline = examples::is_inline(&name);
    // Reset before deriving the new specimen, including when Back restores a route.
    if *last_name.read() != name {
        last_name.set(name.clone());
        config.set(PreviewConfig::from_guide(guide));
        tab.set("preview".into());
        viewport.set("full".into());
        theme.set("auto".into());
        density.set(Density::Standard);
        primary_ready.set(inline);
        background.set(default_bg.into());
        bg_open.set(false);
    }
    let snapshot = config();
    let viewport_key = if inline {
        format!("{name}:{}", snapshot.revision)
    } else {
        "embedded".to_string()
    };
    let code = examples::example_code(&name, &snapshot);
    let mode = theme();
    let stage_mode_override = use_memo(move || ThemeMode::parse(&theme()));
    let stage_density_override = use_memo(move || Some(density()));
    let copy = code.clone();
    let has_controls = guide.variants.len() > 1
        || guide.sizes.len() > 1
        || !guide.extra_controls.is_empty()
        || guide.configurable_radius;
    let next_theme_label = match mode.as_str() {
        "light" => "Light",
        "dark" => "Dark",
        _ => "Auto",
    };
    let density_label = match density() {
        Density::Standard => "Standard",
        Density::Compact => "Compact",
    };
    let vp = viewport();
    let vp_label = match vp.as_str() {
        "tablet" => "768px",
        "mobile" => "390px",
        _ => "Full",
    };
    let bg_label = option_label(&background());
    let bg_aria = format!("Stage background: {bg_label}");
    // Key transient toolbar UI separately so open overlays leave with the route.
    rsx! {
        Card { variant: CardVariant::Panel, class: "docs-preview",
            Tabs { value: tab, on_value_change: move |v| tab.set(v),
                for (route, bg_aria, copy) in [(&name, bg_aria, copy)] {
                    div { key: "{route}", class: "docs-preview-toolbar",
                        TabsList { aria_label: "Preview mode",
                            TabsTrigger { value: "preview", "Preview" }
                            TabsTrigger { value: "code", "Rust RSX" }
                        }
                        div { class: "docs-preview-tools",
                            Tooltip {
                                TooltipTrigger {
                                    r#as: move |slot: Slot| rsx! {
                                        Button {
                                            size: ButtonSize::Sm,
                                            variant: ButtonVariant::Ghost,
                                            class: "docs-tool-btn",
                                            aria_label: "Preview viewport: {vp_label}",
                                            attributes: slot.attributes,
                                            {slot.children}
                                        }
                                    },
                                    onclick: move |_| {
                                        let next = match viewport.peek().as_str() {
                                            "full" => "tablet",
                                            "tablet" => "mobile",
                                            _ => "full",
                                        };
                                        viewport.set(next.to_string());
                                    },
                                    AnimatedIcon {
                                        icon: if vp == "mobile" { icons::SMARTPHONE } else { icons::MONITOR },
                                        size: IconSize::Sm,
                                    }
                                    "{vp_label}"
                                }
                                TooltipContent { "Cycle viewport width (Full / 768px / 390px)" }
                            }
                            Tooltip {
                                TooltipTrigger {
                                    r#as: move |slot: Slot| rsx! {
                                        Button {
                                            size: ButtonSize::Sm,
                                            variant: ButtonVariant::Ghost,
                                            class: "docs-tool-btn",
                                            aria_label: "Preview theme: {next_theme_label}",
                                            attributes: slot.attributes,
                                            {slot.children}
                                        }
                                    },
                                    onclick: move |_| {
                                        let next = match theme.peek().as_str() {
                                            "auto" => "dark",
                                            "dark" => "light",
                                            _ => "auto",
                                        };
                                        theme.set(next.to_string());
                                    },
                                    AnimatedIcon {
                                        icon: if mode == "dark" { icons::MOON } else { icons::SUN },
                                        size: IconSize::Sm,
                                    }
                                    "{next_theme_label}"
                                }
                                TooltipContent { "Cycle preview theme (Auto / Dark / Light)" }
                            }
                            Tooltip {
                                TooltipTrigger {
                                    r#as: move |slot: Slot| rsx! {
                                        Button {
                                            size: ButtonSize::Sm,
                                            variant: ButtonVariant::Ghost,
                                            class: "docs-tool-btn",
                                            "data-testid": "preview-density-toggle",
                                            aria_label: "Preview density: {density_label}",
                                            attributes: slot.attributes,
                                            {slot.children}
                                        }
                                    },
                                    onclick: move |_| {
                                        let next = match *density.peek() {
                                            Density::Compact => Density::Standard,
                                            _ => Density::Compact,
                                        };
                                        density.set(next);
                                    },
                                    AnimatedIcon {
                                        icon: icons::LAYOUT_LIST,
                                        size: IconSize::Sm,
                                    }
                                    "{density_label}"
                                }
                                TooltipContent { "Cycle preview density (Standard / Compact)" }
                            }
                            Popover { open: bg_open, on_open_change: move |v| bg_open.set(v),
                                PopoverTrigger {
                                    r#as: move |slot: Slot| rsx! {
                                        Button {
                                            size: ButtonSize::Sm,
                                            variant: ButtonVariant::Ghost,
                                            class: "docs-tool-btn",
                                            aria_label: bg_aria.clone(),
                                            attributes: slot.attributes,
                                            {slot.children}
                                        }
                                    },
                                    AnimatedIcon { icon: icons::SPARKLES, size: IconSize::Sm }
                                    "{bg_label}"
                                }
                                PopoverContent { class: "docs-bg-popover",
                                    div { class: "docs-bg-picker-grid",
                                        for &opt in BACKGROUNDS {
                                            Button {
                                                key: "{opt}",
                                                size: ButtonSize::Sm,
                                                variant: if background() == opt { ButtonVariant::Accent } else { ButtonVariant::Ghost },
                                                onclick: move |_| {
                                                    background.set(opt.to_string());
                                                    bg_open.set(false);
                                                },
                                                "{option_label(opt)}"
                                            }
                                        }
                                    }
                                }
                            }
                            DocsMotionPanel { icon_only: true }
                            Tooltip {
                                TooltipTrigger {
                                    r#as: move |slot: Slot| rsx! {
                                        Button {
                                            size: ButtonSize::Sm,
                                            variant: ButtonVariant::Ghost,
                                            class: "docs-tool-btn",
                                            aria_label: "Reset example",
                                            attributes: slot.attributes,
                                            {slot.children}
                                        }
                                    },
                                    onclick: move |_| {
                                        let revision = config.peek().revision.wrapping_add(1);
                                        config
                                            .set(PreviewConfig {
                                                revision,
                                                ..PreviewConfig::from_guide(guide)
                                            });
                                        theme.set("auto".into());
                                        density.set(Density::Standard);
                                        viewport.set("full".into());
                                        background.set(default_bg.into());
                                    },
                                    AnimatedIcon {
                                        icon: icons::REFRESH_CW,
                                        size: IconSize::Sm,
                                    }
                                    "Reset"
                                }
                                TooltipContent { "Restore example defaults" }
                            }
                            Tooltip {
                                TooltipTrigger {
                                    r#as: move |slot: Slot| rsx! {
                                        CopyButton {
                                            code: copy.clone(),
                                            aria_label: "Copy Rust code",
                                            attributes: slot.attributes,
                                            {slot.children}
                                        }
                                    },
                                    "Copy"
                                }
                                TooltipContent { "Copy Rust example" }
                            }
                        }
                    }
                }
                TabsContent { value: "preview",
                    if has_controls {
                        for route in [&name] {
                            div { key: "{route}", class: "docs-workbench-controls",
                                if guide.variants.len() > 1 {
                                    Picker {
                                        label: "Variant",
                                        options: guide.variants,
                                        value: snapshot.variant.clone(),
                                        on_value_change: move |v| config.write().variant = v,
                                    }
                                }
                                if guide.sizes.len() > 1 {
                                    Picker {
                                        label: "Size",
                                        options: guide.sizes,
                                        value: snapshot.size.clone(),
                                        on_value_change: move |v| config.write().size = v,
                                    }
                                }
                                for axis in guide.extra_controls {
                                    Picker {
                                        key: "{axis.key}",
                                        label: axis.label,
                                        options: axis.options,
                                        value: snapshot.extra(axis.key).to_owned(),
                                        on_value_change: move |v| config.write().set_extra(axis.key, v),
                                    }
                                }
                                if guide.configurable_radius {
                                    Picker {
                                        label: "Corners",
                                        options: &["default", "square", "soft", "round", "pill"][..],
                                        value: radius_to_str(snapshot.radius).to_owned(),
                                        on_value_change: move |v: String| config.write().radius = radius_from_str(&v),
                                    }
                                }
                            }
                        }
                    }
                    ThemeScope {
                        class: "docs-preview-stage",
                        mode: stage_mode_override,
                        density: stage_density_override,
                        div {
                            class: "docs-stage-bg",
                            aria_hidden: "true",
                            inert: true,
                            Background { value: background() }
                        }
                        for key in [&viewport_key] {
                            div {
                                key: "{key}",
                                class: "docs-preview-viewport",
                                "data-viewport": viewport(),
                                style: radius_css_override(snapshot.radius),
                                div {
                                    class: "docs-specimen",
                                    "data-example": "{name}",
                                    "data-variant": "{snapshot.variant}",
                                    "data-size": "{snapshot.size}",
                                    {examples::render_example(&name, &snapshot, false)}
                                }
                            }
                        }
                    }
                }
                TabsContent { value: "code", class: "docs-preview-code",
                    CodePanel { key: "{name}", label: format!("examples/{name}.rs"), code }
                }
            }
        }
        // All variants comparison gallery
        if guide.variants.len() > 1 && tab() == "preview" {
            section { class: "docs-specimen-section", aria_label: "Variants",
                h3 { "Variants" }
                div {
                    class: "docs-specimen-gallery",
                    "data-example": "{name}",
                    style: radius_css_override(snapshot.radius),
                    for &variant in guide.variants {
                        Card {
                            key: "{name}:{variant}",
                            variant: CardVariant::Default,
                            size: CardSize::Sm,
                            class: "docs-specimen-card",
                            span { class: "docs-specimen-caption", "{option_label(variant)}" }
                            div {
                                class: "docs-specimen",
                                "data-example": "{name}",
                                "data-variant": "{variant}",
                                "data-size": "{snapshot.size}",
                                "data-compact": "true",
                                {examples::render_example(&name, &snapshot.with_variant(variant), true)}
                            }
                        }
                    }
                }
            }
        }
    }
}
