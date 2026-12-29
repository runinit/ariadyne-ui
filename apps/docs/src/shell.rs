//! Documentation shell with sticky desktop `Sidebar`, `ScrollArea`, and mobile drawer.

use crate::{
    brand::BrandMark,
    inventory::{
        ComponentStatus, InventoryEntry, display_title, done_count, grouped_entries, total_count,
    },
    motion_panel::DocsMotionPanel,
    route::{Route, route_href, route_slot},
    search::use_docs_search,
    theme::ThemeControl,
};
use ariadyne_ui::{
    Slot,
    ui::{
        AnimatedIcon, AppearanceMenu, Badge, BadgeSize, BadgeVariant, Button, ButtonShape,
        ButtonSize, ButtonVariant, Collapsible, CollapsibleContent, CollapsibleTrigger, IconSize,
        Kbd, MotionDrawer, ScrollArea, ScrollAreaType, ScrollAreaVariant, Sidebar,
        SidebarAppearance, SidebarContent, SidebarFooter, SidebarHeader, SidebarLayout,
        SidebarMenuBadge, SidebarMenuButton, SidebarMenuLabel, SidebarTrigger, icons,
    },
};
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, closure::Closure};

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

#[component]
fn NavigationEntry(
    entry: &'static InventoryEntry,
    is_active: bool,
    expanded: bool,
    on_select: Option<Callback<()>>,
) -> Element {
    let title = display_title(entry.name);
    let done = entry.status == ComponentStatus::Done;
    let link = use_callback(move |slot: Slot| {
        route_slot(
            Route::Component {
                name: entry.name.into(),
            },
            slot,
            on_select,
        )
    });
    rsx! {
        SidebarMenuButton {
            is_active,
            label: (!expanded).then(|| title.clone()),
            class: "docs-nav-item",
            "data-status": if done { "done" } else { "upcoming" },
            r#as: link,
            SidebarMenuLabel { "{title}" }
            if !done {
                SidebarMenuBadge { class: "docs-nav-phase", "P{entry.phase}" }
            }
        }
    }
}

