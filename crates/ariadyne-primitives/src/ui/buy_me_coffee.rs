use crate::{
    attributes::{merge, style},
    motion::use_motion_visibility,
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Accent colour of the cup in [`BuyMeCoffee`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BuyMeCoffeeTone {
    /// Yellow.
    #[default]
    Yellow,
    /// Pink.
    Pink,
    /// Olive.
    Olive,
    /// Blue.
    Blue,
}

impl BuyMeCoffeeTone {
    fn var(self) -> &'static str {
        match self {
            Self::Yellow => "var(--v-yellow)",
            Self::Pink => "var(--v-pink)",
            Self::Olive => "var(--v-olive)",
            Self::Blue => "var(--v-blue)",
        }
    }
}

/// Validates a caller-provided destination URL, rejecting control characters and executable schemes.
pub(crate) fn support_destination(href: &str) -> Option<&str> {
    let value = href.trim();
    if value.is_empty() || value.bytes().any(|b| b <= 0x1f) {
        return None;
    }
    if value.starts_with('/') && !value.starts_with("//") {
        return Some(value);
    }
    if value.starts_with('#') && value.len() > 1 {
        return Some(value);
    }
    let (scheme, rest) = value.split_once(':')?;
    if scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https") {
        let after = rest.strip_prefix("//")?;
        let authority = after.split(['/', '?', '#']).next().unwrap_or("");
        if !authority.is_empty() && !authority.chars().any(char::is_whitespace) {
            return Some(value);
        }
    } else if scheme.eq_ignore_ascii_case("mailto") && !rest.is_empty() {
        return Some(value);
    }
    None
}

/// A support invitation and native destination link, with no payment behaviour.
#[component]
pub fn BuyMeCoffee(
    /// Destination URL (`https:`, `http:`, `mailto:`, root-relative `/` or `#fragment`).
    #[props(into)]
    href: String,
    #[props(into, default = "Keep good things growing.".to_string())] title: String,
    #[props(into, default = "A little support makes room for the next useful idea.".to_string())]
    description: String,
    #[props(into, default = "Support this work".to_string())] action_label: String,
    #[props(default)] tone: BuyMeCoffeeTone,
    #[props(into)] target: Option<String>,
    #[props(extends = GlobalAttributes, extends = a)] attributes: Vec<Attribute>,
) -> Element {
    let (watch, stage) = use_motion_visibility();
    let destination = support_destination(&href).map(str::to_string);
    let motion_on = stage().enabled && stage().in_view;
    let is_blank = target.as_deref() == Some("_blank");
    let mut base = attributes!(a {
        class: "v-buy-me-coffee",
        "data-slot": "buy-me-coffee",
        "data-motion": if motion_on { "on" } else { "off" },
        href: destination.clone(),
        target: target,
        aria_disabled: destination.is_none().then_some("true"),
        onmounted: watch,
    });
    let mut merged = merge(vec![base.split_off(0), attributes]);
    // Upstream applies `--support-tone` after caller style, and overrides `rel` when `target="_blank"`.
    if is_blank {
        merged.retain(|attr| attr.name != "rel");
        merged.push(Attribute::new("rel", "noopener noreferrer", None, false));
    }
    let merged = merge(vec![merged, vec![style("--support-tone", tone.var())]]);
    let action_text = if destination.is_some() {
        action_label
    } else {
        "Support link unavailable".to_string()
    };
    rsx! {
        a { ..merged,
            span { class: "v-buy-me-coffee__poster", aria_hidden: "true",
                "a little"
                br {}
                "goes a"
                br {}
                "long way."
            }
            span { class: "v-buy-me-coffee__art", aria_hidden: "true",
                svg { view_box: "0 0 180 170", fill: "none",
                    path {
                        class: "v-buy-me-coffee__steam",
                        d: "M66 42C47 26 83 25 65 8M94 42C75 26 111 25 93 8",
                        stroke: "currentColor",
                        stroke_width: "3",
                        stroke_linecap: "round",
                    }
                    path {
                        d: "M122 65H139C158 65 158 96 140 98H121",
                        stroke: "currentColor",
                        stroke_width: "5",
                    }
                    path {
                        d: "M38 58H128L121 127Q118 148 83 148Q48 148 45 127Z",
                        fill: "var(--support-tone)",
                        stroke: "currentColor",
                        stroke_width: "3",
                    }
                    ellipse {
                        cx: "83",
                        cy: "59",
                        rx: "44",
                        ry: "8",
                        fill: "var(--v-paper)",
                        stroke: "currentColor",
                        stroke_width: "3",
                    }
                    path {
                        d: "M66 103C58 84 82 81 84 96C87 81 112 85 99 104L83 119Z",
                        fill: "var(--v-ink)",
                    }
                    path {
                        d: "M27 153H143",
                        stroke: "currentColor",
                        stroke_width: "3",
                        stroke_linecap: "round",
                    }
                }
            }
            span { class: "v-buy-me-coffee__copy",
                strong { "{title}" }
                span { "{description}" }
            }
            span { class: "v-buy-me-coffee__action",
                "{action_text}"
                span { aria_hidden: "true", "↗" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::support_destination;

    /// Ported from `upstream/tests/reference-layouts.test.ts`.
    #[test]
    fn support_destination_accepts_navigable_urls_and_rejects_executable_schemes() {
        assert_eq!(
            support_destination("https://example.com/support"),
            Some("https://example.com/support")
        );
        assert_eq!(
            support_destination("/about#support"),
            Some("/about#support")
        );
        assert_eq!(support_destination("#support"), Some("#support"));
        assert_eq!(
            support_destination("mailto:hi@example.com"),
            Some("mailto:hi@example.com")
        );
        assert_eq!(support_destination("javascript:alert(1)"), None);
        assert_eq!(support_destination("//evil.example"), None);
        assert_eq!(support_destination(""), None);
    }
}
