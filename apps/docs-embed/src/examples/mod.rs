mod phase3_overlays;
mod phase4_content_a;
mod phase4_content_b;
mod phase5_charts_tools;
mod phase6_effects;
mod phase7_webgl;
mod shape_studio;
mod workflow_dashboard;
use crate::config::EmbedConfig;
use dioxus::prelude::*;
pub(super) fn render(config: &EmbedConfig) -> Element {
    match config.widget.as_deref() {
        Some("hero-assembly") => phase7_webgl::render_hero_assembly(),
        Some("shape-playground") => rsx! {
            shape_studio::ShapeStudio {
                eyebrow: "Anything but square",
                subtitle: "Choose a contour. Give it depth. Let it breathe between twelve morphing silhouettes.",
                initial_ambient: true,
                show_inventory: false,
            }
        },
        Some("atmosphere") => phase7_webgl::render_atmosphere(),
        Some("pigment") => phase7_webgl::render_pigment_bg(),
        Some("workflow-dashboard-chart") => workflow_dashboard::render(config),
        _ => match config.name.as_str() {
            "alert-dialog" | "calendar" | "combobox" | "command" | "context-menu" | "dialog"
            | "dropdown-menu" | "menubar" | "navigation-menu" | "radio-group" | "select"
            | "slider" | "switch" | "tabs" | "toast" | "toggle" | "toggle-group" => {
                phase3_overlays::render(&config.name, config, config.compact)
            }
            "accordion" | "action-dock" | "activity-feed" | "agent-chat" | "agent-state"
            | "aspect-ratio" | "assembly-part" | "attachment" | "avatar" | "bento-builder"
            | "bento-grid" | "bubble" | "compact-dashboard" | "conversation-panel"
            | "data-table" | "direction" | "drawer" | "focus-session" | "hover-card"
            | "invite-card" => phase4_content_a::render(&config.name, config, config.compact),
            "item"
            | "kbd"
            | "linear-modal"
            | "marker"
            | "message"
            | "message-scroller"
            | "milestone-path"
            | "organism-assembly"
            | "organism-composition"
            | "profile-card"
            | "resizable"
            | "swapy"
            | "table"
            | "tooltip"
            | "tree"
            | "typography"
            | "work-side-panel" => phase4_content_b::render(&config.name, config, config.compact),
            "adjuster" | "ambient-background" | "appearance" | "area-chart"
            | "article-headings" | "bar-chart" | "caret-swap" | "chart" | "chart-tooltip"
            | "code-block" | "depth-background" | "falling-text" | "float-layer" | "line-chart"
            | "particle-text" | "pattern-background" | "pie-chart" | "radar-chart"
            | "radial-chart" | "scroll-reveal" | "semantic-bloom" | "text-reveal"
            | "text-ribbon" | "typography-vortex" | "variable-proximity" | "warp-text"
            | "word-relay" | "word-stream" | "writing-caret" | "zoom-words" => {
                phase5_charts_tools::render(&config.name, config, config.compact)
            }
            "accordion-gallery"
            | "click-spark"
            | "contours-background"
            | "dither-dissolve"
            | "dots-background"
            | "elastic-mesh"
            | "folds-background"
            | "ghost-cursor"
            | "grain-dissolve"
            | "grid-background"
            | "guided-pointer"
            | "image-masking"
            | "image-trail"
            | "infinite-spiral"
            | "magic-rings"
            | "marquee"
            | "meta-balls"
            | "orbit-images"
            | "pebbles-background"
            | "pixel-swap"
            | "ripple-distortion"
            | "sculpture-orbit"
            | "shape-artwork"
            | "sprouts-background"
            | "strands"
            | "sunwash-background"
            | "swarm-cursor"
            | "target-cursor"
            | "wave-wipe"
            | "weave-background" => phase6_effects::render(&config.name, config, config.compact),
            "contour-field" | "dither-sculpture" | "flow-sculpture" | "glass-sculpture"
            | "glyph-sculpture" | "ink-sculpture" | "particle-sculpture" | "pigment-field"
            | "portal-field" | "preview" | "shape-scene" => {
                phase7_webgl::render(&config.name, config, config.compact)
            }
            _ => rsx! {p { "Unknown example" }},
        },
    }
}
