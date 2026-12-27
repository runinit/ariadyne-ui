//! Registry of live documentation guides, interactive examples, and dynamic Rust/RSX snippets
//! with synchronous metadata and independently loaded examples.

mod batch_a;
mod batch_b;
mod batch_c;
mod batch_d;
mod phase3_overlays;
mod phase4_content_a;
mod phase4_content_b;
mod phase5_charts_tools;
mod phase6_effects;
mod phase7_webgl;

use crate::preview::PreviewConfig;
use ariadyne_ui::ui::{PatternBackground, PatternBackgroundVariant};
use dioxus::prelude::*;
mod frame;
use frame::{EmbedConfig, EmbedFrame};

/// Extra dropdown axis rendered in the preview workbench strip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ExtraControl {
    /// Target field on [`PreviewConfig`] (`"tone"`, `"appearance"`, or `"secondary"`).
    pub(crate) key: &'static str,
    /// Human-readable control label.
    pub(crate) label: &'static str,
    /// Available option values (first is the default).
    pub(crate) options: &'static [&'static str],
}

/// Static documentation metadata for one live component page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ComponentGuide {
    /// Upstream slug, matching `docs/inventory.json`.
    pub(crate) name: &'static str,
    /// One-sentence component summary.
    pub(crate) description: &'static str,
    /// Available variants for the workbench dropdown and comparison gallery.
    pub(crate) variants: &'static [&'static str],
    /// Available sizes for the workbench dropdown.
    pub(crate) sizes: &'static [&'static str],
    /// Whether the preview exposes a corner-radius selector.
    pub(crate) configurable_radius: bool,
    /// Additional workbench dropdown axes (tone, appearance, secondary).
    pub(crate) extra_controls: &'static [ExtraControl],
    /// Rust/Dioxus usage notes adapted from upstream `component-guides.json`.
    pub(crate) usage: &'static [&'static str],
    /// Accessibility notes adapted for Rust/Dioxus.
    pub(crate) accessibility: &'static [&'static str],
    /// Related component slugs (may include upcoming phases).
    pub(crate) related: &'static [&'static str],
    /// Rust/Dioxus exported symbols from `crates/ariadyne-ui/src/ui/<module>.rs`.
    pub(crate) rust_exports: &'static [&'static str],
    /// Signature shape name shown as intro artwork on the docs page.
    pub(crate) artwork_shape: &'static str,
}

/// Looks up guide metadata for any registered guide.
pub(crate) fn guide(name: &str) -> Option<&'static ComponentGuide> {
    batch_a::guide(name)
        .or_else(|| batch_b::guide(name))
        .or_else(|| batch_c::guide(name))
        .or_else(|| batch_d::guide(name))
        .or_else(|| phase3_overlays::guide(name))
        .or_else(|| phase4_content_a::guide(name))
        .or_else(|| phase4_content_b::guide(name))
        .or_else(|| phase5_charts_tools::guide(name))
        .or_else(|| phase6_effects::guide(name))
        .or_else(|| phase7_webgl::guide(name))
}

pub(crate) fn is_inline(name: &str) -> bool {
    batch_a::guide(name).is_some()
        || batch_b::guide(name).is_some()
        || batch_c::guide(name).is_some()
        || batch_d::guide(name).is_some()
        || matches!(name, "motion-drawer" | "sheet")
}

/// Renders the interactive live example for `name` using `config`.
pub(crate) fn render_example(name: &str, config: &PreviewConfig, compact: bool) -> Element {
    if batch_a::guide(name).is_some() {
        batch_a::render(name, config, compact)
    } else if batch_b::guide(name).is_some() {
        batch_b::render(name, config, compact)
    } else if batch_c::guide(name).is_some() {
        batch_c::render(name, config, compact)
    } else if batch_d::guide(name).is_some() {
        batch_d::render(name, config, compact)
    } else if let Some(inline) = phase4_content_b::render_inline(name, config, compact) {
        inline
    } else if guide(name).is_some() {
        let request = EmbedConfig {
            name: name.into(),
            variant: config.variant.clone(),
            size: config.size.clone(),
            radius: config.radius,
            tone: config.tone.clone(),
            appearance: config.appearance.clone(),
            secondary: config.secondary.clone(),
            revision: config.revision,
            compact,
            widget: None,
        };
        rsx! { EmbedFrame { key:"{name}", request } }
    } else {
        rsx! { p { "No live example registered for {name}." } }
    }
}

/// Returns copyable Rust/RSX source code reflecting the active `config`.
pub(crate) fn example_code(name: &str, config: &PreviewConfig) -> String {
    if batch_a::guide(name).is_some() {
        batch_a::code(name, config)
    } else if batch_b::guide(name).is_some() {
        batch_b::code(name, config)
    } else if batch_c::guide(name).is_some() {
        batch_c::code(name, config)
    } else if batch_d::guide(name).is_some() {
        batch_d::code(name, config)
    } else if phase3_overlays::guide(name).is_some() {
        phase3_overlays::code(name, config)
    } else if phase4_content_a::guide(name).is_some() {
        phase4_content_a::code(name, config)
    } else if phase4_content_b::guide(name).is_some() {
        phase4_content_b::code(name, config)
    } else if phase5_charts_tools::guide(name).is_some() {
        phase5_charts_tools::code(name, config)
    } else if phase6_effects::guide(name).is_some() {
        phase6_effects::code(name, config)
    } else if phase7_webgl::guide(name).is_some() {
        phase7_webgl::code(name, config)
    } else {
        String::new()
    }
}

fn widget(name: &str) -> EmbedConfig {
    EmbedConfig {
        widget: Some(name.into()),
        ..Default::default()
    }
}

#[component]
pub(crate) fn DocsAtmosphere() -> Element {
    rsx! {
        div { class: "docs-atmosphere", aria_hidden: "true", inert: true,
            PatternBackground { variant: PatternBackgroundVariant::Contours, opacity: 0.14 }
        }
    }
}
#[component]
pub(crate) fn PigmentBackground() -> Element {
    rsx! {EmbedFrame{request:widget("pigment")}}
}
#[component]
pub(crate) fn HeroAssembly() -> Element {
    rsx! {EmbedFrame{request:widget("hero-assembly")}}
}
#[component]
pub(crate) fn ShapePlayground() -> Element {
    rsx! {EmbedFrame{request:widget("shape-playground"),lazy:true}}
}