// Keep the route subscription here. Unchanged keyed entries retain their button and slot.
#[component]
fn NavigationTree(expanded: bool, on_select: Option<Callback<()>>) -> Element {
    let current = use_route::<Route>();
    let live_count = done_count();
    let total = total_count();
    let groups = use_hook(|| std::rc::Rc::new(grouped_entries()));

    let active_slug = match &current {
        Route::Component { name } => Some(name.as_str()),
        _ => None,
    };

    let is_catalog = matches!(current, Route::Catalog {});
    let is_home = matches!(current, Route::Landing {});
    let is_wf = matches!(current, Route::Workflows {});
    let is_gs = matches!(current, Route::GettingStarted {});
    let count_badge = format!("{live_count}/{total}");
    rsx! {
        SidebarContent { aria_label: "Component documentation", class: "docs-navigation",
            div { class: "docs-overview-links",
                SidebarMenuButton {
                    is_active: is_home,
                    label: (!expanded).then_some("Home".to_string()),
                    class: "docs-nav-item",
                    r#as: move |slot: Slot| route_slot(Route::Landing {}, slot, on_select),
                    SidebarMenuLabel { "Home" }
                }
                SidebarMenuButton {
                    is_active: is_gs,
                    label: (!expanded).then_some("Getting started".to_string()),
                    class: "docs-nav-item",
                    r#as: move |slot: Slot| route_slot(Route::GettingStarted {}, slot, on_select),
                    SidebarMenuLabel { "Getting started" }
                }
                SidebarMenuButton {
                    is_active: is_wf,
                    label: (!expanded).then_some("Workflows".to_string()),
                    class: "docs-nav-item",
                    r#as: move |slot: Slot| route_slot(Route::Workflows {}, slot, on_select),
                    SidebarMenuLabel { "Workflows" }
                    SidebarMenuBadge { class: "docs-nav-phase", "4" }
                }
                SidebarMenuButton {
                    is_active: is_catalog,
                    label: (!expanded).then_some("All components".to_string()),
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
                        span { "{group_name}" }
                        Badge {
                            variant: BadgeVariant::Cream,
                            size: BadgeSize::Sm,
                            "aria-hidden": "true",
                            "{entries.len()}"
                        }
                        span { class: "sr-only", ", {entries.len()} components" }
                    }
                    CollapsibleContent { class: "docs-library-items",
                        for entry in entries.iter() {
                            NavigationEntry {
                                key: "{entry.name}",
                                entry: *entry,
                                is_active: active_slug == Some(entry.name),
                                expanded,
                                on_select,
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn MobileSidebar(expanded: bool, close: Callback<()>) -> Element {
    let live_count = done_count();
    let total = total_count();
    rsx! {
        Sidebar {
            layout: SidebarLayout::Container,
            appearance: SidebarAppearance::Drawer,
            open: Some(true),
            class: "docs-mobile-sidebar",
            div { class: "docs-rail-settings",
                Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm,
                    "{live_count} / {total} live"
                }
                AppearanceMenu { compact:true }
                DocsMotionPanel { label: "Motion" }
            }
            ScrollArea {
                class: "docs-mobile-drawer-scroll",
                r#type: ScrollAreaType::Auto,
                variant: ScrollAreaVariant::Plain,
                NavigationTree { expanded, on_select: close }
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
                            Some(close),
                        )
                    },
                    "Getting started guide"
                }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
struct RailListener(web_sys::MediaQueryList, Closure<dyn FnMut()>);

#[cfg(target_arch = "wasm32")]
impl Drop for RailListener {
    fn drop(&mut self) {
        let _ = self
            .0
            .remove_event_listener_with_callback("change", self.1.as_ref().unchecked_ref());
    }
}

// Defer the hidden tree on narrow entry. Once shown, keep collapsed groups
// and scroll position through rotations. Fall back to eager mounting on error.
fn use_desktop_navigation() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let mut desktop = use_signal(|| true);
        use_hook(|| {
            let query = web_sys::window()?
                .match_media("(max-width: 900px)")
                .ok()??;
            if !query.matches() {
                return None;
            }
            let listener = Closure::<dyn FnMut()>::new(move || {
                if !*desktop.peek() {
                    desktop.set(true);
                }
            });
            query
                .add_event_listener_with_callback("change", listener.as_ref().unchecked_ref())
                .ok()?;
            desktop.set(false);
            Some(std::rc::Rc::new(RailListener(query, listener)))
        });
        desktop()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        true
    }
}

/// Shared layout wrapping `/docs` and `/docs/:name`.
#[component]
pub(crate) fn DocsLayout() -> Element {
    let mut expanded = use_signal(read_nav_expanded);
    let desktop = use_desktop_navigation();
    let mut mobile_open = use_signal(|| false);
    let search = use_docs_search();
    let close = use_callback(move |()| mobile_open.set(false));
    let desktop_home_href = route_href(&Route::Landing {});
    let mobile_home_href = desktop_home_href.clone();
    rsx! {
        div {
            class: "docs-shell",
            "data-navigation": if expanded() { "expanded" } else { "collapsed" },
            crate::examples::DocsAtmosphere {}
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
                        onclick: move |e: MouseEvent| {
                            if e.modifiers().is_empty()
                                && e.trigger_button() == Some(dioxus::html::input_data::MouseButton::Primary)
                            {
                                e.prevent_default();
                                navigator().push(Route::Landing {});
                            }
                        },
                        if !expanded() {
                            span { class: "sr-only", "Ariadyne UI home" }
                        }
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
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        shape: ButtonShape::Card,
                        class: "docs-search-launch",
                        onclick: move |_| search.open_search(),
                        AnimatedIcon { icon: icons::SEARCH, size: IconSize::Sm }
                        span { class: "docs-search-label", "Search library" }
                        Kbd { "⌘K" }
                    }
                } else {
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        shape: ButtonShape::Card,
                        class: "docs-search-launch",
                        aria_label: Some("Search library"),
                        onclick: move |_| search.open_search(),
                        AnimatedIcon { icon: icons::SEARCH, size: IconSize::Sm }
                    }
                }
                if desktop {
                    div { class: "docs-index-content",
                        ScrollArea {
                            class: "docs-navigation-scroll",
                            r#type: ScrollAreaType::Auto,
                            variant: ScrollAreaVariant::Plain,
                            NavigationTree { expanded: expanded() }
                        }
                    }
                }
                SidebarFooter {
                    div { class: "docs-rail-settings",
                        ThemeControl { show_label: false }
                        AppearanceMenu { compact: true }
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
                    MotionDrawer {
                        title:"Browse components", trigger_label:"Browse", close_label:"Close navigation",
                        width:Some(350.0), open:Some(mobile_open()), on_open_change:move |v| mobile_open.set(v),
                        trigger: move |slot:Slot| rsx! {
                            Button { id:"docs-mobile-browse", size: ButtonSize::Sm, variant: ButtonVariant::Secondary,
                                aria_label:"Browse components", attributes:slot.attributes,
                                AnimatedIcon { icon:icons::MENU, size: IconSize::Sm }
                                "Browse"
                            }
                        },
                        MobileSidebar { expanded: expanded(), close }
                    }
                }
            }

            main { id: "docs-main", class: "docs-main", tabindex: "-1",
                Outlet::<Route> {}
            }
        }
    }
}
