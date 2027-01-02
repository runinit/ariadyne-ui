//! Getting started guide for Rust & Dioxus consumers.

use crate::{
    code_panel::CodePanel,
    inventory::{done_count, total_count},
    motion_panel::DocsMotionPanel,
    pages::component::DocsIntroArtwork,
    route::{Route, route_slot},
    theme::ThemeControl,
};
use ariadyne_ui::{
    Slot,
    theme::{
        ColorParseError, Rgb, RoleOverrides, ThemeAccents, ThemeMode, ThemeScope, ThemeSpec,
        ThemeSurfaces, ThemeVariant, grove_theme,
    },
    ui::{
        Alert, AlertBody, AlertDescription, AlertPresentation, AlertTitle, AlertVariant,
        AnimatedIcon, Badge, BadgeVariant, Breadcrumb, BreadcrumbItem, BreadcrumbLink,
        BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator, Button, ButtonVariant, Card, CardSize,
        CardVariant, IconSize, PatternBackground, PatternBackgroundVariant, ReadingTrail,
        ReadingTrailItem, Separator, ShapeArtworkTone, Stat, StatVariant, Stats, icons,
    },
};
use dioxus::prelude::*;

const CARGO_TOML: &str = r#"[dependencies]
ariadyne-ui = { git = "https://github.com/runinit/ariadyne-ui", branch = "main" }
dioxus = { version = "=0.7.10", default-features = false, features = [
    "minimal", "lib", "web",
] }"#;

const STYLES_SNIPPET: &str = r#"use ariadyne_ui::AriadyneStyles;
use dioxus::prelude::*;

#[component]
fn App() -> Element {
    rsx! {
        // Links the bundled CSS and bundled variable fonts from <head>.
        AriadyneStyles {}
        main { "Hello, Ariadyne!" }
    }
}"#;

const FIRST_BUTTON: &str = r#"use ariadyne_ui::ui::{Button, ButtonVariant};
use dioxus::prelude::*;

#[component]
fn SaveAction() -> Element {
    let mut count = use_signal(|| 0);
    rsx! {
        Button {
            variant: ButtonVariant::Accent,
            onclick: move |_| count += 1,
            "Pressed {count} times"
        }
    }
}"#;

const DARK_MODE_SNIPPET: &str = r#"use ariadyne_ui::motion::theme_transition::{
    ThemeChangeDetails, ThemeMode, ThemeRevealOptions, apply_theme,
};
use ariadyne_ui::ui::ThemeToggle;

ThemeToggle {
    mode,
    on_mode_change: move |(next, details): (ThemeMode, Option<ThemeChangeDetails>)| {
        mode.set(next);
        let options = ThemeRevealOptions {
            origin: details.map(|d| d.origin),
        };
        apply_theme(next, false, None, options);
    },
}"#;

const DX_COMMANDS: &str = r#"# Local development with hot reload
dx serve --package docs

# Production release bundle (root domain)
dx build --package docs --web --release

# Production release bundle for a GitHub Pages project site
dx build --package docs --web --release --base-path /ariadyne-ui"#;

fn custom_preview_theme() -> ThemeSpec {
    let parsed = (|| -> Result<ThemeSpec, ColorParseError> {
        let accents = ThemeAccents {
            pink: Rgb::parse_hex("#c9899b")?,
            olive: Rgb::parse_hex("#7ea36d")?,
            blue: Rgb::parse_hex("#6a98a8")?,
            yellow: Rgb::parse_hex("#d8b96a")?,
        };
        Ok(ThemeSpec {
            id: "botanical-custom".to_string(),
            name: "Botanical (custom)".to_string(),
            description: "Custom Rust ThemeSpec built with checked Rgb::parse_hex".to_string(),
            attribution: None,
            light: ThemeVariant {
                id: "botanical-custom-light".to_string(),
                name: "Botanical Light".to_string(),
                mode: ThemeMode::Light,
                surfaces: ThemeSurfaces {
                    canvas: Rgb::parse_hex("#f3f7f2")?,
                    paper: Rgb::parse_hex("#ffffff")?,
                    inset: Rgb::parse_hex("#e1ebe0")?,
                },
                foreground_seed: Rgb::parse_hex("#4d5c50")?,
                ink_pole: None,
                accents,
                semantics: None,
                charts: None,
                structure: None,
                scrim: None,
                overrides: RoleOverrides::default(),
            },
            dark: ThemeVariant {
                id: "botanical-custom-dark".to_string(),
                name: "Botanical Dark".to_string(),
                mode: ThemeMode::Dark,
                surfaces: ThemeSurfaces {
                    canvas: Rgb::parse_hex("#131b15")?,
                    paper: Rgb::parse_hex("#1c271f")?,
                    inset: Rgb::parse_hex("#26352a")?,
                },
                foreground_seed: Rgb::parse_hex("#99ad9c")?,
                ink_pole: None,
                accents,
                semantics: None,
                charts: None,
                structure: None,
                scrim: None,
                overrides: RoleOverrides::default(),
            },
            extra_variants: Vec::new(),
        })
    })();
    parsed.unwrap_or_else(|_| grove_theme())
}

