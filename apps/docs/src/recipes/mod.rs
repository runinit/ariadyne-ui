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
    brand::{SiteFooter, SiteHeader},
    code_panel::CodePanel,
};
use ariadyne_ui::{
    theme::{Density, ThemeMode, ThemeScope, use_theme},
    ui::{
        Badge, BadgeSize, BadgeVariant, Button, ButtonGroup, ButtonGroupItem, ButtonSize,
        ButtonVariant, Card, CardContent, CardDescription, CardHeader, CardSize, CardTitle,
        CardVariant, Container, ContainerSize, Icon, IconSize, Inline, LayoutAlign, LayoutJustify,
        Separator, Space, Stack, Tabs, TabsContent, TabsList, TabsTrigger, TabsVariant, icons,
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
        div { class: "story-page",
            SiteHeader {}
            main { id: "recipes-main", class: "docs-recipes-page",
                Container { size: ContainerSize::Wide, padded: true,
                    Stack { gap: Space::Lg,
                        header {
                            Stack { gap: Space::Sm,
                                Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: true,
                                    Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm,
                                        "{total_count} docs-only recipes"
                                    }
                                    Badge { variant: BadgeVariant::Cream, size: BadgeSize::Sm,
                                        "Not in ariadyne_ui::blocks"
                                    }
                                }
                                h1 { style: "margin:0;font-size:var(--fs-display)", "Responsive block recipes" }
                                p { style: "margin:0;max-width:68ch;color:var(--v-text-2)",
                                    "Curated, editable RSX recipes composed with Stack, Inline, Grid, and Container alongside core primitives. Copy and adapt them directly into your app; they are docs-only and not compiled into ariadyne_ui::blocks."
                                }
                            }
                        }

                        Card { size: CardSize::Sm, variant: CardVariant::Cream,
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
                                Inline {
                                    justify: Some(LayoutJustify::Between),
                                    align: Some(LayoutAlign::Center),
                                    gap: Space::Md,
                                    wrap: true,
                                    role: "group",
                                    aria_label: "Live recipe presentation controls",
                                    Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: true, role: "group", aria_label: "Color mode",
                                        Button {
                                            size: ButtonSize::Sm,
                                            variant: if mode_choice() == ThemeMode::Light { ButtonVariant::Accent } else { ButtonVariant::Outline },
                                            aria_pressed: if mode_choice() == ThemeMode::Light { "true" } else { "false" },
                                            onclick: move |_| mode_choice.set(ThemeMode::Light),
                                            Icon { icon: icons::SUN, size: IconSize::Sm }
                                            "Light"
                                        }
                                        Button {
                                            size: ButtonSize::Sm,
                                            variant: if mode_choice() == ThemeMode::Dark { ButtonVariant::Accent } else { ButtonVariant::Outline },
                                            aria_pressed: if mode_choice() == ThemeMode::Dark { "true" } else { "false" },
                                            onclick: move |_| mode_choice.set(ThemeMode::Dark),
                                            Icon { icon: icons::MOON, size: IconSize::Sm }
                                            "Dark"
                                        }
                                    }
                                    Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: true, role: "group", aria_label: "Layout density",
                                        Button {
                                            size: ButtonSize::Sm,
                                            variant: if density_choice() == Density::Standard { ButtonVariant::Accent } else { ButtonVariant::Outline },
                                            aria_pressed: if density_choice() == Density::Standard { "true" } else { "false" },
                                            onclick: move |_| density_choice.set(Density::Standard),
                                            Icon { icon: icons::LAYOUT_LIST, size: IconSize::Sm }
                                            "Standard"
                                        }
                                        Button {
                                            size: ButtonSize::Sm,
                                            variant: if density_choice() == Density::Compact { ButtonVariant::Accent } else { ButtonVariant::Outline },
                                            aria_pressed: if density_choice() == Density::Compact { "true" } else { "false" },
                                            onclick: move |_| density_choice.set(Density::Compact),
                                            "Compact"
                                        }
                                    }
                                    Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: true, role: "group", aria_label: "Preview width",
                                        Button {
                                            size: ButtonSize::Sm,
                                            variant: if !mobile_viewport() { ButtonVariant::Accent } else { ButtonVariant::Outline },
                                            aria_pressed: if !mobile_viewport() { "true" } else { "false" },
                                            onclick: move |_| mobile_viewport.set(false),
                                            Icon { icon: icons::MONITOR, size: IconSize::Sm }
                                            "Full"
                                        }
                                        Button {
                                            size: ButtonSize::Sm,
                                            variant: if mobile_viewport() { ButtonVariant::Accent } else { ButtonVariant::Outline },
                                            aria_pressed: if mobile_viewport() { "true" } else { "false" },
                                            onclick: move |_| mobile_viewport.set(true),
                                            Icon { icon: icons::SMARTPHONE, size: IconSize::Sm }
                                            "390px"
                                        }
                                    }
                                }
                            }
                        }

                        ThemeScope {
                            class: "docs-recipes-stage",
                            mode: scope_mode,
                            density: scope_density,
                            div {
                                class: "docs-preview-viewport",
                                "data-viewport": viewport_attr,
                                style: "{viewport_style}",
                                Stack { gap: Space::Lg,
                                    for recipe in visible {
                                        Card {
                                            key: "{recipe.id}",
                                            variant: CardVariant::Panel,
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
                                                                Icon { icon: icons::EYE, size: IconSize::Sm }
                                                                "Preview"
                                                            }
                                                            TabsTrigger { value: "rsx",
                                                                Icon { icon: icons::CODE, size: IconSize::Sm }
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
            SiteFooter { compact: true }
        }
    }
}
