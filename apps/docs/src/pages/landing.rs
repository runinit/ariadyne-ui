//! Landing page showcasing the live interactive OrganismAssembly hero, six featured components,
//! the living morphing Shape Studio, and quickstart.

use crate::{
    brand::{SiteFooter, SiteHeader},
    code_panel::CodePanel,
    inventory::{done_count, total_count},
    route::{Route, route_slot},
};
use ariadyne_ui::{
    Slot,
    ui::{
        AgentState, AgentStateSize, AgentStatus, AnimatedIcon, Badge, BadgeSize, BadgeVariant,
        Button, ButtonSize, ButtonVariant, Card, CardContent, CardDescription, CardFooter,
        CardHeader, CardTitle, CardVariant, Dock, DockItem, DockVariant, HeroButton, Icon,
        IconMotion, IconSize, MotionDrawer, MotionDrawerPanel, MotionDrawerVariant,
        PatternBackground, PatternBackgroundVariant, SemanticBloom, SemanticBloomControls,
        Separator, Shape, ShapeName, icons,
    },
};
use dioxus::prelude::*;

const QUICKSTART_CODE: &str = r#"use ariadyne_ui::{AriadyneStyles, ui::{Button, ButtonVariant}};
use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        AriadyneStyles {}
        Button {
            variant: ButtonVariant::Accent,
            "A little more alive"
        }
    }
}"#;

