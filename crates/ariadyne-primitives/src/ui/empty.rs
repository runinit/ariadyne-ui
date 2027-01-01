//! Explains an empty collection or unavailable result and creates space for a next step.
//!
//! No-op `variant="default"` and `size="default"` axes on parts with a single choice are omitted.
//! Pass `class: "v-card"` to [`Empty`] to combine it with the card surface rules from
//! `card.base.css`; `empty.css` preserves `.v-empty`'s padding.

use crate::{
    attributes::{AsChild, Slot, merge},
    motion::{MorphCategory, use_morph},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Semantic tone of an [`EmptyState`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmptyStateVariant {
    /// Standard elevated paper surface.
    #[default]
    Default,
    /// Soft yellow surface for partially loaded or incomplete results.
    Partial,
    /// Danger-tinted surface for failed loads.
    Error,
    /// Dashed transparent outline for searches or filters with no matches.
    Filtered,
}

impl EmptyStateVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Partial => "-partial",
            Self::Error => "-error",
            Self::Filtered => "-filtered",
        }
    }
}

/// Centered layout explaining an empty collection with space for a heading, description, and action.
#[component]
pub fn Empty(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Cards);
    let base = attributes!(div {
        class: "v-empty",
        "data-slot": "empty",
        "data-part": "root",
        onmounted: morph,
    });
    // When the caller passes `v-card`, `card.base.css` supplies the card surface rules and
    // `empty.css` keeps `.v-empty`'s padding.
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { div { ..merged, {children} } },
    }
}

/// Display heading (`h3`) inside an [`Empty`].
#[component]
pub fn EmptyTitle(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = h3)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(h3 {
        class: "v-empty__title",
        "data-slot": "empty-title",
        "data-part": "title",
    });
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { h3 { ..merged, {children} } },
    }
}

/// Supporting description copy inside an [`Empty`].
#[component]
pub fn EmptyDescription(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = p)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(p {
        class: "v-empty__text",
        "data-slot": "empty-description",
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

/// Surface communicating an empty, partial, errored, or filtered state.
#[component]
pub fn EmptyState(
    #[props(default)] variant: EmptyStateVariant,
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let morph = use_morph(MorphCategory::Cards);
    let class = match variant.class() {
        "" => "v-state".to_string(),
        modifier => format!("v-state {modifier}"),
    };
    let base = attributes!(div {
        class,
        "data-slot": "empty-state",
        "data-part": "state",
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

/// Short status heading row inside an [`EmptyState`].
#[component]
pub fn EmptyStateTitle(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-state__word",
        "data-slot": "empty-state-title",
        "data-part": "state-title",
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

/// Supporting explanation text inside an [`EmptyState`].
#[component]
pub fn EmptyStateDescription(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = p)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(p {
        class: "v-state__why",
        "data-slot": "empty-state-description",
        "data-part": "state-description",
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
