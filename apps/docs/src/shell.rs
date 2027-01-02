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
        AnimatedIcon, AppearanceMenu, Button, ButtonShape, ButtonSize, ButtonVariant, Collapsible,
        CollapsibleContent, CollapsibleTrigger, IconSize, Kbd, MotionDrawer, ScrollArea,
        ScrollAreaType, ScrollAreaVariant, Sidebar, SidebarAppearance, SidebarContent,
        SidebarFooter, SidebarGroupLabel, SidebarHeader, SidebarLayout, SidebarMenuBadge,
        SidebarMenuButton, SidebarMenuLabel, SidebarTrigger, icons,
    },
};
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, closure::Closure};

#[cfg(target_arch = "wasm32")]
const NAV_PREF_KEY: &str = "cojeev-docs-navigation";
#[cfg(target_arch = "wasm32")]
const COLLAPSED_STYLE_KEY: &str = "cojeev-docs-collapsed-style";

/// Selectable visual layout used when the desktop docs sidebar is collapsed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum CollapsedStyle {
    /// Upstream Cojeev compact floating ribbon with fold-down component index.
    #[default]
    Ribbon,
    /// Full-height narrow rail keeping the component index visible with three bottom icons.
    Mini,
    /// Ultra-slim icon dock with quick route icons and centered bottom controls.
    Icon,
}

impl CollapsedStyle {
    pub(crate) const ALL: [Self; 3] = [Self::Ribbon, Self::Mini, Self::Icon];

    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Ribbon => "ribbon",
            Self::Mini => "mini",
            Self::Icon => "icon",
        }
    }

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Self::Ribbon => "Ribbon",
            Self::Mini => "Mini",
            Self::Icon => "Icon",
        }
    }

    pub(crate) const fn next(self) -> Self {
        match self {
            Self::Ribbon => Self::Mini,
            Self::Mini => Self::Icon,
            Self::Icon => Self::Ribbon,
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn parse(raw: &str) -> Option<Self> {
        match raw {
            "ribbon" => Some(Self::Ribbon),
            "mini" => Some(Self::Mini),
            "icon" => Some(Self::Icon),
            _ => None,
        }
    }
}

/// Shared collapsed-rail presentation context consumed by the sidebar and motion sheet.
#[derive(Clone, Copy)]
pub(crate) struct DocsSidebarContext {
    pub(crate) style: Signal<CollapsedStyle>,
}

impl DocsSidebarContext {
    pub(crate) fn set_style(mut self, next: CollapsedStyle) {
        self.style.set(next);
        save_collapsed_style(next);
    }
}

fn read_collapsed_style() -> CollapsedStyle {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window()
            && let Ok(Some(storage)) = window.local_storage()
            && let Ok(Some(val)) = storage.get_item(COLLAPSED_STYLE_KEY)
            && let Some(parsed) = CollapsedStyle::parse(&val)
        {
            return parsed;
        }
    }
    CollapsedStyle::default()
}

fn save_collapsed_style(_style: CollapsedStyle) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(window) = web_sys::window()
            && let Ok(Some(storage)) = window.local_storage()
        {
            let _ = storage.set_item(COLLAPSED_STYLE_KEY, _style.as_str());
        }
    }
}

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

