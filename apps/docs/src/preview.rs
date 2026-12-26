//! Interactive component preview studio with variant, size, radius, theme, viewport, and code controls.

use crate::{
    code_panel::{CodePanel, copy_text},
    examples::{self, ComponentGuide},
    motion_panel::DocsMotionPanel,
};
use cojeev_ui::ui::{
    Button, ButtonSize, ButtonVariant, ControlRadius, Icon, IconSize, NativeSelect,
    NativeSelectOption, icons,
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

    rsx! {
        div { class: "docs-preview",
            // Toolbar
            div { class: "docs-preview-toolbar",
                div { class: "docs-preview-tabs", role: "tablist", aria_label: "Preview mode",
                    Button {
                        role: "tab",
                        size: ButtonSize::Sm,
                        variant: if tab() == StudioTab::Preview { ButtonVariant::Default } else { ButtonVariant::Ghost },
                        aria_selected: if tab() == StudioTab::Preview { "true" } else { "false" },
                        onclick: move |_| tab.set(StudioTab::Preview),
                        Icon { icon: icons::EYE, size: IconSize::Sm }
                        "Preview"
                    }
                    Button {
                        role: "tab",
                        size: ButtonSize::Sm,
                        variant: if tab() == StudioTab::Code { ButtonVariant::Default } else { ButtonVariant::Ghost },
                        aria_selected: if tab() == StudioTab::Code { "true" } else { "false" },
                        onclick: move |_| tab.set(StudioTab::Code),
                        Icon { icon: icons::CODE, size: IconSize::Sm }
                        "Rust RSX"
                    }
                }
                div { class: "docs-preview-tools",
                    if tab() == StudioTab::Preview {
                        Button {
                            size: ButtonSize::Sm,
                            variant: if viewport() == PreviewViewport::Full { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                            aria_label: "Full width viewport",
                            aria_pressed: if viewport() == PreviewViewport::Full { "true" } else { "false" },
                            onclick: move |_| viewport.set(PreviewViewport::Full),
                            Icon { icon: icons::MONITOR, size: IconSize::Sm }
                        }
                        Button {
                            size: ButtonSize::Sm,
                            variant: if viewport() == PreviewViewport::Tablet { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                            aria_label: "Tablet 768px viewport",
                            aria_pressed: if viewport() == PreviewViewport::Tablet { "true" } else { "false" },
                            onclick: move |_| viewport.set(PreviewViewport::Tablet),
                            Icon { icon: icons::TABLET, size: IconSize::Sm }
                        }
                        Button {
                            size: ButtonSize::Sm,
                            variant: if viewport() == PreviewViewport::Mobile { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                            aria_label: "Mobile 390px viewport",
                            aria_pressed: if viewport() == PreviewViewport::Mobile { "true" } else { "false" },
                            onclick: move |_| viewport.set(PreviewViewport::Mobile),
                            Icon { icon: icons::SMARTPHONE, size: IconSize::Sm }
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
                                ScopedTheme::Light => rsx! { Icon { icon: icons::SUN, size: IconSize::Sm } "Light" },
                                ScopedTheme::Dark => rsx! { Icon { icon: icons::MOON, size: IconSize::Sm } "Dark" },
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
                        Icon { icon: icons::REFRESH_CW, size: IconSize::Sm }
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
                            Icon { icon: icons::CHECK, size: IconSize::Sm }
                            "Copied"
                        } else {
                            Icon { icon: icons::COPY, size: IconSize::Sm }
                            "Copy"
                        }
                    }
                }
            }

            // Workbench controls strip
            if has_controls && tab() == StudioTab::Preview {
                div { class: "docs-workbench-controls",
                    if guide.variants.len() > 1 {
                        label { class: "docs-workbench-choice",
                            span { "Variant" }
                            NativeSelect {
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
                        label { class: "docs-workbench-choice",
                            span { "Size" }
                            NativeSelect {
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
                        label { key: "{axis.key}", class: "docs-workbench-choice",
                            span { "{axis.label}" }
                            NativeSelect {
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
                    if guide.configurable_radius {
                        label { class: "docs-workbench-choice",
                            span { "Corners" }
                            NativeSelect {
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
                        figure { key: "{variant}",
                            figcaption { "{option_label(variant)}" }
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
