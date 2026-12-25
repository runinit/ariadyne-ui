//! Navigation trail showing the current location within a hierarchy.

use super::{Icon, IconButton, icons};
use crate::attributes::{AsChild, Slot, merge};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Visual arrangement for a [`Breadcrumb`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BreadcrumbPresentation {
    /// Inline trail with a highlighted current page.
    #[default]
    Trail,
    /// Compact card layout with a leading back button and wrapped current page.
    Pocket,
    /// Vertical indented directory tree.
    Directory,
}

impl BreadcrumbPresentation {
    fn as_str(self) -> &'static str {
        match self {
            Self::Trail => "trail",
            Self::Pocket => "pocket",
            Self::Directory => "directory",
        }
    }
}

/// Landmark wrapper for a hierarchical navigation trail.
#[component]
pub fn Breadcrumb(
    /// Authored layout arrangement. Omit to keep the plain inline breadcrumb.
    presentation: Option<BreadcrumbPresentation>,
    #[props(extends = GlobalAttributes, extends = nav)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(nav {
        class: "v-crumbs",
        "data-slot": "breadcrumb",
        "data-part": "root",
        "data-presentation": presentation.map(BreadcrumbPresentation::as_str),
        aria_label: "Breadcrumb",
    });
    rsx! {
        nav { ..merge(vec![base, attributes]), {children} }
    }
}

/// Ordered list container holding breadcrumb items and separators.
#[component]
pub fn BreadcrumbList(
    #[props(extends = GlobalAttributes, extends = ol)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(ol {
        "data-slot": "breadcrumb-list",
    });
    rsx! {
        ol { ..merge(vec![base, attributes]), {children} }
    }
}

/// Single step in a [`BreadcrumbList`].
#[component]
pub fn BreadcrumbItem(
    #[props(extends = GlobalAttributes, extends = li)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(li {
        "data-slot": "breadcrumb-item",
    });
    rsx! {
        li { ..merge(vec![base, attributes]), {children} }
    }
}

/// Link to an ancestor location in the trail.
#[component]
pub fn BreadcrumbLink(
    /// Render as another element, such as a router link.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = a)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(a {
        "data-slot": "breadcrumb-link",
        "data-part": "item",
        "data-stable-hit": "",
    });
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

/// Non-interactive label for the current page at the end of the trail.
#[component]
pub fn BreadcrumbPage(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        "data-slot": "breadcrumb-page",
        "data-part": "page",
        aria_current: "page",
        "data-state": "active",
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

/// Decorative separator between adjacent breadcrumb items.
#[component]
pub fn BreadcrumbSeparator(
    /// Render as another element instead of `<li>`.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = li)] attributes: Vec<Attribute>,
    /// Custom separator glyph. Defaults to a right chevron icon.
    children: Option<Element>,
) -> Element {
    let base = attributes!(li {
        "data-slot": "breadcrumb-separator",
        role: "presentation",
        aria_hidden: "true",
    });
    let merged = merge(vec![base, attributes]);
    let content = children.unwrap_or_else(|| {
        rsx! {
            Icon { icon: icons::CHEVRON_RIGHT }
        }
    });
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children: content,
        }),
        None => rsx! {
            li { ..merged, {content} }
        },
    }
}

/// Decorative ellipsis marking collapsed ancestors in a long trail.
#[component]
pub fn BreadcrumbEllipsis(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(span {
        "data-slot": "breadcrumb-ellipsis",
        role: "presentation",
        aria_hidden: "true",
    });
    rsx! {
        span { ..merge(vec![base, attributes]), "\u{2026}" }
    }
}

/// Round 44px back control paired with a breadcrumb trail.
#[component]
pub fn BreadcrumbBack(
    /// Handler invoked when the back button is activated.
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    /// Custom icon content. Defaults to a left arrow icon.
    children: Option<Element>,
) -> Element {
    let base = attributes!(button {
        "data-slot": "breadcrumb-back",
        "data-stable-hit": "",
        r#type: "button",
        aria_label: "Back",
    });
    let content = children.unwrap_or_else(|| {
        rsx! {
            Icon { icon: icons::ARROW_LEFT }
        }
    });
    rsx! {
        IconButton { onclick, attributes: merge(vec![base, attributes]), {content} }
    }
}
