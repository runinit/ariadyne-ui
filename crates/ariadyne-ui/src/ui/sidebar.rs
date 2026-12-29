//! Collapsible navigation rail with shared open state and optional appearances.
//!
//! Exports [`Sidebar`], [`SidebarContent`], [`SidebarFooter`], [`SidebarGroupLabel`],
//! [`SidebarHeader`], [`SidebarMenuBadge`], [`SidebarMenuButton`], [`SidebarMenuLabel`],
//! [`SidebarProvider`], [`SidebarTrigger`], [`SidebarLayout`], [`SidebarAppearance`], and
//! [`use_sidebar`].
//!
//! [`SidebarMenuButton`] accepts an explicit `label` (or a caller-supplied `aria-label`
//! attribute) because Dioxus [`Element`] values do not expose React's `React.Children` text
//! reflection (`getSidebarText`).

use super::{Button, ButtonType, ButtonVariant, Icon, icons};
use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{FlowOptions, MorphCategory, use_flow_group, use_morph},
};
use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, use_controlled};

/// Shared open state provided by [`SidebarProvider`] or [`Sidebar`].
#[derive(Clone, Copy)]
pub struct SidebarContext {
    /// Whether the sidebar rail is expanded.
    pub open: Memo<bool>,
    /// Updates the sidebar expanded state.
    pub set_open: Callback<bool>,
}

/// Returns the nearest [`SidebarContext`] from an enclosing [`Sidebar`] or [`SidebarProvider`].
///
/// Panics if called outside a [`Sidebar`] or [`SidebarProvider`].
pub fn use_sidebar() -> SidebarContext {
    try_use_context::<SidebarContext>()
        .unwrap_or_else(|| panic!("Sidebar parts must be inside Sidebar or SidebarProvider"))
}

/// Placement contract for a [`Sidebar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarLayout {
    /// Fills its parent container.
    #[default]
    Container,
    /// Sticky standalone viewport rail.
    Viewport,
}

impl SidebarLayout {
    fn as_str(self) -> &'static str {
        match self {
            Self::Container => "container",
            Self::Viewport => "viewport",
        }
    }
}

/// Optional visual composition for a [`Sidebar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarAppearance {
    /// Paper folio rail with a soft blue wash.
    Folio,
    /// Compact index rail with a yellow top wash.
    Index,
    /// Full-width drawer composition without an outline stroke.
    Drawer,
}

impl SidebarAppearance {
    fn as_str(self) -> &'static str {
        match self {
            Self::Folio => "folio",
            Self::Index => "index",
            Self::Drawer => "drawer",
        }
    }
}

/// Provides shared expanded/collapsed state to descendant sidebar parts.
#[component]
pub fn SidebarProvider(
    /// Controlled expanded state.
    open: ReadSignal<Option<bool>>,
    /// Initial expanded state when uncontrolled.
    #[props(default = true)]
    default_open: bool,
    /// Called whenever the expanded state changes.
    #[props(default)]
    on_open_change: Callback<bool>,
    children: Element,
) -> Element {
    let (open, set_open) = use_controlled(open, default_open, on_open_change);
    use_context_provider(|| SidebarContext { open, set_open });
    children
}

/// Root navigation rail container. Reuses an enclosing [`SidebarProvider`] when neither `open`
/// nor `on_open_change` is specified.
#[component]
pub fn Sidebar(
    /// Controlled expanded state.
    open: ReadSignal<Option<bool>>,
    /// Initial expanded state when uncontrolled.
    #[props(default = true)]
    default_open: bool,
    /// Called whenever the expanded state changes.
    on_open_change: Option<Callback<bool>>,
    /// Placement contract (`container` fills its parent; `viewport` is a sticky standalone rail).
    #[props(default)]
    layout: SidebarLayout,
    /// Optional visual composition (`folio`, `index`, or `drawer`). Omit for the legacy dark rail.
    appearance: Option<SidebarAppearance>,
    #[props(extends = GlobalAttributes, extends = aside)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let parent = try_use_context::<SidebarContext>();
    let reuse_parent = parent.is_some() && open().is_none() && on_open_change.is_none();
    if reuse_parent {
        rsx! {
            SidebarRail { layout, appearance, attributes, {children} }
        }
    } else {
        rsx! {
            SidebarProvider {
                open,
                default_open,
                on_open_change: on_open_change.unwrap_or_default(),
                SidebarRail { layout, appearance, attributes, {children} }
            }
        }
    }
}

