//! Landing page showcasing the live ported count, featured components, and quickstart.

use crate::{
    brand::{SiteFooter, SiteHeader},
    code_panel::CodePanel,
    inventory::{done_count, phase_counts, total_count},
    route::{Route, route_slot},
    theme::ThemeControl,
};
use ariadyne_ui::{
    Slot,
    ui::{
        AnimatedIcon, AnimatedNumber, Badge, BadgeSize, BadgeVariant, Button, ButtonSize,
        ButtonVariant, Card, CardContent, CardDescription, CardFooter, CardHeader, CardSize,
        CardTitle, CardVariant, Carousel, CarouselContent, CarouselDots, CarouselItem,
        CarouselNext, CarouselPrevious, Dock, DockItem, DockVariant, HeroButton, Icon, IconMotion,
        IconSize, MultiSelect, MultiSelectOption, MultiSelectPresentation, NumberInput,
        OptionWheel, OptionWheelItem, Progress, ProgressAppearance, Separator, Shape, ShapeName,
        icons,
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
    let pct = (live as f64 / total.max(1) as f64) * 100.0;

    let mut icon_replay = use_signal(|| 0u32);
    let mut dock_sel = use_signal(|| "notes".to_string());
    let mut wheel_idx = use_signal(|| 1isize);
    let mut num_val = use_signal(|| Some(42.0_f64));
    let mut tags = use_signal(|| vec!["morph".to_string(), "springs".to_string()]);

    let dock_items = vec![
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
    ];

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
            crate::examples::DocsAtmosphere {}
            SiteHeader {}
            main { id: "story-main",
                section { class: "launch-hero", aria_labelledby: "hero-title",
                    div { class: "launch-hero-bg", aria_hidden: "true" }
                    div { class: "launch-introduction",
                        span { class: "launch-eyebrow",
                            "Open-source Rust & Dioxus components, with a little character."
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
                            "Rust 2024 · Dioxus 0.7 · dioxus-primitives · MIT"
                        }
                    }

                    // Live progress card
                    Card { variant: CardVariant::Panel, class: "launch-hero-panel", aria_label: "Port progress",
                        div { class: "launch-stat-row",
                            div {
                                span { class: "launch-stat-big",
                                    AnimatedNumber { value: live as f64 }
                                }
                                span { class: "launch-stat-total", " / {total} live" }
                            }
                            Badge { variant: BadgeVariant::OliveSoft, "Phases 0–7 complete" }
                        }
                        Progress {
                            value: Some(pct),
                            max: 100.0,
                            appearance: ProgressAppearance::Organic,
                            aria_label: "Component port progress",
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
                        Separator { decorative: true }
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
                                ariadyne_ui::ui::Kbd { "⌘K" }
                                " to jump straight to any component."
                            }
                        }
                    }
                }

                // Collection intro
                crate::examples::ShapePlayground {}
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
                    Card { variant: CardVariant::Default, class: "launch-specimen", "data-tone": "pink",
                        CardHeader { class: "launch-specimen-head",
                            div {
                                span { class: "launch-step", "01 / Play with it" }
                                CardTitle { Link { to: Route::Component { name: "animated-icon".into() }, "Animated Icon" } }
                                CardDescription { "Small gestures with draw-on motion and replayable character." }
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
                                "Replay"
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

                    // 2. Dock
                    Card { variant: CardVariant::Default, class: "launch-specimen", "data-tone": "yellow",
                        CardHeader { class: "launch-specimen-head",
                            div {
                                span { class: "launch-step", "02 / Play with it" }
                                CardTitle { Link { to: Route::Component { name: "dock".into() }, "Dock" } }
                                CardDescription { "Your favourite tools with pointer magnification and roving focus." }
                            }
                        }
                        CardContent { class: "launch-specimen-demo",
                            span { style: "font-size:var(--fs-meta);color:var(--v-text-2)",
                                "Selected: {dock_sel}"
                            }
                            Dock {
                                items: dock_items,
                                variant: DockVariant::Shelf,
                                value: Some(dock_sel()),
                                on_value_change: Callback::new(move |next: String| dock_sel.set(next)),
                                item_size: 40.0,
                                magnification: 1.32,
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

                    // 3. Number Input & Option Wheel
                    Card { variant: CardVariant::Default, class: "launch-specimen", "data-tone": "blue",
                        CardHeader { class: "launch-specimen-head",
                            div {
                                span { class: "launch-step", "03 / Play with it" }
                                CardTitle { Link { to: Route::Component { name: "number-input".into() }, "Number & Wheel" } }
                                CardDescription { "Tactile numeric stepping paired with a curved option dial." }
                            }
                        }
                        CardContent { class: "launch-specimen-demo",
                            NumberInput {
                                value: Some(num_val()),
                                on_value_change: move |next: Option<f64>| num_val.set(next),
                                min: Some(0.0),
                                max: Some(172.0),
                                step: 1.0,
                                aria_label: "Component count",
                            }
                            OptionWheel {
                                items: wheel_items,
                                selected_index: Some(wheel_idx()),
                                on_selection_change: Callback::new(move |idx: usize| wheel_idx.set(idx as isize)),
                                aria_label: "Flow character",
                            }
                        }
                        CardFooter { class: "launch-specimen-foot",
                            Badge { variant: BadgeVariant::BlueSoft, size: BadgeSize::Sm, "Forms" }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                r#as: move |slot: Slot| route_slot(Route::Component { name: "option-wheel".into() }, slot, None),
                                "View docs"
                                AnimatedIcon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                            }
                        }
                    }

                    // 4. Multi-Select
                    Card { variant: CardVariant::Default, class: "launch-specimen", "data-tone": "olive",
                        CardHeader { class: "launch-specimen-head",
                            div {
                                span { class: "launch-step", "04 / Play with it" }
                                CardTitle { Link { to: Route::Component { name: "multi-select".into() }, "Multi-Select" } }
                                CardDescription { "Tokens, summary, and checklist modes on the D6 top-layer popover." }
                            }
                        }
                        CardContent { class: "launch-specimen-demo",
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
                        CardFooter { class: "launch-specimen-foot",
                            Badge { variant: BadgeVariant::OliveSoft, size: BadgeSize::Sm, "Forms" }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                r#as: move |slot: Slot| route_slot(Route::Component { name: "multi-select".into() }, slot, None),
                                "View docs"
                                AnimatedIcon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                            }
                        }
                    }

                    // 5. Carousel
                    Card { variant: CardVariant::Default, class: "launch-specimen", "data-tone": "pink",
                        CardHeader { class: "launch-specimen-head",
                            div {
                                span { class: "launch-step", "05 / Play with it" }
                                CardTitle { Link { to: Route::Component { name: "carousel".into() }, "Carousel" } }
                                CardDescription { "Smooth scrolling slides with dot indicators and keyboard arrows." }
                            }
                        }
                        CardContent { class: "launch-specimen-demo",
                            div { style: "width:100%;max-width:290px",
                                Carousel {
                                    CarouselContent {
                                        CarouselItem {
                                            Card { variant: CardVariant::Default, size: CardSize::Sm, style: "text-align:center",
                                                strong { "Slide 1" }
                                                p { style: "font-size:var(--fs-meta);color:var(--v-text-2)", "Organic outlines" }
                                            }
                                        }
                                        CarouselItem {
                                            Card { variant: CardVariant::Default, size: CardSize::Sm, style: "text-align:center",
                                                strong { "Slide 2" }
                                                p { style: "font-size:var(--fs-meta);color:var(--v-text-2)", "Shared rAF loop" }
                                            }
                                        }
                                        CarouselItem {
                                            Card { variant: CardVariant::Default, size: CardSize::Sm, style: "text-align:center",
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
                        CardFooter { class: "launch-specimen-foot",
                            Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm, "Navigation" }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                r#as: move |slot: Slot| route_slot(Route::Component { name: "carousel".into() }, slot, None),
                                "View docs"
                                AnimatedIcon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                            }
                        }
                    }

                    // 6. Theme Toggle & Button
                    Card { variant: CardVariant::Default, class: "launch-specimen", "data-tone": "blue",
                        CardHeader { class: "launch-specimen-head",
                            div {
                                span { class: "launch-step", "06 / Play with it" }
                                CardTitle { Link { to: Route::Component { name: "theme-toggle".into() }, "Theme & Buttons" } }
                                CardDescription { "Morphing sun/moon reveals and spring-pressed actions in one click." }
                            }
                        }
                        CardContent { class: "launch-specimen-demo",
                            ThemeControl { show_label: true }
                            div { style: "display:flex;flex-wrap:wrap;gap:var(--s-2);justify-content:center",
                                Button { variant: ButtonVariant::Accent, size: ButtonSize::Sm, "Accent" }
                                Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, "Outline" }
                            }
                        }
                        CardFooter { class: "launch-specimen-foot",
                            Badge { variant: BadgeVariant::BlueSoft, size: BadgeSize::Sm, "Actions" }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                r#as: move |slot: Slot| route_slot(Route::Component { name: "button".into() }, slot, None),
                                "View docs"
                                AnimatedIcon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                            }
                        }
                    }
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
