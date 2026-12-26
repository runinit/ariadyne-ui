//! Keeps a media container at a chosen width-to-height ratio as its available width changes.
//!
//! Upstream's single-choice `size="default"` axis is omitted. `dioxus_primitives::aspect_ratio::AspectRatio`
//! is not wrapped because it emits two nested wrapper `<div>`s using `padding-bottom` percentages
//! instead of upstream's single `<div>` with CSS `aspect-ratio: var(--ar, 16/9)` and morph outline.

use crate::{
    attributes::{merge, style},
    motion::{MorphCategory, use_morph},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

const DEFAULT_RATIO: f64 = 16.0 / 9.0;

/// Surface tint of an [`AspectRatio`] frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AspectRatioVariant {
    /// Hatched neutral surface drawn when no modifier class is applied.
    #[default]
    Default,
    /// Soft pink accent surface.
    Pink,
    /// Soft yellow accent surface.
    Yellow,
    /// Soft blue accent surface.
    Blue,
    /// Soft olive accent surface.
    Olive,
}

impl AspectRatioVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "v-ratio",
            Self::Pink => "v-ratio -pink",
            Self::Yellow => "v-ratio -yellow",
            Self::Blue => "v-ratio -blue",
            Self::Olive => "v-ratio -olive",
        }
    }
}

/// Returns `ratio` when finite and strictly positive, otherwise falls back to `16.0 / 9.0`.
fn resolve_ratio(ratio: f64) -> f64 {
    if ratio.is_finite() && ratio > 0.0 {
        ratio
    } else {
        DEFAULT_RATIO
    }
}

/// Container that maintains a fixed width-to-height ratio as its available width changes.
#[component]
pub fn AspectRatio(
    /// Surface colour treatment for placeholder and watermarked frames.
    #[props(default)]
    variant: AspectRatioVariant,
    /// Desired width-to-height ratio. Non-finite or non-positive values fall back to `16.0 / 9.0`.
    #[props(default = DEFAULT_RATIO)]
    ratio: f64,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    /// Media or decorative content rendered inside the frame.
    children: Option<Element>,
) -> Element {
    let morph = use_morph(MorphCategory::Controls);
    let resolved = resolve_ratio(ratio);
    let mut base = attributes!(div {
        class: variant.class(),
        "data-slot": "aspect-ratio",
        "data-part": "root",
        onmounted: morph,
    });
    base.push(style("--ar", resolved));

    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

#[cfg(test)]
mod tests {
    use super::{DEFAULT_RATIO, resolve_ratio};

    #[test]
    fn resolves_valid_ratios_verbatim() {
        assert_eq!(resolve_ratio(1.0), 1.0);
        assert_eq!(resolve_ratio(4.0 / 3.0), 4.0 / 3.0);
        assert_eq!(resolve_ratio(21.0 / 9.0), 21.0 / 9.0);
        assert_eq!(resolve_ratio(0.5), 0.5);
    }

    #[test]
    fn falls_back_for_non_positive_or_non_finite_ratios() {
        assert_eq!(resolve_ratio(0.0), DEFAULT_RATIO);
        assert_eq!(resolve_ratio(-16.0 / 9.0), DEFAULT_RATIO);
        assert_eq!(resolve_ratio(f64::NAN), DEFAULT_RATIO);
        assert_eq!(resolve_ratio(f64::INFINITY), DEFAULT_RATIO);
        assert_eq!(resolve_ratio(f64::NEG_INFINITY), DEFAULT_RATIO);
    }
}
