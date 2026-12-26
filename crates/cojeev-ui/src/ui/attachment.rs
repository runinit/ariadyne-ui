//! Compact attachment row for presenting a file type badge, name, metadata, and nearby actions.
//!
//! Exports [`Attachment`], [`AttachmentType`], [`AttachmentName`], [`AttachmentMeta`],
//! [`AttachmentActions`], and [`AttachmentAction`].

use super::{Disk, IconButton};
use crate::attributes::{AsChild, Slot, merge};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Pill container for a file attachment row.
#[component]
pub fn Attachment(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-attach",
        "data-slot": "attachment",
        "data-part": "root",
    });
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { div { ..merged, {children} } },
    }
}

/// Circular ink disk displaying a short file type label or icon inside an [`Attachment`].
#[component]
pub fn AttachmentType(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        "data-slot": "attachment-type",
    });
    rsx! {
        Disk { attributes: merge(vec![base, attributes]), {children} }
    }
}

/// Truncating file name label inside an [`Attachment`].
///
/// May wrap an [`AttachmentMeta`] directly or sit with one inside a `<div>`.
#[component]
pub fn AttachmentName(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "v-attach__name",
        "data-slot": "attachment-name",
        "data-part": "title",
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

/// Secondary file metadata line inside an [`AttachmentName`] or adjacent container.
#[component]
pub fn AttachmentMeta(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "v-attach__meta",
        "data-slot": "attachment-meta",
        "data-part": "description",
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

/// Non-shrinking container grouping trailing [`AttachmentAction`] buttons.
#[component]
pub fn AttachmentActions(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "v-actions",
        "data-slot": "attachment-actions",
        "data-part": "footer",
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

/// Circular 36px icon button for preview, download, or removal actions. Give it an `aria_label`.
#[component]
pub fn AttachmentAction(
    /// Handler invoked when the action button is activated.
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(button {
        r#type: "button",
        "data-slot": "attachment-action",
    });
    rsx! {
        IconButton { onclick, attributes: merge(vec![base, attributes]), {children} }
    }
}
