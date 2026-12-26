//! Documentation shell with sticky desktop `Sidebar`, `ScrollArea`, and mobile drawer.

use crate::{
    brand::BrandMark,
    inventory::{ComponentStatus, display_title, done_count, grouped_entries, total_count},
    motion_panel::DocsMotionPanel,
    route::{Route, route_href, route_slot},
    search::use_docs_search,
    theme::ThemeControl,
};
use ariadyne_ui::{
    Slot,
    ui::{
        AnimatedIcon, Badge, BadgeSize, BadgeVariant, Button, ButtonShape, ButtonSize,
        ButtonVariant, Collapsible, CollapsibleContent, CollapsibleTrigger, IconSize,
        MotionPresence, MotionSurface, PresencePreset, ScrollArea, ScrollAreaType,
        ScrollAreaVariant, Sidebar, SidebarAppearance, SidebarContent, SidebarFooter,
        SidebarHeader, SidebarLayout, SidebarMenuBadge, SidebarMenuButton, SidebarMenuLabel,
        SidebarTrigger, icons,
    },
};
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
const NAV_PREF_KEY: &str = "cojeev-docs-navigation";

fn read_nav_expanded() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window()
            && let Ok(Some(storage)) = window.local_storage()
            && let Ok(Some(val)) = storage.get_item(NAV_PREF_KEY)
        {
            return val != "collapsed";
        }
    }
    true
}

fn save_nav_expanded(_expanded: bool) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window()
            && let Ok(Some(storage)) = window.local_storage()
        {
            let _ = storage.set_item(
                NAV_PREF_KEY,
                if _expanded { "expanded" } else { "collapsed" },
            );
        }
    }
}

