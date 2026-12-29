//! Groups related content, metadata, and actions into a distinct surface.

use super::{Button, ButtonShape, ButtonSize, ButtonType, ButtonVariant, ControlRadius};
use crate::{
    attributes::{AsChild, merge, style},
    motion::{MorphCategory, use_depth, use_morph},
    surface::{
        SurfaceRole, SurfaceStyle, render_surface_face, surface_attributes, use_resolved_surface,
    },
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Surface emphasis of a [`Card`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CardVariant {
    /// Standard elevated paper surface.
    #[default]
    Default,
    /// Soft pink accent surface.
    Pink,
    /// Soft yellow accent surface.
    Yellow,
    /// Soft olive accent surface.
    Olive,
    /// Soft blue accent surface.
    Blue,
    /// High-contrast ink surface.
    Ink,
    /// Slightly tinted cream surface.
    Cream,
    /// Outlined canvas surface for highlighted items.
    Featured,
    /// Larger outer panel radius.
    Panel,
    /// Opt-in hover lift and pointer-relative depth.
    Lift,
}

impl CardVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Pink => "-pink",
            Self::Yellow => "-yellow",
            Self::Olive => "-olive",
            Self::Blue => "-blue",
            Self::Ink => "-ink",
            Self::Cream => "-cream",
            Self::Featured => "-featured",
            Self::Panel => "-panel",
            Self::Lift => "-lift",
        }
    }
}

/// Padding and corner density of a [`Card`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CardSize {
    /// Standard card padding and radius.
    #[default]
    Default,
    /// Compact card padding and radius.
    Sm,
}

/// Structural layout composition of a [`Card`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CardAppearance {
    /// Two-column cover paired with reading detail.
    Editorial,
    /// Progress heading paired with steps and next action.
    Project,
    /// Browsable stack cover paired with collection metadata.
    Collection,
}

impl CardAppearance {
    fn as_str(self) -> &'static str {
        match self {
            Self::Editorial => "editorial",
            Self::Project => "project",
            Self::Collection => "collection",
        }
    }
}

/// Surface container grouping related content, metadata, and actions.
#[component]
pub fn Card(
    /// Override the enclosing scope's surface geometry.
    #[props(default)]
    surface: Option<SurfaceStyle>,
    #[props(default)] variant: CardVariant,
    #[props(default)] size: CardSize,
    /// Enables opt-in hover lift and pointer-relative tilt, lift, and specular light.
    #[props(default)]
    lift: bool,
    /// Optional composition layout, separate from surface, size, and lift choices.
    appearance: Option<CardAppearance>,
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let surface = use_resolved_surface(surface, None, SurfaceRole::Panel);
    let has_cut_face = surface.is_some_and(SurfaceStyle::uses_polygon_face);
    let morph = use_morph(MorphCategory::Cards);
    let depth_enabled = lift || variant == CardVariant::Lift;
    let depth = use_depth(depth_enabled);
    let class = [
        "v-card",
        variant.class(),
        match size {
            CardSize::Default => "",
            CardSize::Sm => "-sm",
        },
        if lift && variant != CardVariant::Lift {
            "-lift"
        } else {
            ""
        },
    ]
    .into_iter()
    .filter(|name| !name.is_empty())
    .collect::<Vec<_>>()
    .join(" ");

    let base = attributes!(div {
        class,
        "data-slot": "card",
        "data-part": "root",
        "data-state": "rest",
        "data-appearance": appearance.map(CardAppearance::as_str),
        "data-motion-quiet": depth.quiet.then_some("true"),
        "data-depth": depth.active.then_some("on"),
        onmounted: move |event: MountedEvent| {
            morph.call(event.clone());
            depth.mount.call(event);
        },
    });
    rsx! {
        div { ..merge(vec![base, surface_attributes(surface, SurfaceRole::Panel), attributes]),
            {render_surface_face(has_cut_face)}
            {children}
        }
    }
}

