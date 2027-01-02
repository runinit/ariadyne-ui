//! Shared brand mark, landing header, and footer.

use crate::{
    motion_panel::DocsMotionPanel,
    route::{Route, route_href, route_slot},
    search::use_docs_search,
    theme::ThemeControl,
};
use ariadyne_ui::{
    Slot,
    ui::{
        AnimatedIcon, Button, ButtonSize, ButtonVariant, Card, CardSize, CardVariant, IconSize,
        LivingLink, LivingLinkDirection, LivingLinkTreatment, MotionPresence, MotionSurface,
        PresencePreset, Separator, Shape, ShapeName, icons,
    },
};
use dioxus::prelude::*;

/// Upstream brand mark (`0` seed with hand-shaped inner contour).
const BRAND_PATH: &str = "M58 9C77 10 87 27 86 45C84 66 63 87 43 86C25 85 10 71 10 52C10 33 36 7 58 9ZM56 30C47 27 35 36 31 47C26 60 32 70 40 69C52 68 64 54 65 43C66 37 62 32 56 30Z";

/// Primary 2D seed mark inheriting `currentColor`.
#[component]
pub(crate) fn BrandMark(
    /// Optional extra CSS class.
    #[props(into, default = "docs-brand-mark".to_string())]
    class: String,
) -> Element {
    rsx! {
        svg {
            view_box: "0 0 96 96",
            width: "32",
            height: "32",
            fill: "currentColor",
            "aria-hidden": "true",
            "focusable": "false",
            class: "{class}",
            path { d: "{BRAND_PATH}", fill_rule: "evenodd" }
        }
    }
}

/// Top navigation bar for `/` and `/getting-started`.
#[component]
pub(crate) fn SiteHeader() -> Element {
    let mut mobile_open = use_signal(|| false);
    let search = use_docs_search();
    let current = use_route::<Route>();
    let home_href = route_href(&Route::Landing {});

    rsx! {
        a { class: "story-skip", href: "#story-main", "Skip to content" }
        header {
            class: "story-header",
            onkeydown: move |e: KeyboardEvent| {
                if e.key() == Key::Escape && *mobile_open.peek() {
                    e.prevent_default();
                    mobile_open.set(false);
                }
            },
            a {
                class: "story-brand",
                href: "{home_href}",
                onclick: move |e: MouseEvent| {
                    if e.modifiers().is_empty()
                        && e.trigger_button() == Some(dioxus::html::input_data::MouseButton::Primary)
                    {
                        e.prevent_default();
                        navigator().push(Route::Landing {});
                    }
                },
                span { class: "sr-only", "Ariadyne UI for Dioxus, home" }
                span { class: "launch-wordmark", aria_hidden: "true",
                    BrandMark {}
                    span { "00h" }
                }
                span { class: "story-brand-ui", aria_hidden: "true", "for Dioxus" }
            }
            nav { class: "story-nav", aria_label: "Main navigation",
                Button {
                    variant: if matches!(current, Route::Catalog {} | Route::Component { .. }) {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                    size: ButtonSize::Sm,
                    aria_current: matches!(current, Route::Catalog {} | Route::Component { .. }).then_some("page"),
                    r#as: move |slot: Slot| route_slot(Route::Catalog {}, slot, None),
                    "Components"
                }
                Button {
                    variant: if matches!(current, Route::Workflows {}) {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                    size: ButtonSize::Sm,
                    aria_current: matches!(current, Route::Workflows {}).then_some("page"),
                    r#as: move |slot: Slot| route_slot(Route::Workflows {}, slot, None),
                    "Workflows"
                }
                Button {
                    variant: if matches!(current, Route::WorkflowEditor {}) {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                    size: ButtonSize::Sm,
                    aria_current: matches!(current, Route::WorkflowEditor {}).then_some("page"),
                    r#as: move |slot: Slot| route_slot(Route::WorkflowEditor {}, slot, None),
                    "Graph"
                }
                Button {
                    variant: if matches!(current, Route::Recipes {}) {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                    size: ButtonSize::Sm,
                    aria_current: matches!(current, Route::Recipes {}).then_some("page"),
                    r#as: move |slot: Slot| route_slot(Route::Recipes {}, slot, None),
                    "Recipes"
                }
                Button {
                    variant: if matches!(current, Route::Hooks {}) {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                    size: ButtonSize::Sm,
                    aria_current: matches!(current, Route::Hooks {}).then_some("page"),
                    r#as: move |slot: Slot| route_slot(Route::Hooks {}, slot, None),
                    "Hooks"
                }
                Button {
                    variant: if matches!(current, Route::ThemeStudio {}) {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                    size: ButtonSize::Sm,
                    aria_current: matches!(current, Route::ThemeStudio {}).then_some("page"),
                    r#as: move |slot: Slot| route_slot(Route::ThemeStudio {}, slot, None),
                    "Studio"
                }
                Button {
                    variant: if matches!(current, Route::GettingStarted {}) {
                        ButtonVariant::Secondary
                    } else {
                        ButtonVariant::Ghost
                    },
                    size: ButtonSize::Sm,
                    aria_current: matches!(current, Route::GettingStarted {}).then_some("page"),
                    r#as: move |slot: Slot| route_slot(Route::GettingStarted {}, slot, None),
                    "Get started"
                }
            }
            div { class: "story-header-tools",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    aria_label: "Search components",
                    onclick: move |_| search.open_search(),
                    AnimatedIcon { icon: icons::SEARCH, size: IconSize::Sm }
                }
                DocsMotionPanel { icon_only: true }
                ThemeControl { show_label: true, responsive: true }
                Button {
                    class: "story-menu-trigger",
                    variant: ButtonVariant::Secondary,
                    size: ButtonSize::Sm,
                    aria_label: if mobile_open() { "Close navigation" } else { "Open navigation" },
                    aria_expanded: if mobile_open() { "true" } else { "false" },
                    onclick: move |_| mobile_open.toggle(),
                    AnimatedIcon {
                        icon: if mobile_open() { icons::X } else { icons::MENU },
                        size: IconSize::Sm,
                    }
                }
            }
        }
        MotionPresence { present: mobile_open(),
            MotionSurface { preset: PresencePreset::Rise,
                Card {
                    variant: CardVariant::Panel,
                    size: CardSize::Sm,
                    class: "story-mobile-nav",
                    nav {
                        aria_label: "Mobile navigation",
                        onkeydown: move |e: KeyboardEvent| {
                            if e.key() == Key::Escape && *mobile_open.peek() {
                                e.prevent_default();
                                mobile_open.set(false);
                            }
                        },
                        Button {
                            variant: ButtonVariant::Ghost,
                            full_width: true,
                            r#as: move |slot: Slot| {
                                route_slot(Route::Catalog {}, slot, Some(Callback::new(move |()| mobile_open.set(false))))
                            },
                            "Components"
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            full_width: true,
                            r#as: move |slot: Slot| {
                                route_slot(Route::Workflows {}, slot, Some(Callback::new(move |()| mobile_open.set(false))))
                            },
                            "Workflows"
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            full_width: true,
                            r#as: move |slot: Slot| {
                                route_slot(Route::WorkflowEditor {}, slot, Some(Callback::new(move |()| mobile_open.set(false))))
                            },
                            "Graph"
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            full_width: true,
                            r#as: move |slot: Slot| {
                                route_slot(Route::Recipes {}, slot, Some(Callback::new(move |()| mobile_open.set(false))))
                            },
                            "Recipes"
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            full_width: true,
                            r#as: move |slot: Slot| {
                                route_slot(Route::Hooks {}, slot, Some(Callback::new(move |()| mobile_open.set(false))))
                            },
                            "Hooks"
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            full_width: true,
                            r#as: move |slot: Slot| {
                                route_slot(Route::ThemeStudio {}, slot, Some(Callback::new(move |()| mobile_open.set(false))))
                            },
                            "Studio"
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            full_width: true,
                            r#as: move |slot: Slot| {
                                route_slot(Route::GettingStarted {}, slot, Some(Callback::new(move |()| mobile_open.set(false))))
                            },
                            "Get started"
                        }
                        Separator { decorative: true }
                        Button {
                            variant: ButtonVariant::Secondary,
                            full_width: true,
                            onclick: move |_| {
                                mobile_open.set(false);
                                search.open_search();
                            },
                            AnimatedIcon { icon: icons::SEARCH, size: IconSize::Sm }
                            "Search components (⌘K)"
                        }
                    }
                }
            }
        }
    }
}