// Keep the route subscription here. Unchanged keyed entries retain their button and slot, and
// rail collapse/expand does not re-render the entire navigation tree.
#[component]
fn NavigationTree(on_select: Option<Callback<()>>) -> Element {
    let current = use_route::<Route>();
    let live_count = done_count();
    let total = total_count();
    let groups = use_hook(|| std::rc::Rc::new(grouped_entries()));
    let mut open_groups = use_signal(|| {
        let mut set = std::collections::BTreeSet::<&'static str>::new();
        if matches!(current, Route::Catalog {} | Route::Component { .. }) {
            for (group_name, _) in groups.iter() {
                set.insert(*group_name);
            }
        }
        set
    });

    let active_slug = match &current {
        Route::Component { name } => Some(name.as_str()),
        _ => None,
    };
    let active_group = active_slug.and_then(|slug| {
        groups.iter().find_map(|(group_name, entries)| {
            entries
                .iter()
                .any(|entry| entry.name == slug)
                .then_some(*group_name)
        })
    });
    use_effect(use_reactive(&active_group, move |group| {
        if let Some(group_name) = group
            && !open_groups.peek().contains(group_name)
        {
            open_groups.write().insert(group_name);
        }
    }));

    let is_catalog = matches!(current, Route::Catalog {});
    let is_wf = matches!(current, Route::Workflows {});
    let is_wf_ed = matches!(current, Route::WorkflowEditor {});
    let is_recipes = matches!(current, Route::Recipes {});
    let is_hooks = matches!(current, Route::Hooks {});
    let is_studio = matches!(current, Route::ThemeStudio {});
    let is_gs = matches!(current, Route::GettingStarted {});
    let count_badge = format!("{live_count}/{total}");
    let gs_link =
        use_callback(move |slot: Slot| route_slot(Route::GettingStarted {}, slot, on_select));
    let wf_link = use_callback(move |slot: Slot| route_slot(Route::Workflows {}, slot, on_select));
    let wf_ed_link =
        use_callback(move |slot: Slot| route_slot(Route::WorkflowEditor {}, slot, on_select));
    let recipes_link =
        use_callback(move |slot: Slot| route_slot(Route::Recipes {}, slot, on_select));
    let hooks_link = use_callback(move |slot: Slot| route_slot(Route::Hooks {}, slot, on_select));
    let studio_link =
        use_callback(move |slot: Slot| route_slot(Route::ThemeStudio {}, slot, on_select));
    let catalog_link =
        use_callback(move |slot: Slot| route_slot(Route::Catalog {}, slot, on_select));
    rsx! {
        SidebarContent { aria_label: "Component documentation", class: "docs-navigation",
            div { class: "docs-overview-links",
                div { class: "docs-nav-section",
                    SidebarGroupLabel { class: "docs-nav-group-label",
                        AnimatedIcon { icon: icons::BOOK_OPEN, size: IconSize::Sm, class: "docs-nav-group-icon" }
                        span { "Guide" }
                    }
                    SidebarMenuButton {
                        is_active: is_gs,
                        class: "docs-nav-item",
                        r#as: gs_link,
                        AnimatedIcon { icon: icons::BOOK_OPEN, size: IconSize::Sm, class: "docs-nav-item-icon" }
                        SidebarMenuLabel { "Getting started" }
                    }
                    SidebarMenuButton {
                        is_active: is_hooks,
                        class: "docs-nav-item",
                        r#as: hooks_link,
                        AnimatedIcon { icon: icons::WRENCH, size: IconSize::Sm, class: "docs-nav-item-icon" }
                        SidebarMenuLabel { "Hooks" }
                    }
                    SidebarMenuButton {
                        is_active: is_recipes,
                        class: "docs-nav-item",
                        r#as: recipes_link,
                        AnimatedIcon { icon: icons::LAYOUT_TEMPLATE, size: IconSize::Sm, class: "docs-nav-item-icon" }
                        SidebarMenuLabel { "Recipes" }
                        SidebarMenuBadge { class: "docs-nav-phase", "12" }
                    }
                }
                div { class: "docs-nav-section",
                    SidebarGroupLabel { class: "docs-nav-group-label",
                        AnimatedIcon { icon: icons::SPARKLES, size: IconSize::Sm, class: "docs-nav-group-icon" }
                        span { "Studios & Workspaces" }
                    }
                    SidebarMenuButton {
                        is_active: is_studio,
                        class: "docs-nav-item",
                        r#as: studio_link,
                        AnimatedIcon { icon: icons::PALETTE, size: IconSize::Sm, class: "docs-nav-item-icon" }
                        SidebarMenuLabel { "Theme Studio" }
                    }
                    SidebarMenuButton {
                        is_active: is_wf_ed,
                        class: "docs-nav-item",
                        r#as: wf_ed_link,
                        AnimatedIcon { icon: icons::WORKFLOW, size: IconSize::Sm, class: "docs-nav-item-icon" }
                        SidebarMenuLabel { "Graph Editor" }
                    }
                    SidebarMenuButton {
                        is_active: is_wf,
                        class: "docs-nav-item",
                        r#as: wf_link,
                        AnimatedIcon { icon: icons::LAYERS, size: IconSize::Sm, class: "docs-nav-item-icon" }
                        SidebarMenuLabel { "Workflows" }
                        SidebarMenuBadge { class: "docs-nav-phase", "8" }
                    }
                }
                div { class: "docs-nav-section",
                    SidebarGroupLabel { class: "docs-nav-group-label",
                        AnimatedIcon { icon: icons::LAYOUT_GRID, size: IconSize::Sm, class: "docs-nav-group-icon" }
                        span { "Library" }
                        small {
                            class: "docs-library-count",
                            "aria-hidden": "true",
                            "{total}"
                        }
                    }
                    SidebarMenuButton {
                        is_active: is_catalog,
                        class: "docs-nav-item",
                        r#as: catalog_link,
                        AnimatedIcon { icon: icons::LAYOUT_GRID, size: IconSize::Sm, class: "docs-nav-item-icon" }
                        SidebarMenuLabel { "All components" }
                        SidebarMenuBadge { class: "docs-nav-phase", "{count_badge}" }
                    }
                }
            }
            for (group_name, entries) in groups.iter() {
                {
                    let group_key = *group_name;
                    let is_open = open_groups.read().contains(group_key);
                    rsx! {
                        Collapsible {
                            key: "{group_key}",
                            open: is_open,
                            on_open_change: move |next: bool| {
                                let already_open = open_groups.peek().contains(group_key);
                                if next && !already_open {
                                    open_groups.write().insert(group_key);
                                } else if !next && already_open {
                                    open_groups.write().remove(group_key);
                                }
                            },
                            class: "docs-library-group",
                            CollapsibleTrigger {
                                class: "docs-library-trigger",
                                span { "{group_key}" }
                                small {
                                    class: "docs-library-count",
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
                                        on_select,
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
fn MobileSidebar(close: Callback<()>, on_search: Callback<()>) -> Element {
    rsx! {
        Sidebar {
            layout: SidebarLayout::Container,
            appearance: SidebarAppearance::Drawer,
            open: true,
            class: "docs-mobile-sidebar",
            div { class: "docs-search-row",
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    shape: ButtonShape::Card,
                    class: "docs-search-launch",
                    aria_label: Some("Search components"),
                    onclick: move |_| on_search.call(()),
                    AnimatedIcon { icon: icons::SEARCH, size: IconSize::Sm }
                    span { class: "docs-search-label", "Search library" }
                }
            }
            ScrollArea {
                class: "docs-mobile-drawer-scroll",
                r#type: ScrollAreaType::Auto,
                variant: ScrollAreaVariant::Plain,
                NavigationTree { on_select: close }
            }
            SidebarFooter { class: "docs-navigation-footer",
                div { class: "docs-rail-settings", aria_label: "Display settings",
                    ThemeControl { show_label: true, label: Some("Theme".to_string()) }
                    AppearanceMenu { compact: false }
                    DocsMotionPanel { label: "Motion", icon_only: false }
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
        let desktop = use_signal(|| {
            !web_sys::window()
                .and_then(|w| w.match_media("(max-width: 900px)").ok().flatten())
                .is_some_and(|q| q.matches())
        });
        use_hook(|| {
            if *desktop.peek() {
                return None;
            }
            let query = web_sys::window()?
                .match_media("(max-width: 900px)")
                .ok()??;
            if !query.matches() {
                return None;
            }
            let listener = Closure::<dyn FnMut()>::new(move || {
                ariadyne_ui::hooks::set_if_changed(desktop, true);
            });
            query
                .add_event_listener_with_callback("change", listener.as_ref().unchecked_ref())
                .ok()?;
            Some(std::rc::Rc::new(RailListener(query, listener)))
        });
        desktop()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        true
    }
}

#[component]
fn IconDockNav() -> Element {
    let current = use_route::<Route>();
    let is_gs = matches!(current, Route::GettingStarted {});
    let is_wf = matches!(current, Route::Workflows {});
    let is_wf_ed = matches!(current, Route::WorkflowEditor {});
    let is_recipes = matches!(current, Route::Recipes {});
    let is_hooks = matches!(current, Route::Hooks {});
    let is_studio = matches!(current, Route::ThemeStudio {});
    let is_catalog = matches!(current, Route::Catalog {} | Route::Component { .. });
    rsx! {
        SidebarContent { aria_label: "Quick navigation", class: "docs-icon-dock-nav",
            SidebarMenuButton {
                is_active: is_gs,
                label: "Getting started",
                title: "Getting started",
                class: "docs-nav-item docs-icon-nav-item",
                r#as: move |slot: Slot| route_slot(Route::GettingStarted {}, slot, None),
                AnimatedIcon { icon: icons::BOOK_OPEN, size: IconSize::Sm }
            }
            SidebarMenuButton {
                is_active: is_hooks,
                label: "Hooks",
                title: "Hooks",
                class: "docs-nav-item docs-icon-nav-item",
                r#as: move |slot: Slot| route_slot(Route::Hooks {}, slot, None),
                AnimatedIcon { icon: icons::WRENCH, size: IconSize::Sm }
            }
            SidebarMenuButton {
                is_active: is_recipes,
                label: "Recipes",
                title: "Recipes",
                class: "docs-nav-item docs-icon-nav-item",
                r#as: move |slot: Slot| route_slot(Route::Recipes {}, slot, None),
                AnimatedIcon { icon: icons::LAYOUT_TEMPLATE, size: IconSize::Sm }
            }
            div { class: "docs-icon-dock-sep", aria_hidden: "true" }
            SidebarMenuButton {
                is_active: is_studio,
                label: "Theme Studio",
                title: "Theme Studio",
                class: "docs-nav-item docs-icon-nav-item",
                r#as: move |slot: Slot| route_slot(Route::ThemeStudio {}, slot, None),
                AnimatedIcon { icon: icons::PALETTE, size: IconSize::Sm }
            }
            SidebarMenuButton {
                is_active: is_wf_ed,
                label: "Graph Editor",
                title: "Graph Editor",
                class: "docs-nav-item docs-icon-nav-item",
                r#as: move |slot: Slot| route_slot(Route::WorkflowEditor {}, slot, None),
                AnimatedIcon { icon: icons::WORKFLOW, size: IconSize::Sm }
            }
            SidebarMenuButton {
                is_active: is_wf,
                label: "Workflows",
                title: "Workflows",
                class: "docs-nav-item docs-icon-nav-item",
                r#as: move |slot: Slot| route_slot(Route::Workflows {}, slot, None),
                AnimatedIcon { icon: icons::LAYERS, size: IconSize::Sm }
            }
            div { class: "docs-icon-dock-sep", aria_hidden: "true" }
            SidebarMenuButton {
                is_active: is_catalog,
                label: "All components",
                title: "All components",
                class: "docs-nav-item docs-icon-nav-item",
                r#as: move |slot: Slot| route_slot(Route::Catalog {}, slot, None),
                AnimatedIcon { icon: icons::LAYOUT_GRID, size: IconSize::Sm }
            }
        }
    }
}

#[component]
fn CollapsedStyleSwitcher(style: CollapsedStyle, on_select: Callback<CollapsedStyle>) -> Element {
    if style == CollapsedStyle::Icon {
        let next = style.next();
        let tooltip = format!(
            "Collapsed style: {} (switch to {})",
            style.label(),
            next.label()
        );
        return rsx! {
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                class: "docs-collapsed-style-cycle",
                aria_label: tooltip.clone(),
                title: tooltip,
                onclick: move |_| on_select.call(next),
                AnimatedIcon { icon: icons::PANEL_LEFT, size: IconSize::Sm }
            }
        };
    }
    rsx! {
        div {
            class: "docs-collapsed-style-switcher",
            role: "group",
            "aria-label": "Collapsed sidebar style",
            for option in CollapsedStyle::ALL {
                button {
                    key: "{option.as_str()}",
                    r#type: "button",
                    class: "docs-collapsed-style-pill",
                    "data-active": if style == option { "true" } else { "false" },
                    "aria-pressed": if style == option { "true" } else { "false" },
                    onclick: move |_| on_select.call(option),
                    "{option.label()}"
                }
            }
        }
    }
}

/// Shared layout wrapping guides, workspaces, studios, catalog, and component pages.
#[component]
pub(crate) fn DocsLayout() -> Element {
    let current = use_route::<Route>();
    let is_wide = matches!(
        current,
        Route::Workflows {} | Route::WorkflowEditor {} | Route::ThemeStudio {} | Route::Recipes {}
    );
    let width_mode = if is_wide { "wide" } else { "reading" };
    let mut expanded = use_signal(read_nav_expanded);
    let collapsed_style = use_signal(read_collapsed_style);
    let sidebar_ctx = use_context_provider(|| DocsSidebarContext {
        style: collapsed_style,
    });
    let mut compact_index_open = use_signal(|| false);
    let desktop = use_desktop_navigation();
    let mut mobile_open = use_signal(|| false);
    let search = use_docs_search();
    let close = use_callback(move |()| mobile_open.set(false));
    let close_ribbon = use_callback(move |()| {
        ariadyne_ui::hooks::set_if_changed(compact_index_open, false);
    });
    let mut search_after_close = use_hook(|| CopyValue::new(false));
    let on_mobile_search = use_callback(move |()| {
        search_after_close.set(true);
        mobile_open.set(false);
    });
    let desktop_home_href = route_href(&Route::Landing {});
    let mobile_home_href = desktop_home_href.clone();

    let style = collapsed_style();
    let is_expanded = expanded();
    let is_ribbon = !is_expanded && style == CollapsedStyle::Ribbon;
    let is_mini = !is_expanded && style == CollapsedStyle::Mini;
    let is_icon = !is_expanded && style == CollapsedStyle::Icon;
    let show_settings_labels = is_expanded || is_ribbon;
    let ribbon_index_open = is_ribbon && compact_index_open();

    let on_style_select = use_callback(move |next: CollapsedStyle| {
        sidebar_ctx.set_style(next);
        if next != CollapsedStyle::Ribbon {
            compact_index_open.set(false);
        }
    });

    rsx! {
        div {
            class: "docs-shell",
            "data-docs-width": width_mode,
            "data-navigation": if is_expanded { "expanded" } else { "collapsed" },
            "data-collapsed-style": style.as_str(),
            onkeydown: move |e: KeyboardEvent| {
                if is_ribbon && compact_index_open() && e.key() == Key::Escape {
                    #[cfg(target_arch = "wasm32")]
                    let fold = if !e.default_action_enabled() {
                        false
                    } else if let Some(raw) = e.data().downcast::<web_sys::KeyboardEvent>() {
                        if raw.default_prevented() {
                            false
                        } else if let Some(target) = raw.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                            && let Some(rail) = web_sys::window()
                                .and_then(|w| w.document())
                                .and_then(|d| d.get_element_by_id("docs-navigation"))
                        {
                            // Portalled overlays (Colours popover, Motion sheet) own Escape first.
                            rail.contains(Some(target.as_ref()))
                        } else {
                            false
                        }
                    } else {
                        true
                    };
                    #[cfg(not(target_arch = "wasm32"))]
                    let fold = e.default_action_enabled();
                    if fold {
                        e.prevent_default();
                        compact_index_open.set(false);
                        #[cfg(target_arch = "wasm32")]
                        if let Some(btn) = web_sys::window()
                            .and_then(|w| w.document())
                            .and_then(|d| d.get_element_by_id("docs-compact-disclosure"))
                            .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
                        {
                            let opts = web_sys::FocusOptions::new();
                            opts.set_prevent_scroll(true);
                            let _ = btn.focus_with_options(&opts);
                        }
                    }
                }
            },
            crate::examples::DocsAtmosphere {}
            a { class: "docs-skip", href: "#docs-main", "Skip to content" }

            // Desktop sticky rail
            Sidebar {
                id: "docs-navigation",
                class: "docs-sidebar",
                "data-morph": "none",
                "data-morph-isolate": "true",
                "data-collapsed-style": style.as_str(),
                "data-compact-index": if ribbon_index_open { "open" } else { "closed" },
                layout: SidebarLayout::Container,
                open: expanded,
                on_open_change: move |next: bool| {
                    expanded.set(next);
                    compact_index_open.set(false);
                    save_nav_expanded(next);
                },
                div {
                    class: "docs-navigation-surface",
                    "data-slot": "navigation-surface",
                    aria_hidden: "true",
                    div { class: "docs-navigation-art" }
                }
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
                        if !is_expanded {
                            span { class: "sr-only", "Ariadyne UI home" }
                        }
                        span { class: "docs-brand-seal",
                            BrandMark {}
                        }
                        if is_expanded {
                            span { class: "docs-brand-name",
                                "Ariadyne UI"
                                small { "Rust & Dioxus UI" }
                            }
                        }
                    }
                    SidebarTrigger {
                        aria_label: if is_expanded { "Collapse navigation" } else { "Expand navigation" },
                        title: if is_expanded { "Collapse navigation" } else { "Expand navigation" },
                        AnimatedIcon {
                            icon: if is_expanded { icons::CHEVRON_LEFT } else { icons::ARROW_RIGHT },
                            size: IconSize::Sm,
                        }
                    }
                }
                if is_expanded {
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
                } else if is_icon {
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        shape: ButtonShape::Card,
                        class: "docs-search-launch docs-search-launch--icon",
                        aria_label: Some("Search library"),
                        title: Some("Search library (⌘K)"),
                        onclick: move |_| search.open_search(),
                        AnimatedIcon { icon: icons::SEARCH, size: IconSize::Sm }
                    }
                } else {
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        shape: ButtonShape::Card,
                        class: "docs-search-launch",
                        aria_label: Some("Search components"),
                        onclick: move |_| search.open_search(),
                        AnimatedIcon { icon: icons::SEARCH, size: IconSize::Sm }
                        span { class: "docs-search-label", "Search" }
                    }
                }
                if is_ribbon {
                    div { class: "docs-rail-settings docs-rail-settings--stacked", aria_label: "Display settings",
                        ThemeControl { show_label: true, label: Some("Theme".to_string()) }
                        AppearanceMenu { compact: false }
                        DocsMotionPanel { label: "Motion", icon_only: false }
                    }
                }
                if desktop {
                    if is_icon {
                        IconDockNav {}
                    } else {
                        div {
                            id: "docs-index-content",
                            class: "docs-index-content",
                            hidden: is_ribbon && !ribbon_index_open,
                            ScrollArea {
                                class: "docs-navigation-scroll",
                                r#type: ScrollAreaType::Auto,
                                variant: ScrollAreaVariant::Plain,
                                NavigationTree { on_select: close_ribbon }
                            }
                        }
                    }
                }
                if is_ribbon {
                    Button {
                        id: "docs-compact-disclosure",
                        variant: ButtonVariant::Secondary,
                        size: ButtonSize::Sm,
                        class: "docs-compact-disclosure",
                        aria_label: if ribbon_index_open {
                            "Hide compact component index"
                        } else {
                            "Show compact component index"
                        },
                        aria_controls: "docs-index-content",
                        aria_expanded: if ribbon_index_open { "true" } else { "false" },
                        onclick: move |_| compact_index_open.set(!compact_index_open()),
                        span {
                            if ribbon_index_open { "Fold index" } else { "Components" }
                        }
                        span { class: "docs-compact-disclosure-arrow", aria_hidden: "true",
                            AnimatedIcon { icon: icons::CHEVRON_DOWN, size: IconSize::Sm }
                        }
                    }
                }
                SidebarFooter { class: "docs-navigation-footer",
                    if !is_ribbon {
                        div {
                            class: if is_mini {
                                "docs-rail-settings docs-rail-settings--icons-row"
                            } else if is_icon {
                                "docs-rail-settings docs-rail-settings--icons-col"
                            } else {
                                "docs-rail-settings"
                            },
                            aria_label: "Display settings",
                            ThemeControl {
                                show_label: show_settings_labels,
                                label: show_settings_labels.then(|| "Theme".to_string()),
                            }
                            AppearanceMenu { compact: !show_settings_labels }
                            DocsMotionPanel {
                                label: "Motion",
                                icon_only: !show_settings_labels,
                            }
                        }
                    }
                    if !is_expanded {
                        CollapsedStyleSwitcher {
                            style,
                            on_select: on_style_select,
                        }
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
                        class: "docs-mobile-drawer",
                        title:"Browse components", trigger_label:"Browse", close_label:"Close navigation",
                        width:Some(340.0), open:mobile_open, on_open_change:move |v| mobile_open.set(v),
                        on_close_auto_focus: move |event: ariadyne_ui::ui::MotionDrawerEvent| {
                            if search_after_close.replace(false) {
                                // Return focus now so Search remembers Browse as its opener.
                                // The drawer's deferred restore would steal focus from the input.
                                event.prevent_default();
                                #[cfg(target_arch = "wasm32")]
                                if let Some(browse) = web_sys::window()
                                    .and_then(|window| window.document())
                                    .and_then(|doc| doc.get_element_by_id("docs-mobile-browse"))
                                    .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
                                {
                                    ariadyne_ui::motion::restore_focus(&browse);
                                }
                                search.open_search();
                            }
                        },
                        trigger: move |slot:Slot| rsx! {
                            Button { id:"docs-mobile-browse", size: ButtonSize::Sm, variant: ButtonVariant::Secondary,
                                aria_label:"Browse components", attributes:slot.attributes,
                                AnimatedIcon { icon:icons::MENU, size: IconSize::Sm }
                                "Browse"
                            }
                        },
                        MobileSidebar { close, on_search: on_mobile_search }
                    }
                }
            }

            main {
                id: "docs-main",
                class: "docs-main",
                "data-morph-isolate": "true",
                "data-docs-width": width_mode,
                tabindex: "-1",
                Outlet::<Route> {}
            }
        }
    }
}
