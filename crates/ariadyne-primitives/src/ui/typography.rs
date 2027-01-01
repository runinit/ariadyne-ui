//! Text roles for headings, body copy, metadata, values, and identifiers.
//!
//! No-op `variant="default"` and `size="default"` axes are omitted because every component in this
//! module has a single default variant and size.
//!
//! [`Title`] and [`Meta`] match the upstream names and collide with `dioxus::document::{Title,
//! Meta}` when glob-importing both `ariadyne_ui::ui::*` and `dioxus::prelude::*`. Import them
//! explicitly (`use ariadyne_ui::ui::{Meta, Title};`) or qualify them as `ui::Title` / `ui::Meta`.

use crate::attributes::{AsChild, Slot, merge, style};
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

/// Horizontal alignment for tabular [`NumericText`] values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NumericAlign {
    /// Align numbers to the inline end (default for financial columns).
    #[default]
    End,
    /// Align numbers to the inline start.
    Start,
    /// Center-align numbers within their box.
    Center,
}

impl NumericAlign {
    /// Returns the `data-align` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::End => "end",
            Self::Start => "start",
            Self::Center => "center",
        }
    }
}

/// Semantic colour tone for tabular [`NumericText`] values.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NumericTone {
    /// Default body ink.
    #[default]
    Default,
    /// Secondary muted ink.
    Muted,
    /// Positive market direction (`--v-market-up`).
    Up,
    /// Negative market direction (`--v-market-down`).
    Down,
    /// Flat or unchanged market value (`--v-market-flat`).
    Flat,
    /// Bid/buy quote tone (`--v-market-bid`).
    Bid,
    /// Ask/sell quote tone (`--v-market-ask`).
    Ask,
}

impl NumericTone {
    /// Returns the `data-tone` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Muted => "muted",
            Self::Up => "up",
            Self::Down => "down",
            Self::Flat => "flat",
            Self::Bid => "bid",
            Self::Ask => "ask",
        }
    }
}

/// Tabular lining numeric text with optional minimum character width and market tone.
///
/// Updates immediately without animated rolling digits so fast streaming tables stay legible and
/// jitter-free.
#[component]
pub fn NumericText(
    /// Inline alignment of the numeric run.
    #[props(default)]
    align: NumericAlign,
    /// Semantic foreground tone.
    #[props(default)]
    tone: NumericTone,
    /// Optional minimum width in `ch` units to keep streaming columns steady.
    #[props(default)]
    min_chars: Option<u8>,
    /// Render as another element, receiving slot attributes and children.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut base = attributes!(span {
        class: "v-numeric",
        "data-slot": "numeric-text",
        "data-part": "numeric",
        "data-align": align.as_str(),
        "data-tone": tone.as_str(),
    });
    if let Some(chars) = min_chars {
        base.push(style("min-width", format!("{chars}ch")));
    }
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { span { ..merged, {children} } },
    }
}

/// Direction of a numeric change displayed by [`ChangeIndicator`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChangeDirection {
    /// Positive increase.
    Up,
    /// Negative decrease.
    Down,
    /// Unchanged or zero delta.
    #[default]
    Flat,
}

impl ChangeDirection {
    /// Classifies an integer delta into a direction.
    #[must_use]
    pub const fn from_i32(delta: i32) -> Self {
        if delta > 0 {
            Self::Up
        } else if delta < 0 {
            Self::Down
        } else {
            Self::Flat
        }
    }

    /// Classifies a floating-point delta into a direction, treating non-finite or zero values as [`Self::Flat`].
    #[must_use]
    pub fn from_f64(delta: f64) -> Self {
        if !delta.is_finite() || delta == 0.0 {
            Self::Flat
        } else if delta > 0.0 {
            Self::Up
        } else {
            Self::Down
        }
    }

    /// Returns the `data-direction` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
            Self::Flat => "flat",
        }
    }

    /// Returns the concise screen-reader direction label.
    #[must_use]
    pub const fn sr_label(self) -> &'static str {
        match self {
            Self::Up => "Up",
            Self::Down => "Down",
            Self::Flat => "Unchanged",
        }
    }
}

/// Formats a change string with an explicit sign when `show_sign` is enabled and `value` is not
/// already prefixed with `+`, `-`, or `−`.
#[must_use]
pub fn format_change_value(direction: ChangeDirection, value: &str, show_sign: bool) -> String {
    if !show_sign || value.is_empty() {
        return value.to_string();
    }
    let trimmed = value.trim_start();
    if trimmed.starts_with('+') || trimmed.starts_with('-') || trimmed.starts_with('−') {
        return value.to_string();
    }
    match direction {
        ChangeDirection::Up => format!("+{value}"),
        ChangeDirection::Down => format!("-{value}"),
        ChangeDirection::Flat => value.to_string(),
    }
}

