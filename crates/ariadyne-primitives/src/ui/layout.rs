//! Zero-JS, SSR-safe layout primitives (`Stack`, `Inline`, `Grid`, and `Container`).
//!
//! Each primitive forwards `GlobalAttributes`, merges caller `class`/`style`/attributes, supports
//! `r#as` for semantic landmarks (`<main>`, `<section>`, `<form>`, `<fieldset>`), and enforces
//! `min-width: 0` in CSS so nested flex and grid children never overflow horizontally.

use crate::attributes::{AsChild, Slot, attributes, merge, style};
use dioxus::prelude::*;

/// Spacing token step for layout gaps and padding.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Space {
    /// Zero spacing (`0`).
    None,
    /// Extra-small step (`var(--s-1)`).
    Xs,
    /// Small step (`var(--s-2)`).
    Sm,
    /// Medium step (`var(--s-3)`).
    Md,
    /// Default base step (`var(--s-4)`).
    #[default]
    Base,
    /// Large step (`var(--s-6)`).
    Lg,
    /// Extra-large step (`var(--s-8)`).
    Xl,
    /// Double extra-large step (`var(--s-12)`).
    Xxl,
    /// Density-aware card gap (`var(--card-gap)`).
    CardGap,
    /// Density-aware card padding (`var(--card-pad)`).
    CardPad,
}

impl Space {
    /// Returns the `data-layout-gap` / `data-layout-pad` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Xs => "xs",
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Base => "base",
            Self::Lg => "lg",
            Self::Xl => "xl",
            Self::Xxl => "xxl",
            Self::CardGap => "card-gap",
            Self::CardPad => "card-pad",
        }
    }

    /// Returns the CSS length or custom-property reference for this spacing step.
    #[must_use]
    pub const fn as_css(self) -> &'static str {
        match self {
            Self::None => "0",
            Self::Xs => "var(--s-1)",
            Self::Sm => "var(--s-2)",
            Self::Md => "var(--s-3)",
            Self::Base => "var(--s-4)",
            Self::Lg => "var(--s-6)",
            Self::Xl => "var(--s-8)",
            Self::Xxl => "var(--s-12)",
            Self::CardGap => "var(--card-gap)",
            Self::CardPad => "var(--card-pad)",
        }
    }
}

/// Cross-axis alignment for layout primitives (distinct from `ariadyne_foundation::position::Align`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LayoutAlign {
    /// Align items to the start of the cross axis.
    Start,
    /// Center items on the cross axis.
    Center,
    /// Align items to the end of the cross axis.
    End,
    /// Stretch items to fill the cross axis.
    Stretch,
    /// Align items along their text baseline.
    Baseline,
}

impl LayoutAlign {
    /// Returns the `data-layout-align` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
            Self::Stretch => "stretch",
            Self::Baseline => "baseline",
        }
    }
}

/// Main-axis distribution for flex layout primitives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LayoutJustify {
    /// Pack items at the start of the main axis.
    Start,
    /// Center items along the main axis.
    Center,
    /// Pack items at the end of the main axis.
    End,
    /// Distribute remaining space evenly between items.
    Between,
    /// Distribute remaining space evenly around items.
    Around,
    /// Distribute remaining space equally between items and edges.
    Evenly,
}

impl LayoutJustify {
    /// Returns the `data-layout-justify` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
            Self::Between => "between",
            Self::Around => "around",
            Self::Evenly => "evenly",
        }
    }
}

/// Maximum inline width preset for [`Container`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ContainerSize {
    /// Comfortable long-form reading measure (`68ch`).
    Reading,
    /// Narrow column layout (`768px`).
    Narrow,
    /// Standard page content width (`1120px`).
    #[default]
    Standard,
    /// Wide application canvas (`var(--content-max, 1440px)`).
    Wide,
}

impl ContainerSize {
    /// Returns the `data-size` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Reading => "reading",
            Self::Narrow => "narrow",
            Self::Standard => "standard",
            Self::Wide => "wide",
        }
    }
}

