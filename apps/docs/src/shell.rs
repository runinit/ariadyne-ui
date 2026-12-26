//! Documentation shell with sticky desktop `Sidebar`, `ScrollArea`, and mobile drawer.

use crate::{
    brand::BrandMark,
    inventory::{ComponentStatus, display_title, done_count, grouped_entries, total_count},
    motion_panel::DocsMotionPanel,
    route::{Route, route_href, route_slot},
    search::use_docs_search,
    theme::ThemeControl,
};
use cojeev_ui::{
    Slot,
    ui::{
        Badge, BadgeSize, BadgeVariant, Button, ButtonShape, ButtonSize, ButtonVariant, Icon,
        IconSize, MotionPresence, MotionSurface, PresencePreset, ScrollArea, ScrollAreaType,
        Sidebar, SidebarAppearance, SidebarContent, SidebarFooter, SidebarLayout, SidebarMenuLabel,
        icons,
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
        let on_catalog_click = on_select;
        let is_catalog = matches!(current, Route::Catalog {});
        let home_href = route_href(&Route::Landing {});
        let gs_href = route_href(&Route::GettingStarted {});
        let cat_href = route_href(&Route::Catalog {});
        rsx! {
            SidebarContent { aria_label: "Component documentation", class: "docs-navigation",
                div { class: "docs-overview-links",
                    a {
                        class: "docs-nav-item",
                        href: "{home_href}",
                        onclick: move |e: MouseEvent| {
                            if e.modifiers().is_empty()
                                && e.trigger_button() == Some(dioxus::html::input_data::MouseButton::Primary)
                            {
                                e.prevent_default();
                                if let Some(cb) = on_select {
                                    cb.call(());
                                }
                                navigator().push(Route::Landing {});
                            }
                        },
                        "Home"
                    }
                    a {
                        class: "docs-nav-item",
                        href: "{gs_href}",
                        onclick: move |e: MouseEvent| {
                            if e.modifiers().is_empty()
                                && e.trigger_button() == Some(dioxus::html::input_data::MouseButton::Primary)
                            {
                                e.prevent_default();
                                if let Some(cb) = on_select {
                                    cb.call(());
                                }
                                navigator().push(Route::GettingStarted {});
                            }
                        },
                        "Getting started"
                    }
                    a {
                        class: "docs-nav-item",
                        href: "{cat_href}",
                        aria_current: is_catalog.then_some("page"),
                        onclick: move |e: MouseEvent| {
                            if e.modifiers().is_empty()
                                && e.trigger_button() == Some(dioxus::html::input_data::MouseButton::Primary)
                            {
                                e.prevent_default();
                                if let Some(cb) = on_catalog_click {
                                    cb.call(());
                                }
                                navigator().push(Route::Catalog {});
                            }
                        },
                        span { "All components" }
                        span { class: "docs-nav-phase", "{live_count}/{total}" }
                    }
                }
                for (group_name, entries) in groups.iter() {
                    details {
                        key: "{group_name}",
                        class: "docs-library-group",
                        open: true,
                        summary { aria_label: "{group_name}, {entries.len()} components",
                            span { "{group_name}" }
                            small { "{entries.len()}" }
                        }
                        div {
                            for entry in entries.iter() {
                                {
                                    let slug = entry.name.to_string();
                                    let title = display_title(entry.name);
                                    let is_active = active_slug.as_deref() == Some(entry.name);
                                    let is_done = entry.status == ComponentStatus::Done;
                                    let target = Route::Component { name: slug.clone() };
                                    let href = route_href(&target);
                                    let phase_tag = format!("P{}", entry.phase);
                                    rsx! {
                                        a {
                                            key: "{slug}",
                                            class: "docs-nav-item",
                                            href: "{href}",
                                            "data-status": if is_done { "done" } else { "upcoming" },
                                            aria_current: is_active.then_some("page"),
                                            onclick: move |e: MouseEvent| {
                                                if e.modifiers().is_empty()
                                                    && e.trigger_button() == Some(dioxus::html::input_data::MouseButton::Primary)
                                                {
                                                    e.prevent_default();
                                                    if let Some(cb) = on_select {
                                                        cb.call(());
                                                    }
                                                    navigator().push(target.clone());
                                                }
                                            },
                                            SidebarMenuLabel { "{title}" }
                                            if !is_done {
                                                span { class: "docs-nav-phase", "{phase_tag}" }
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
                div { class: "docs-rail-heading",
                    a {
                        class: "docs-brand",
                        href: "{desktop_home_href}",
                        aria_label: "000h by Cojeev home",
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
                                "000h"
                                small { "by Cojeev · Dioxus" }
                            }
                        }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        aria_label: if expanded() { "Collapse navigation" } else { "Expand navigation" },
                        aria_expanded: if expanded() { "true" } else { "false" },
                        onclick: move |_| {
                            let next = !expanded();
                            expanded.set(next);
                            save_nav_expanded(next);
                        },
                        Icon {
                            icon: if expanded() { icons::CHEVRON_LEFT } else { icons::CHEVRON_RIGHT },
                            size: IconSize::Sm,
                        }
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
                    Icon { icon: icons::SEARCH, size: IconSize::Sm }
                    if expanded() {
                        span { "Search library" }
                        kbd { "⌘K" }
                    }
                }
                div { class: "docs-index-content",
                    ScrollArea {
                        class: "docs-navigation-scroll",
                        r#type: ScrollAreaType::Auto,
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
                    span { "000h" }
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
                        Icon { icon: icons::SEARCH, size: IconSize::Sm }
                    }
                    ThemeControl { show_label: false }
                    Button {
                        id: "docs-mobile-browse",
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        aria_expanded: if mobile_open() { "true" } else { "false" },
                        aria_controls: "docs-mobile-nav",
                        onclick: move |_| mobile_open.toggle(),
                        Icon {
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
                        div { class: "docs-rail-settings",
                            Badge { variant: BadgeVariant::PinkSoft, size: BadgeSize::Sm,
                                "{live_count} / {total} live"
                            }
                            DocsMotionPanel { label: "Motion" }
                        }
                        ScrollArea {
                            class: "docs-mobile-drawer-scroll",
                            r#type: ScrollAreaType::Auto,
                            {render_nav_tree(Some(Callback::new(move |()| mobile_open.set(false))))}
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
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

            main { id: "docs-main", class: "docs-main", tabindex: "-1",
                Outlet::<Route> {}
            }
        }
    }
}