#[component]
fn SidebarRail(
    layout: SidebarLayout,
    appearance: Option<SidebarAppearance>,
    attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let sidebar = use_sidebar();
    let morph = use_morph(MorphCategory::Surfaces);
    let is_open = (sidebar.open)();
    let class = if is_open {
        "v-sidebar"
    } else {
        "v-sidebar -mini"
    };
    let base = attributes!(aside {
        class,
        "data-slot": "sidebar",
        "data-part": "root",
        "data-state": if is_open { "expanded" } else { "collapsed" },
        "data-layout": layout.as_str(),
        "data-appearance": appearance.map(SidebarAppearance::as_str),
        "data-morph": appearance.map(|_| "both"),
        "data-r": appearance.map(|_| "css"),
        onmounted: morph,
    });
    rsx! {
        aside { ..merge(vec![base, attributes]), {children} }
    }
}

/// Top header region inside a [`Sidebar`].
#[component]
pub fn SidebarHeader(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-brand",
        "data-slot": "sidebar-header",
        "data-part": "header",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Button that toggles the enclosing [`Sidebar`]'s expanded and collapsed states.
#[component]
pub fn SidebarTrigger(
    /// Runs before toggling. Call `event.prevent_default()` to keep the current state.
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    /// Custom icon content. Defaults to a left or right chevron matching the open state.
    children: Option<Element>,
) -> Element {
    let sidebar = use_sidebar();
    let is_open = (sidebar.open)();
    let base = attributes!(button {
        class: "v-collapse",
        "data-slot": "sidebar-trigger",
        "data-part": "trigger",
        "data-rail-collapse": "",
        aria_expanded: if is_open { "true" } else { "false" },
        aria_label: if is_open {
            "Collapse the rail"
        } else {
            "Expand the rail"
        },
    });
    let content = children.unwrap_or_else(|| {
        rsx! {
            Icon {
                icon: if is_open {
                    icons::CHEVRON_LEFT
                } else {
                    icons::CHEVRON_RIGHT
                },
            }
        }
    });
    rsx! {
        Button {
            variant: ButtonVariant::Ghost,
            r#type: ButtonType::Button,
            onclick: move |event: MouseEvent| {
                if let Some(onclick) = onclick {
                    onclick.call(event.clone());
                }
                if !is_default_prevented(&event) {
                    let next = !*sidebar.open.peek();
                    sidebar.set_open.call(next);
                }
            },
            attributes: merge(vec![base, attributes]),
            {content}
        }
    }
}

fn is_default_prevented(event: &MouseEvent) -> bool {
    if !event.default_action_enabled() {
        return true;
    }
    #[cfg(target_arch = "wasm32")]
    {
        event
            .data()
            .downcast::<web_sys::MouseEvent>()
            .is_some_and(|e| e.default_prevented())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

/// Primary navigation landmark inside a [`Sidebar`].
#[component]
pub fn SidebarContent(
    #[props(extends = GlobalAttributes, extends = nav)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let flow = use_flow_group(FlowOptions::default());
    let base = attributes!(nav {
        class: "v-nav",
        "data-slot": "sidebar-content",
        "data-part": "viewport",
        aria_label: "Destinations",
        onmounted: flow,
    });
    rsx! {
        nav { ..merge(vec![base, attributes]), {children} }
    }
}

/// Section heading inside [`SidebarContent`].
#[component]
pub fn SidebarGroupLabel(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-nav__group",
        "data-slot": "sidebar-group-label",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Destination link inside [`SidebarContent`].
#[component]
pub fn SidebarMenuButton(
    /// Marks this destination as the current page.
    #[props(default)]
    is_active: bool,
    /// Accessible name for the link, especially when the label is hidden in collapsed mode.
    #[props(into)]
    label: Option<String>,
    /// Called when the destination is activated.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element, such as a button or router link.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = a)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Nav);
    let accessible_label = label.filter(|text| !text.is_empty());
    let mut base = attributes!(a {
        class: "v-nav__item",
        "data-slot": "sidebar-menu-button",
        "data-state": if is_active { "active" } else { "inactive" },
        aria_current: is_active.then_some("page"),
        aria_label: accessible_label,
        onmounted: morph,
    });
    if let Some(onclick) = onclick {
        base.extend(attributes!(a { onclick }));
    }
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! {
            a { ..merged, {children} }
        },
    }
}

/// Truncated text label inside a [`SidebarMenuButton`] or [`SidebarHeader`].
#[component]
pub fn SidebarMenuLabel(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "v-nav__label",
        "data-slot": "sidebar-menu-label",
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

/// Bottom footer region anchored to the end of a [`Sidebar`].
#[component]
pub fn SidebarFooter(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-sidebar__foot",
        "data-slot": "sidebar-footer",
        "data-part": "footer",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Small count badge displayed inside a [`SidebarMenuButton`].
#[component]
pub fn SidebarMenuBadge(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Pills);
    let base = attributes!(span {
        class: "v-nav__count",
        "data-slot": "sidebar-menu-badge",
        onmounted: morph,
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}
