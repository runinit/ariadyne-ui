//! Docs-only curated responsive block recipes built with `Stack`, `Inline`, `Grid`, and
//! `Container`. These editable RSX recipes are intentionally not compiled into
//! `ariadyne_ui::blocks`.

mod faq;
mod footers;
mod headers;
mod integrations;
mod login;
mod sidenav;

use crate::{
    code_panel::CodePanel,
    pages::component::DocsIntroArtwork,
    route::{Route, route_slot},
};
use ariadyne_ui::{
    Slot,
    theme::{Density, ThemeMode, ThemeScope, use_theme},
    ui::{
        AnimatedIcon, Badge, BadgeSize, BadgeVariant, Breadcrumb, BreadcrumbItem, BreadcrumbLink,
        BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator, ButtonGroup, ButtonGroupItem, Card,
        CardContent, CardDescription, CardHeader, CardSize, CardTitle, CardVariant, Display,
        IconSize, Inline, LayoutAlign, LayoutJustify, PatternBackground, PatternBackgroundVariant,
        Separator, ShapeArtworkTone, Space, Stack, Tabs, TabsContent, TabsList, TabsTrigger,
        TabsVariant, Toolbar, ToolbarGroup, ToolbarSeparator, icons,
    },
};
use dioxus::prelude::*;

/// Static metadata and copyable RSX source for a curated responsive block recipe.
pub(crate) struct Recipe {
    /// Unique recipe identifier and filename stem for the copyable RSX tab.
    pub(crate) id: &'static str,
    /// Human-readable family label matching the filter strip.
    pub(crate) family: &'static str,
    /// Short title displayed in the recipe card header.
    pub(crate) title: &'static str,
    /// Concise summary describing the layout structure and interactions.
    pub(crate) summary: &'static str,
    /// Editable RSX snippet shown in the `RSX` tab.
    pub(crate) code: &'static str,
}

const FAMILIES: &[(&str, &str)] = &[
    ("All", "All"),
    ("Login", "Login"),
    ("Sidenav", "Sidenav"),
    ("Headers", "Headers"),
    ("Footers", "Footers"),
    ("FAQ", "FAQ"),
    ("Integrations", "Integrations"),
];

fn all_recipes() -> impl Iterator<Item = &'static Recipe> {
    login::RECIPES
        .iter()
        .chain(sidenav::RECIPES.iter())
        .chain(headers::RECIPES.iter())
        .chain(footers::RECIPES.iter())
        .chain(faq::RECIPES.iter())
        .chain(integrations::RECIPES.iter())
}

fn render_recipe(recipe: &Recipe) -> Element {
    match recipe.family {
        "Login" => login::render(recipe.id),
        "Sidenav" => sidenav::render(recipe.id),
        "Headers" => headers::render(recipe.id),
        "Footers" => footers::render(recipe.id),
        "FAQ" => faq::render(recipe.id),
        "Integrations" => integrations::render(recipe.id),
        _ => rsx! {},
    }
}

