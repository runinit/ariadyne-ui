//! Separates or annotates a sequence with a short event, status, or time label.
//!
//! Upstream's no-op `size="default"` axis is omitted.

use crate::attributes::{AsChild, Slot, merge};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Semantic tone of a [`Marker`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkerVariant {
    /// Neutral muted divider label.
    #[default]
    Default,
    /// Positive status tone.
    Ok,
    /// Destructive or attention-needed status tone.
    Danger,
}

impl MarkerVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Ok => "-ok",
            Self::Danger => "-danger",
        }
    }
}

/// Inline rule with a centered label marking a date, event, or status inside a sequence.
///
/// The visual treatment does not add a live-region announcement; keep the marker text
/// meaningful in reading order.
#[component]
pub fn Marker(
    /// Semantic tone of the marker text.
    #[props(default)]
    variant: MarkerVariant,
    /// Render as another element.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let class = match variant.class() {
        "" => "v-marker".to_string(),
        modifier => format!("v-marker {modifier}"),
    };
    let base = attributes!(div {
        class,
        "data-slot": "marker",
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
