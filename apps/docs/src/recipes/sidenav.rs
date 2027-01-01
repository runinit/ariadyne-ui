//! Sidenav block recipes: grouped collapsible navigation and an embedded icon-rail shell.

use super::Recipe;
use ariadyne_ui::{
    Slot,
    ui::{
        Avatar, AvatarFallback, AvatarSize, AvatarVariant, Badge, BadgeSize, BadgeVariant, Button,
        ButtonSize, ButtonVariant, Card, CardContent, CardDescription, CardHeader, CardSize,
        CardTitle, CardVariant, Collapsible, CollapsibleContent, CollapsibleTrigger, Container,
        ContainerSize, Icon, IconSize, Inline, Input, InputSize, Label, LabelSize, LayoutAlign,
        LayoutJustify, Separator, Sidebar, SidebarAppearance, SidebarContent, SidebarFooter,
        SidebarGroupLabel, SidebarHeader, SidebarLayout, SidebarMenuBadge, SidebarMenuButton,
        SidebarMenuLabel, SidebarTrigger, Space, Stack, icons, use_sidebar,
    },
};
use dioxus::prelude::*;

/// Curated sidenav layout recipes (docs-only editable RSX).
pub(crate) const RECIPES: &[Recipe] = &[
    Recipe {
        id: "sidenav-grouped",
        family: "Sidenav",
        title: "Grouped collapsible sidebar",
        summary: "Sectioned Collapsible nav groups with active item state, Badge counters, and an inset reading pane.",
        code: GROUPED_CODE,
    },
    Recipe {
        id: "sidenav-rail",
        family: "Sidenav",
        title: "Icon-rail workspace shell",
        summary: "Embedded container-layout Sidebar with live search filtering, collapse trigger, and collapsible account footer.",
        code: RAIL_CODE,
    },
];

/// Renders the live preview for a sidenav recipe by `id`.
pub(crate) fn render(id: &str) -> Element {
    match id {
        "sidenav-grouped" => rsx! { GroupedSidenavPreview {} },
        "sidenav-rail" => rsx! { RailSidenavPreview {} },
        _ => rsx! {},
    }
}

const GROUPED_CODE: &str = r#"use ariadyne_ui::ui::{
    Badge, BadgeSize, BadgeVariant, Button, ButtonSize, ButtonVariant, Card, CardContent,
    CardDescription, CardHeader, CardTitle, Collapsible, CollapsibleContent, CollapsibleTrigger,
    Inline, LayoutAlign, LayoutJustify, Space, Stack,
};
use dioxus::prelude::*;

let mut active = use_signal(|| "overview");

