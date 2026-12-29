//! Upstream exposes a no-op `size="default"` variant axis on every alert part; it is omitted
//! here.

use super::{Button, ButtonVariant};
use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{MorphCategory, use_morph},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Semantic tone of an [`Alert`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AlertVariant {
    /// Neutral beige surface.
    #[default]
    Default,
    /// Informational blue tint.
    Info,
    /// Positive olive tint.
    Ok,
    /// Caution yellow tint.
    Warn,
    /// Urgent danger tint.
    Danger,
    /// High-emphasis pink surface.
    Pink,
}

impl AlertVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Info => "-info",
            Self::Ok => "-ok",
            Self::Warn => "-warn",
            Self::Danger => "-danger",
            Self::Pink => "-pink",
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Info => "info",
            Self::Ok => "ok",
            Self::Warn => "warn",
            Self::Danger => "danger",
            Self::Pink => "pink",
        }
    }
}

/// Optional layout composition for an [`Alert`]. Omitting it keeps the default stamped card.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AlertPresentation {
    /// Bordered note with an accent start rail.
    Note,
    /// Compact banner with trailing actions.
    Banner,
    /// Editorial dispatch with a folded corner.
    Dispatch,
}

impl AlertPresentation {
    fn as_str(self) -> &'static str {
        match self {
            Self::Note => "note",
            Self::Banner => "banner",
            Self::Dispatch => "dispatch",
        }
    }
}

/// A callout message with an optional icon stamp, actions and dismiss control.
#[component]
pub fn Alert(
    #[props(default)] variant: AlertVariant,
    /// Layout composition, independent of the semantic [`AlertVariant`].
    presentation: Option<AlertPresentation>,
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Cards);
    let class = match variant.class() {
        "" => "v-alert".to_string(),
        modifier => format!("v-alert {modifier}"),
    };
    let base = attributes!(div {
        class,
        "data-slot": "alert",
        "data-part": "root",
        "data-presentation": presentation.map(AlertPresentation::as_str),
        "data-tone": variant.as_str(),
        "data-morph": presentation.map(|_| "none"),
        role: "alert",
        onmounted: morph,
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

/// Text and action column inside an [`Alert`].
#[component]
pub fn AlertBody(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-alert__body",
        "data-slot": "alert-body",
        "data-part": "body",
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

/// Short heading summarizing an [`Alert`].
#[component]
pub fn AlertTitle(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-alert__title",
        "data-slot": "alert-title",
        "data-part": "title",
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

/// Supporting detail text inside an [`AlertBody`].
#[component]
pub fn AlertDescription(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-alert__text",
        "data-slot": "alert-description",
        "data-part": "description",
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

/// Uppercase label displayed above an [`AlertTitle`].
#[component]
pub fn AlertKicker(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-alert__kicker",
        "data-slot": "alert-kicker",
        "data-part": "kicker",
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

/// Morphing pebble stamp holding the icon of an [`Alert`].
#[component]
pub fn AlertIcon(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let morph = use_morph(MorphCategory::Icons);
    let base = attributes!(span {
        class: "v-alert__blob",
        "data-slot": "alert-icon",
        "data-part": "icon",
        "data-morph": "fill",
        "data-shape": "pebble",
        "data-tier": "blob",
        onmounted: morph,
    });
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children: rsx! { {children} },
        }),
        None => rsx! { span { ..merged, {children} } },
    }
}

/// Row of follow-up actions inside an [`AlertBody`].
#[component]
pub fn AlertActions(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-alert__actions",
        "data-slot": "alert-footer",
        "data-part": "footer",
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

/// Dismiss button pinned to the corner of an [`Alert`].
#[component]
pub fn AlertClose(
    #[props(default)] disabled: ReadSignal<bool>,
    /// Runs when clicked while enabled.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let mut base = attributes!(button {
        class: "v-alert__close",
        "data-slot": "alert-close",
        "data-part": "close",
        "data-morph": "none",
        "data-flow": "off",
        "data-stable-hit": "",
        aria_label: "Dismiss alert",
    });
    if r#as.is_none() {
        base.extend(attributes!(button {
            r#type: "button",
            disabled: disabled()
        }));
    }
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => {
            let slot_attrs = merged;
            rsx! {
                Button {
                    variant: ButtonVariant::Ghost,
                    disabled,
                    onclick,
                    r#as: move |slot: Slot| {
                        render.call(Slot {
                            attributes: merge(vec![slot.attributes, slot_attrs.clone()]),
                            children: slot.children,
                        })
                    },
                    {children}
                }
            }
        }
        None => rsx! {
            Button {
                variant: ButtonVariant::Ghost,
                disabled,
                onclick,
                attributes: merged,
                {children}
            }
        },
    }
}
