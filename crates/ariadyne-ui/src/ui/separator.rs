use dioxus::prelude::*;
use dioxus_primitives::{dioxus_attributes::attributes, merge_attributes};

/// Direction a [`Separator`] runs in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SeparatorOrientation {
    /// A line across the block.
    #[default]
    Horizontal,
    /// A line that stretches to the height of its flex row.
    Vertical,
}

/// A thin rule between groups of content.
#[component]
pub fn Separator(
    #[props(default)] orientation: SeparatorOrientation,
    /// Hides the rule from assistive technology when it only adds visual rhythm.
    #[props(default)]
    decorative: bool,
    #[props(extends = GlobalAttributes, extends = hr)] attributes: Vec<Attribute>,
) -> Element {
    let (class, aria) = match orientation {
        SeparatorOrientation::Horizontal => ("v-sep", "horizontal"),
        SeparatorOrientation::Vertical => ("v-sep -v", "vertical"),
    };
    let base = attributes!(hr {
        class,
        "data-slot": "separator",
        "data-part": "root",
        role: if decorative { "none" } else { "separator" },
        aria_orientation: (!decorative).then_some(aria),
    });
    rsx! {
        hr { ..merge_attributes(vec![base, attributes]) }
    }
}
