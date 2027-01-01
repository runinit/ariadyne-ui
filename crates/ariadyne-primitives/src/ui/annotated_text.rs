//! Inline emphasis with a pen-like mark on each line of text.

use crate::attributes::merge;
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Shape drawn around or below the emphasized phrase.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AnnotatedTextVariant {
    /// A curved stroke beneath the text.
    #[default]
    Underline,
    /// A loose oval around the phrase.
    Circle,
    /// A pair of open brackets.
    Brackets,
}

/// Emphasizes inline content without duplicating or splitting its text.
///
/// The mark is decorative. Use the surrounding words to convey any distinction
/// between variants that a reader needs to understand.
#[component]
pub fn AnnotatedText(
    /// Pen mark applied to each wrapped line.
    #[props(default)]
    variant: AnnotatedTextVariant,
    #[props(extends = GlobalAttributes, extends = em)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let variant = match variant {
        AnnotatedTextVariant::Underline => "underline",
        AnnotatedTextVariant::Circle => "circle",
        AnnotatedTextVariant::Brackets => "brackets",
    };
    let base = attributes!(em {
        class: "v-annotated-text",
        "data-slot": "annotated-text",
        "data-variant": variant,
    });
    rsx! { em { ..merge(vec![base, attributes]), {children} } }
}
