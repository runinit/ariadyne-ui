//! Landing page showcasing the live ported count, featured components, and quickstart.

use crate::{
    brand::{SiteFooter, SiteHeader},
    code_panel::CodePanel,
    inventory::{done_count, phase_counts, total_count},
    route::{Route, route_slot},
    theme::ThemeControl,
};
use cojeev_ui::{
    Slot,
    ui::{
        AnimatedIcon, Badge, BadgeSize, BadgeVariant, Button, ButtonGroup, ButtonGroupItem,
        ButtonSize, ButtonVariant, Carousel, CarouselContent, CarouselDots, CarouselItem,
        CarouselNext, CarouselPrevious, HeroButton, Icon, IconMotion, IconSize, MultiSelect,
        MultiSelectOption, MultiSelectPresentation, OptionWheel, OptionWheelItem, Popover,
        PopoverClose, PopoverContent, PopoverTrigger, Progress, ProgressIndicator, Shape,
        ShapeName, Side, icons,
    },
};
use dioxus::prelude::*;

const QUICKSTART_CODE: &str = r#"use cojeev_ui::{CojeevStyles, ui::{Button, ButtonVariant}};
use dioxus::prelude::*;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        CojeevStyles {}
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
    let pct = (live as f64 / total.max(1) as f64) * 100.0;

    let mut icon_replay = use_signal(|| 0u32);
    let mut group_sel = use_signal(|| "flow".to_string());
    let mut wheel_idx = use_signal(|| 1isize);
    let mut tags = use_signal(|| vec!["morph".to_string(), "springs".to_string()]);

    let wheel_items = vec![
        OptionWheelItem {
            id: "glide".to_string(),
            label: "Glide".to_string(),
            description: None,
        },
        OptionWheelItem {
            id: "jelly".to_string(),
            label: "Jelly".to_string(),
            description: None,
        },
        OptionWheelItem {
            id: "comet".to_string(),
            label: "Comet".to_string(),
            description: None,
        },
        OptionWheelItem {
            id: "pebble".to_string(),
            label: "Pebble".to_string(),
            description: None,
        },
        OptionWheelItem {
            id: "ripple".to_string(),
            label: "Ripple".to_string(),
            description: None,
        },
    ];

    let tag_options = vec![
        MultiSelectOption::new("morph", "Morph"),
        MultiSelectOption::new("springs", "Springs"),
        MultiSelectOption::new("a11y", "WCAG 2.2"),
        MultiSelectOption::new("wasm", "WASM"),
        MultiSelectOption::new("tokens", "Tokens"),
    ];

    rsx! {
        div { class: "story-page launch-home",
            SiteHeader {}
            main { id: "story-main",
                section { class: "launch-hero", aria_labelledby: "hero-title",
                    div { class: "launch-hero-bg", aria_hidden: "true" }
                    div { class: "launch-introduction",
                        span { class: "launch-eyebrow",
                            "Open-source Rust & Dioxus components, with a little character."
                        }
                        h1 { id: "hero-title", class: "launch-hero-title",
                            "Good things"
                            br {}
                            span { "come together." }
                        }
                        p { class: "launch-hero-copy",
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
                                Icon { icon: icons::ARROW_RIGHT, size: IconSize::Sm }
                            }
                        }
                        span { class: "launch-hero-meta",
                            "Rust 2024 · Dioxus 0.7 · dioxus-primitives · MIT"
                        }
                    }

                    // Live progress card
                    aside { class: "launch-hero-panel", aria_label: "Port progress",
                        div { class: "launch-stat-row",
                            div {
                                span { class: "launch-stat-big", "{live}" }
                                span { class: "launch-stat-total", " / {total} live" }
                            }
                            Badge { variant: BadgeVariant::OliveSoft, "Phases 0–2 complete" }
                        }
                        Progress {
                            value: Some(pct),
                            max: 100.0,
                            aria_label: "Component port progress",
                            ProgressIndicator { style: "width:{pct:.1}%" }
                        }
                        div { class: "launch-phase-strip",
                            for phase in 1u8..=7u8 {
                                {
                                    let (p_done, p_total) = phase_counts(phase);
                                    let variant = if p_done == p_total && p_total > 0 {
                                        BadgeVariant::PinkSoft
                                    } else {
                                        BadgeVariant::Cream
                                    };
                                    rsx! {
                                        Badge { key: "{phase}", variant, size: BadgeSize::Sm,
                                            "P{phase}: {p_done}/{p_total}"
                                        }
                                    }
                                }
                            }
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
                                "Every specimen on this site is real Dioxus RSX. Press, focus, flip dark mode, or hit "
                                kbd { "⌘K" }
                                " to jump straight to any component."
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
                    p { "Open one, tweak its variant and motion preset, and copy idiomatic Rust/RSX." }
                }

                // 6 interactive featured cards using already-ported components
                section { class: "launch-featured", aria_label: "Featured components", id: "featured-components",
                    // 1. Animated Icon
                    article { class: "launch-specimen", "data-tone": "pink",
                        header {
                            span { class: "launch-step", "01 / Play with it" }
                            h3 { Link { to: Route::Component { name: "animated-icon".into() }, "Animated Icon" } }
                            p { "Small gestures with draw-on motion and replayable character." }
                        }
                        div { class: "launch-specimen-demo",
                            div { key: "{icon_replay}", class: "launch-icon-family",
                                span { AnimatedIcon { icon: icons::HEART, preset: IconMotion::Draw, active: true, size: IconSize::Lg } }
                                span { AnimatedIcon { icon: icons::SPARKLES, preset: IconMotion::Draw, active: true, size: IconSize::Lg } }
                                span { AnimatedIcon { icon: icons::BELL, preset: IconMotion::Draw, active: true, size: IconSize::Lg } }
                            }
                            Button {
                                variant: ButtonVariant::Secondary,
                                size: ButtonSize::Sm,
                                onclick: move |_| icon_replay += 1,
                                Icon { icon: icons::REFRESH_CW, size: IconSize::Sm }
                                "Replay"
                            }
                        }
                        footer {
                            Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm, "Effects" }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                r#as: move |slot: Slot| route_slot(Route::Component { name: "animated-icon".into() }, slot, None),
                                "View docs"
                                Icon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                            }
                        }
                    }

                    // 2. Popover & ButtonGroup
                    article { class: "launch-specimen", "data-tone": "yellow",
                        header {
                            span { class: "launch-step", "02 / Play with it" }
                            h3 { Link { to: Route::Component { name: "popover".into() }, "Popover & Groups" } }
                            p { "Collision-aware top-layer panels paired with travelling button groups." }
                        }
                        div { class: "launch-specimen-demo",
                            ButtonGroup {
                                value: Some(group_sel()),
                                on_value_change: move |next: String| group_sel.set(next),
                                aria_label: "Highlight axis",
                                ButtonGroupItem { value: "flow", "Flow" }
                                ButtonGroupItem { value: "morph", "Morph" }
                                ButtonGroupItem { value: "spring", "Spring" }
                            }
                            Popover {
                                PopoverTrigger {
                                    class: "v-btn -secondary -sm",
                                    "Open popover"
                                }
                                PopoverContent {
                                    side: Side::Top,
                                    side_offset: 8.0,
                                    style: "padding:var(--s-4);display:grid;gap:var(--s-2);max-width:240px",
                                    strong { "Top-layer panel" }
                                    p { style: "font-size:var(--fs-small);color:var(--v-text-2)",
                                        "Active mode: {group_sel}. Flips automatically near viewport edges."
                                    }
                                    PopoverClose {
                                        class: "v-btn -ghost -sm",
                                        "Close"
                                    }
                                }
                            }
                        }
                        footer {
                            Badge { variant: BadgeVariant::YellowSoft, size: BadgeSize::Sm, "Layout" }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                r#as: move |slot: Slot| route_slot(Route::Component { name: "popover".into() }, slot, None),
                                "View docs"
                                Icon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                            }
                        }
                    }

                    // 3. Option Wheel
                    article { class: "launch-specimen", "data-tone": "blue",
                        header {
                            span { class: "launch-step", "03 / Play with it" }
                            h3 { Link { to: Route::Component { name: "option-wheel".into() }, "Option Wheel" } }
                            p { "A curved dial for choosing motion characters with keyboard or wheel." }
                        }
                        div { class: "launch-specimen-demo",
                            Badge { variant: BadgeVariant::BlueSoft, size: BadgeSize::Sm,
                                {
                                    let idx = wheel_idx().clamp(0, wheel_items.len().saturating_sub(1) as isize) as usize;
                                    wheel_items.get(idx).map(|i| format!("Selected: {}", i.label)).unwrap_or_default()
                                }
                            }
                            OptionWheel {
                                items: wheel_items,
                                selected_index: Some(wheel_idx()),
                                on_selection_change: Callback::new(move |idx: usize| wheel_idx.set(idx as isize)),
                                aria_label: "Flow character",
                            }
                        }
                        footer {
                            Badge { variant: BadgeVariant::BlueSoft, size: BadgeSize::Sm, "Forms" }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                r#as: move |slot: Slot| route_slot(Route::Component { name: "option-wheel".into() }, slot, None),
                                "View docs"
                                Icon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                            }
                        }
                    }

                    // 4. Multi-Select
                    article { class: "launch-specimen", "data-tone": "olive",
                        header {
                            span { class: "launch-step", "04 / Play with it" }
                            h3 { Link { to: Route::Component { name: "multi-select".into() }, "Multi-Select" } }
                            p { "Tokens, summary, and checklist modes on the D6 top-layer popover." }
                        }
                        div { class: "launch-specimen-demo",
                            div { style: "width:100%;max-width:290px",
                                MultiSelect {
                                    label: "Highlights",
                                    presentation: MultiSelectPresentation::Tokens,
                                    options: tag_options,
                                    value: Some(tags()),
                                    on_value_change: Callback::new(move |next: Vec<String>| tags.set(next)),
                                }
                            }
                        }
                        footer {
                            Badge { variant: BadgeVariant::OliveSoft, size: BadgeSize::Sm, "Forms" }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                r#as: move |slot: Slot| route_slot(Route::Component { name: "multi-select".into() }, slot, None),
                                "View docs"
                                Icon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                            }
                        }
                    }

                    // 5. Carousel
                    article { class: "launch-specimen", "data-tone": "pink",
                        header {
                            span { class: "launch-step", "05 / Play with it" }
                            h3 { Link { to: Route::Component { name: "carousel".into() }, "Carousel" } }
                            p { "Smooth scrolling slides with dot indicators and keyboard arrows." }
                        }
                        div { class: "launch-specimen-demo",
                            div { style: "width:100%;max-width:290px",
                                Carousel {
                                    CarouselContent {
                                        CarouselItem {
                                            div { style: "padding:var(--s-4);border-radius:var(--r-card-sm);background:var(--v-paper);border:1px solid var(--v-border);text-align:center",
                                                strong { "Slide 1" }
                                                p { style: "font-size:var(--fs-meta);color:var(--v-text-2)", "Organic outlines" }
                                            }
                                        }
                                        CarouselItem {
                                            div { style: "padding:var(--s-4);border-radius:var(--r-card-sm);background:var(--v-paper);border:1px solid var(--v-border);text-align:center",
                                                strong { "Slide 2" }
                                                p { style: "font-size:var(--fs-meta);color:var(--v-text-2)", "Shared rAF loop" }
                                            }
                                        }
                                        CarouselItem {
                                            div { style: "padding:var(--s-4);border-radius:var(--r-card-sm);background:var(--v-paper);border:1px solid var(--v-border);text-align:center",
                                                strong { "Slide 3" }
                                                p { style: "font-size:var(--fs-meta);color:var(--v-text-2)", "Reduced motion" }
                                            }
                                        }
                                    }
                                    div { style: "display:flex;align-items:center;justify-content:space-between;gap:var(--s-2);margin-top:var(--s-2)",
                                        CarouselPrevious {}
                                        CarouselDots {}
                                        CarouselNext {}
                                    }
                                }
                            }
                        }
                        footer {
                            Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm, "Navigation" }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                r#as: move |slot: Slot| route_slot(Route::Component { name: "carousel".into() }, slot, None),
                                "View docs"
                                Icon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                            }
                        }
                    }

                    // 6. Theme Toggle & Button
                    article { class: "launch-specimen", "data-tone": "blue",
                        header {
                            span { class: "launch-step", "06 / Play with it" }
                            h3 { Link { to: Route::Component { name: "theme-toggle".into() }, "Theme & Buttons" } }
                            p { "Morphing sun/moon reveals and spring-pressed actions in one click." }
                        }
                        div { class: "launch-specimen-demo",
                            ThemeControl { show_label: true }
                            div { style: "display:flex;flex-wrap:wrap;gap:var(--s-2);justify-content:center",
                                Button { variant: ButtonVariant::Accent, size: ButtonSize::Sm, "Accent" }
                                Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, "Outline" }
                            }
                        }
                        footer {
                            Badge { variant: BadgeVariant::BlueSoft, size: BadgeSize::Sm, "Actions" }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                r#as: move |slot: Slot| route_slot(Route::Component { name: "button".into() }, slot, None),
                                "View docs"
                                Icon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                            }
                        }
                    }
                }

                // Quickstart section
                section { class: "launch-quickstart", aria_labelledby: "quickstart-heading",
                    div {
                        Badge { variant: BadgeVariant::PinkSoft, "Quickstart" }
                        h2 { id: "quickstart-heading", "One stylesheet. Plain RSX." }
                        p {
                            "Render CojeevStyles once near your root, then compose any control directly from cojeev_ui::ui. No PostCSS, no Tailwind config, and zero JS build pipeline."
                        }
                        Button {
                            variant: ButtonVariant::Default,
                            r#as: move |slot: Slot| route_slot(Route::GettingStarted {}, slot, None),
                            "Read the setup guide"
                            Icon { icon: icons::ARROW_RIGHT, size: IconSize::Sm }
                        }
                    }
                    CodePanel {
                        label: "src/main.rs",
                        code: QUICKSTART_CODE,
                    }
                }

                // Bottom catalog CTA
                section { class: "launch-more", aria_label: "Explore the full catalog",
                    div { class: "launch-more__invitation",
                        Shape {
                            name: ShapeName::Daisy12,
                            style: "width:68px;height:68px;flex:none;color:var(--v-olive);--c:var(--v-olive)",
                        }
                        div {
                            h2 { "Small beginnings. Good possibilities." }
                            p { "Explore all {total} components across Phases 1–7, with {live} live interactive pages today." }
                        }
                    }
                    Button {
                        variant: ButtonVariant::Default,
                        size: ButtonSize::Lg,
                        r#as: move |slot: Slot| route_slot(Route::Catalog {}, slot, None),
                        "Browse all {total} components"
                        Icon { icon: icons::ARROW_RIGHT, size: IconSize::Sm }
                    }
                }
            }
            SiteFooter { compact: true }
        }
    }
}