#[component]
pub(crate) fn Landing() -> Element {
    let live = done_count();
    let total = total_count();

    let mut icon_replay = use_signal(|| 0u32);
    let mut dock_sel = use_signal(|| "notes".to_string());
    let mut agent_status = use_signal(|| AgentStatus::Thinking);
    let mut bg_variant = use_signal(|| PatternBackgroundVariant::Weave);
    let bloom_controls = use_signal(|| None::<SemanticBloomControls>);

    let dock_items = use_hook(|| {
        vec![
            DockItem {
                value: "notes".to_string(),
                label: "Notes".to_string(),
                icon: rsx! { Icon { icon: icons::FILE_TEXT, size: IconSize::Default } },
                disabled: false,
                badge: None,
                on_select: None,
            },
            DockItem {
                value: "files".to_string(),
                label: "Files".to_string(),
                icon: rsx! { Icon { icon: icons::FOLDER, size: IconSize::Default } },
                disabled: false,
                badge: None,
                on_select: None,
            },
            DockItem {
                value: "ideas".to_string(),
                label: "Ideas".to_string(),
                icon: rsx! { Icon { icon: icons::SPARKLES, size: IconSize::Default } },
                disabled: false,
                badge: None,
                on_select: None,
            },
            DockItem {
                value: "tune".to_string(),
                label: "Tune".to_string(),
                icon: rsx! { Icon { icon: icons::SETTINGS, size: IconSize::Default } },
                disabled: false,
                badge: None,
                on_select: None,
            },
        ]
    });

    let dock_label = match dock_sel().as_str() {
        "files" => "Files",
        "ideas" => "Ideas",
        "tune" => "Tune",
        _ => "Notes",
    };

    let drawer_panels = use_hook(|| {
        vec![
            MotionDrawerPanel::new(
                "idea",
                "The idea",
                rsx! {
                    div { class: "launch-drawer-content",
                        Shape { name: ShapeName::CloverSoft, style: "width:84px;height:84px;color:var(--v-olive);--c:var(--v-olive)" }
                        p { "A place for a thought, a task, or your next good idea. Switch between the sheets to try the stack." }
                    }
                },
            ),
            MotionDrawerPanel::new(
                "details",
                "The details",
                rsx! {
                    div { class: "launch-drawer-content",
                        p { "Keyboard navigation, focus return, top-layer stacking, and reduced-motion preferences are built in. Press Escape to return." }
                        Button {
                            r#as: move |slot: Slot| route_slot(Route::Component { name: "motion-drawer".into() }, slot, None),
                            "Explore Motion Drawer"
                        }
                    }
                },
            ),
            MotionDrawerPanel::new(
                "yours",
                "Make it yours",
                rsx! {
                    div { class: "launch-drawer-content",
                        p { "A layered stack for settings, notes, or something entirely your own — compiled straight to WebAssembly." }
                        Button {
                            variant: ButtonVariant::Secondary,
                            r#as: move |slot: Slot| route_slot(Route::GettingStarted {}, slot, None),
                            "Read the setup guide"
                        }
                    }
                },
            ),
        ]
    });

    rsx! {
        div { class: "story-page launch-home",
            crate::examples::DocsAtmosphere {}
            SiteHeader {}
            main { id: "story-main",
                section { class: "launch-hero launch-hero-story", aria_labelledby: "hero-title",
                    div { class: "launch-hero-bg", aria_hidden: "true" }
                    div { class: "launch-introduction",
                        div { class: "launch-eyebrow-row",
                            span { class: "launch-eyebrow",
                                "Open-source Rust & Dioxus components, with a little character."
                            }
                            Badge { variant: BadgeVariant::OliveSoft, size: BadgeSize::Sm,
                                "{live} / {total} live"
                            }
                        }
                        ariadyne_ui::ui::Display { id: "hero-title", class: "launch-hero-title",
                            "Good things"
                            br {}
                            span { "come together." }
                        }
                        ariadyne_ui::ui::Lead { class: "launch-hero-copy",
                            "Organic silhouettes, spring-driven outlines, and accessible controls compiled straight to WebAssembly. No React, no Tailwind, no JavaScript build step."
                        }
                        div { class: "launch-hero-actions",
                            HeroButton {
                                r#as: move |slot: Slot| route_slot(Route::Catalog {}, slot, None),
                                "Explore {live} live components"
                            }
                            Button {
                                variant: ButtonVariant::Ghost,
                                r#as: move |slot: Slot| route_slot(Route::GettingStarted {}, slot, None),
                                "Get started"
                                AnimatedIcon { icon: icons::ARROW_RIGHT, size: IconSize::Sm }
                            }
                        }
                        span { class: "launch-hero-meta",
                            "Rust 2024 · Dioxus 0.7 · WebAssembly · MIT"
                        }
                        div { class: "launch-whisper",
                            div { class: "launch-companion", aria_hidden: "true",
                                Shape { name: ShapeName::CloverSoft }
                                svg { view_box: "0 0 80 80", fill: "none",
                                    ellipse { cx: "31", cy: "35", rx: "2.5", ry: "4", fill: "currentColor" }
                                    ellipse { cx: "48", cy: "35", rx: "2.5", ry: "4", fill: "currentColor" }
                                    path {
                                        d: "M33 47q7 6 13-1",
                                        stroke: "currentColor",
                                        stroke_width: "2.4",
                                        stroke_linecap: "round",
                                    }
                                }
                            }
                            p {
                                "Go on. Pull it apart."
                                br {}
                                span { "See what comes together." }
                            }
                        }
                    }

                    // Interactive OrganismAssembly hero scene (matching cojeev.com/ui/)
                    div { class: "launch-assembly-scene", role: "group", aria_labelledby: "hero-demo-title",
                        h2 { id: "hero-demo-title", class: "sr-only",
                            "A working interface, assembled from real parts"
                        }
                        crate::examples::HeroAssembly {}
                        div { class: "launch-assembly-link-row",
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                r#as: move |slot: Slot| route_slot(Route::Component { name: "organism-assembly".into() }, slot, None),
                                "These are real components. Make them yours."
                                AnimatedIcon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                            }
                        }
                    }
                }

                // Collection intro
                div { class: "launch-collection-intro",
                    div {
                        span { class: "launch-eyebrow", "A few of the little things" }
                        h2 { "Find your kind of character." }
                    }
                    p { "Open it. Change it. Give it a little nudge." }
                }

                // 6 interactive featured cards matching upstream cojeev.com/ui/
                section { class: "launch-featured", aria_label: "Featured components", id: "featured-components",
                    // 01. Motion Drawer
                    Card { variant: CardVariant::Default, class: "launch-specimen", "data-tone": "blue",
                        CardHeader { class: "launch-specimen-head",
                            div {
                                span { class: "launch-step", "01 / Play with it" }
                                CardTitle { Link { to: Route::Component { name: "motion-drawer".into() }, "Motion Drawer" } }
                                CardDescription { "A little stack with room for your ideas." }
                            }
                        }
                        CardContent { class: "launch-specimen-demo",
                            div { class: "launch-drawer",
                                div { class: "launch-paper-stack", aria_hidden: "true",
                                    span {}
                                    span {}
                                    span { Shape { name: ShapeName::CloverSoft } }
                                }
                                MotionDrawer {
                                    title: "A little room for ideas".to_string(),
                                    description: Some("Real Dioxus components, ready for your own content.".to_string()),
                                    variant: MotionDrawerVariant::Stack,
                                    trigger_label: "Open drawer".to_string(),
                                    panels: Some(drawer_panels),
                                }
                            }
                        }
                        CardFooter { class: "launch-specimen-foot",
                            Badge { variant: BadgeVariant::BlueSoft, size: BadgeSize::Sm, "Overlays" }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                r#as: move |slot: Slot| route_slot(Route::Component { name: "motion-drawer".into() }, slot, None),
                                "View docs"
                                AnimatedIcon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                            }
                        }
                    }

                    // 02. Semantic Bloom
                    Card { variant: CardVariant::Default, class: "launch-specimen", "data-tone": "olive",
                        CardHeader { class: "launch-specimen-head",
                            div {
                                span { class: "launch-step", "02 / Play with it" }
                                CardTitle { Link { to: Route::Component { name: "semantic-bloom".into() }, "Semantic Bloom" } }
                                CardDescription { "A wordmark with a life of its own." }
                            }
                        }
                        CardContent { class: "launch-specimen-demo launch-specimen-demo--bloom",
                            div { class: "launch-bloom",
                                SemanticBloom {
                                    text: "000h".to_string(),
                                    size: 1.25,
                                    seed: 17.0,
                                    controls_ref: Some(bloom_controls),
                                }
                                div { class: "launch-demo-tools",
                                    Button {
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::Sm,
                                        onclick: move |_| {
                                            if let Some(ctrl) = bloom_controls() {
                                                ctrl.gather();
                                            }
                                        },
                                        "Gather"
                                    }
                                    Button {
                                        variant: ButtonVariant::Ghost,
                                        size: ButtonSize::Sm,
                                        onclick: move |_| {
                                            if let Some(ctrl) = bloom_controls() {
                                                ctrl.scatter();
                                            }
                                        },
                                        "Scatter"
                                    }
                                }
                            }
                        }
                        CardFooter { class: "launch-specimen-foot",
                            Badge { variant: BadgeVariant::OliveSoft, size: BadgeSize::Sm, "Effects" }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                r#as: move |slot: Slot| route_slot(Route::Component { name: "semantic-bloom".into() }, slot, None),
                                "View docs"
                                AnimatedIcon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                            }
                        }
                    }

                    // 03. Animated Icon
                    Card { variant: CardVariant::Default, class: "launch-specimen", "data-tone": "pink",
                        CardHeader { class: "launch-specimen-head",
                            div {
                                span { class: "launch-step", "03 / Play with it" }
                                CardTitle { Link { to: Route::Component { name: "animated-icon".into() }, "Animated Icon" } }
                                CardDescription { "Small gestures. A little personality." }
                            }
                        }
                        CardContent { class: "launch-specimen-demo",
                            div { key: "{icon_replay}", class: "launch-icon-family",
                                span { AnimatedIcon { icon: icons::HEART, preset: IconMotion::Draw, active: true, size: IconSize::Lg } }
                                span { AnimatedIcon { icon: icons::SPARKLES, preset: IconMotion::Draw, active: true, size: IconSize::Lg } }
                                span { AnimatedIcon { icon: icons::BELL, preset: IconMotion::Draw, active: true, size: IconSize::Lg } }
                            }
                            Button {
                                variant: ButtonVariant::Secondary,
                                size: ButtonSize::Sm,
                                onclick: move |_| icon_replay += 1,
                                AnimatedIcon { icon: icons::REFRESH_CW, size: IconSize::Sm }
                                "Replay the details"
                            }
                        }
                        CardFooter { class: "launch-specimen-foot",
                            Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm, "Effects" }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                r#as: move |slot: Slot| route_slot(Route::Component { name: "animated-icon".into() }, slot, None),
                                "View docs"
                                AnimatedIcon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                            }
                        }
                    }

                    // 04. Dock
                    Card { variant: CardVariant::Default, class: "launch-specimen", "data-tone": "yellow",
                        CardHeader { class: "launch-specimen-head",
                            div {
                                span { class: "launch-step", "04 / Play with it" }
                                CardTitle { Link { to: Route::Component { name: "dock".into() }, "Dock" } }
                                CardDescription { "Your favourite tools, close at hand." }
                            }
                        }
                        CardContent { class: "launch-specimen-demo launch-dock-demo",
                            p { class: "launch-dock-selection", role: "status", "{dock_label}" }
                            Dock {
                                items: dock_items,
                                variant: DockVariant::Shelf,
                                value: dock_sel,
                                on_value_change: Callback::new(move |next: String| dock_sel.set(next)),
                                item_size: 38.0,
                                magnification: 1.35,
                                aria_label: "Try the dock",
                            }
                        }
                        CardFooter { class: "launch-specimen-foot",
                            Badge { variant: BadgeVariant::YellowSoft, size: BadgeSize::Sm, "Navigation" }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                r#as: move |slot: Slot| route_slot(Route::Component { name: "dock".into() }, slot, None),
                                "View docs"
                                AnimatedIcon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                            }
                        }
                    }

                    // 05. Agent State
                    Card { variant: CardVariant::Default, class: "launch-specimen", "data-tone": "pink",
                        CardHeader { class: "launch-specimen-head",
                            div {
                                span { class: "launch-step", "05 / Play with it" }
                                CardTitle { Link { to: Route::Component { name: "agent-state".into() }, "Agent State" } }
                                CardDescription { "Give the waiting a little character." }
                            }
                        }
                        CardContent { class: "launch-specimen-demo launch-agent-demo",
                            AgentState {
                                status: agent_status(),
                                size: AgentStateSize::Sm,
                            }
                            div { class: "launch-choices", role: "group", aria_label: "Try an agent state",
                                for (st, label) in [
                                    (AgentStatus::Thinking, "Think"),
                                    (AgentStatus::Working, "Work"),
                                    (AgentStatus::Complete, "Done"),
                                ] {
                                    Button {
                                        key: "{label}",
                                        variant: if agent_status() == st { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                        size: ButtonSize::Sm,
                                        aria_pressed: if agent_status() == st { "true" } else { "false" },
                                        onclick: move |_| agent_status.set(st),
                                        "{label}"
                                    }
                                }
                            }
                        }
                        CardFooter { class: "launch-specimen-foot",
                            Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm, "Feedback" }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                r#as: move |slot: Slot| route_slot(Route::Component { name: "agent-state".into() }, slot, None),
                                "View docs"
                                AnimatedIcon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                            }
                        }
                    }

                    // 06. Subtle Backgrounds
                    Card { variant: CardVariant::Default, class: "launch-specimen", "data-tone": "olive",
                        CardHeader { class: "launch-specimen-head",
                            div {
                                span { class: "launch-step", "06 / Play with it" }
                                CardTitle { Link { to: Route::Component { name: "pattern-background".into() }, "Subtle Backgrounds" } }
                                CardDescription { "A little texture. A different feeling." }
                            }
                        }
                        CardContent { class: "launch-specimen-demo launch-background-demo",
                            PatternBackground {
                                variant: bg_variant(),
                                opacity: 0.3,
                                spacing: 27.0,
                            }
                            div { class: "launch-background-caption",
                                Shape { name: ShapeName::CloverSoft }
                                span { "Space to think." }
                            }
                            div { class: "launch-choices", role: "group", aria_label: "Try a background",
                                for (pat, label) in [
                                    (PatternBackgroundVariant::Weave, "Weave"),
                                    (PatternBackgroundVariant::Pebbles, "Pebbles"),
                                    (PatternBackgroundVariant::Folds, "Folds"),
                                ] {
                                    Button {
                                        key: "{label}",
                                        variant: if bg_variant() == pat { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                        size: ButtonSize::Sm,
                                        aria_pressed: if bg_variant() == pat { "true" } else { "false" },
                                        onclick: move |_| bg_variant.set(pat),
                                        "{label}"
                                    }
                                }
                            }
                        }
                        CardFooter { class: "launch-specimen-foot",
                            Badge { variant: BadgeVariant::OliveSoft, size: BadgeSize::Sm, "Backgrounds" }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                r#as: move |slot: Slot| route_slot(Route::Component { name: "pattern-background".into() }, slot, None),
                                "View docs"
                                AnimatedIcon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                            }
                        }
                    }
                }

                // Living morphing Shape Studio ("Anything but square.")
                div { class: "launch-shape-studio-wrap",
                    crate::examples::ShapePlayground {}
                }

                // Quickstart section
                Card { variant: CardVariant::Cream, class: "launch-quickstart", aria_labelledby: "quickstart-heading",
                    div {
                        Badge { variant: BadgeVariant::PinkSoft, "Quickstart" }
                        h2 { id: "quickstart-heading", "One stylesheet. Plain RSX." }
                        p {
                            "Render AriadyneStyles once near your root, then compose any control directly from ariadyne_ui::ui. No PostCSS, no Tailwind config, and zero JS build pipeline."
                        }
                        Button {
                            variant: ButtonVariant::Default,
                            r#as: move |slot: Slot| route_slot(Route::GettingStarted {}, slot, None),
                            "Read the setup guide"
                            AnimatedIcon { icon: icons::ARROW_RIGHT, size: IconSize::Sm }
                        }
                    }
                    CodePanel {
                        label: "src/main.rs",
                        code: QUICKSTART_CODE,
                    }
                }

                Separator { decorative: true, class: "launch-more-sep" }

                // Bottom catalog CTA
                section { class: "launch-more", aria_label: "Explore the full catalog",
                    div { class: "launch-more__invitation",
                        Shape {
                            name: ShapeName::Daisy12,
                            style: "width:68px;height:68px;flex:none;color:var(--v-olive);--c:var(--v-olive)",
                        }
                        div {
                            h2 { "Small beginnings. Good possibilities." }
                            p { "Explore all {total} components across Phases 1–7 and try the interactive guides." }
                        }
                    }
                    Button {
                        variant: ButtonVariant::Default,
                        size: ButtonSize::Lg,
                        r#as: move |slot: Slot| route_slot(Route::Catalog {}, slot, None),
                        "Browse all {total} components"
                        AnimatedIcon { icon: icons::ARROW_RIGHT, size: IconSize::Sm }
                    }
                }
            }
            SiteFooter { compact: true }
        }
    }
}
