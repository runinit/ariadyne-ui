//! Header block recipes: marketing/app top bar and workspace command header.

use super::Recipe;
use crate::brand::BrandMark;
use ariadyne_ui::{
    Slot,
    ui::{
        Badge, BadgeSize, BadgeVariant, Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList,
        BreadcrumbPage, BreadcrumbSeparator, Button, ButtonGroup, ButtonGroupItem, ButtonSize,
        ButtonVariant, Card, CardSize, CardVariant, Container, ContainerSize, Icon, IconSize,
        Inline, Input, InputSize, Label, LabelSize, LayoutAlign, LayoutJustify, Separator, Space,
        Stack, icons,
    },
};
use dioxus::prelude::*;

/// Curated header layout recipes (docs-only editable RSX).
pub(crate) const RECIPES: &[Recipe] = &[
    Recipe {
        id: "headers-topbar",
        family: "Headers",
        title: "App top bar with search and menu",
        summary: "Responsive navigation bar combining brand mark, primary links, inline search trigger, and collapsible mobile menu.",
        code: TOPBAR_CODE,
    },
    Recipe {
        id: "headers-workspace",
        family: "Headers",
        title: "Workspace command header",
        summary: "Breadcrumb trail, title and status Badge, primary action group, and filter strip built from Stack and Inline.",
        code: WORKSPACE_CODE,
    },
];

/// Renders the live preview for a header recipe by `id`.
pub(crate) fn render(id: &str) -> Element {
    match id {
        "headers-topbar" => rsx! { TopbarPreview {} },
        "headers-workspace" => rsx! { WorkspaceHeaderPreview {} },
        _ => rsx! {},
    }
}

const TOPBAR_CODE: &str = r#"use ariadyne_ui::ui::{
    Button, ButtonSize, ButtonVariant, Card, CardSize, Container, ContainerSize, Icon, IconSize,
    Inline, Input, InputSize, LayoutAlign, LayoutJustify, Separator, Space, Stack, icons,
};
use dioxus::prelude::*;

let mut active = use_signal(|| "overview");
let mut search_open = use_signal(|| false);
let mut menu_open = use_signal(|| false);
let mut query = use_signal(String::new);

rsx! {
    Container { size: ContainerSize::Wide, padded: false,
        Card { size: CardSize::Sm,
            Stack { gap: Space::Sm,
                Inline { justify: Some(LayoutJustify::Between), align: Some(LayoutAlign::Center), gap: Space::Md, wrap: true,
                    Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: false,
                        Icon { icon: icons::COMPASS, size: IconSize::Sm }
                        strong { "Northstar" }
                    }
                    Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: true,
                        for (id, label) in [("overview", "Overview"), ("docs", "Docs"), ("pricing", "Pricing")] {
                            Button {
                                key: "{id}",
                                size: ButtonSize::Sm,
                                variant: if active() == id { ButtonVariant::Secondary } else { ButtonVariant::Ghost },
                                onclick: move |_| active.set(id),
                                "{label}"
                            }
                        }
                    }
                    Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: false,
                        Button {
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Outline,
                            aria_label: "Toggle search",
                            aria_expanded: if search_open() { "true" } else { "false" },
                            onclick: move |_| search_open.toggle(),
                            Icon { icon: icons::SEARCH, size: IconSize::Sm }
                        }
                        Button {
                            size: ButtonSize::Sm,
                            variant: ButtonVariant::Secondary,
                            aria_label: "Toggle navigation menu",
                            aria_expanded: if menu_open() { "true" } else { "false" },
                            onclick: move |_| menu_open.toggle(),
                            Icon { icon: if menu_open() { icons::X } else { icons::MENU }, size: IconSize::Sm }
                        }
                    }
                }
                if search_open() {
                    Input {
                        id: "topbar-search",
                        size: InputSize::Sm,
                        value: query,
                        placeholder: "Search documentation...",
                        oninput: move |e: FormEvent| query.set(e.value()),
                    }
                }
                if menu_open() {
                    Separator { decorative: true }
                    Stack { gap: Space::Xs,
                        Button { full_width: true, size: ButtonSize::Sm, variant: ButtonVariant::Ghost, "Overview" }
                        Button { full_width: true, size: ButtonSize::Sm, variant: ButtonVariant::Ghost, "Docs" }
                        Button { full_width: true, size: ButtonSize::Sm, variant: ButtonVariant::Ghost, "Pricing" }
                    }
                }
            }
        }
    }
}"#;