/// Top-level `/recipes` docs showcase with family filters and live `ThemeScope` controls.
#[component]
pub(crate) fn Recipes() -> Element {
    let initial_mode = use_theme()
        .map(|ctx| *ctx.mode.peek())
        .unwrap_or(ThemeMode::Light);
    let mut selected_family = use_signal(|| Some("All".to_string()));
    let mut mode_choice = use_signal(move || initial_mode);
    let mut density_choice = use_signal(|| Density::Standard);
    let mut mobile_viewport = use_signal(|| false);

    let scope_mode = use_memo(move || Some(mode_choice()));
    let scope_density = use_memo(move || Some(density_choice()));

    let active_family = selected_family().unwrap_or_else(|| "All".to_string());
    let visible: Vec<&'static Recipe> = all_recipes()
        .filter(|recipe| active_family == "All" || recipe.family == active_family)
        .collect();
    let total_count = all_recipes().count();

    let viewport_attr = if mobile_viewport() { "mobile" } else { "full" };
    let viewport_style = if mobile_viewport() {
        "width:100%;max-width:390px;margin-inline:auto;min-width:0"
    } else {
        "width:100%;min-width:0"
    };

    rsx! {
        div { class: "docs-recipes-page",
            Stack { gap: Space::Lg,
                header { class: "docs-intro docs-intro--compact",
                    Breadcrumb {
                        BreadcrumbList {
                            BreadcrumbItem {
                                BreadcrumbLink {
                                    r#as: move |slot: Slot| route_slot(Route::Landing {}, slot, None),
                                    "Home"
                                }
                            }
                            BreadcrumbSeparator {}
                            BreadcrumbItem { BreadcrumbPage { "Recipes" } }
                        }
                    }
                    Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: true,
                        Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm,
                            "{total_count} docs-only recipes"
                        }
                        Badge { variant: BadgeVariant::Cream, size: BadgeSize::Sm,
                            "Not in ariadyne_ui::blocks"
                        }
                    }
                    Display { "Responsive block recipes" }
                    p {
                        "Curated, editable RSX recipes composed with Stack, Inline, Grid, and Container alongside core primitives. Copy and adapt them directly into your app; they are docs-only and not compiled into ariadyne_ui::blocks."
                    }
                    DocsIntroArtwork { seed: "recipes".to_string(), tone: ShapeArtworkTone::Yellow }
                }

                Card { size: CardSize::Sm, variant: CardVariant::Panel, class: "docs-recipes-filters",
                    Stack { gap: Space::Md,
                        Inline {
                            justify: Some(LayoutJustify::Between),
                            align: Some(LayoutAlign::Center),
                            gap: Space::Md,
                            wrap: true,
                            ButtonGroup {
                                aria_label: "Filter recipes by family",
                                value: selected_family,
                                on_value_change: move |next: Option<String>| {
                                    if let Some(val) = next {
                                        selected_family.set(Some(val));
                                    }
                                },
                                for (value, label) in FAMILIES {
                                    ButtonGroupItem { key: "{value}", value: "{value}", "{label}" }
                                }
                            }
                            Badge { variant: BadgeVariant::Default, size: BadgeSize::Sm,
                                "{visible.len()} shown"
                            }
                        }
                        Separator { decorative: true }
                        Toolbar {
                            class: "docs-recipes-toolbar",
                            aria_label: "Live recipe presentation controls",
                            ToolbarGroup { aria_label: "Color mode",
                                ButtonGroup {
                                    aria_label: "Color mode",
                                    value: Some(mode_choice().as_str().to_string()),
                                    on_value_change: move |next: Option<String>| {
                                        if let Some(val) = next {
                                            mode_choice.set(if val == "dark" {
                                                ThemeMode::Dark
                                            } else {
                                                ThemeMode::Light
                                            });
                                        }
                                    },
                                    ButtonGroupItem { value: "light",
                                        AnimatedIcon { icon: icons::SUN, size: IconSize::Sm }
                                        "Light"
                                    }
                                    ButtonGroupItem { value: "dark",
                                        AnimatedIcon { icon: icons::MOON, size: IconSize::Sm }
                                        "Dark"
                                    }
                                }
                            }
                            ToolbarSeparator {}
                            ToolbarGroup { aria_label: "Layout density",
                                ButtonGroup {
                                    aria_label: "Layout density",
                                    value: Some(density_choice().as_str().to_string()),
                                    on_value_change: move |next: Option<String>| {
                                        if let Some(val) = next {
                                            density_choice.set(if val == "compact" {
                                                Density::Compact
                                            } else {
                                                Density::Standard
                                            });
                                        }
                                    },
                                    ButtonGroupItem { value: "standard",
                                        AnimatedIcon { icon: icons::LAYOUT_LIST, size: IconSize::Sm }
                                        "Standard"
                                    }
                                    ButtonGroupItem { value: "compact", "Compact" }
                                }
                            }
                            ToolbarSeparator {}
                            ToolbarGroup { aria_label: "Preview width",
                                ButtonGroup {
                                    aria_label: "Preview width",
                                    value: Some(if mobile_viewport() { "mobile" } else { "full" }.to_string()),
                                    on_value_change: move |next: Option<String>| {
                                        if let Some(val) = next {
                                            mobile_viewport.set(val == "mobile");
                                        }
                                    },
                                    ButtonGroupItem { value: "full",
                                        AnimatedIcon { icon: icons::MONITOR, size: IconSize::Sm }
                                        "Full"
                                    }
                                    ButtonGroupItem { value: "mobile",
                                        AnimatedIcon { icon: icons::SMARTPHONE, size: IconSize::Sm }
                                        "390px"
                                    }
                                }
                            }
                        }
                    }
                }

                ThemeScope {
                    class: "docs-recipes-stage",
                    mode: scope_mode,
                    density: scope_density,
                    PatternBackground {
                        variant: PatternBackgroundVariant::Grid,
                        spacing: 28.0,
                        opacity: 0.10,
                        class: "docs-stage-pattern",
                    }
                    div {
                        class: "docs-preview-viewport",
                        "data-viewport": viewport_attr,
                        style: "{viewport_style}",
                        Stack { gap: Space::Lg,
                            for recipe in visible {
                                Card {
                                    key: "{recipe.id}",
                                    variant: CardVariant::Default,
                                    class: "docs-recipe-card",
                                    CardHeader {
                                        Stack { gap: Space::Xs, style: "width:100%",
                                            Inline {
                                                justify: Some(LayoutJustify::Between),
                                                align: Some(LayoutAlign::Center),
                                                gap: Space::Sm,
                                                wrap: true,
                                                CardTitle { "{recipe.title}" }
                                                Badge { variant: BadgeVariant::BlueSoft, size: BadgeSize::Sm,
                                                    "{recipe.family}"
                                                }
                                            }
                                            CardDescription { "{recipe.summary}" }
                                        }
                                    }
                                    CardContent {
                                        Tabs {
                                            default_value: "preview",
                                            variant: TabsVariant::Pills,
                                            Stack { gap: Space::Md,
                                                TabsList { aria_label: "{recipe.title} mode",
                                                    TabsTrigger { value: "preview",
                                                        AnimatedIcon { icon: icons::EYE, size: IconSize::Sm }
                                                        "Preview"
                                                    }
                                                    TabsTrigger { value: "rsx",
                                                        AnimatedIcon { icon: icons::CODE, size: IconSize::Sm }
                                                        "RSX"
                                                    }
                                                }
                                                TabsContent { value: "preview",
                                                    {render_recipe(recipe)}
                                                }
                                                TabsContent { value: "rsx",
                                                    CodePanel {
                                                        label: format!("{}.rs", recipe.id),
                                                        code: recipe.code.to_string(),
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