/// Top row of a [`Card`] pairing title content with an optional trailing action or badge.
#[component]
pub fn CardHeader(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div {
        class: "v-card__head",
        "data-slot": "card-header",
        "data-part": "header",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Primary heading (`h3`) of a [`Card`].
#[component]
pub fn CardTitle(
    #[props(extends = GlobalAttributes, extends = h3)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(h3 {
        class: "v-card__title",
        "data-slot": "card-title",
        "data-part": "title",
    });
    rsx! {
        h3 { ..merge(vec![base, attributes]), {children} }
    }
}

/// Main vertical stack of body elements inside a [`Card`].
#[component]
pub fn CardContent(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div { "data-slot": "card-content" });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Supporting description copy inside a [`Card`].
#[component]
pub fn CardDescription(
    #[props(extends = GlobalAttributes, extends = p)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(p {
        class: "v-body-2",
        "data-slot": "card-description",
    });
    rsx! {
        p { ..merge(vec![base, attributes]), {children} }
    }
}

/// Bottom row of a [`Card`] holding metadata or secondary actions.
#[component]
pub fn CardFooter(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let base = attributes!(div { "data-slot": "card-footer" });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Decorative watermark shape layered behind [`Card`] content.
#[component]
pub fn CardWatermark(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let base = attributes!(span {
        class: "v-wm v-shape",
        "data-slot": "card-watermark",
        "data-part": "watermark",
        "aria-hidden": "true",
    });
    rsx! {
        span { ..merge(vec![base, attributes]), {children} }
    }
}

/// Visual cover region used by editorial and collection [`Card`] appearances.
#[component]
pub fn CardCover(
    #[props(extends = GlobalAttributes, extends = div)] attributes: Vec<Attribute>,
    children: Option<Element>,
) -> Element {
    let base = attributes!(div {
        class: "v-card__cover",
        "data-slot": "card-cover",
    });
    rsx! {
        div { ..merge(vec![base, attributes]), {children} }
    }
}

/// Explicit action button inside a [`Card`], keeping stable hit geometry separate from the card.
#[component]
pub fn CardAction(
    /// Override the enclosing scope's surface geometry.
    #[props(default)]
    surface: Option<SurfaceStyle>,
    #[props(default = ButtonVariant::Outline)] variant: ButtonVariant,
    #[props(default = ButtonSize::Default)] size: ButtonSize,
    shape: Option<ButtonShape>,
    /// Corners, when they should differ from the shape's.
    radius: Option<ControlRadius>,
    /// Fills the width of the container.
    #[props(default)]
    full_width: bool,
    /// Shows an indicator and ignores clicks. The button stays focusable and readable.
    #[props(default)]
    loading: ReadSignal<bool>,
    /// Replaces the spinner shown while loading.
    loading_indicator: Option<Element>,
    #[props(default)] disabled: ReadSignal<bool>,
    /// The native button type. Use [`ButtonType::Submit`] inside a form.
    #[props(default)]
    r#type: ButtonType,
    /// Does not run while the button is disabled or loading.
    onclick: Option<EventHandler<MouseEvent>>,
    /// Render as another element, such as a link.
    r#as: Option<AsChild>,
    #[props(extends = GlobalAttributes, extends = button)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let effective_surface = use_resolved_surface(surface, radius, SurfaceRole::Action);
    let has_cut_face = effective_surface.is_some_and(SurfaceStyle::uses_polygon_face);
    let mut base = attributes!(button {
        class: "v-card__action"
    });
    base.push(style("min-height", "44px"));
    base.push(style(
        if has_cut_face {
            "--v-surface-bg"
        } else {
            "background"
        },
        "var(--v-canvas)",
    ));
    base.push(style("color", "var(--v-text)"));
    rsx! {
        Button {
            variant,
            size,
            shape,
            radius,
            surface,
            full_width,
            loading,
            loading_indicator,
            disabled,
            r#type,
            onclick,
            r#as,
            attributes: merge(vec![base, attributes]),
            {children}
        }
    }
}