/// Viewport breakpoint below which a fixed-column [`Grid`] collapses to a single column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GridStackBelow {
    /// Stack below `480px`.
    Sm,
    /// Stack below `640px`.
    Md,
    /// Stack below `768px`.
    Lg,
    /// Stack below `960px`.
    Xl,
}

impl GridStackBelow {
    /// Returns the `data-stack-below` attribute value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
            Self::Xl => "xl",
        }
    }
}

/// Clamps a fixed [`Grid`] column count into the supported `1..=12` range.
#[must_use]
pub fn clamp_grid_columns(columns: u8) -> u8 {
    columns.clamp(1, 12)
}

/// Vertical flex stack with token-based spacing and safe `min-width: 0` defaults.
#[component]
pub fn Stack(
    /// Vertical gap between direct children.
    #[props(default = Space::Base)]
    gap: Space,
    /// Optional cross-axis alignment.
    #[props(default)]
    align: Option<LayoutAlign>,
    /// Optional main-axis justification.
    #[props(default)]
    justify: Option<LayoutJustify>,
    /// Optional uniform inner padding.
    #[props(default)]
    padding: Option<Space>,
    /// Render as another element, receiving slot attributes and children.
    #[props(default)]
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-stack",
        "data-slot": "stack",
        "data-layout-gap": gap.as_str(),
        "data-layout-align": align.map(LayoutAlign::as_str),
        "data-layout-justify": justify.map(LayoutJustify::as_str),
        "data-layout-pad": padding.map(Space::as_str),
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

/// Horizontal flex row with optional wrapping and token-based spacing.
#[component]
pub fn Inline(
    /// Gap between direct children.
    #[props(default = Space::Sm)]
    gap: Space,
    /// Optional cross-axis alignment.
    #[props(default)]
    align: Option<LayoutAlign>,
    /// Optional main-axis justification.
    #[props(default)]
    justify: Option<LayoutJustify>,
    /// Whether items wrap onto multiple lines when space is constrained.
    #[props(default = true)]
    wrap: bool,
    /// Optional uniform inner padding.
    #[props(default)]
    padding: Option<Space>,
    /// Render as another element, receiving slot attributes and children.
    #[props(default)]
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-inline",
        "data-slot": "inline",
        "data-layout-gap": gap.as_str(),
        "data-wrap": if wrap { "true" } else { "false" },
        "data-layout-align": align.map(LayoutAlign::as_str),
        "data-layout-justify": justify.map(LayoutJustify::as_str),
        "data-layout-pad": padding.map(Space::as_str),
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

/// CSS Grid container supporting responsive `auto-fit` tracks or fixed clamped columns.
#[component]
pub fn Grid(
    /// Fixed column count (`1..=12`). When `None`, uses responsive `auto-fit` tracks.
    #[props(default)]
    columns: Option<u8>,
    /// Minimum item width in `auto-fit` mode (for example `"18rem"`). Ignored when blank or fixed.
    #[props(default, into)]
    min_item_width: Option<String>,
    /// Viewport width below which a fixed-column grid collapses to a single column.
    #[props(default)]
    stack_below: Option<GridStackBelow>,
    /// Row and column gap between grid items.
    #[props(default = Space::Base)]
    gap: Space,
    /// Optional cross-axis alignment for grid items.
    #[props(default)]
    align: Option<LayoutAlign>,
    /// Optional uniform inner padding.
    #[props(default)]
    padding: Option<Space>,
    /// Render as another element, receiving slot attributes and children.
    #[props(default)]
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let mut base = attributes!(div {
        class: "v-grid",
        "data-slot": "grid",
        "data-grid-mode": if columns.is_some() { "fixed" } else { "auto-fit" },
        "data-layout-gap": gap.as_str(),
        "data-layout-align": align.map(LayoutAlign::as_str),
        "data-layout-pad": padding.map(Space::as_str),
        "data-stack-below": columns.and(stack_below).map(GridStackBelow::as_str),
    });
    match columns {
        Some(cols) => base.push(style("--v-grid-cols", clamp_grid_columns(cols).to_string())),
        None => {
            if let Some(width) = min_item_width
                .as_deref()
                .map(str::trim)
                .filter(|width| !width.is_empty())
            {
                base.push(style("--v-grid-min", width.to_string()));
            }
        }
    }
    let merged = merge(vec![base, attributes]);
    match r#as {
        Some(render) => render.call(Slot {
            attributes: merged,
            children,
        }),
        None => rsx! { div { ..merged, {children} } },
    }
}

/// Centered max-width content wrapper with optional horizontal shell padding.
#[component]
pub fn Container(
    /// Maximum inline width preset.
    #[props(default)]
    size: ContainerSize,
    /// Whether horizontal inset padding (`--shell-inset`) is applied.
    #[props(default = true)]
    padded: bool,
    /// Render as another element, receiving slot attributes and children.
    #[props(default)]
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-container",
        "data-slot": "container",
        "data-size": size.as_str(),
        "data-padded": if padded { "true" } else { "false" },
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

#[cfg(test)]
mod tests {
    use super::{
        ContainerSize, GridStackBelow, LayoutAlign, LayoutJustify, Space, clamp_grid_columns,
    };

    #[test]
    fn space_maps_all_variants_to_attr_and_css() {
        assert_eq!(Space::default(), Space::Base);
        for (space, name, css) in [
            (Space::None, "none", "0"),
            (Space::Xs, "xs", "var(--s-1)"),
            (Space::Sm, "sm", "var(--s-2)"),
            (Space::Md, "md", "var(--s-3)"),
            (Space::Base, "base", "var(--s-4)"),
            (Space::Lg, "lg", "var(--s-6)"),
            (Space::Xl, "xl", "var(--s-8)"),
            (Space::Xxl, "xxl", "var(--s-12)"),
            (Space::CardGap, "card-gap", "var(--card-gap)"),
            (Space::CardPad, "card-pad", "var(--card-pad)"),
        ] {
            assert_eq!(space.as_str(), name);
            assert_eq!(space.as_css(), css);
        }
    }

    #[test]
    fn alignment_justify_container_and_breakpoints_map_cleanly() {
        assert_eq!(ContainerSize::default(), ContainerSize::Standard);
        for (align, expected) in [
            (LayoutAlign::Start, "start"),
            (LayoutAlign::Center, "center"),
            (LayoutAlign::End, "end"),
            (LayoutAlign::Stretch, "stretch"),
            (LayoutAlign::Baseline, "baseline"),
        ] {
            assert_eq!(align.as_str(), expected);
        }
        for (justify, expected) in [
            (LayoutJustify::Start, "start"),
            (LayoutJustify::Center, "center"),
            (LayoutJustify::End, "end"),
            (LayoutJustify::Between, "between"),
            (LayoutJustify::Around, "around"),
            (LayoutJustify::Evenly, "evenly"),
        ] {
            assert_eq!(justify.as_str(), expected);
        }
        for (size, expected) in [
            (ContainerSize::Reading, "reading"),
            (ContainerSize::Narrow, "narrow"),
            (ContainerSize::Standard, "standard"),
            (ContainerSize::Wide, "wide"),
        ] {
            assert_eq!(size.as_str(), expected);
        }
        for (bp, expected) in [
            (GridStackBelow::Sm, "sm"),
            (GridStackBelow::Md, "md"),
            (GridStackBelow::Lg, "lg"),
            (GridStackBelow::Xl, "xl"),
        ] {
            assert_eq!(bp.as_str(), expected);
        }
    }

    #[test]
    fn clamps_grid_columns_into_supported_range() {
        assert_eq!(clamp_grid_columns(0), 1);
        assert_eq!(clamp_grid_columns(1), 1);
        assert_eq!(clamp_grid_columns(3), 3);
        assert_eq!(clamp_grid_columns(12), 12);
        assert_eq!(clamp_grid_columns(15), 12);
    }
}
