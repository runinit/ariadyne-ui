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
        Align, AmbientBackground, AmbientBackgroundVariant, AnimatedIcon, Button, ButtonShape,
        ButtonSize, ButtonVariant, Card, CardVariant, ControlRadius, CopyButton, DepthBackground,
        DepthBackgroundVariant, Icon, IconSize, Label, LabelSize, Meta, Padding, PatternBackground,
        PatternBackgroundVariant, Popover, PopoverContent, PopoverTrigger, Select, SelectContent,
        SelectItem, SelectTrigger, SelectValue, Tabs, TabsContent, TabsList, TabsTrigger,
        TabsVariant, Tooltip, TooltipContent, TooltipTrigger, icons,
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

    /// Returns a clone with an extra axis override, useful for appearance comparison galleries.
    pub(crate) fn with_extra(&self, key: &str, value: &str) -> Self {
        let mut next = self.clone();
        next.set_extra(key, value.to_string());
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

#[derive(Clone, Copy, PartialEq, Eq)]
struct BgChoice {
    id: &'static str,
    label: &'static str,
    description: &'static str,
    pattern: Option<PatternBackgroundVariant>,
}

const BG_PLAIN: BgChoice = BgChoice {
    id: "plain",
    label: "Plain",
    description: "No decorative background.",
    pattern: None,
};

const BG_GROUPS: &[(&str, &[BgChoice])] = &[
    (
        "Atmosphere",
        &[
            BgChoice {
                id: "pigment",
                label: "Pigment wash",
                description: "Slowly blending color with a fine pigment texture.",
                pattern: None,
            },
            BgChoice {
                id: "pollen",
                label: "Pollen",
                description: "Soft pieces floating at different depths.",
                pattern: None,
            },
            BgChoice {
                id: "depth-contour",
                label: "Depth contours",
                description: "Layered organic contours around the edges.",
                pattern: None,
            },
            BgChoice {
                id: "orbital",
                label: "Orbital",
                description: "Small orbiting shapes with perspective.",
                pattern: None,
            },
            BgChoice {
                id: "ambient-drift",
                label: "Ambient drift",
                description: "Sparse shapes drifting past the canvas edges.",
                pattern: None,
            },
            BgChoice {
                id: "ambient-orbit",
                label: "Ambient orbit",
                description: "A slow orbit of soft, colored shapes.",
                pattern: None,
            },
            BgChoice {
                id: "ambient-contour",
                label: "Ambient contours",
                description: "Broad curved bands framing the content.",
                pattern: None,
            },
        ],
    ),
    (
        "Patterns",
        &[
            BgChoice {
                id: "dots",
                label: "Dots",
                description: "A quiet field of points.",
                pattern: Some(PatternBackgroundVariant::Dots),
            },
            BgChoice {
                id: "grid",
                label: "Grid",
                description: "Light rules for gentle structure.",
                pattern: Some(PatternBackgroundVariant::Grid),
            },
            BgChoice {
                id: "contours",
                label: "Contours",
                description: "Nested organic linework.",
                pattern: Some(PatternBackgroundVariant::Contours),
            },
            BgChoice {
                id: "weave",
                label: "Weave",
                description: "Short interlaced strokes.",
                pattern: Some(PatternBackgroundVariant::Weave),
            },
            BgChoice {
                id: "pebbles",
                label: "Pebbles",
                description: "Sparse hand-drawn outlines.",
                pattern: Some(PatternBackgroundVariant::Pebbles),
            },
            BgChoice {
                id: "sunwash",
                label: "Sunwash",
                description: "A broad, soft paper wash.",
                pattern: Some(PatternBackgroundVariant::Sunwash),
            },
            BgChoice {
                id: "folds",
                label: "Folds",
                description: "Low-contrast faceted paper.",
                pattern: Some(PatternBackgroundVariant::Folds),
            },
            BgChoice {
                id: "sprouts",
                label: "Sprouts",
                description: "Paired seed leaves in open space.",
                pattern: Some(PatternBackgroundVariant::Sprouts),
            },
        ],
    ),
];

#[component]
fn BgSwatchButton(
    choice: &'static BgChoice,
    selected: bool,
    on_select: Callback<&'static str>,
) -> Element {
    rsx! {
        Button {
            shape: ButtonShape::Card,
            variant: ButtonVariant::Ghost,
            class: "v-preview-background-picker__choice",
            aria_label: choice.label,
            aria_pressed: if selected { "true" } else { "false" },
            title: choice.description,
            onclick: move |_| on_select.call(choice.id),
            span { class: "v-preview-background-picker__swatch", aria_hidden: "true",
                if choice.id == "plain" {
                    Icon { icon: icons::BAN, size: IconSize::Sm }
                } else if let Some(variant) = choice.pattern {
                    PatternBackground { variant, spacing: 12.0, opacity: 0.25 }
                } else {
                    span {
                        class: "v-preview-background-thumbnail",
                        "data-preview-thumbnail": choice.id,
                        aria_hidden: "true",
                    }
                }
            }
            span { class: "v-preview-background-picker__label",
                "{choice.label}"
                span { class: "v-preview-background-picker__check", aria_hidden: "true",
                    if selected {
                        Icon { icon: icons::CHECK, size: IconSize::Sm }
                    }
                }
            }
        }
    }
}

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
    let opacity = if variant == Pattern::Dots {
        0.26
    } else {
        0.20
    };
    rsx! {
        PatternBackground { variant, opacity }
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
    let mut ground = use_signal(|| "canvas".to_string());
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
        ground.set("canvas".into());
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
    let stage_ground = ground();
    let ground_label = match stage_ground.as_str() {
        "paper" => "Paper",
        "ink" => "Ink",
        _ => "Canvas",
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
    let preview_active = tab() == "preview";
    let hero = name == "hero-button";
    let gallery_axis: Option<(&'static str, &'static [&'static str])> =
        if !hero && guide.variants.len() > 1 {
            Some(("variant", guide.variants))
        } else {
            guide
                .extra_controls
                .iter()
                .find(|ctrl| ctrl.key == "appearance" && ctrl.options.len() > 1)
                .map(|ctrl| ("appearance", ctrl.options))
        };
    let is_compact_grid = matches!(
        name.as_str(),
        "button"
            | "hero-button"
            | "agent-state"
            | "marker"
            | "icon"
            | "animated-icon"
            | "toggle"
            | "theme-toggle"
    );
    let select_bg = use_callback(move |next: &'static str| {
        background.set(next.to_string());
        bg_open.set(false);
    });
    // Key transient toolbar UI separately so open overlays leave with the route.
    rsx! {
        Card { variant: CardVariant::Panel, class: "docs-preview",
            Tabs {
                value: tab,
                on_value_change: move |v: String| {
                    if v != "preview" {
                        bg_open.set(false);
                    }
                    tab.set(v);
                },
                variant: TabsVariant::Pills,
                for (route, bg_aria, copy) in [(&name, bg_aria, copy)] {
                    div { key: "{route}", class: "docs-preview-toolbar",
                        TabsList { aria_label: "Preview mode",
                            TabsTrigger { value: "preview",
                                AnimatedIcon { icon: icons::EYE, size: IconSize::Sm }
                                "Preview"
                            }
                            TabsTrigger { value: "code",
                                AnimatedIcon { icon: icons::CODE, size: IconSize::Sm }
                                "Rust RSX"
                            }
                        }
                        div {
                            class: "docs-preview-tools",
                            role: "group",
                            aria_label: "Example tools",
                            Popover { open: bg_open, on_open_change: move |v| bg_open.set(v),
                                PopoverTrigger {
                                    disabled: !preview_active,
                                    r#as: move |slot: Slot| rsx! {
                                        Button {
                                            size: ButtonSize::Sm,
                                            variant: ButtonVariant::Ghost,
                                            class: "docs-tool-btn",
                                            disabled: !preview_active,
                                            aria_label: bg_aria.clone(),
                                            attributes: slot.attributes,
                                            {slot.children}
                                        }
                                    },
                                    AnimatedIcon { icon: icons::PAINTBRUSH, size: IconSize::Sm }
                                    "Background"
                                }
                                PopoverContent {
                                    align: Align::End,
                                    collision_padding: Padding::all(12.0),
                                    class: "docs-bg-popover v-preview-background-picker",
                                    aria_label: "Choose preview background",
                                    div { class: "v-preview-background-picker__heading",
                                        strong { "Preview backgrounds" }
                                        span { "Change the canvas. Keep your example." }
                                    }
                                    div { class: "v-preview-background-picker__plain",
                                        BgSwatchButton {
                                            choice: &BG_PLAIN,
                                            selected: background() == BG_PLAIN.id,
                                            on_select: select_bg,
                                        }
                                    }
                                    for &(group_label, choices) in BG_GROUPS {
                                        div {
                                            key: "{group_label}",
                                            class: "v-preview-background-picker__group",
                                            role: "group",
                                            aria_label: group_label,
                                            strong { class: "v-preview-background-picker__group-label",
                                                "{group_label}"
                                            }
                                            div { class: "v-preview-background-picker__choices",
                                                for choice in choices {
                                                    BgSwatchButton {
                                                        key: "{choice.id}",
                                                        choice,
                                                        selected: background() == choice.id,
                                                        on_select: select_bg,
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            DocsMotionPanel {
                                label: "Motion settings".to_string(),
                                variant: ButtonVariant::Secondary,
                            }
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
                                        ground.set("canvas".into());
                                        density.set(Density::Standard);
                                        viewport.set("full".into());
                                        background.set(default_bg.into());
                                    },
                                    AnimatedIcon {
                                        icon: icons::REFRESH_CW,
                                        size: IconSize::Sm,
                                    }
                                    "Reset example"
                                }
                                TooltipContent { "Restore example defaults" }
                            }
                        }
                        CopyButton {
                            code: copy.clone(),
                            aria_label: "Copy code",
                            "Copy code"
                        }
                    }
                }
                TabsContent { value: "preview",
                    for route in [&name] {
                        div { key: "{route}", class: "docs-workbench-controls",
                            if has_controls {
                                div { class: "docs-workbench-choices",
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
                            div {
                                class: "docs-studio-controls",
                                role: "group",
                                aria_label: "Preview stage controls",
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
                                                "data-testid": "preview-ground-toggle",
                                                aria_label: "Stage ground: {ground_label}",
                                                attributes: slot.attributes,
                                                {slot.children}
                                            }
                                        },
                                        onclick: move |_| {
                                            let next = match ground.peek().as_str() {
                                                "canvas" => "paper",
                                                "paper" => "ink",
                                                _ => "canvas",
                                            };
                                            ground.set(next.to_string());
                                        },
                                        AnimatedIcon {
                                            icon: icons::LAYERS,
                                            size: IconSize::Sm,
                                        }
                                        "{ground_label}"
                                    }
                                    TooltipContent { "Cycle stage ground (Canvas / Paper / Ink)" }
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
                            }
                            if has_controls {
                                Meta { class: "docs-workbench-caption",
                                    "Change the example. Copy takes these settings with it."
                                }
                            }
                        }
                    }
                    ThemeScope {
                        class: "docs-preview-stage",
                        "data-ground": stage_ground,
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
                                class: "docs-preview-stack",
                                style: radius_css_override(snapshot.radius),
                                div {
                                    class: "docs-preview-viewport",
                                    "data-viewport": viewport(),
                                    div {
                                        class: "docs-specimen",
                                        "data-example": "{name}",
                                        "data-variant": "{snapshot.variant}",
                                        "data-size": "{snapshot.size}",
                                        "data-example-role": "interactive",
                                        {examples::render_example(&name, &snapshot, false)}
                                    }
                                }
                                if let Some((axis_key, options)) = gallery_axis {
                                    section {
                                        class: "docs-specimen-section",
                                        aria_label: "Variants",
                                        div { class: "docs-specimen-heading",
                                            h3 { "Variants" }
                                            Meta { "Compare each treatment. Every example is live." }
                                        }
                                        div {
                                            class: "docs-specimen-gallery",
                                            "data-example": "{name}",
                                            "data-compact": if is_compact_grid { "true" } else { "false" },
                                            for value in options.iter().copied().chain(hero.then_some("capsule")) {
                                                {
                                                    let item_cfg = if hero {
                                                        let (appearance, shape) = match value {
                                                            "capsule" => ("liquid", "capsule"),
                                                            "liquid" => ("liquid", "organic"),
                                                            _ => (value, snapshot.extra("secondary")),
                                                        };
                                                        snapshot.with_extra("appearance", appearance).with_extra("secondary", shape)
                                                    } else if axis_key == "variant" {
                                                        snapshot.with_variant(value)
                                                    } else {
                                                        snapshot.with_extra(axis_key, value)
                                                    };
                                                    let caption = if hero && value == "liquid" { "Organic".to_owned() } else { option_label(value) };
                                                    rsx! {
                                                        figure {
                                                            key: "{name}:{axis_key}:{value}",
                                                            class: "docs-specimen-card",
                                                            figcaption { class: "docs-specimen-caption",
                                                                "{caption}"
                                                            }
                                                            div {
                                                                class: "docs-specimen",
                                                                "data-example": "{name}",
                                                                "data-variant": "{item_cfg.variant}",
                                                                "data-size": "{item_cfg.size}",
                                                                "data-compact": "true",
                                                                "data-example-role": "gallery",
                                                                {examples::render_example(&name, &item_cfg, true)}
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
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
    }
}