/// Shared footer for `/` and `/getting-started`.
#[component]
pub(crate) fn SiteFooter(
    /// Omit the large closing wordmark on compact pages.
    #[props(default)]
    compact: bool,
) -> Element {
    rsx! {
        footer { class: "story-footer",
            Separator { decorative: true, class: "story-footer-sep" }
            if !compact {
                div { class: "story-footer-wordmark", aria_hidden: "true",
                    span { "Make it feel " em { "human." } }
                    Shape { name: ShapeName::Aster9 }
                }
            }
            div { class: "story-footer-row",
                span { "000h by Cojeev · Rust & Dioxus port · MIT licensed" }
                div { class: "story-footer-links",
                    Link { to: Route::Catalog {}, class: "story-link", "Components" }
                    Link { to: Route::Workflows {}, class: "story-link", "Workflows" }
                    Link { to: Route::WorkflowEditor {}, class: "story-link", "Graph" }
                    Link { to: Route::Recipes {}, class: "story-link", "Recipes" }
                    Link { to: Route::Hooks {}, class: "story-link", "Hooks" }
                    Link { to: Route::ThemeStudio {}, class: "story-link", "Studio" }
                    Link { to: Route::GettingStarted {}, class: "story-link", "Get started" }
                    LivingLink {
                        href: "https://github.com/runinit/ariadyne-ui",
                        direction: LivingLinkDirection::UpRight,
                        treatment: LivingLinkTreatment::UnderlineStart,
                        target: "_blank",
                        rel: "noopener noreferrer",
                        class: "story-living-link",
                        "GitHub"
                    }
                    LivingLink {
                        href: "https://github.com/luv-jeri/cojeev-ui",
                        direction: LivingLinkDirection::UpRight,
                        treatment: LivingLinkTreatment::Contour,
                        target: "_blank",
                        rel: "noopener noreferrer",
                        class: "story-living-link",
                        "Upstream"
                    }
                    DocsMotionPanel { label: "Motion settings" }
                }
            }
        }
    }
}