const WORKSPACE_CODE: &str = r##"use ariadyne_ui::ui::{
    Badge, BadgeSize, BadgeVariant, Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList,
    BreadcrumbPage, BreadcrumbSeparator, Button, ButtonGroup, ButtonGroupItem, ButtonSize,
    ButtonVariant, Card, CardSize, Inline, LayoutAlign, LayoutJustify, Separator, Space, Stack,
};
use dioxus::prelude::*;

let mut filter = use_signal(|| Some("all".to_string()));
let mut notice = use_signal(|| "Ready".to_string());

rsx! {
    Card { size: CardSize::Sm,
        Stack { gap: Space::Md,
            Breadcrumb {
                BreadcrumbList {
                    BreadcrumbItem { BreadcrumbLink { href: "#workspaces", "Workspaces" } }
                    BreadcrumbSeparator {}
                    BreadcrumbItem { BreadcrumbPage { "Release train" } }
                }
            }
            Inline { justify: Some(LayoutJustify::Between), align: Some(LayoutAlign::Center), gap: Space::Md, wrap: true,
                Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: true,
                    h3 { "Release train" }
                    Badge { variant: BadgeVariant::OliveSoft, size: BadgeSize::Sm, "Healthy" }
                }
                ButtonGroup {
                    Button { size: ButtonSize::Sm, variant: ButtonVariant::Outline, onclick: move |_| notice.set("Export queued".into()), "Export" }
                    Button { size: ButtonSize::Sm, variant: ButtonVariant::Accent, onclick: move |_| notice.set("Release created".into()), "New release" }
                }
            }
            Separator { decorative: true }
            Inline { justify: Some(LayoutJustify::Between), align: Some(LayoutAlign::Center), gap: Space::Sm, wrap: true,
                ButtonGroup {
                    value: filter,
                    on_value_change: move |next: Option<String>| {
                        if let Some(val) = next { filter.set(Some(val)); }
                    },
                    ButtonGroupItem { value: "all", "All" }
                    ButtonGroupItem { value: "active", "Active" }
                    ButtonGroupItem { value: "risk", "At risk" }
                }
                span { "{notice}" }
            }
        }
    }
}"##;

