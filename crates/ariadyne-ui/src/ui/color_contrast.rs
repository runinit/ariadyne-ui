//! Text contrast feedback for opaque sRGB pairs.

use crate::{
    attributes::merge,
    theme::{Rgb, WCAG_TEXT_MIN},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Shows the contrast ratio and which [WCAG AA text thresholds] the pair meets.
///
/// The verdict uses the full ratio. The display truncates to two decimals so
/// a failing pair never appears to reach the threshold by rounding up.
///
/// [WCAG AA text thresholds]: https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html
#[component]
pub fn ColorContrast(
    /// Opaque text color.
    foreground: ReadSignal<Rgb>,
    /// Opaque background behind the text.
    background: ReadSignal<Rgb>,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
) -> Element {
    let ratio = foreground().contrast_ratio(background());
    let (level, verdict) = if ratio >= WCAG_TEXT_MIN {
        ("normal", "Meets AA for normal and large text")
    } else if ratio >= 3.0 {
        ("large-only", "Meets AA for large text only")
    } else {
        ("below", "Below AA for all text sizes")
    };
    let displayed = (ratio * 100.0).floor() / 100.0;
    let base = attributes!(span {
        class: "v-color-contrast",
        "data-slot": "color-contrast",
        "data-level": level,
    });
    rsx! {
        span { ..merge(vec![base, attributes]),
            span { "data-part": "ratio", "{displayed:.2}:1" }
            " {verdict}"
        }
    }
}
