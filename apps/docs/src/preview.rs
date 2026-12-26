//! Interactive component preview studio with variant, size, radius, theme, viewport, and code controls.

use crate::{
    code_panel::{CodePanel, copy_text},
    examples::{self, ComponentGuide},
    motion_panel::DocsMotionPanel,
};
use ariadyne_ui::ui::{
    AnimatedIcon, Button, ButtonGroup, ButtonGroupItem, ButtonSize, ButtonVariant, Card, CardSize,
    CardVariant, ControlRadius, IconSize, Label, LabelSize, NativeSelect, NativeSelectOption,
    icons,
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum StudioTab {
    Preview,
    Code,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PreviewViewport {
    Full,
    Tablet,
    Mobile,
}

impl PreviewViewport {
    fn as_str(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Tablet => "tablet",
            Self::Mobile => "mobile",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ScopedTheme {
    Auto,
    Light,
    Dark,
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

/// Interactive preview studio rendered at the top of every live component documentation page.
#[component]
pub(crate) fn ComponentPreview(
    /// Component slug (e.g. `"button"`).
    name: String,
    /// Guide metadata defining workbench control axes.
    guide: &'static ComponentGuide,
) -> Element {
    let mut config = use_signal(|| PreviewConfig::from_guide(guide));
    let mut tab = use_signal(|| StudioTab::Preview);
    let mut viewport = use_signal(|| PreviewViewport::Full);
    let mut scoped_theme = use_signal(|| ScopedTheme::Auto);
    let mut copied = use_signal(|| false);

    let snapshot = config.read().clone();
    let code = examples::example_code(&name, &snapshot);
    let code_for_copy = code.clone();

    let has_controls = guide.variants.len() > 1
        || guide.sizes.len() > 1
        || guide.configurable_radius
        || !guide.extra_controls.is_empty();

    let stage_mode = match scoped_theme() {
        ScopedTheme::Auto => None,
        ScopedTheme::Light => Some("light"),
        ScopedTheme::Dark => Some("dark"),
    };

    let tab_key = match tab() {
        StudioTab::Preview => "preview".to_string(),
        StudioTab::Code => "code".to_string(),
    };
    let variant_id = format!("preview-{name}-variant");
    let size_id = format!("preview-{name}-size");
    let radius_id = format!("preview-{name}-radius");

    rsx! {
        Card { variant: CardVariant::Panel, class: "docs-preview",
            // Toolbar
            div { class: "docs-preview-toolbar",
                ButtonGroup {
                    class: "docs-preview-tabs",
                    role: "tablist",
                    aria_label: "Preview mode",
                    value: Some(tab_key),
                    on_value_change: move |next: String| {
                        tab.set(if next == "code" { StudioTab::Code } else { StudioTab::Preview });
                    },
                    ButtonGroupItem {
                        value: "preview",
                        role: "tab",
                        aria_selected: if tab() == StudioTab::Preview { "true" } else { "false" },
                        AnimatedIcon { icon: icons::EYE, size: IconSize::Sm }
                        "Preview"
                    }
                    ButtonGroupItem {
                        value: "code",
                        role: "tab",
                        aria_selected: if tab() == StudioTab::Code { "true" } else { "false" },
                        AnimatedIcon { icon: icons::CODE, size: IconSize::Sm }
                        "Rust RSX"
                    }
                }
                div { class: "docs-preview-tools",
                    if tab() == StudioTab::Preview {
                        ButtonGroup {
                            aria_label: "Preview viewport",
                            value: Some(viewport().as_str().to_string()),
                            on_value_change: move |next: String| {
                                let next_vp = match next.as_str() {
                                    "tablet" => PreviewViewport::Tablet,
                                    "mobile" => PreviewViewport::Mobile,
                                    _ => PreviewViewport::Full,
                                };
                                viewport.set(next_vp);
                            },
                            ButtonGroupItem {
                                value: "full",
                                aria_label: "Full width viewport",
                                AnimatedIcon { icon: icons::MONITOR, size: IconSize::Sm }
                            }
                            ButtonGroupItem {
                                value: "tablet",
                                aria_label: "Tablet 768px viewport",
                                AnimatedIcon { icon: icons::TABLET, size: IconSize::Sm }
                            }
                            ButtonGroupItem {
                                value: "mobile",
                                aria_label: "Mobile 390px viewport",
                                AnimatedIcon { icon: icons::SMARTPHONE, size: IconSize::Sm }
                            }
                        }
                        Button {
                            size: ButtonSize::Sm,
                            variant: if scoped_theme() != ScopedTheme::Auto { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                            aria_label: "Cycle preview theme",
                            onclick: move |_| {
                                let next = match scoped_theme() {
                                    ScopedTheme::Auto => ScopedTheme::Dark,
                                    ScopedTheme::Dark => ScopedTheme::Light,
                                    ScopedTheme::Light => ScopedTheme::Auto,
                                };
                                scoped_theme.set(next);
                            },
                            match scoped_theme() {
                                ScopedTheme::Auto => rsx! { "Theme: Auto" },
                                ScopedTheme::Light => rsx! { AnimatedIcon { icon: icons::SUN, size: IconSize::Sm } "Light" },
                                ScopedTheme::Dark => rsx! { AnimatedIcon { icon: icons::MOON, size: IconSize::Sm } "Dark" },
                            }
                        }
                    }
                    DocsMotionPanel { icon_only: true }
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Ghost,
                        aria_label: "Reset example",
                        onclick: move |_| {
                            let mut current = config.write();
                            current.revision = current.revision.wrapping_add(1);
                        },
                        AnimatedIcon { icon: icons::REFRESH_CW, size: IconSize::Sm }
                        "Reset"
                    }
                    Button {
                        size: ButtonSize::Sm,
                        variant: ButtonVariant::Secondary,
                        aria_label: if copied() { "Copied Rust code" } else { "Copy Rust code" },
                        onclick: move |_| {
                            copy_text(&code_for_copy);
                            copied.set(true);
                        },
                        if copied() {
                            AnimatedIcon { icon: icons::CHECK, size: IconSize::Sm }
                            "Copied"
                        } else {
                            AnimatedIcon { icon: icons::COPY, size: IconSize::Sm }
                            "Copy"
                        }
                    }
                }
            }

            // Workbench controls strip
            if has_controls && tab() == StudioTab::Preview {
                div { class: "docs-workbench-controls",
                    if guide.variants.len() > 1 {
                        div { class: "docs-workbench-choice",
                            Label { size: LabelSize::Sm, r#for: "{variant_id}", "Variant" }
                            NativeSelect {
                                id: "{variant_id}",
                                value: snapshot.variant.clone(),
                                aria_label: "Example variant",
                                onchange: move |e: FormEvent| {
                                    config.write().variant = e.value();
                                    copied.set(false);
                                },
                                for &v in guide.variants {
                                    NativeSelectOption { key: "{v}", value: "{v}", "{option_label(v)}" }
                                }
                            }
                        }
                    }
                    if guide.sizes.len() > 1 {
                        div { class: "docs-workbench-choice",
                            Label { size: LabelSize::Sm, r#for: "{size_id}", "Size" }
                            NativeSelect {
                                id: "{size_id}",
                                value: snapshot.size.clone(),
                                aria_label: "Example size",
                                onchange: move |e: FormEvent| {
                                    config.write().size = e.value();
                                    copied.set(false);
                                },
                                for &s in guide.sizes {
                                    NativeSelectOption { key: "{s}", value: "{s}", "{option_label(s)}" }
                                }
                            }
                        }
                    }
                    for axis in guide.extra_controls {
                        {
                            let axis_id = format!("preview-{name}-{}", axis.key);
                            rsx! {
                                div { key: "{axis.key}", class: "docs-workbench-choice",
                                    Label { size: LabelSize::Sm, r#for: "{axis_id}", "{axis.label}" }
                                    NativeSelect {
                                        id: "{axis_id}",
                                        value: snapshot.extra(axis.key).to_string(),
                                        aria_label: "{axis.label}",
                                        onchange: move |e: FormEvent| {
                                            config.write().set_extra(axis.key, e.value());
                                            copied.set(false);
                                        },
                                        for &opt in axis.options {
                                            NativeSelectOption { key: "{opt}", value: "{opt}", "{option_label(opt)}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if guide.configurable_radius {
                        div { class: "docs-workbench-choice",
                            Label { size: LabelSize::Sm, r#for: "{radius_id}", "Corners" }
                            NativeSelect {
                                id: "{radius_id}",
                                value: radius_to_str(snapshot.radius).to_string(),
                                aria_label: "Example corner radius",
                                onchange: move |e: FormEvent| {
                                    config.write().radius = radius_from_str(&e.value());
                                    copied.set(false);
                                },
                                NativeSelectOption { value: "default", "Default" }
                                NativeSelectOption { value: "square", "Square" }
                                NativeSelectOption { value: "soft", "Soft" }
                                NativeSelectOption { value: "round", "Round" }
                                NativeSelectOption { value: "pill", "Pill" }
                            }
                        }
                    }
                }
            }

            // Stage or Code tab
            if tab() == StudioTab::Preview {
                div {
                    class: "docs-preview-stage",
                    "data-mode": stage_mode,
                    div {
                        key: "{name}:{snapshot.revision}",
                        class: "docs-preview-viewport",
                        "data-viewport": viewport().as_str(),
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
            } else {
                div { class: "docs-preview-code",
                    CodePanel {
                        label: format!("examples/{name}.rs"),
                        code,
                    }
                }
            }
        }

        // All variants comparison gallery
        if guide.variants.len() > 1 && tab() == StudioTab::Preview {
            section { class: "docs-specimen-section", aria_label: "Variants",
                h3 { "Variants" }
                div {
                    class: "docs-specimen-gallery",
                    style: radius_css_override(snapshot.radius),
                    for &variant in guide.variants {
                        Card {
                            key: "{variant}",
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