rsx! {
    Inline { align: Some(LayoutAlign::Stretch), gap: Space::Md, wrap: true,
        Card { style: "flex:1 1 14rem;max-width:100%;min-width:0",
            nav { aria_label: "Workspace sections",
                Stack { gap: Space::Sm,
                    Collapsible { default_open: true,
                        CollapsibleTrigger { "Workspace" }
                        CollapsibleContent {
                            Stack { gap: Space::Xs,
                                Button {
                                    full_width: true,
                                    size: ButtonSize::Sm,
                                    variant: if active() == "overview" { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                    onclick: move |_| active.set("overview"),
                                    Inline { justify: Some(LayoutJustify::Between), align: Some(LayoutAlign::Center), wrap: false, style: "width:100%",
                                        span { "Overview" }
                                        Badge { variant: BadgeVariant::Count, size: BadgeSize::Sm, "3" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        Card { style: "flex:999 1 16rem;min-width:0",
            CardHeader { CardTitle { "Active: {active}" } }
            CardContent { CardDescription { "Content updates locally without navigating." } }
        }
    }
}"#;

const RAIL_CODE: &str = r#"use ariadyne_ui::ui::{
    Avatar, AvatarFallback, AvatarSize, Collapsible, CollapsibleContent, CollapsibleTrigger,
    Container, ContainerSize, Icon, IconSize, Inline, Input, InputSize, LayoutAlign, Sidebar,
    SidebarAppearance, SidebarContent, SidebarFooter, SidebarGroupLabel, SidebarHeader,
    SidebarLayout, SidebarMenuBadge, SidebarMenuButton, SidebarMenuLabel, SidebarTrigger, Space,
    Stack, icons,
};
use dioxus::prelude::*;

let mut query = use_signal(String::new);
let mut active = use_signal(|| "home");

rsx! {
    Inline { align: Some(LayoutAlign::Stretch), gap: Space::Md, wrap: true,
        Sidebar {
            layout: SidebarLayout::Container,
            appearance: SidebarAppearance::Folio,
            default_open: true,
            style: "max-width:100%",
            SidebarHeader {
                span { "Atlas" }
                SidebarTrigger {}
            }
            Input {
                id: "rail-search",
                size: InputSize::Sm,
                value: query,
                placeholder: "Filter nav...",
                oninput: move |e: FormEvent| query.set(e.value()),
            }
            SidebarContent {
                SidebarGroupLabel { "Navigate" }
                SidebarMenuButton {
                    is_active: active() == "home",
                    label: "Home",
                    onclick: move |_| active.set("home"),
                    Icon { icon: icons::HOME, size: IconSize::Sm }
                    SidebarMenuLabel { "Home" }
                    SidebarMenuBadge { "4" }
                }
            }
            SidebarFooter {
                Collapsible { default_open: false,
                    CollapsibleTrigger {
                        Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: false,
                            Avatar { size: AvatarSize::Sm, AvatarFallback { "MR" } }
                            span { "M. Rivera" }
                        }
                    }
                    CollapsibleContent {
                        Stack { gap: Space::Xs,
                            span { "Workspace Owner" }
                        }
                    }
                }
            }
        }
        Container { size: ContainerSize::Standard, padded: false, style: "flex:999 1 16rem;min-width:0",
            Stack { gap: Space::Sm,
                h4 { "Selected: {active}" }
                p { "Embedded container layout avoids colliding with fixed shells." }
            }
        }
    }
}"#;

#[derive(Clone, Copy, PartialEq, Eq)]
struct NavItem {
    id: &'static str,
    label: &'static str,
    count: Option<&'static str>,
    summary: &'static str,
}

const WORKSPACE_ITEMS: &[NavItem] = &[
    NavItem {
        id: "overview",
        label: "Overview",
        count: None,
        summary: "Snapshot of active streams, alerts, and team checklists.",
    },
    NavItem {
        id: "inbox",
        label: "Inbox",
        count: Some("5"),
        summary: "Review incoming handoffs, mentions, and release sign-offs.",
    },
    NavItem {
        id: "activity",
        label: "Activity",
        count: Some("12"),
        summary: "Chronological ledger of edits, policy changes, and deployments.",
    },
];

const SETTINGS_ITEMS: &[NavItem] = &[
    NavItem {
        id: "members",
        label: "Members",
        count: Some("8"),
        summary: "Manage roles, invitations, and hardware key requirements.",
    },
    NavItem {
        id: "billing",
        label: "Billing",
        count: None,
        summary: "Seat allocation, invoices, and usage thresholds.",
    },
];

#[component]
fn GroupedSidenavPreview() -> Element {
    let mut active = use_signal(|| "overview");
    let current = WORKSPACE_ITEMS
        .iter()
        .chain(SETTINGS_ITEMS.iter())
        .find(|item| item.id == active())
        .copied()
        .unwrap_or(WORKSPACE_ITEMS[0]);

    rsx! {
        Inline {
            align: Some(LayoutAlign::Stretch),
            gap: Space::Md,
            wrap: true,
            Card {
                size: CardSize::Sm,
                variant: CardVariant::Cream,
                style: "flex:1 1 14rem;max-width:100%;min-width:0",
                nav { aria_label: "Grouped workspace navigation",
                    Stack { gap: Space::Sm,
                        Collapsible { default_open: true,
                            CollapsibleTrigger { style: "width:100%;display:flex;align-items:center;justify-content:space-between;padding:var(--s-1) var(--s-2)",
                                "Workspace"
                            }
                            CollapsibleContent {
                                Stack { gap: Space::Xs, padding: Some(Space::Xs),
                                    for item in WORKSPACE_ITEMS {
                                        Button {
                                            key: "{item.id}",
                                            full_width: true,
                                            size: ButtonSize::Sm,
                                            variant: if active() == item.id {
                                                ButtonVariant::Secondary
                                            } else {
                                                ButtonVariant::Ghost
                                            },
                                            aria_current: (active() == item.id).then_some("page"),
                                            onclick: move |_| active.set(item.id),
                                            Inline {
                                                justify: Some(LayoutJustify::Between),
                                                align: Some(LayoutAlign::Center),
                                                wrap: false,
                                                gap: Space::Xs,
                                                style: "width:100%",
                                                span { "{item.label}" }
                                                if let Some(count) = item.count {
                                                    Badge {
                                                        variant: BadgeVariant::Count,
                                                        size: BadgeSize::Sm,
                                                        "{count}"
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        Separator { decorative: true }
                        Collapsible { default_open: true,
                            CollapsibleTrigger { style: "width:100%;display:flex;align-items:center;justify-content:space-between;padding:var(--s-1) var(--s-2)",
                                "Administration"
                            }
                            CollapsibleContent {
                                Stack { gap: Space::Xs, padding: Some(Space::Xs),
                                    for item in SETTINGS_ITEMS {
                                        Button {
                                            key: "{item.id}",
                                            full_width: true,
                                            size: ButtonSize::Sm,
                                            variant: if active() == item.id {
                                                ButtonVariant::Secondary
                                            } else {
                                                ButtonVariant::Ghost
                                            },
                                            aria_current: (active() == item.id).then_some("page"),
                                            onclick: move |_| active.set(item.id),
                                            Inline {
                                                justify: Some(LayoutJustify::Between),
                                                align: Some(LayoutAlign::Center),
                                                wrap: false,
                                                gap: Space::Xs,
                                                style: "width:100%",
                                                span { "{item.label}" }
                                                if let Some(count) = item.count {
                                                    Badge {
                                                        variant: BadgeVariant::Count,
                                                        size: BadgeSize::Sm,
                                                        "{count}"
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
            Card { style: "flex:999 1 16rem;min-width:0",
                CardHeader {
                    Stack { gap: Space::Xs,
                        Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: true,
                            CardTitle { "{current.label}" }
                            if let Some(count) = current.count {
                                Badge { variant: BadgeVariant::BlueSoft, size: BadgeSize::Sm, "{count} open" }
                            }
                        }
                        CardDescription { "{current.summary}" }
                    }
                }
                CardContent {
                    Stack { gap: Space::Sm,
                        p { style: "font-size:var(--fs-meta);color:var(--v-text-2)",
                            "Active route key: {current.id}. Collapsing groups preserves selection state."
                        }
                    }
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct RailEntry {
    id: &'static str,
    label: &'static str,
    badge: Option<&'static str>,
}

const RAIL_ENTRIES: &[RailEntry] = &[
    RailEntry {
        id: "home",
        label: "Home",
        badge: None,
    },
    RailEntry {
        id: "reports",
        label: "Reports",
        badge: Some("4"),
    },
    RailEntry {
        id: "folders",
        label: "Library",
        badge: None,
    },
    RailEntry {
        id: "preferences",
        label: "Preferences",
        badge: None,
    },
];

fn rail_icon(id: &str) -> ariadyne_ui::ui::IconData {
    match id {
        "reports" => icons::BAR_CHART_3,
        "folders" => icons::FOLDER,
        "preferences" => icons::SETTINGS,
        _ => icons::HOME,
    }
}

#[component]
fn RailSearchBox(query: Signal<String>) -> Element {
    let sidebar = use_sidebar();
    if !(sidebar.open)() {
        return rsx! {};
    }
    rsx! {
        Stack { gap: Space::Xs,
            Label {
                r#for: "recipe-sidenav-rail-search",
                size: LabelSize::Sm,
                class: "sr-only",
                "Filter navigation"
            }
            Input {
                id: "recipe-sidenav-rail-search",
                size: InputSize::Sm,
                value: query,
                placeholder: "Filter nav...",
                oninput: move |e: FormEvent| query.set(e.value()),
            }
        }
    }
}

#[component]
fn RailAccountFooter(account_note: Signal<String>) -> Element {
    let sidebar = use_sidebar();
    let expanded = (sidebar.open)();
    rsx! {
        Collapsible { default_open: false,
            CollapsibleTrigger { style: "width:100%;display:flex;align-items:center;justify-content:space-between;gap:var(--s-2);padding:var(--s-1)",
                Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: false,
                    Avatar { variant: AvatarVariant::Olive, size: AvatarSize::Sm,
                        AvatarFallback { "MR" }
                    }
                    if expanded {
                        span { style: "font-size:var(--fs-meta)", "M. Rivera" }
                    }
                }
            }
            if expanded {
                CollapsibleContent {
                    Stack { gap: Space::Xs, padding: Some(Space::Xs),
                        Button {
                            full_width: true,
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| account_note.set("Opened profile preferences locally.".to_string()),
                            "Profile"
                        }
                        Button {
                            full_width: true,
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| account_note.set("Signed out preview session locally.".to_string()),
                            "Sign out"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn RailSidenavPreview() -> Element {
    let query = use_signal(String::new);
    let mut active = use_signal(|| "home");
    let account_note = use_signal(|| "Account menu collapsed.".to_string());
    let needle = query().trim().to_ascii_lowercase();
    let matches: Vec<RailEntry> = RAIL_ENTRIES
        .iter()
        .copied()
        .filter(|entry| needle.is_empty() || entry.label.to_ascii_lowercase().contains(&needle))
        .collect();
    let match_count = matches.len();
    let active_label = RAIL_ENTRIES
        .iter()
        .find(|entry| entry.id == active())
        .map_or("Home", |entry| entry.label);

    rsx! {
        Inline {
            align: Some(LayoutAlign::Stretch),
            gap: Space::Md,
            wrap: true,
            Sidebar {
                layout: SidebarLayout::Container,
                appearance: SidebarAppearance::Folio,
                default_open: true,
                style: "max-width:100%;min-height:20rem",
                aria_label: "Workspace rail recipe",
                SidebarHeader {
                    Inline {
                        justify: Some(LayoutJustify::Between),
                        align: Some(LayoutAlign::Center),
                        wrap: false,
                        gap: Space::Xs,
                        style: "width:100%",
                        span { style: "font-size:var(--fs-body);font-weight:var(--fw-semibold)", "Atlas" }
                        SidebarTrigger {}
                    }
                }
                RailSearchBox { query }
                SidebarContent { aria_label: "Atlas rail destinations",
                    SidebarGroupLabel { "Destinations" }
                    if matches.is_empty() {
                        p { style: "font-size:var(--fs-meta);padding:var(--s-2)", "No matching links." }
                    } else {
                        for entry in matches {
                            SidebarMenuButton {
                                key: "{entry.id}",
                                is_active: active() == entry.id,
                                label: entry.label,
                                r#as: move |slot: Slot| rsx! {
                                    button { r#type: "button", ..slot.attributes, {slot.children} }
                                },
                                onclick: move |_| active.set(entry.id),
                                Icon { icon: rail_icon(entry.id), size: IconSize::Sm }
                                SidebarMenuLabel { "{entry.label}" }
                                if let Some(badge) = entry.badge {
                                    SidebarMenuBadge { "{badge}" }
                                }
                            }
                        }
                    }
                }
                SidebarFooter {
                    RailAccountFooter { account_note }
                }
            }
            Container {
                size: ContainerSize::Standard,
                padded: false,
                style: "flex:999 1 15rem;min-width:0",
                Card { style: "height:100%",
                    CardHeader {
                        Stack { gap: Space::Xs,
                            Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: true,
                                CardTitle { "{active_label}" }
                                Badge { variant: BadgeVariant::OliveSoft, size: BadgeSize::Sm, "Container layout" }
                            }
                            CardDescription {
                                "Uses SidebarLayout::Container inside the recipe card so it never overlaps fixed docs chrome."
                            }
                        }
                    }
                    CardContent {
                        Stack { gap: Space::Sm,
                            p { style: "font-size:var(--fs-meta);color:var(--v-text-2)",
                                "Filter matches: {match_count} of {RAIL_ENTRIES.len()} destinations."
                            }
                            p { style: "font-size:var(--fs-meta);color:var(--v-text-2)",
                                "{account_note}"
                            }
                        }
                    }
                }
            }
        }
    }
}
