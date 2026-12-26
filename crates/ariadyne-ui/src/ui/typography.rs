//! Text roles for headings, body copy, metadata, values, and identifiers.
//!
//! No-op `variant="default"` and `size="default"` axes are omitted because every component in this
//! module has a single default variant and size.
//!
//! [`Title`] and [`Meta`] match the upstream names and collide with `dioxus::document::{Title,
//! Meta}` when glob-importing both `ariadyne_ui::ui::*` and `dioxus::prelude::*`. Import them
//! explicitly (`use ariadyne_ui::ui::{Meta, Title};`) or qualify them as `ui::Title` / `ui::Meta`.

use crate::attributes::{AsChild, Slot, merge};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Prose container that spaces and styles nested headings, paragraphs, lists, quotes, code, and links.
#[component]
pub fn Typography(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-prose",
        "data-slot": "typography",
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

/// Largest display heading (`h1`) for hero statements.
#[component]
pub fn Hero(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = h1)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(h1 {
        class: "v-hero",
        "data-slot": "typography-hero",
        "data-part": "hero",
    });
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { h1 { ..merged, {children} } },
    }
}

/// Prominent page heading (`h1`).
#[component]
pub fn Display(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = h1)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(h1 {
        class: "v-display",
        "data-slot": "typography-display",
        "data-part": "display",
    });
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { h1 { ..merged, {children} } },
    }
}

/// Heading (`h2`) introducing a major section.
#[component]
pub fn SectionTitle(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = h2)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(h2 {
        class: "v-section",
        "data-slot": "typography-section",
        "data-part": "section",
    });
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { h2 { ..merged, {children} } },
    }
}

/// Subsection or card heading (`h3`).
#[component]
pub fn Title(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = h3)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(h3 {
        class: "v-title",
        "data-slot": "typography-title",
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

/// Introductory paragraph set slightly larger and heavier than body copy.
#[component]
pub fn Lead(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = p)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(p {
        class: "v-lead",
        "data-slot": "typography-lead",
        "data-part": "lead",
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

/// Primary reading paragraph (`p`).
#[component]
pub fn Body(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = p)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(p {
        class: "v-body",
        "data-slot": "typography-body",
        "data-part": "body",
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

/// Supporting paragraph (`p`) in muted ink.
#[component]
pub fn BodySecondary(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = p)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(p {
        class: "v-body-2",
        "data-slot": "typography-body-secondary",
        "data-part": "body-secondary",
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

/// Text role for interactive controls and labels (`span`).
#[component]
pub fn ControlText(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "v-control",
        "data-slot": "typography-control",
        "data-part": "control",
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

/// Small muted metadata text (`span`) such as timestamps or status notes.
#[component]
pub fn Meta(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "v-meta",
        "data-slot": "typography-meta",
        "data-part": "meta",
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

/// Uppercase eyebrow or category label (`span`).
#[component]
pub fn Caps(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "v-caps",
        "data-slot": "typography-caps",
        "data-part": "caps",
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

/// Tabular lining numeric value (`span`), pairing naturally with a `.u` unit child.
#[component]
pub fn Value(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(span {
        class: "v-value",
        "data-slot": "typography-value",
        "data-part": "value",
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

/// Inline tabular identifier (`code`) for IDs, tokens, or short keys.
#[component]
pub fn Identifier(
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = code)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(code {
        class: "v-id",
        "data-slot": "typography-identifier",
        "data-part": "identifier",
    });
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { code { ..merged, {children} } },
    }
}
