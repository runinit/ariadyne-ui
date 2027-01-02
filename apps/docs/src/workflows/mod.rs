//! Slice 3A reference workflows showcase hosted at `/workflows` under one live `ThemeScope`.

mod dashboard;
mod feedback;
mod login;
mod multi_step_form;
mod order;
mod releases;
mod resources;
mod watchlist;

use crate::{
    examples::workflow_custom_theme,
    pages::component::DocsIntroArtwork,
    route::{Route, route_slot},
};
use ariadyne_ui::{
    Slot,
    motion::BROWSER,
    theme::{Density, MotionPolicy, ROSE_PINE_ATTRIBUTION, ThemeMode, ThemeScope, use_theme},
    ui::{
        AnimatedIcon, Badge, BadgeSize, BadgeVariant, Breadcrumb, BreadcrumbItem, BreadcrumbLink,
        BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator, Button, ButtonGroup, ButtonGroupItem,
        ButtonSize, ButtonVariant, Card, CardSize, CardVariant, Dialog, DialogClose, DialogContent,
        DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger, Display,
        IconSize, PatternBackground, PatternBackgroundVariant, ShapeArtworkTone, SurfaceStyle,
        Tabs, TabsContent, TabsList, TabsTrigger, TabsVariant, Toolbar, ToolbarGroup,
        ToolbarSeparator, ToolbarToggle, icons,
    },
};
use dioxus::prelude::*;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum WorkflowThemeChoice {
    #[default]
    Paper,
    Tide,
    Grove,
    Clay,
    Orchid,
    Graphite,
    RosePine,
    RosePineMoon,
    AtelierCustom,
}

impl WorkflowThemeChoice {
    fn as_str(self) -> &'static str {
        match self {
            Self::Paper => "paper",
            Self::Tide => "tide",
            Self::Grove => "grove",
            Self::Clay => "clay",
            Self::Orchid => "orchid",
            Self::Graphite => "graphite",
            Self::RosePine => "rose-pine",
            Self::RosePineMoon => "rose-pine-moon",
            Self::AtelierCustom => "atelier-custom",
        }
    }

    fn from_str(raw: &str) -> Option<Self> {
        match raw {
            "paper" => Some(Self::Paper),
            "tide" => Some(Self::Tide),
            "grove" => Some(Self::Grove),
            "clay" => Some(Self::Clay),
            "orchid" => Some(Self::Orchid),
            "graphite" => Some(Self::Graphite),
            "rose-pine" => Some(Self::RosePine),
            "rose-pine-moon" => Some(Self::RosePineMoon),
            "atelier-custom" => Some(Self::AtelierCustom),
            _ => None,
        }
    }

    fn theme_id(self) -> Option<&'static str> {
        match self {
            Self::Paper => Some("paper"),
            Self::Tide => Some("tide"),
            Self::Grove => Some("grove"),
            Self::Clay => Some("clay"),
            Self::Orchid => Some("orchid"),
            Self::Graphite => Some("graphite"),
            Self::RosePine => Some("rose-pine"),
            Self::RosePineMoon => Some("rose-pine-moon"),
            Self::AtelierCustom => None,
        }
    }
}

