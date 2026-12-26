//! Structures a conversational or activity entry with a main content stack and supporting description.
//!
//! No-op `size="default"` on [`Message`] and no-op `variant="default"` / `size="default"` axes on
//! [`MessageContent`] and [`MessageDescription`] are omitted.

use crate::attributes::{AsChild, Slot, merge};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Sender alignment of a [`Message`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MessageVariant {
    /// Incoming message aligned to the inline start.
    #[default]
    Default,
    /// Outgoing message reversed to the inline end.
    Me,
}

impl MessageVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "v-msg",
            Self::Me => "v-msg -me",
        }
    }
}

/// Conversational or activity row pairing an optional avatar/icon with a [`MessageContent`] stack.
#[component]
pub fn Message(
    #[props(default)] variant: MessageVariant,
    /// Render as another element, such as `article` or `li`.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: variant.class(),
        "data-slot": "message",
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

/// Main vertical stack of content and descriptions inside a [`Message`].
#[component]
pub fn MessageContent(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-msg__stack",
        "data-slot": "message-content",
        "data-part": "content",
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

/// Supporting provenance metadata (sender, timestamp, or status) inside a [`MessageContent`].
#[component]
pub fn MessageDescription(
    /// Render as another element, such as `span` or `time`.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = p)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(p {
        class: "v-prov",
        "data-slot": "message-description",
        "data-part": "description",
    });
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { p { ..merged, {children} } },
    }
}