#[component]
pub(crate) fn GettingStarted() -> Element {
    let mut presses = use_signal(|| 0u32);
    let live = done_count();
    let total = total_count();
    let custom_theme = use_hook(custom_preview_theme);

    let toc_items = vec![
        ReadingTrailItem {
            id: "prepare-your-project".to_string(),
            label: rsx! { "01 / Cargo.toml" },
            description: None,
        },
        ReadingTrailItem {
            id: "mount-styles".to_string(),
            label: rsx! { "02 / AriadyneStyles" },
            description: None,
        },
        ReadingTrailItem {
            id: "first-component".to_string(),
            label: rsx! { "03 / First component" },
            description: None,
        },
        ReadingTrailItem {
            id: "dark-mode".to_string(),
            label: rsx! { "04 / Dark mode" },
            description: None,
        },
        ReadingTrailItem {
            id: "serve-and-build".to_string(),
            label: rsx! { "05 / Build & deploy" },
            description: None,
        },
        ReadingTrailItem {
            id: "motion".to_string(),
            label: rsx! { "06 / Motion" },
            description: None,
        },
    ];

    rsx! {
        div { class: "docs-page-grid",
            article { class: "docs-article launch-guide",
                header { class: "docs-intro",
                    Breadcrumb {
                        BreadcrumbList {
                            BreadcrumbItem {
                                BreadcrumbLink {
                                    r#as: move |slot: Slot| route_slot(Route::Landing {}, slot, None),
                                    "Home"
                                }
                            }
                            BreadcrumbSeparator {}
                            BreadcrumbItem { BreadcrumbPage { "Getting started" } }
                        }
                    }
                    Badge { variant: BadgeVariant::PinkSoft, "A small beginning" }
                    ariadyne_ui::ui::Display { "Make something yours." }
                    p {
                        "Add ariadyne-ui to a Dioxus 0.7.10 web app, mount one stylesheet component, and render organic, accessible controls directly in Rust."
                    }
                    Stats {
                        Stat { variant: StatVariant::Ul,
                            small { "Edition" }
                            strong { "Rust 2024" }
                        }
                        Stat { variant: StatVariant::Ul,
                            small { "Framework" }
                            strong { "Dioxus 0.7.10" }
                        }
                        Stat { variant: StatVariant::Ul,
                            small { "Components" }
                            strong { "{live} / {total} live" }
                        }
                        Stat { variant: StatVariant::Ul,
                            small { "JS build step" }
                            strong { "0 deps" }
                        }
                    }
                    DocsIntroArtwork { seed: "getting-started".to_string(), tone: ShapeArtworkTone::Pink }
                }
                div { class: "launch-prose",
                    Separator { decorative: true, class: "docs-section-sep" }
                    section {
                        h2 { id: "prepare-your-project", "01 / Add ariadyne-ui to Cargo.toml" }
                        p {
                            "ariadyne-ui ships its plain CSS bundle, variable fonts (DM Sans and Bricolage Grotesque), icons, and motion engine inside a single crate. No Node.js, Tailwind, or PostCSS setup is required."
                        }
                        CodePanel { label: "Cargo.toml", code: CARGO_TOML }
                        p {
                            "Pin "
                            code { "tag = \"v0.2.0\"" }
                            " (or track "
                            code { "branch = \"main\"" }
                            " / a commit "
                            code { "rev" }
                            ") for "
                            code { "ariadyne_ui::theme" }
                            ", "
                            code { "ariadyne_ui::surface" }
                            ", "
                            code { "ariadyne_ui::blocks" }
                            ", and opt-in "
                            code { "grid" }
                            " / "
                            code { "workflow-editor" }
                            " crates; the legacy "
                            code { "v0.1.0" }
                            " tag ("
                            code { "6cf8ec5" }
                            ") is the initial Phase 8 port snapshot predating those modules."
                        }
                    }
                    Separator { decorative: true, class: "docs-section-sep" }
                    section {
                        h2 { id: "mount-styles", "02 / Mount AriadyneStyles {{}}" }
                        p {
                            "Render "
                            code { "AriadyneStyles {{}}" }
                            " once near the root of your app. Dioxus links the bundled stylesheet from "
                            code { "<head>" }
                            " so controls paint with their final tokens and fonts on the first frame."
                        }
                        CodePanel { label: "src/main.rs", code: STYLES_SNIPPET }
                    }
                    Separator { decorative: true, class: "docs-section-sep" }
                    section {
                        h2 { id: "first-component", "03 / Render your first component" }
                        p {
                            "Start with a button. Every component uses strongly typed variant enums, forwards global attributes cleanly, and chains event handlers through "
                            code { "attributes::merge" }
                            "."
                        }
                        div { class: "docs-demo-mat",
                            PatternBackground { variant: PatternBackgroundVariant::Dots, spacing: 24.0, opacity: 0.12 }
                            Card { variant: CardVariant::Default, class: "launch-first-preview",
                                Button {
                                    variant: ButtonVariant::Accent,
                                    onclick: move |_| presses += 1,
                                    AnimatedIcon { icon: icons::SPARKLES, size: IconSize::Sm }
                                    if presses() == 0 {
                                        "A little more alive"
                                    } else {
                                        "Pressed {presses} times"
                                    }
                                }
                                Button {
                                    variant: ButtonVariant::Outline,
                                    r#as: move |slot: Slot| {
                                        route_slot(Route::Component { name: "button".into() }, slot, None)
                                    },
                                    "Button docs"
                                    AnimatedIcon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                                }
                            }
                        }
                        CodePanel { label: "src/save_action.rs", code: FIRST_BUTTON }
                        p {
                            "For a prop typed "
                            code { "Controlled<T>" }
                            ", pass a value or signal directly. Omit the prop to let the component manage its state. For example, a "
                            code { "Select" }
                            " with "
                            code { "value: None::<String>" }
                            " stays empty until your app supplies a selection. To accept changes, update the signal in "
                            code { "on_value_change" }
                            "."
                        }
                    }
                    Separator { decorative: true, class: "docs-section-sep" }
                    section {
                        h2 { id: "dark-mode", "04 / Dark mode & ThemeToggle" }
                        p {
                            "Light and dark palettes share the same spacing, radii, and typography tokens. Toggle "
                            code { "data-mode=\"dark\"" }
                            " on "
                            code { "document.documentElement" }
                            ", wrap isolated subtrees in "
                            code { "ThemeScope" }
                            " for built-in palettes like Rosé Pine or a custom Rust "
                            code { "ThemeSpec" }
                            ", or wire "
                            code { "ThemeToggle" }
                            " to "
                            code { "apply_theme" }
                            " for an organic View Transition reveal."
                        }
                        div { class: "docs-paper-pair",
                            ThemeScope {
                                theme_id: Some("paper".to_string()),
                                mode: Some(ThemeMode::Light),
                                Card {
                                    size: CardSize::Sm,
                                    style: "background:var(--v-canvas);color:var(--v-text);border-color:var(--v-border)",
                                    "Aa"
                                    small { "Paper (light)" }
                                }
                            }
                            ThemeScope {
                                theme_id: Some("rose-pine".to_string()),
                                mode: Some(ThemeMode::Dark),
                                Card {
                                    size: CardSize::Sm,
                                    style: "background:var(--v-canvas);color:var(--v-text);border-color:var(--v-border)",
                                    "Aa"
                                    small { "Rosé Pine (dark)" }
                                }
                            }
                            ThemeScope {
                                theme: Some(custom_theme),
                                mode: Some(ThemeMode::Light),
                                Card {
                                    size: CardSize::Sm,
                                    style: "background:var(--v-canvas);color:var(--v-text);border-color:var(--v-border)",
                                    "Aa"
                                    small { "Botanical (custom)" }
                                }
                            }
                        }
                        Alert {
                            variant: AlertVariant::Info,
                            presentation: Some(AlertPresentation::Note),
                            AlertBody {
                                AlertTitle { "Try the live theme switch" }
                                AlertDescription { "Changes apply across every page with an organic View Transition reveal." }
                                div { style: "margin-top:var(--s-2)",
                                    ThemeControl { show_label: true }
                                }
                            }
                        }
                        CodePanel { label: "src/theme.rs", code: DARK_MODE_SNIPPET }
                    }
                    Separator { decorative: true, class: "docs-section-sep" }
                    section {
                        h2 { id: "serve-and-build", "05 / Serve locally & build for GitHub Pages" }
                        p {
                            "Use "
                            code { "dx serve" }
                            " for hot reload during development, and "
                            code { "dx build --web --release" }
                            " for static hosting. For project sites hosted under a subpath, pass "
                            code { "--base-path" }
                            " and copy "
                            code { "index.html" }
                            " to "
                            code { "404.html" }
                            " so deep links like "
                            code { "/docs/button" }
                            " resolve on refresh."
                        }
                        CodePanel { label: "terminal", code: DX_COMMANDS }
                    }
                    Separator { decorative: true, class: "docs-section-sep" }
                    section {
                        h2 { id: "motion", "06 / Motion & reduced motion" }
                        p {
                            "A single shared "
                            code { "requestAnimationFrame" }
                            " loop drives springs, morphing outlines, and travelling selection surfaces. System "
                            code { "prefers-reduced-motion: reduce" }
                            ", hidden tabs, and Motion Off settle immediately in the final resting state."
                        }
                        Alert {
                            variant: AlertVariant::Info,
                            presentation: Some(AlertPresentation::Note),
                            AlertBody {
                                AlertTitle { "Tune the live motion engine" }
                                AlertDescription { "Adjust flow preset, speed, and morph categories across the entire site." }
                                div { style: "margin-top:var(--s-2)",
                                    DocsMotionPanel { label: "Open motion settings" }
                                }
                            }
                        }
                    }
                }
            }
            aside { class: "docs-contents",
                ReadingTrail { items: toc_items, offset: 64.0 }
            }
        }
    }
}