/// Top-level `/workflows` route wrapping the reference workflows in a live `ThemeScope`.
#[component]
pub(crate) fn Workflows() -> Element {
    let custom_spec = use_hook(workflow_custom_theme);
    let extra_themes = use_signal(|| vec![custom_spec.clone()]);
    let initial_mode = use_theme()
        .map(|ctx| *ctx.mode.peek())
        .unwrap_or(ThemeMode::Light);

    let mut theme_choice = use_signal(|| WorkflowThemeChoice::Paper);
    let mut mode_choice = use_signal(move || initial_mode);
    let mut density_choice = use_signal(|| Density::Standard);
    let mut motion_choice = use_signal(|| MotionPolicy::Inherit);
    let mut cut_primary = use_signal(|| false);
    let mut scope_cut = use_signal(|| false);
    let active_tab = use_signal(|| "dashboard".to_string());

    let custom_for_memo = custom_spec.clone();
    let scope_theme = use_memo(move || {
        (theme_choice() == WorkflowThemeChoice::AtelierCustom).then(|| custom_for_memo.clone())
    });
    let scope_theme_id = use_memo(move || theme_choice().theme_id().map(ToString::to_string));
    let scope_mode = use_memo(move || Some(mode_choice()));
    let scope_density = use_memo(move || Some(density_choice()));
    let scope_motion = use_memo(move || Some(motion_choice()));
    let scope_surface = use_memo(move || scope_cut().then(|| SurfaceStyle::cut_diagonal(8.0)));

    rsx! {
        div { class: "wf-page",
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
                        BreadcrumbItem { BreadcrumbPage { "Workflows" } }
                    }
                }
                Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm, "8 interactive workflows" }
                Display { "Reference workflows" }
                p {
                    "Try eight workflows with live theme, density, motion and surface controls. Switch settings while editing to see how drafts and selections persist."
                }
                DocsIntroArtwork { seed: "workflows".to_string(), tone: ShapeArtworkTone::Blue }
            }

            Card {
                variant: CardVariant::Panel,
                size: CardSize::Sm,
                class: "wf-pres-card",
                "data-testid": "wf-presentation-bar",
                aria_label: "Live presentation controls",
                div { class: "wf-pres-row",
                    span { class: "wf-pres-label", "Theme" }
                    ButtonGroup {
                        class: "wf-pres-theme-group",
                        aria_label: "Theme",
                        value: Some(theme_choice().as_str().to_string()),
                        on_value_change: move |next: Option<String>| {
                            if let Some(val) = next
                                && let Some(choice) = WorkflowThemeChoice::from_str(&val)
                            {
                                theme_choice.set(choice);
                            }
                        },
                        ButtonGroupItem { value: "paper", "data-testid": "wf-theme-paper", "Paper" }
                        ButtonGroupItem { value: "tide", "data-testid": "wf-theme-tide", "Tide" }
                        ButtonGroupItem { value: "grove", "data-testid": "wf-theme-grove", "Grove" }
                        ButtonGroupItem { value: "clay", "data-testid": "wf-theme-clay", "Clay" }
                        ButtonGroupItem { value: "orchid", "data-testid": "wf-theme-orchid", "Orchid" }
                        ButtonGroupItem { value: "graphite", "data-testid": "wf-theme-graphite", "Graphite" }
                        ButtonGroupItem { value: "rose-pine", "data-testid": "wf-theme-rose-pine", "Rosé Pine" }
                        ButtonGroupItem { value: "rose-pine-moon", "data-testid": "wf-theme-rose-pine-moon", "Rosé Pine Moon" }
                        ButtonGroupItem { value: "atelier-custom", "data-testid": "wf-theme-custom", "Atelier (custom)" }
                    }
                }

                Toolbar {
                    class: "wf-pres-toolbar",
                    aria_label: "Mode, density, motion, and surface",
                    ToolbarGroup { aria_label: "Mode",
                        ButtonGroup {
                            aria_label: "Mode",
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
                            ButtonGroupItem { value: "light", "data-testid": "wf-mode-light",
                                AnimatedIcon { icon: icons::SUN, size: IconSize::Sm }
                                "Light"
                            }
                            ButtonGroupItem { value: "dark", "data-testid": "wf-mode-dark",
                                AnimatedIcon { icon: icons::MOON, size: IconSize::Sm }
                                "Dark"
                            }
                        }
                    }
                    ToolbarSeparator {}
                    ToolbarGroup { aria_label: "Density",
                        ButtonGroup {
                            aria_label: "Density",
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
                            ButtonGroupItem { value: "standard", "data-testid": "wf-density-standard", "Standard" }
                            ButtonGroupItem { value: "compact", "data-testid": "wf-density-compact", "Compact" }
                        }
                    }
                    ToolbarSeparator {}
                    ToolbarGroup { aria_label: "Motion policy",
                        ButtonGroup {
                            aria_label: "Motion policy",
                            value: Some(motion_choice().as_str().to_string()),
                            on_value_change: move |next: Option<String>| {
                                if let Some(val) = next {
                                    motion_choice.set(match val.as_str() {
                                        "subtle" => MotionPolicy::Subtle,
                                        "reduced" => MotionPolicy::Reduced,
                                        _ => MotionPolicy::Inherit,
                                    });
                                }
                            },
                            ButtonGroupItem { value: "inherit", "data-testid": "wf-motion-inherit", "Inherit" }
                            ButtonGroupItem { value: "subtle", "data-testid": "wf-motion-subtle", "Subtle" }
                            ButtonGroupItem { value: "reduced", "data-testid": "wf-motion-reduced", "Reduced" }
                        }
                    }
                    ToolbarSeparator {}
                    ToolbarGroup { aria_label: "Surface treatment",
                        ToolbarToggle {
                            "data-testid": "wf-surface-cut-toggle",
                            pressed: cut_primary,
                            on_pressed_change: move |next: bool| cut_primary.set(next),
                            "Cut primary CTA"
                        }
                        ToolbarToggle {
                            "data-testid": "wf-surface-scope-cut",
                            pressed: scope_cut,
                            on_pressed_change: move |next: bool| scope_cut.set(next),
                            "Scope cut (8px)"
                        }
                    }
                }
            }

            ThemeScope {
                "data-testid": "wf-theme-scope",
                class: "wf-scope-stage",
                theme: scope_theme,
                theme_id: scope_theme_id,
                mode: scope_mode,
                density: scope_density,
                motion: scope_motion,
                surface: scope_surface,
                extra_themes,
                PatternBackground {
                    variant: PatternBackgroundVariant::Dots,
                    spacing: 24.0,
                    opacity: 0.12,
                    class: "docs-stage-pattern",
                }
                WorkflowWorkspace { active_tab, cut_primary }
            }
        }
    }
}

