use super::ControlRadius;
use crate::{
    attributes::{merge, style},
    motion::{MorphCategory, use_morph},
    surface::{SurfaceRole, SurfaceStyle, render_surface_face, use_control_surface},
};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

/// Colour and status treatment of a [`Badge`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    /// Neutral beige pill.
    #[default]
    Default,
    /// Solid pink accent.
    Pink,
    /// Warning status surface.
    Yellow,
    /// Positive status surface.
    Olive,
    /// Informational status surface.
    Blue,
    /// High-contrast ink surface.
    Ink,
    /// Canvas surface.
    Cream,
    /// Soft pink tint.
    PinkSoft,
    /// Soft yellow tint.
    YellowSoft,
    /// Soft olive tint.
    OliveSoft,
    /// Soft blue tint.
    BlueSoft,
    /// Destructive status surface.
    Danger,
    /// Pending status pill.
    Pending,
    /// Compact tabular counter.
    Count,
    /// Dashed outline badge.
    Dashed,
    /// Uppercase metadata label.
    Caps,
    /// Outlined test badge.
    Test,
    /// Live status badge.
    Live,
}

impl BadgeVariant {
    fn class(self) -> &'static str {
        match self {
            Self::Default => "",
            Self::Pink => "-pink",
            Self::Yellow => "-yellow",
            Self::Olive => "-olive",
            Self::Blue => "-blue",
            Self::Ink => "-ink",
            Self::Cream => "-cream",
            Self::PinkSoft => "-pink-soft",
            Self::YellowSoft => "-yellow-soft",
            Self::OliveSoft => "-olive-soft",
            Self::BlueSoft => "-blue-soft",
            Self::Danger => "-danger",
            Self::Pending => "-pending",
            Self::Count => "-count",
            Self::Dashed => "-dashed",
            Self::Caps => "-caps",
            Self::Test => "-test",
            Self::Live => "-live",
        }
    }

    fn face(self) -> &'static str {
        match self {
            Self::Default | Self::Caps => "var(--v-beige)",
            Self::Pink => "var(--v-pink)",
            Self::Yellow => "var(--status-warn-bg)",
            Self::Olive => "var(--status-ok-bg)",
            Self::Blue => "var(--status-info-bg)",
            Self::Ink | Self::Pending | Self::Count => "var(--v-ink)",
            Self::Cream | Self::Dashed | Self::Test | Self::Live => "var(--v-canvas)",
            Self::PinkSoft => "var(--v-pink-soft)",
            Self::YellowSoft => "var(--v-yellow-soft)",
            Self::OliveSoft => "var(--v-olive-soft)",
            Self::BlueSoft => "var(--v-blue-soft)",
            Self::Danger => "var(--status-danger-bg)",
        }
    }
}

/// Height and padding scale of a [`Badge`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeSize {
    /// Standard 26px pill.
    #[default]
    Default,
    /// Compact 20px pill.
    Sm,
    /// Spacious 32px pill.
    Lg,
}

/// Optional silhouette treatment for a [`Badge`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgeAppearance {
    /// Dashed stamp outline.
    Stamp,
    /// Filing tag with a punched hole.
    Tag,
    /// Circular tabular counter.
    Counter,
}

impl BadgeAppearance {
    fn name(self) -> &'static str {
        match self {
            Self::Stamp => "stamp",
            Self::Tag => "tag",
            Self::Counter => "counter",
        }
    }
}

/// A compact label for a status, category or count.
#[component]
pub fn Badge(
    #[props(default)] variant: BadgeVariant,
    #[props(default)] size: BadgeSize,
    /// Independent silhouette treatment. Omit for the standard pill.
    appearance: Option<BadgeAppearance>,
    /// Corner radius override.
    radius: Option<ControlRadius>,
    /// Override the enclosing scope's surface geometry.
    #[props(default)]
    surface: Option<SurfaceStyle>,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let (surface_attrs, has_cut_face) = use_control_surface(surface, radius, SurfaceRole::Badge);
    let morph = use_morph(MorphCategory::Pills);
    let class = [
        "v-badge",
        variant.class(),
        match size {
            BadgeSize::Default => "",
            BadgeSize::Sm => "-sm",
            BadgeSize::Lg => "-lg",
        },
    ]
    .into_iter()
    .filter(|name| !name.is_empty())
    .collect::<Vec<_>>()
    .join(" ");

    let mut base = attributes!(span {
        class,
        "data-slot": "badge",
        "data-part": "root",
        "data-state": "rest",
        "data-appearance": appearance.map(BadgeAppearance::name),
        "data-morph": appearance.map(|_| "both"),
        "data-r": appearance.map(|_| "css"),
        "data-dash": (appearance == Some(BadgeAppearance::Stamp)).then_some("2 3"),
        onmounted: morph,
    });
    if appearance.is_some() || has_cut_face {
        base.push(style("--badge-face", variant.face()));
    }
    let merged = merge(vec![base, surface_attrs, attributes]);
    rsx! {
        span { ..merged,
            {render_surface_face(has_cut_face)}
            {children}
        }
    }
}

/// A small circular marker inside a [`Badge`].
#[component]
pub fn BadgeIndicator(
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
) -> Element {
    let base = attributes!(span {
        class: "v-dot",
        "data-slot": "badge-indicator",
        "data-part": "indicator",
        aria_hidden: "true",
    });
    rsx! {
        span { ..merge(vec![base, attributes]) }
    }
}
