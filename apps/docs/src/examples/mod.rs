//! Registry of live documentation guides, interactive examples, and dynamic Rust/RSX snippets
//! with synchronous metadata and independently loaded examples.

mod batch_a;
mod batch_b;
mod batch_c;
mod batch_d;
mod blocks;
mod editable_grid_guide;
mod extensions;
mod icon_typecase;
mod layout_guide;
mod phase11f_guides;
mod phase3_overlays;
mod phase4_content_a;
mod phase4_content_b;
mod phase5_charts_tools;
mod phase6_effects;
mod phase7_webgl;
#[path = "../../../docs-embed/src/routing.rs"]
mod routing;
#[path = "../../../docs-embed/src/examples/shape_studio.rs"]
mod shape_studio;
mod workflow_editor_guide;

use crate::preview::PreviewConfig;
use dioxus::prelude::*;
mod frame;
pub(crate) use frame::EmbedConfig;
use frame::EmbedFrame;
#[cfg(test)]
pub(crate) use frame::initial_embed_height;
pub(crate) use frame::workflow_custom_theme;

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
        .or_else(|| extensions::guide(name))
        .or_else(|| layout_guide::guide(name))
        .or_else(|| phase11f_guides::guide(name))
        .or_else(|| editable_grid_guide::guide(name))
        .or_else(|| workflow_editor_guide::guide(name))
        .or_else(|| blocks::guide(name))
        .or_else(|| phase3_overlays::guide(name))
        .or_else(|| phase4_content_a::guide(name))
        .or_else(|| phase4_content_b::guide(name))
        .or_else(|| phase5_charts_tools::guide(name))
        .or_else(|| phase6_effects::guide(name))
        .or_else(|| phase7_webgl::guide(name))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ExampleHostMode {
    InlineCore,
    InlineViewportOverlay,
    InlineScrollLinked,
    EmbedIframe,
}

pub(crate) fn host_mode(name: &str) -> ExampleHostMode {
    if batch_a::guide(name).is_some()
        || batch_b::guide(name).is_some()
        || batch_c::guide(name).is_some()
        || batch_d::guide(name).is_some()
        || extensions::guide(name).is_some()
        || layout_guide::guide(name).is_some()
        || phase11f_guides::guide(name).is_some()
        || editable_grid_guide::guide(name).is_some()
        || workflow_editor_guide::guide(name).is_some()
        || blocks::guide(name).is_some()
    {
        ExampleHostMode::InlineCore
    } else if routing::INLINE_VIEWPORT_OVERLAYS.contains(&name) {
        ExampleHostMode::InlineViewportOverlay
    } else if routing::INLINE_SCROLL_LINKED.contains(&name) {
        ExampleHostMode::InlineScrollLinked
    } else {
        ExampleHostMode::EmbedIframe
    }
}

pub(crate) fn is_inline(name: &str) -> bool {
    !matches!(host_mode(name), ExampleHostMode::EmbedIframe)
}

/// Builds the [`EmbedConfig`] for a component preview.
pub(crate) fn embed_config_for(name: &str, config: &PreviewConfig, compact: bool) -> EmbedConfig {
    EmbedConfig {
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
    }
}

/// Renders the primary preview iframe so the host can keep it warm across inline↔embed routes.
#[component]
pub(crate) fn PrimaryEmbed(request: EmbedConfig, #[props(default)] parked: bool) -> Element {
    rsx! { EmbedFrame { request, parked } }
}