#[component]
fn WorkflowWorkspace(mut active_tab: Signal<String>, cut_primary: ReadSignal<bool>) -> Element {
    let mut visited = use_signal(|| {
        let mut set = HashSet::new();
        set.insert("dashboard".to_string());
        set
    });
    let theme_ctx = use_theme();
    let active_theme_id = theme_ctx
        .map(|ctx| (ctx.active_theme_id)())
        .unwrap_or_else(|| "paper".to_string());
    let active_variant_id = theme_ctx
        .map(|ctx| (ctx.resolved)().variant_id)
        .unwrap_or_else(|| "paper-light".to_string());
    let active_mode = theme_ctx
        .map(|ctx| (ctx.mode)().as_str())
        .unwrap_or("light");
    let active_density = theme_ctx
        .map(|ctx| (ctx.density)().as_str())
        .unwrap_or("standard");
    let active_motion = theme_ctx
        .map(|ctx| (ctx.motion)().as_str())
        .unwrap_or("inherit");
    let active_surface =
        theme_ctx
            .and_then(|ctx| (ctx.surface)())
            .map_or("surface: default", |surface| {
                if surface.uses_polygon_face() {
                    "surface: cut-8px"
                } else {
                    "surface: custom"
                }
            });
    let current = active_tab();

    rsx! {
        Toolbar { class: "wf-scope-header", aria_label: "Active presentation scope",
            div { class: "wf-scope-readout", "data-testid": "wf-active-scope-readout", role: "status", aria_live: "polite",
                Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm, "{active_theme_id}" }
                span { class: "wf-scope-summary",
                    "variant: {active_variant_id} · mode: {active_mode} · density: {active_density} · motion: {active_motion} · {active_surface}"
                }
            }
            Dialog {
                DialogTrigger {
                    r#as: move |slot: Slot| rsx! {
                        Button {
                            "data-testid": "wf-scope-dialog-trigger",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            attributes: slot.attributes,
                            AnimatedIcon { icon: icons::LAYERS, size: IconSize::Sm }
                            {slot.children}
                        }
                    },
                    "Scope modal"
                }
                DialogContent {
                    "data-testid": "wf-scope-dialog-content",
                    show_close_button: true,
                    DialogHeader {
                        DialogTitle { "Scoped presentation" }
                        DialogDescription { "Overlays inherit the active ThemeScope surface geometry." }
                    }
                    DialogFooter {
                        DialogClose {
                            r#as: move |slot: Slot| rsx! {
                                Button {
                                    "data-testid": "wf-scope-dialog-close",
                                    variant: ButtonVariant::Outline,
                                    size: ButtonSize::Sm,
                                    attributes: slot.attributes,
                                    {slot.children}
                                }
                            },
                            "Close"
                        }
                    }
                }
            }
        }

        Tabs {
            class: "wf-tabs",
            value: active_tab,
            on_value_change: move |next: String| {
                if !visited.peek().contains(&next) {
                    visited.write().insert(next.clone());
                }
                active_tab.set(next);
            },
            variant: TabsVariant::Pills,
            TabsList {
                class: "wf-tabs-list",
                "data-testid": "wf-tabs-list",
                aria_label: "Reference workflows",
                TabsTrigger {
                    "data-testid": "wf-tab-dashboard",
                    value: "dashboard".to_string(),
                    AnimatedIcon { icon: icons::ACTIVITY, size: IconSize::Sm }
                    "Standard dashboard"
                }
                TabsTrigger {
                    "data-testid": "wf-tab-order",
                    value: "order".to_string(),
                    AnimatedIcon { icon: icons::SHOPPING_CART, size: IconSize::Sm }
                    "Order"
                }
                TabsTrigger {
                    "data-testid": "wf-tab-login",
                    value: "login".to_string(),
                    AnimatedIcon { icon: icons::LOG_IN, size: IconSize::Sm }
                    "Login"
                }
                TabsTrigger {
                    "data-testid": "wf-tab-multi-step",
                    value: "multi-step".to_string(),
                    AnimatedIcon { icon: icons::LIST_CHECKS, size: IconSize::Sm }
                    "Multi-step form"
                }
                TabsTrigger {
                    "data-testid": "wf-tab-watchlist",
                    value: "watchlist".to_string(),
                    AnimatedIcon { icon: icons::TRENDING_UP, size: IconSize::Sm }
                    "Watchlist (10k)"
                }
                TabsTrigger {
                    "data-testid": "wf-tab-resources",
                    value: "resources",
                    AnimatedIcon { icon: icons::SERVER, size: IconSize::Sm }
                    "Resources"
                }
                TabsTrigger {
                    "data-testid": "wf-tab-feedback",
                    value: "feedback",
                    AnimatedIcon { icon: icons::MESSAGE_SQUARE, size: IconSize::Sm }
                    "Feedback"
                }
                TabsTrigger {
                    "data-testid": "wf-tab-releases",
                    value: "releases",
                    AnimatedIcon { icon: icons::ROCKET, size: IconSize::Sm }
                    "Releases"
                }
            }

            TabsContent {
                class: "wf-tab-panel",
                value: "dashboard".to_string(),
                force_mount: true,
                hidden: current != "dashboard",
                if !BROWSER || visited.read().contains("dashboard") {
                    dashboard::DashboardWorkflow { cut_primary }
                }
            }
            TabsContent {
                class: "wf-tab-panel",
                value: "order".to_string(),
                force_mount: true,
                hidden: current != "order",
                if !BROWSER || visited.read().contains("order") {
                    order::OrderWorkflow { cut_primary }
                }
            }
            TabsContent {
                class: "wf-tab-panel",
                value: "login".to_string(),
                force_mount: true,
                hidden: current != "login",
                if !BROWSER || visited.read().contains("login") {
                    login::LoginWorkflow { cut_primary }
                }
            }
            TabsContent {
                class: "wf-tab-panel",
                value: "multi-step".to_string(),
                force_mount: true,
                hidden: current != "multi-step",
                if !BROWSER || visited.read().contains("multi-step") {
                    multi_step_form::MultiStepFormWorkflow { cut_primary }
                }
            }
            TabsContent {
                class: "wf-tab-panel",
                value: "watchlist".to_string(),
                force_mount: true,
                hidden: current != "watchlist",
                if !BROWSER || visited.read().contains("watchlist") {
                    watchlist::WatchlistWorkflow { cut_primary, active: current == "watchlist" }
                }
            }
            TabsContent {
                class: "wf-tab-panel",
                value: "resources",
                force_mount: true,
                hidden: current != "resources",
                if !BROWSER || visited.read().contains("resources") {
                    resources::ResourcesWorkflow {}
                }
            }
            TabsContent {
                class: "wf-tab-panel",
                value: "feedback",
                force_mount: true,
                hidden: current != "feedback",
                if !BROWSER || visited.read().contains("feedback") {
                    feedback::FeedbackWorkflow { cut_primary }
                }
            }
            TabsContent {
                class: "wf-tab-panel",
                value: "releases",
                force_mount: true,
                hidden: current != "releases",
                if !BROWSER || visited.read().contains("releases") {
                    releases::ReleasesWorkflow {}
                }
            }
        }

        p { class: "wf-attribution", "{ROSE_PINE_ATTRIBUTION}" }
    }
}
