//! Native form labels and compact stat-value pairs.
//!
//! Single-choice variant axes (`variant` on `Label` and `Stats`, `size` on `Stats` and `Stat`) are
//! omitted. Pass `r#for` on [`Label`] to associate it with a form control.

use crate::attributes::{AsChild, Slot, merge};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Text size of a [`Label`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LabelSize {
    /// Matches standard form controls.
    #[default]
    Default,
    /// Compact label for dense layouts.
    Sm,
}

/// Identifies and activates an associated form control.
#[component]
pub fn Label(
    #[props(default)] size: LabelSize,
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = label)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(label {
        class: match size {
            LabelSize::Default => "v-label",
            LabelSize::Sm => "v-label -sm",
        },
        "data-slot": "label",
        "data-part": "root",
    });
    let attributes = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes,
            children,
        }),
        None => rsx! { label { ..attributes, {children} } },
    }
}

/// A wrapping row of [`Stat`] items.
#[component]
pub fn Stats(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-stats",
        "data-slot": "label-stats",
        "data-part": "stats",
    });
    let attributes = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes,
            children,
        }),
        None => rsx! { div { ..attributes, {children} } },
    }
}

/// Visual treatment of a [`Stat`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatVariant {
    /// Plain label and value stack.
    #[default]
    Default,
    /// Underlined with a bottom rule (`--wm` overrides the colour).
    Ul,
}

/// A named value inside [`Stats`].
#[component]
pub fn Stat(
    #[props(default)] variant: StatVariant,
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: match variant {
            StatVariant::Default => "v-stat",
            StatVariant::Ul => "v-stat -ul",
        },
        "data-slot": "label-stat",
        "data-part": "stat",
    });
    let attributes = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes,
            children,
        }),
        None => rsx! { div { ..attributes, {children} } },
    }
}
