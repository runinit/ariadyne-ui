//! Getting started guide for Rust & Dioxus consumers.

use crate::{
    brand::{SiteFooter, SiteHeader},
    code_panel::CodePanel,
    motion_panel::DocsMotionPanel,
    route::{Route, route_slot},
    theme::ThemeControl,
};
use cojeev_ui::{
    Slot,
    ui::{Badge, BadgeVariant, Button, ButtonVariant, Icon, IconSize, icons},
};
use dioxus::prelude::*;

const CARGO_TOML: &str = r#"[dependencies]
cojeev-ui = { path = "crates/cojeev-ui" }
dioxus = { version = "=0.7.10", default-features = false, features = [
    "minimal", "lib", "devtools", "logger", "web",
] }"#;

const STYLES_SNIPPET: &str = r#"use cojeev_ui::CojeevStyles;
use dioxus::prelude::*;

#[component]
fn App() -> Element {
    rsx! {
        // Links the bundled CSS and bundled variable fonts from <head>.
        CojeevStyles {}
        main { "Hello, Cojeev!" }
    }
}"#;

const FIRST_BUTTON: &str = r#"use cojeev_ui::ui::{Button, ButtonVariant};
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

const DARK_MODE_SNIPPET: &str = r#"use cojeev_ui::motion::theme_transition::{
    ThemeChangeDetails, ThemeMode, ThemeRevealOptions, apply_theme,
};
use cojeev_ui::ui::ThemeToggle;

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
dx build --package docs --web --release --base-path /cojeev-dioxus"#;

#[component]
pub(crate) fn GettingStarted() -> Element {
    let mut presses = use_signal(|| 0u32);

    rsx! {
        div { class: "story-page",
            SiteHeader {}
            main { id: "story-main", class: "launch-guide",
                header {
                    Badge { variant: BadgeVariant::PinkSoft, "A small beginning" }
                    h1 { "Make something yours." }
                    p {
                        "Add cojeev-ui to a Dioxus 0.7.10 web app, mount one stylesheet component, and render organic, accessible controls directly in Rust."
                    }
                }
                div { class: "launch-prose",
                    section {
                        h2 { id: "prepare-your-project", "01 / Add cojeev-ui to Cargo.toml" }
                        p {
                            "cojeev-ui ships its plain CSS bundle, variable fonts (DM Sans and Bricolage Grotesque), icons, and motion engine inside a single crate. No Node.js, Tailwind, or PostCSS setup is required."
                        }
                        CodePanel { label: "Cargo.toml", code: CARGO_TOML }
                    }
                    section {
                        h2 { id: "mount-styles", "02 / Mount CojeevStyles {{}}" }
                        p {
                            "Render "
                            code { "CojeevStyles {{}}" }
                            " once near the root of your app. Dioxus links the bundled stylesheet from "
                            code { "<head>" }
                            " so controls paint with their final tokens and fonts on the first frame."
                        }
                        CodePanel { label: "src/main.rs", code: STYLES_SNIPPET }
                    }
                    section {
                        h2 { id: "first-component", "03 / Render your first component" }
                        p {
                            "Start with a button. Every component uses strongly typed variant enums, forwards global attributes cleanly, and chains event handlers through "
                            code { "attributes::merge" }
                            "."
                        }
                        div { class: "launch-first-preview",
                            Button {
                                variant: ButtonVariant::Accent,
                                onclick: move |_| presses += 1,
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
                                Icon { icon: icons::ARROW_UP_RIGHT, size: IconSize::Sm }
                            }
                        }
                        CodePanel { label: "src/save_action.rs", code: FIRST_BUTTON }
                    }
                    section {
                        h2 { id: "dark-mode", "04 / Dark mode & ThemeToggle" }
                        p {
                            "Light and dark palettes share the same spacing, radii, and typography tokens. Toggle "
                            code { "data-mode=\"dark\"" }
                            " on "
                            code { "document.documentElement" }
                            ", or wire "
                            code { "ThemeToggle" }
                            " to "
                            code { "apply_theme" }
                            " for an organic View Transition reveal."
                        }
                        div { class: "docs-paper-pair", aria_hidden: "true",
                            span { "Aa" small { "Paper (light)" } }
                            span { "Aa" small { "After hours (dark)" } }
                        }
                        div { class: "launch-guide-note",
                            p { "Try the live theme switch right here:" }
                            div {
                                ThemeControl { show_label: true }
                            }
                        }
                        CodePanel { label: "src/theme.rs", code: DARK_MODE_SNIPPET }
                    }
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
                    section {
                        h2 { id: "motion", "06 / Motion & reduced motion" }
                        p {
                            "A single shared "
                            code { "requestAnimationFrame" }
                            " loop drives springs, morphing outlines, and travelling selection surfaces. System "
                            code { "prefers-reduced-motion: reduce" }
                            ", hidden tabs, and Motion Off settle immediately in the final resting state."
                        }
                        div { class: "launch-guide-note",
                            p { "Tune the live motion preset, speed, and morph categories across the entire site:" }
                            div {
                                DocsMotionPanel { label: "Open motion settings" }
                            }
                        }
                    }
                }
            }
            SiteFooter {}
        }
    }
}
