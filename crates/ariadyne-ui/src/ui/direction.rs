//! Sets a reading direction for a subtree and shares it with direction-aware primitives.

use crate::attributes::merge;
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Reading direction shared with a subtree and direction-aware primitives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextDirection {
    /// Left-to-right reading direction.
    #[default]
    Ltr,
    /// Right-to-left reading direction.
    Rtl,
}

impl TextDirection {
    /// Returns the HTML `dir` attribute value (`"ltr"` or `"rtl"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ltr => "ltr",
            Self::Rtl => "rtl",
        }
    }

    /// Parses an HTML `dir` attribute value, ignoring surrounding whitespace and ASCII case.
    pub fn parse(value: &str) -> Option<Self> {
        let trimmed = value.trim();
        if trimmed.eq_ignore_ascii_case("rtl") {
            Some(Self::Rtl)
        } else if trimmed.eq_ignore_ascii_case("ltr") {
            Some(Self::Ltr)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy)]
struct DirectionContext(ReadSignal<TextDirection>);

/// Resolves an optional local direction override against an inherited direction.
pub const fn resolve_direction(
    local: Option<TextDirection>,
    inherited: TextDirection,
) -> TextDirection {
    match local {
        Some(direction) => direction,
        None => inherited,
    }
}

/// Returns the direction from the nearest [`DirectionProvider`], defaulting to
/// [`TextDirection::Ltr`].
pub fn use_direction() -> TextDirection {
    try_use_context::<DirectionContext>()
        .map(|ctx| *ctx.0.read())
        .unwrap_or_default()
}

/// Provides a [`TextDirection`] to descendant direction-aware components without adding a DOM
/// element.
#[component]
pub fn DirectionProvider(
    /// Reading direction exposed to descendants via [`use_direction`].
    dir: ReadSignal<TextDirection>,
    children: Element,
) -> Element {
    use_context_provider(|| DirectionContext(dir));
    children
}

/// Wraps a subtree with a `dir` attribute and provides the same [`TextDirection`] via
/// [`DirectionProvider`]. Defaults to [`TextDirection::Rtl`], matching upstream.
#[component]
pub fn Direction(
    /// Reading direction applied to the wrapper `dir` attribute and shared via context.
    #[props(default = TextDirection::Rtl)]
    dir: ReadSignal<TextDirection>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        "data-slot": "direction",
        dir: dir().as_str(),
    });
    rsx! {
        DirectionProvider { dir,
            div { ..merge(vec![base, attributes]), {children} }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direction_strings_and_parsing_match_html_values() {
        assert_eq!(TextDirection::Ltr.as_str(), "ltr");
        assert_eq!(TextDirection::Rtl.as_str(), "rtl");
        assert_eq!(TextDirection::parse("ltr"), Some(TextDirection::Ltr));
        assert_eq!(TextDirection::parse(" RTL "), Some(TextDirection::Rtl));
        assert_eq!(TextDirection::parse("auto"), None);
        assert_eq!(TextDirection::parse(""), None);
    }

    #[test]
    fn local_override_takes_precedence_over_inherited_direction() {
        assert_eq!(
            resolve_direction(Some(TextDirection::Ltr), TextDirection::Rtl),
            TextDirection::Ltr
        );
        assert_eq!(
            resolve_direction(Some(TextDirection::Rtl), TextDirection::Ltr),
            TextDirection::Rtl
        );
        assert_eq!(
            resolve_direction(None, TextDirection::Rtl),
            TextDirection::Rtl
        );
        assert_eq!(
            resolve_direction(None, TextDirection::Ltr),
            TextDirection::Ltr
        );
    }
}