/// Shared layout wrapping `/docs` and `/docs/:name`.
#[component]
pub(crate) fn DocsLayout() -> Element {
    let mut expanded = use_signal(read_nav_expanded);
    let mut mobile_open = use_signal(|| false);
    let search = use_docs_search();
    let current = use_route::<Route>();
    let live_count = done_count();
    let total = total_count();
    let groups = use_hook(grouped_entries);

    let active_slug = match &current {
        Route::Component { name } => Some(name.clone()),
        _ => None,
    };

    let render_nav_tree = |on_select: Option<Callback<()>>| {
        let is_catalog = matches!(current, Route::Catalog {});
        let is_home = matches!(current, Route::Landing {});
        let is_gs = matches!(current, Route::GettingStarted {});
        let count_badge = format!("{live_count}/{total}");
        rsx! {
            SidebarContent { aria_label: "Component documentation", class: "docs-navigation",
                div { class: "docs-overview-links",
                    SidebarMenuButton {
                        is_active: is_home,
                        label: "Home",
                        class: "docs-nav-item",
                        r#as: move |slot: Slot| route_slot(Route::Landing {}, slot, on_select),
                        SidebarMenuLabel { "Home" }
                    }
                    SidebarMenuButton {
                        is_active: is_gs,
                        label: "Getting started",
                        class: "docs-nav-item",
                        r#as: move |slot: Slot| route_slot(Route::GettingStarted {}, slot, on_select),
                        SidebarMenuLabel { "Getting started" }
                    }
                    SidebarMenuButton {
                        is_active: is_catalog,
                        label: "All components",
                        class: "docs-nav-item",
                        r#as: move |slot: Slot| route_slot(Route::Catalog {}, slot, on_select),
                        SidebarMenuLabel { "All components" }
                        SidebarMenuBadge { class: "docs-nav-phase", "{count_badge}" }
                    }
                }
                for (group_name, entries) in groups.iter() {
                    Collapsible {
                        key: "{group_name}",
                        default_open: true,
                        class: "docs-library-group",
                        CollapsibleTrigger {
                            class: "docs-library-trigger",
                            aria_label: "{group_name}, {entries.len()} components",
                            span { "{group_name}" }
                            Badge { variant: BadgeVariant::Cream, size: BadgeSize::Sm, "{entries.len()}" }
                        }
                        CollapsibleContent { class: "docs-library-items",
                            for entry in entries.iter() {
                                {
                                    let slug = entry.name.to_string();
                                    let title = display_title(entry.name);
                                    let is_active = active_slug.as_deref() == Some(entry.name);
                                    let is_done = entry.status == ComponentStatus::Done;
                                    let target = Route::Component { name: slug.clone() };
                                    let phase_tag = format!("P{}", entry.phase);
                                    rsx! {
                                        SidebarMenuButton {
                                            key: "{slug}",
                                            is_active,
                                            label: title.clone(),
                                            class: "docs-nav-item",
                                            "data-status": if is_done { "done" } else { "upcoming" },
                                            r#as: move |slot: Slot| route_slot(target.clone(), slot, on_select),
                                            SidebarMenuLabel { "{title}" }
                                            if !is_done {
                                                SidebarMenuBadge { class: "docs-nav-phase", "{phase_tag}" }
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
    };

    let desktop_home_href = route_href(&Route::Landing {});
    let mobile_home_href = desktop_home_href.clone();
    rsx! {
        div {
            class: "docs-shell",
            "data-navigation": if expanded() { "expanded" } else { "collapsed" },
            onkeydown: move |e: KeyboardEvent| {
                if e.key() == Key::Escape && *mobile_open.peek() {
                    e.prevent_default();
                    mobile_open.set(false);
                    #[cfg(target_arch = "wasm32")]
                    {
                        use wasm_bindgen::JsCast;
                        if let Some(el) = web_sys::window()
                            .and_then(|w| w.document())
                            .and_then(|d| d.get_element_by_id("docs-mobile-browse"))
                            && let Ok(html) = el.dyn_into::<web_sys::HtmlElement>()
                        {
                            let _ = html.focus();
                        }
                    }
                }
            },
            a { class: "docs-skip", href: "#docs-main", "Skip to content" }

            // Desktop sticky rail
            Sidebar {
                id: "docs-navigation",
                class: "docs-sidebar",
                layout: SidebarLayout::Container,
                appearance: SidebarAppearance::Folio,
                open: Some(expanded()),
                on_open_change: move |next: bool| {
                    expanded.set(next);
                    save_nav_expanded(next);
                },
                SidebarHeader { class: "docs-rail-heading",
                    a {
                        class: "docs-brand",
                        href: "{desktop_home_href}",
                        aria_label: "Ariadyne UI home",
                        onclick: move |e: MouseEvent| {
                            if e.modifiers().is_empty()
                                && e.trigger_button() == Some(dioxus::html::input_data::MouseButton::Primary)
                            {
                                e.prevent_default();
                                navigator().push(Route::Landing {});
                            }
                        },
                        span { class: "docs-brand-seal",
                            BrandMark {}
                        }
                        if expanded() {
                            span { class: "docs-brand-name",
                                "Ariadyne UI"
                                small { "Cojeev port · Dioxus" }
                            }
                        }
                    }
                    SidebarTrigger {
                        aria_label: if expanded() { "Collapse navigation" } else { "Expand navigation" },
                    }
                }
                if expanded() {
                    div {
                        Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm,
                            "{live_count} / {total} live"
                        }
                    }
                }
                Button {
                    variant: ButtonVariant::Secondary,
                    size: ButtonSize::Sm,
                    shape: ButtonShape::Card,
                    class: "docs-search-launch",
                    aria_label: "Search components",
                    onclick: move |_| search.open_search(),
                    AnimatedIcon { icon: icons::SEARCH, size: IconSize::Sm }
                    if expanded() {
                        span { "Search library" }
                        kbd { "⌘K" }
                    }
                }
                div { class: "docs-index-content",
                    ScrollArea {
                        class: "docs-navigation-scroll",
                        r#type: ScrollAreaType::Auto,
                        variant: ScrollAreaVariant::Plain,
                        {render_nav_tree(None)}
                    }
                }
                SidebarFooter {
                    div { class: "docs-rail-settings",
                        ThemeControl { show_label: expanded() }
                        DocsMotionPanel { label: "Motion", icon_only: !expanded() }
                    }
                }
            }

            // Mobile sticky header + collapsible drawer
            header { class: "docs-mobile",
                a {
                    class: "docs-brand",
                    href: "{mobile_home_href}",
                    onclick: move |e: MouseEvent| {
                        if e.modifiers().is_empty()
                            && e.trigger_button() == Some(dioxus::html::input_data::MouseButton::Primary)
                        {
                            e.prevent_default();
                            mobile_open.set(false);
                            navigator().push(Route::Landing {});
                        }
                    },
                    span { class: "docs-brand-seal", BrandMark {} }
                    span { "Ariadyne UI" }
                }
                div { class: "docs-mobile-actions",
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        aria_label: "Search components",
                        onclick: move |_| {
                            mobile_open.set(false);
                            search.open_search();
                        },
                        AnimatedIcon { icon: icons::SEARCH, size: IconSize::Sm }
                    }
                    ThemeControl { show_label: false }
                    Button {
                        id: "docs-mobile-browse",
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        aria_expanded: if mobile_open() { "true" } else { "false" },
                        aria_controls: "docs-mobile-nav",
                        onclick: move |_| mobile_open.toggle(),
                        AnimatedIcon {
                            icon: if mobile_open() { icons::X } else { icons::MENU },
                            size: IconSize::Sm,
                        }
                        "Browse"
                    }
                }
            }
            MotionPresence { present: mobile_open(),
                MotionSurface { preset: PresencePreset::Rise,
                    div {
                        id: "docs-mobile-nav",
                        class: "docs-mobile-drawer",
                        role: "dialog",
                        aria_label: "Browse components",
                        tabindex: "-1",
                        Sidebar {
                            layout: SidebarLayout::Container,
                            appearance: SidebarAppearance::Drawer,
                            open: Some(true),
                            class: "docs-mobile-sidebar",
                            div { class: "docs-rail-settings",
                                Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm,
                                    "{live_count} / {total} live"
                                }
                                DocsMotionPanel { label: "Motion" }
                            }
                            ScrollArea {
                                class: "docs-mobile-drawer-scroll",
                                r#type: ScrollAreaType::Auto,
                                variant: ScrollAreaVariant::Plain,
                                {render_nav_tree(Some(Callback::new(move |()| mobile_open.set(false))))}
                            }
                            SidebarFooter {
                                Button {
                                    variant: ButtonVariant::Ghost,
                                    size: ButtonSize::Sm,
                                    full_width: true,
                                    r#as: move |slot: Slot| {
                                        route_slot(
                                            Route::GettingStarted {},
                                            slot,
                                            Some(Callback::new(move |()| mobile_open.set(false))),
                                        )
                                    },
                                    "Getting started guide"
                                }
                            }
                        }
                    }
                }
            }

            main { id: "docs-main", class: "docs-main", tabindex: "-1",
                Outlet::<Route> {}
            }
        }
    }
}