#[component]
fn TopbarPreview() -> Element {
    let mut active = use_signal(|| "overview");
    let mut search_open = use_signal(|| false);
    let mut menu_open = use_signal(|| false);
    let mut query = use_signal(String::new);

    let links = [
        ("overview", "Overview"),
        ("docs", "Docs"),
        ("changelog", "Changelog"),
    ];

    rsx! {
        Container { size: ContainerSize::Wide, padded: false,
            Card { size: CardSize::Sm, variant: CardVariant::Cream,
                Stack { gap: Space::Sm,
                    header {
                        Inline {
                            justify: Some(LayoutJustify::Between),
                            align: Some(LayoutAlign::Center),
                            gap: Space::Md,
                            wrap: true,
                            Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: false,
                                BrandMark {}
                                strong { style: "font-size:var(--fs-body)", "Northstar" }
                            }
                            nav { aria_label: "Topbar recipe navigation",
                                Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: true,
                                    for (id, label) in links {
                                        Button {
                                            key: "{id}",
                                            size: ButtonSize::Sm,
                                            variant: if active() == id {
                                                ButtonVariant::Secondary
                                            } else {
                                                ButtonVariant::Ghost
                                            },
                                            aria_current: (active() == id).then_some("page"),
                                            onclick: move |_| active.set(id),
                                            "{label}"
                                        }
                                    }
                                }
                            }
                            Inline { gap: Space::Xs, align: Some(LayoutAlign::Center), wrap: false,
                                Button {
                                    size: ButtonSize::Sm,
                                    variant: ButtonVariant::Outline,
                                    aria_label: if search_open() { "Close search bar" } else { "Open search bar" },
                                    aria_expanded: if search_open() { "true" } else { "false" },
                                    onclick: move |_| search_open.toggle(),
                                    Icon { icon: icons::SEARCH, size: IconSize::Sm }
                                }
                                Button {
                                    size: ButtonSize::Sm,
                                    variant: ButtonVariant::Secondary,
                                    aria_label: if menu_open() { "Close mobile menu" } else { "Open mobile menu" },
                                    aria_expanded: if menu_open() { "true" } else { "false" },
                                    onclick: move |_| menu_open.toggle(),
                                    Icon {
                                        icon: if menu_open() { icons::X } else { icons::MENU },
                                        size: IconSize::Sm,
                                    }
                                }
                            }
                        }
                    }
                    if search_open() {
                        Stack { gap: Space::Xs,
                            Label {
                                r#for: "recipe-headers-topbar-search",
                                size: LabelSize::Sm,
                                class: "sr-only",
                                "Search Northstar"
                            }
                            Input {
                                id: "recipe-headers-topbar-search",
                                size: InputSize::Sm,
                                value: query,
                                placeholder: "Search docs, guides, or recipes...",
                                oninput: move |e: FormEvent| query.set(e.value()),
                            }
                            if !query().trim().is_empty() {
                                p { style: "font-size:var(--fs-meta);color:var(--v-text-2)",
                                    "Local filter preview: \"{query}\""
                                }
                            }
                        }
                    }
                    if menu_open() {
                        Separator { decorative: true }
                        nav { aria_label: "Topbar recipe mobile menu",
                            Stack { gap: Space::Xs,
                                for (id, label) in links {
                                    Button {
                                        key: "mobile-{id}",
                                        full_width: true,
                                        size: ButtonSize::Sm,
                                        variant: if active() == id {
                                            ButtonVariant::Secondary
                                        } else {
                                            ButtonVariant::Ghost
                                        },
                                        onclick: move |_| {
                                            active.set(id);
                                            menu_open.set(false);
                                        },
                                        "{label}"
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

#[component]
fn WorkspaceHeaderPreview() -> Element {
    let mut filter = use_signal(|| Some("all".to_string()));
    let mut last_action = use_signal(|| "No pending actions.".to_string());
    let visible_count = match filter().as_deref() {
        Some("active") => 14,
        Some("risk") => 2,
        Some("archived") => 6,
        _ => 22,
    };

    rsx! {
        Container { size: ContainerSize::Wide, padded: false,
            Card { size: CardSize::Sm,
                Stack { gap: Space::Md,
                    Breadcrumb { aria_label: "Workspace recipe breadcrumb",
                        BreadcrumbList {
                            BreadcrumbItem {
                                BreadcrumbLink {
                                    r#as: move |slot: Slot| rsx! {
                                        a {
                                            href: "#recipe-headers-workspace",
                                            onclick: move |e: MouseEvent| {
                                                e.prevent_default();
                                                last_action.set("Navigated to Workspaces.".to_string());
                                            },
                                            ..slot.attributes,
                                            {slot.children}
                                        }
                                    },
                                    "Workspaces"
                                }
                            }
                            BreadcrumbSeparator {}
                            BreadcrumbItem { BreadcrumbPage { "Release train" } }
                        }
                    }
                    Inline {
                        justify: Some(LayoutJustify::Between),
                        align: Some(LayoutAlign::Center),
                        gap: Space::Md,
                        wrap: true,
                        Stack { gap: Space::Xs,
                            Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: true,
                                h3 { style: "margin:0;font-size:var(--fs-title)", "Release train" }
                                Badge { variant: BadgeVariant::OliveSoft, size: BadgeSize::Sm, "Healthy" }
                            }
                            p { style: "margin:0;font-size:var(--fs-meta);color:var(--v-text-2)",
                                "Monitor staged deploys and sign off gates without leaving the queue."
                            }
                        }
                        ButtonGroup { aria_label: "Workspace header actions",
                            Button {
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Outline,
                                onclick: move |_| last_action.set("Exported snapshot locally.".to_string()),
                                "Export"
                            }
                            Button {
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Secondary,
                                onclick: move |_| last_action.set("Copied share summary locally.".to_string()),
                                "Share"
                            }
                            Button {
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Accent,
                                onclick: move |_| last_action.set("Queued new release draft locally.".to_string()),
                                "New release"
                            }
                        }
                    }
                    Separator { decorative: true }
                    Inline {
                        justify: Some(LayoutJustify::Between),
                        align: Some(LayoutAlign::Center),
                        gap: Space::Sm,
                        wrap: true,
                        ButtonGroup {
                            aria_label: "Release status filter",
                            value: filter,
                            on_value_change: move |next: Option<String>| {
                                if let Some(val) = next {
                                    filter.set(Some(val));
                                }
                            },
                            ButtonGroupItem { value: "all", "All" }
                            ButtonGroupItem { value: "active", "Active" }
                            ButtonGroupItem { value: "risk", "At risk" }
                            ButtonGroupItem { value: "archived", "Archived" }
                        }
                        Inline { gap: Space::Sm, align: Some(LayoutAlign::Center), wrap: true,
                            Badge { variant: BadgeVariant::Cream, size: BadgeSize::Sm, "{visible_count} items" }
                            span { role: "status", style: "font-size:var(--fs-meta);color:var(--v-text-2)",
                                "{last_action}"
                            }
                        }
                    }
                }
            }
        }
    }
}