/// Tabular directional delta combining a semantic market tone, optional directional icon,
/// screen-reader direction text, and explicit sign.
#[component]
pub fn ChangeIndicator(
    /// Direction of the delta (`Up`, `Down`, or `Flat`).
    direction: ChangeDirection,
    /// Formatted change text (for example `"1.25%"` or `"+1.25%"`).
    #[props(into)]
    value: String,
    /// Prepends `+` or `-` when `value` is unsigned.
    #[props(default = true)]
    show_sign: bool,
    /// Renders a decorative directional arrow or dash icon.
    #[props(default = true)]
    show_icon: bool,
    /// Uses the paired soft market background tint (`--v-market-*-soft`).
    #[props(default)]
    soft: bool,
    /// Optional minimum width in `ch` units on the numeric value span.
    #[props(default)]
    min_chars: Option<u8>,
    /// Optional custom screen-reader prefix overriding [`ChangeDirection::sr_label`].
    #[props(default, into)]
    sr_prefix: Option<String>,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
) -> Element {
    let class = if soft { "v-change -soft" } else { "v-change" };
    let display = format_change_value(direction, &value, show_sign);
    let sr_text = sr_prefix.unwrap_or_else(|| direction.sr_label().to_string());
    let base = attributes!(span {
        class,
        "data-slot": "change-indicator",
        "data-part": "change",
        "data-direction": direction.as_str(),
        "data-soft": soft.then_some("true"),
    });
    let value_style = min_chars.map(|chars| format!("min-width:{chars}ch;"));

    rsx! {
        span { ..merge(vec![base, attributes]),
            if show_icon {
                svg {
                    class: "v-change__icon",
                    view_box: "0 0 12 12",
                    width: "12",
                    height: "12",
                    fill: "none",
                    "aria-hidden": "true",
                    "focusable": "false",
                    match direction {
                        ChangeDirection::Up => rsx! {
                            path {
                                d: "M6 9.5V2.5M6 2.5L2.75 5.75M6 2.5L9.25 5.75",
                                stroke: "currentColor",
                                "stroke-width": "1.6",
                                "stroke-linecap": "round",
                                "stroke-linejoin": "round",
                            }
                        },
                        ChangeDirection::Down => rsx! {
                            path {
                                d: "M6 2.5V9.5M6 9.5L2.75 6.25M6 9.5L9.25 6.25",
                                stroke: "currentColor",
                                "stroke-width": "1.6",
                                "stroke-linecap": "round",
                                "stroke-linejoin": "round",
                            }
                        },
                        ChangeDirection::Flat => rsx! {
                            path {
                                d: "M2.5 6H9.5",
                                stroke: "currentColor",
                                "stroke-width": "1.6",
                                "stroke-linecap": "round",
                            }
                        },
                    }
                }
            }
            span { class: "v-change__sr", "{sr_text} " }
            span { class: "v-change__value", style: value_style, "{display}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ChangeDirection, format_change_value};
    use ChangeDirection::{Down, Flat, Up};

    #[test]
    fn deltas_classify_by_sign_with_neutral_zero_and_non_finite_values() {
        assert_eq!(ChangeDirection::from_i32(i32::MIN), Down);
        assert_eq!(ChangeDirection::from_i32(0), Flat);
        assert_eq!(ChangeDirection::from_i32(i32::MAX), Up);
        assert_eq!(ChangeDirection::from_f64(-0.01), Down);
        assert_eq!(ChangeDirection::from_f64(0.01), Up);
        for delta in [0.0, -0.0, f64::NAN, f64::NEG_INFINITY, f64::INFINITY] {
            assert_eq!(ChangeDirection::from_f64(delta), Flat);
        }
    }

    #[test]
    fn sign_is_optional_and_never_duplicated() {
        assert_eq!(format_change_value(Up, "1.25%", true), "+1.25%");
        assert_eq!(format_change_value(Down, "1.25%", true), "-1.25%");
        assert_eq!(format_change_value(Flat, "0.00", true), "0.00");
        assert_eq!(format_change_value(Down, "1.25%", false), "1.25%");
        for value in ["", "+1", "-1", "−1", "  −1"] {
            assert_eq!(format_change_value(Up, value, true), value);
        }
    }
}
