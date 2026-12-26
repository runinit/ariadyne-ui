//! Structured list rows and collection items with flow group and press motion.
//!
//! Exports [`Item`], [`ItemGroup`], [`ItemContent`], [`ItemTitle`], [`ItemDescription`], and
//! [`ItemTrailing`] along with their variant and appearance enums.
//!
//! No-op `size="default"` axes across the family and no-op `variant="default"` axes on
//! [`ItemContent`], [`ItemTitle`], and [`ItemDescription`] are omitted.

use super::ControlRadius;
use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{FlowOptions, MorphCategory, use_flow_group, use_flow_press, use_morph},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Visual treatment of an [`Item`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemVariant {
    /// Standard elevated row surface.
    #[default]
    Default,
    /// Highlighted active selection row.
    Selected,
    /// Borderless transparent row for grouped containers.
    Flat,
}

impl ItemVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "v-item",
            Self::Selected => "v-item -selected",
            Self::Flat => "v-item -flat",
        }
    }
}

/// Collection layout treatment for an [`Item`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemAppearance {
    /// Notebook ledger row.
    Ledger,
    /// Illustrated collection card row.
    Cover,
    /// Actionable detail card container.
    Detail,
}

impl ItemAppearance {
    fn as_str(self) -> &'static str {
        match self {
            Self::Ledger => "ledger",
            Self::Cover => "cover",
            Self::Detail => "detail",
        }
    }
}

/// Layout treatment of an [`ItemGroup`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemGroupVariant {
    /// Spaced stack of individual items.
    #[default]
    Default,
    /// Single card container with zero inner gap.
    Grouped,
}

impl ItemGroupVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "v-list",
            Self::Grouped => "v-list -grouped",
        }
    }
}

/// Accent colour treatment of an [`ItemTrailing`] pill.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemTrailingVariant {
    /// Neutral canvas pill.
    #[default]
    Default,
    /// Blue accent pill.
    Blue,
    /// Pink accent pill.
    Pink,
    /// Olive accent pill.
    Olive,
    /// Yellow accent pill.
    Yellow,
}

impl ItemTrailingVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "v-time",
            Self::Blue => "v-time -blue",
            Self::Pink => "v-time -pink",
            Self::Olive => "v-time -olive",
            Self::Yellow => "v-time -yellow",
        }
    }
}

/// Interactive list row or collection item with morph and press motion.
///
/// Renders a `<button type="button">` by default. Pass `r#as` to render another element such as
/// `article` when nesting separate interactive buttons inside the item.
#[component]
pub fn Item(
    /// Visual treatment (`default`, `selected`, or `flat`).
    #[props(default)]
    variant: ItemVariant,
    /// Optional collection layout (`ledger`, `cover`, or `detail`).
    appearance: Option<ItemAppearance>,
    /// Corner radius override. Without one, the item inherits the nearest owner's.
    radius: Option<ControlRadius>,
    /// Called when the element mounts, after internal motion setup.
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Called when the item is clicked.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element, such as `article` or `a`.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Nav);
    let press = use_flow_press();

    let mut base = attributes!(button {
        class: variant.class(),
        "data-slot": "item-item",
        "data-part": "item",
        "data-appearance": appearance.map(ItemAppearance::as_str),
        "data-morph": appearance.map(|_| "both"),
        "data-r": appearance.map(|_| "css"),
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            press.call(event.clone());
            if let Some(handler) = onmounted {
                handler.call(event);
            }
        },
    });
    if let Some(onclick) = onclick {
        base.extend(attributes!(button {
            onclick: move |event: MouseEvent| onclick.call(event),
        }));
    }
    if r#as.is_none() {
        base.extend(attributes!(button { r#type: "button" }));
    }
    base.extend(radius.map(ControlRadius::style));

    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { button { ..merged, {children} } },
    }
}

/// Container that stacks [`Item`] rows and coordinates their shared flow-group surface.
#[component]
pub fn ItemGroup(
    /// Layout treatment (`default` or `grouped`).
    #[props(default)]
    variant: ItemGroupVariant,
    /// Called when the element mounts, after internal flow-group and morph setup.
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Render as another element, such as `ul` or `section`.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let flow = use_flow_group(FlowOptions::default());
    let morph = use_morph(MorphCategory::Cards);

    let base = attributes!(div {
        class: variant.class(),
        "data-slot": "item",
        "data-part": "root",
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            flow.call(event.clone());
            if let Some(handler) = onmounted {
                handler.call(event);
            }
        },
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

/// Flexible text stack inside an [`Item`].
#[component]
pub fn ItemContent(
    /// Render as another element, such as `span` inside a button [`Item`].
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-item__body",
        "data-slot": "item-content",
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

/// Clamped primary heading inside an [`ItemContent`].
#[component]
pub fn ItemTitle(
    /// Render as another element, such as `span` inside a button [`Item`].
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-item__title",
        "data-slot": "item-title",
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

/// Supporting metadata line inside an [`ItemContent`].
#[component]
pub fn ItemDescription(
    /// Render as another element, such as `span` inside a button [`Item`].
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-item__sub",
        "data-slot": "item-description",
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

/// Trailing pill, timestamp or status marker inside an [`Item`] with morph motion.
#[component]
pub fn ItemTrailing(
    /// Accent colour treatment (`default`, `blue`, `pink`, `olive`, or `yellow`).
    #[props(default)]
    variant: ItemTrailingVariant,
    /// Called when the element mounts, after internal morph setup.
    onmounted: Option<EventHandler<MountedEvent>>,
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Pills);

    let base = attributes!(span {
        class: variant.class(),
        "data-slot": "item-trailing",
        "data-part": "trailing",
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            if let Some(handler) = onmounted {
                handler.call(event);
            }
        },
    });
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { span { ..merged, {children} } },
    }
}