/// Renders the interactive live example for `name` using `config`.
pub(crate) fn render_example(name: &str, config: &PreviewConfig, compact: bool) -> Element {
    match host_mode(name) {
        ExampleHostMode::InlineCore => {
            if batch_a::guide(name).is_some() {
                batch_a::render(name, config, compact)
            } else if batch_b::guide(name).is_some() {
                batch_b::render(name, config, compact)
            } else if batch_c::guide(name).is_some() {
                batch_c::render(name, config, compact)
            } else if batch_d::guide(name).is_some() {
                batch_d::render(name, config, compact)
            } else if extensions::guide(name).is_some() {
                extensions::render(name, config, compact)
            } else if layout_guide::guide(name).is_some() {
                layout_guide::render(name, config, compact)
            } else if phase11f_guides::guide(name).is_some() {
                phase11f_guides::render(name, config, compact)
            } else if editable_grid_guide::guide(name).is_some() {
                editable_grid_guide::render(name, config, compact)
            } else if workflow_editor_guide::guide(name).is_some() {
                workflow_editor_guide::render(name, config, compact)
            } else {
                blocks::render(name, config, compact)
            }
        }
        ExampleHostMode::InlineViewportOverlay => {
            phase3_overlays::render_inline(name, config, compact)
                .or_else(|| phase4_content_a::render_inline(name, config, compact))
                .or_else(|| phase4_content_b::render_inline(name, config, compact))
                .unwrap_or_else(|| rsx! { p { "No live example registered for {name}." } })
        }
        ExampleHostMode::InlineScrollLinked => phase6_effects::render_inline(name, config, compact)
            .unwrap_or_else(|| rsx! { p { "No live example registered for {name}." } }),
        ExampleHostMode::EmbedIframe => {
            if guide(name).is_some() {
                let request = embed_config_for(name, config, compact);
                rsx! { EmbedFrame { request, defer: compact } }
            } else {
                rsx! { p { "No live example registered for {name}." } }
            }
        }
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
    } else if extensions::guide(name).is_some() {
        extensions::code(name, config)
    } else if layout_guide::guide(name).is_some() {
        layout_guide::code(name, config)
    } else if phase11f_guides::guide(name).is_some() {
        phase11f_guides::code(name, config)
    } else if editable_grid_guide::guide(name).is_some() {
        editable_grid_guide::code(name, config)
    } else if workflow_editor_guide::guide(name).is_some() {
        workflow_editor_guide::code(name, config)
    } else if blocks::guide(name).is_some() {
        blocks::code(name, config)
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
            div {
                class: "v-pigment-field",
                "data-slot": "pigment-field",
                "data-tone": "balanced",
                "data-renderer": "fallback",
                style: "--field-intensity: 0.8;",
                span { "data-slot": "field-fallback" }
            }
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
    rsx! {
        shape_studio::ShapeStudio {
            eyebrow: "Anything but square",
            subtitle: "Choose a contour. Give it depth. Let it breathe between twelve morphing silhouettes.",
            initial_ambient: true,
            show_inventory: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_inventory_entries_have_guides_and_disjoint_late_routing() {
        let entries = crate::inventory::all_entries();
        assert_eq!(crate::inventory::ported_count(), 172);
        assert_eq!(crate::inventory::extension_count(), 29);
        assert_eq!(entries.len(), 201);

        let mut inline_late = std::collections::BTreeSet::new();
        let mut embed_late = std::collections::BTreeSet::new();
        for &entry in entries {
            assert!(
                guide(entry.name).is_some(),
                "missing guide for inventory entry `{}`",
                entry.name
            );
            if entry.phase < 3 || entry.name == "separator" {
                assert!(
                    !routing::is_host_inline_late(entry.name),
                    "early entry `{}` must not be listed in late host-inline routing",
                    entry.name
                );
                continue;
            }
            match host_mode(entry.name) {
                ExampleHostMode::InlineViewportOverlay => {
                    assert!(routing::INLINE_VIEWPORT_OVERLAYS.contains(&entry.name));
                    assert!(!routing::INLINE_SCROLL_LINKED.contains(&entry.name));
                    assert!(inline_late.insert(entry.name));
                }
                ExampleHostMode::InlineScrollLinked => {
                    assert!(routing::INLINE_SCROLL_LINKED.contains(&entry.name));
                    assert!(!routing::INLINE_VIEWPORT_OVERLAYS.contains(&entry.name));
                    assert!(inline_late.insert(entry.name));
                }
                ExampleHostMode::EmbedIframe => {
                    assert!(!routing::is_host_inline_late(entry.name));
                    assert!(embed_late.insert(entry.name));
                }
                ExampleHostMode::InlineCore => {
                    panic!(
                        "late entry `{}` unexpectedly routed to InlineCore",
                        entry.name
                    );
                }
            }
        }

        let declared_late: std::collections::BTreeSet<&str> = routing::INLINE_VIEWPORT_OVERLAYS
            .iter()
            .chain(routing::INLINE_SCROLL_LINKED.iter())
            .copied()
            .collect();
        assert_eq!(
            declared_late.len(),
            routing::INLINE_VIEWPORT_OVERLAYS.len() + routing::INLINE_SCROLL_LINKED.len(),
            "duplicate slug in routing inline lists"
        );
        assert_eq!(inline_late, declared_late);
        assert_eq!(inline_late.len(), 10);
        assert_eq!(embed_late.len(), 120);
        assert!(inline_late.is_disjoint(&embed_late));
    }
}
