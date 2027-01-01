//! Sets a reading direction for a subtree and shares it with direction-aware primitives.

use crate::attributes::merge;
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Reading direction shared with a subtree and direction-aware primitives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Direction {
    /// Left-to-right reading direction.
    #[default]
    Ltr,
    /// Right-to-left reading direction.
    Rtl,
}

impl Direction {
    /// Returns the HTML `dir` attribute value (`"ltr"` or `"rtl"`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ltr => "ltr",
            Self::Rtl => "rtl",
        }
    }

    /// Parses an HTML `dir` attribute value, ignoring surrounding whitespace and ASCII case.
    #[must_use]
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
struct DirectionContext(ReadSignal<Direction>);

/// Resolves an optional local direction override against an inherited direction.
pub const fn resolve_direction(local: Option<Direction>, inherited: Direction) -> Direction {
    match local {
        Some(direction) => direction,
        None => inherited,
    }
}

/// Returns the direction from the nearest [`DirectionProvider`], defaulting to
/// [`Direction::Ltr`].
pub fn use_direction() -> Direction {
    try_use_context::<DirectionContext>()
        .map(|ctx| *ctx.0.read())
        .unwrap_or_default()
}

/// Provides a [`enum@Direction`] to descendant direction-aware components without adding a DOM
/// element.
#[component]
pub fn DirectionProvider(
    /// Reading direction exposed to descendants via [`use_direction`].
    dir: ReadSignal<Direction>,
    children: Element,
) -> Element {
    use_context_provider(|| DirectionContext(dir));
    children
}

/// Properties for [`fn@Direction`].
#[derive(Props, Clone, PartialEq)]
pub struct DirectionProps {
    /// Reading direction applied to the wrapper and shared via context.
    #[props(default = Direction::Rtl)]
    pub dir: ReadSignal<Direction>,
    /// Additional attributes for the wrapper.
    #[props(extends = GlobalAttributes, extends = div)]
    pub attributes: Vec<Attribute>,
    /// Content that inherits the reading direction.
    pub children: Element,
}

/// Wraps a subtree with a `dir` attribute and provides the same [`enum@Direction`] via
/// [`DirectionProvider`]. Defaults to [`Direction::Rtl`].
#[allow(non_snake_case)]
pub fn Direction(props: DirectionProps) -> Element {
    let DirectionProps {
        dir,
        attributes,
        children,
    } = props;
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
    fn enum_and_component_share_the_public_name() {
        use crate::ui::Direction;
        let mut dom = VirtualDom::new(|| rsx! { Direction { dir: Direction::Ltr } });
        dom.rebuild_in_place();
        assert!(dioxus_ssr::render(&dom).contains(r#"dir="ltr""#));
    }

    #[test]
    fn direction_strings_and_parsing_match_html_values() {
        assert_eq!(Direction::Ltr.as_str(), "ltr");
        assert_eq!(Direction::Rtl.as_str(), "rtl");
        assert_eq!(Direction::parse("ltr"), Some(Direction::Ltr));
        assert_eq!(Direction::parse(" RTL "), Some(Direction::Rtl));
        assert_eq!(Direction::parse("auto"), None);
        assert_eq!(Direction::parse(""), None);
    }

    #[test]
    fn local_override_takes_precedence_over_inherited_direction() {
        assert_eq!(
            resolve_direction(Some(Direction::Ltr), Direction::Rtl),
            Direction::Ltr
        );
        assert_eq!(
            resolve_direction(Some(Direction::Rtl), Direction::Ltr),
            Direction::Rtl
        );
        assert_eq!(resolve_direction(None, Direction::Rtl), Direction::Rtl);
        assert_eq!(resolve_direction(None, Direction::Ltr), Direction::Ltr);
    }
}
