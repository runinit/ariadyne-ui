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
    brand::{SiteFooter, SiteHeader},
    examples::workflow_custom_theme,
};
use ariadyne_ui::{
    Slot,
    motion::BROWSER,
    theme::{Density, MotionPolicy, ROSE_PINE_ATTRIBUTION, ThemeMode, ThemeScope, use_theme},
    ui::{
        Badge, BadgeSize, BadgeVariant, Button, ButtonSize, ButtonVariant, Dialog, DialogClose,
        DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger,
        SurfaceStyle, Tabs, TabsContent, TabsList, TabsTrigger, TabsVariant,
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
        div { class: "story-page",
            SiteHeader {}
            main { id: "workflows-main", class: "wf-page",
                header { class: "wf-hero",
                    Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm, "8 interactive workflows" }
                    h1 { class: "wf-title", "Reference workflows" }
                    p { class: "wf-subtitle",
                        "Try eight workflows with live theme, density, motion and surface controls. Switch settings while editing to see how drafts and selections persist."
                    }
                }

                section {
                    class: "wf-pres-bar",
                    "data-testid": "wf-presentation-bar",
                    aria_label: "Live presentation controls",
                    div { class: "wf-pres-group", role: "group", aria_label: "Theme",
                        span { class: "wf-pres-label", "Theme" }
                        Button {
                            "data-testid": "wf-theme-paper",
                            size: ButtonSize::Sm,
                            variant: if theme_choice() == WorkflowThemeChoice::Paper { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            aria_pressed: if theme_choice() == WorkflowThemeChoice::Paper { "true" } else { "false" },
                            onclick: move |_| theme_choice.set(WorkflowThemeChoice::Paper),
                            "Paper"
                        }
                        Button {
                            "data-testid": "wf-theme-tide",
                            size: ButtonSize::Sm,
                            variant: if theme_choice() == WorkflowThemeChoice::Tide { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            aria_pressed: if theme_choice() == WorkflowThemeChoice::Tide { "true" } else { "false" },
                            onclick: move |_| theme_choice.set(WorkflowThemeChoice::Tide),
                            "Tide"
                        }
                        Button {
                            "data-testid": "wf-theme-grove",
                            size: ButtonSize::Sm,
                            variant: if theme_choice() == WorkflowThemeChoice::Grove { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            aria_pressed: if theme_choice() == WorkflowThemeChoice::Grove { "true" } else { "false" },
                            onclick: move |_| theme_choice.set(WorkflowThemeChoice::Grove),
                            "Grove"
                        }
                        Button {
                            "data-testid": "wf-theme-clay",
                            size: ButtonSize::Sm,
                            variant: if theme_choice() == WorkflowThemeChoice::Clay { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            aria_pressed: if theme_choice() == WorkflowThemeChoice::Clay { "true" } else { "false" },
                            onclick: move |_| theme_choice.set(WorkflowThemeChoice::Clay),
                            "Clay"
                        }
                        Button {
                            "data-testid": "wf-theme-orchid",
                            size: ButtonSize::Sm,
                            variant: if theme_choice() == WorkflowThemeChoice::Orchid { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            aria_pressed: if theme_choice() == WorkflowThemeChoice::Orchid { "true" } else { "false" },
                            onclick: move |_| theme_choice.set(WorkflowThemeChoice::Orchid),
                            "Orchid"
                        }
                        Button {
                            "data-testid": "wf-theme-graphite",
                            size: ButtonSize::Sm,
                            variant: if theme_choice() == WorkflowThemeChoice::Graphite { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            aria_pressed: if theme_choice() == WorkflowThemeChoice::Graphite { "true" } else { "false" },
                            onclick: move |_| theme_choice.set(WorkflowThemeChoice::Graphite),
                            "Graphite"
                        }
                        Button {
                            "data-testid": "wf-theme-rose-pine",
                            size: ButtonSize::Sm,
                            variant: if theme_choice() == WorkflowThemeChoice::RosePine { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            aria_pressed: if theme_choice() == WorkflowThemeChoice::RosePine { "true" } else { "false" },
                            onclick: move |_| theme_choice.set(WorkflowThemeChoice::RosePine),
                            "Rosé Pine"
                        }
                        Button {
                            "data-testid": "wf-theme-rose-pine-moon",
                            size: ButtonSize::Sm,
                            variant: if theme_choice() == WorkflowThemeChoice::RosePineMoon { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            aria_pressed: if theme_choice() == WorkflowThemeChoice::RosePineMoon { "true" } else { "false" },
                            onclick: move |_| theme_choice.set(WorkflowThemeChoice::RosePineMoon),
                            "Rosé Pine Moon"
                        }
                        Button {
                            "data-testid": "wf-theme-custom",
                            size: ButtonSize::Sm,
                            variant: if theme_choice() == WorkflowThemeChoice::AtelierCustom { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            aria_pressed: if theme_choice() == WorkflowThemeChoice::AtelierCustom { "true" } else { "false" },
                            onclick: move |_| theme_choice.set(WorkflowThemeChoice::AtelierCustom),
                            "Atelier (custom)"
                        }
                    }

                    div { class: "wf-pres-group", role: "group", aria_label: "Mode",
                        span { class: "wf-pres-label", "Mode" }
                        Button {
                            "data-testid": "wf-mode-light",
                            size: ButtonSize::Sm,
                            variant: if mode_choice() == ThemeMode::Light { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            aria_pressed: if mode_choice() == ThemeMode::Light { "true" } else { "false" },
                            onclick: move |_| mode_choice.set(ThemeMode::Light),
                            "Light"
                        }
                        Button {
                            "data-testid": "wf-mode-dark",
                            size: ButtonSize::Sm,
                            variant: if mode_choice() == ThemeMode::Dark { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            aria_pressed: if mode_choice() == ThemeMode::Dark { "true" } else { "false" },
                            onclick: move |_| mode_choice.set(ThemeMode::Dark),
                            "Dark"
                        }
                    }

                    div { class: "wf-pres-group", role: "group", aria_label: "Density",
                        span { class: "wf-pres-label", "Density" }
                        Button {
                            "data-testid": "wf-density-standard",
                            size: ButtonSize::Sm,
                            variant: if density_choice() == Density::Standard { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            aria_pressed: if density_choice() == Density::Standard { "true" } else { "false" },
                            onclick: move |_| density_choice.set(Density::Standard),
                            "Standard"
                        }
                        Button {
                            "data-testid": "wf-density-compact",
                            size: ButtonSize::Sm,
                            variant: if density_choice() == Density::Compact { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            aria_pressed: if density_choice() == Density::Compact { "true" } else { "false" },
                            onclick: move |_| density_choice.set(Density::Compact),
                            "Compact"
                        }
                    }

                    div { class: "wf-pres-group", role: "group", aria_label: "Motion policy",
                        span { class: "wf-pres-label", "Motion" }
                        Button {
                            "data-testid": "wf-motion-inherit",
                            size: ButtonSize::Sm,
                            variant: if motion_choice() == MotionPolicy::Inherit { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            aria_pressed: if motion_choice() == MotionPolicy::Inherit { "true" } else { "false" },
                            onclick: move |_| motion_choice.set(MotionPolicy::Inherit),
                            "Inherit"
                        }
                        Button {
                            "data-testid": "wf-motion-subtle",
                            size: ButtonSize::Sm,
                            variant: if motion_choice() == MotionPolicy::Subtle { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            aria_pressed: if motion_choice() == MotionPolicy::Subtle { "true" } else { "false" },
                            onclick: move |_| motion_choice.set(MotionPolicy::Subtle),
                            "Subtle"
                        }
                        Button {
                            "data-testid": "wf-motion-reduced",
                            size: ButtonSize::Sm,
                            variant: if motion_choice() == MotionPolicy::Reduced { ButtonVariant::Accent } else { ButtonVariant::Outline },
                            aria_pressed: if motion_choice() == MotionPolicy::Reduced { "true" } else { "false" },
                            onclick: move |_| motion_choice.set(MotionPolicy::Reduced),
                            "Reduced"
                        }
                    }

                    div { class: "wf-pres-group", role: "group", aria_label: "Surface treatment",
                        span { class: "wf-pres-label", "Surface" }
                        Button {
                            "data-testid": "wf-surface-cut-toggle",
                            size: ButtonSize::Sm,
                            variant: if cut_primary() { ButtonVariant::Secondary } else { ButtonVariant::Outline },
                            aria_pressed: if cut_primary() { "true" } else { "false" },
                            onclick: move |_| cut_primary.toggle(),
                            "Cut primary CTA"
                        }
                        Button {
                            "data-testid": "wf-surface-scope-cut",
                            size: ButtonSize::Sm,
                            variant: if scope_cut() { ButtonVariant::Secondary } else { ButtonVariant::Outline },
                            aria_pressed: if scope_cut() { "true" } else { "false" },
                            onclick: move |_| scope_cut.toggle(),
                            "Scope cut (8px)"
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
                    WorkflowWorkspace { active_tab, cut_primary }
                }
            }
            SiteFooter { compact: true }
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
        div { class: "wf-scope-readout", "data-testid": "wf-active-scope-readout", role: "status", aria_live: "polite",
            Badge { variant: BadgeVariant::Cream, size: BadgeSize::Sm, "theme: {active_theme_id}" }
            Badge { variant: BadgeVariant::Default, size: BadgeSize::Sm, "variant: {active_variant_id}" }
            Badge { variant: BadgeVariant::BlueSoft, size: BadgeSize::Sm, "mode: {active_mode}" }
            Badge { variant: BadgeVariant::OliveSoft, size: BadgeSize::Sm, "density: {active_density}" }
            Badge { variant: BadgeVariant::YellowSoft, size: BadgeSize::Sm, "motion: {active_motion}" }
            Badge { variant: BadgeVariant::Default, size: BadgeSize::Sm, "{active_surface}" }
            Dialog {
                DialogTrigger {
                    r#as: move |slot: Slot| rsx! {
                        Button {
                            "data-testid": "wf-scope-dialog-trigger",
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            attributes: slot.attributes,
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
                    "Standard dashboard"
                }
                TabsTrigger {
                    "data-testid": "wf-tab-order",
                    value: "order".to_string(),
                    "Order"
                }
                TabsTrigger {
                    "data-testid": "wf-tab-login",
                    value: "login".to_string(),
                    "Login"
                }
                TabsTrigger {
                    "data-testid": "wf-tab-multi-step",
                    value: "multi-step".to_string(),
                    "Multi-step form"
                }
                TabsTrigger {
                    "data-testid": "wf-tab-watchlist",
                    value: "watchlist".to_string(),
                    "Watchlist (10k)"
                }
                TabsTrigger {
                    "data-testid": "wf-tab-resources",
                    value: "resources",
                    "Resources"
                }
                TabsTrigger {
                    "data-testid": "wf-tab-feedback",
                    value: "feedback",
                    "Feedback"
                }
                TabsTrigger {
                    "data-testid": "wf-tab-releases",
                    value: "releases",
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
