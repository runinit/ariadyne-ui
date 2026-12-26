//! Decorative background pattern layers that sit behind an isolated surface.

use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;

use crate::attributes::{merge, style as attr_style};

static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

/// Visual pattern rendered by [`PatternBackground`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PatternBackgroundVariant {
    /// A quiet field of points.
    #[default]
    Dots,
    /// Light rules for gentle structure.
    Grid,
    /// Nested organic linework.
    Contours,
    /// Short interlaced strokes.
    Weave,
    /// Sparse hand-drawn outlines.
    Pebbles,
    /// A broad, soft paper wash.
    Sunwash,
    /// Low-contrast faceted paper.
    Folds,
    /// Paired seed leaves in open space.
    Sprouts,
    /// No decorative pattern paint.
    None,
}

impl PatternBackgroundVariant {
    /// Upstream `data-pattern` attribute value.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dots => "dots",
            Self::Grid => "grid",
            Self::Contours => "contours",
            Self::Weave => "weave",
            Self::Pebbles => "pebbles",
            Self::Sunwash => "sunwash",
            Self::Folds => "folds",
            Self::Sprouts => "sprouts",
            Self::None => "none",
        }
    }

    /// Tile multiplier applied to `spacing` for SVG pattern tiles.
    pub const fn tile_multiplier(self) -> f64 {
        match self {
            Self::Sunwash => 16.0,
            Self::Folds => 8.0,
            _ => 4.0,
        }
    }

    const fn uses_svg(self) -> bool {
        !matches!(self, Self::Dots | Self::Grid | Self::None)
    }
}

/// Metadata for a selectable subtle background pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubtleBackgroundOption {
    /// Pattern variant value.
    pub value: PatternBackgroundVariant,
    /// Short display label.
    pub label: &'static str,
    /// Brief description of the pattern.
    pub description: &'static str,
}

/// Catalogue of the eight selectable subtle background patterns (excludes `None`).
pub const SUBTLE_BACKGROUNDS: &[SubtleBackgroundOption] = &[
    SubtleBackgroundOption {
        value: PatternBackgroundVariant::Dots,
        label: "Dots",
        description: "A quiet field of points.",
    },
    SubtleBackgroundOption {
        value: PatternBackgroundVariant::Grid,
        label: "Grid",
        description: "Light rules for gentle structure.",
    },
    SubtleBackgroundOption {
        value: PatternBackgroundVariant::Contours,
        label: "Contours",
        description: "Nested organic linework.",
    },
    SubtleBackgroundOption {
        value: PatternBackgroundVariant::Weave,
        label: "Weave",
        description: "Short interlaced strokes.",
    },
    SubtleBackgroundOption {
        value: PatternBackgroundVariant::Pebbles,
        label: "Pebbles",
        description: "Sparse hand-drawn outlines.",
    },
    SubtleBackgroundOption {
        value: PatternBackgroundVariant::Sunwash,
        label: "Sunwash",
        description: "A broad, soft paper wash.",
    },
    SubtleBackgroundOption {
        value: PatternBackgroundVariant::Folds,
        label: "Folds",
        description: "Low-contrast faceted paper.",
    },
    SubtleBackgroundOption {
        value: PatternBackgroundVariant::Sprouts,
        label: "Sprouts",
        description: "Paired seed leaves in open space.",
    },
];

/// Clamp pattern spacing to `[8, 80]`, falling back to `24` when non-finite.
pub fn clamp_spacing(spacing: f64) -> f64 {
    if spacing.is_finite() {
        spacing.clamp(8.0, 80.0)
    } else {
        24.0
    }
}

/// Clamp pattern opacity to `[0, 1]`, falling back to `0.12` when non-finite.
pub fn clamp_opacity(opacity: f64) -> f64 {
    if opacity.is_finite() {
        opacity.clamp(0.0, 1.0)
    } else {
        0.12
    }
}

/// Compute the SVG tile size in pixels for a variant and spacing.
pub fn tile_size(variant: PatternBackgroundVariant, spacing: f64) -> f64 {
    clamp_spacing(spacing) * variant.tile_multiplier()
}

fn fmt_num(n: f64) -> String {
    if n.fract() == 0.0 {
        format!("{}", n as i64)
    } else {
        let s = format!("{n}");
        s
    }
}

/// Props for [`PatternBackground`].
#[derive(Clone, PartialEq, Props)]
pub struct PatternBackgroundProps {
    /// Which decorative pattern to paint.
    #[props(default)]
    pub variant: PatternBackgroundVariant,
    /// Distance between marks, in pixels (`8`–`80`).
    #[props(default = 24.0)]
    pub spacing: f64,
    /// Decorative ink strength, from `0` to `1`.
    #[props(default = 0.12)]
    pub opacity: f64,
    /// CSS color value for the pattern ink.
    #[props(default = "var(--v-text-3)".to_string())]
    pub color: String,
    /// Extra attributes forwarded to the root `<span>`.
    #[props(extends = GlobalAttributes, extends = span)]
    pub attributes: Vec<Attribute>,
}

/// Place inside a positioned, isolated surface. Never captures input or adds layout.
#[component]
pub fn PatternBackground(props: PatternBackgroundProps) -> Element {
    let instance_id = use_hook(|| {
        let n = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        format!("pb{n}")
    });

    let pattern = props.variant;
    let safe_spacing = clamp_spacing(props.spacing);
    let safe_opacity = clamp_opacity(props.opacity);
    let tile = safe_spacing * pattern.tile_multiplier();

    let base = vec![
        Attribute::new("data-slot", "pattern-background", None, false),
        Attribute::new("data-pattern", pattern.as_str(), None, false),
        Attribute::new("aria-hidden", "true", None, false),
        Attribute::new("class", "v-pattern-background", None, false),
        attr_style("--pattern-spacing", format!("{}px", fmt_num(safe_spacing))),
        attr_style("--pattern-color", props.color.clone()),
        attr_style("opacity", fmt_num(safe_opacity)),
    ];
    let merged = merge(vec![base, props.attributes]);

    let svg_paint = if pattern.uses_svg() {
        let tile_id = format!("{instance_id}-{}-tile", pattern.as_str());
        let svg_id = format!("{instance_id}-{}", pattern.as_str());
        let scale = tile / 100.0;
        let scale_attr = format!("scale({})", fmt_num(scale));
        let half = -tile / 2.0;
        let pattern_transform = format!("translate({} {})", fmt_num(half), fmt_num(half));
        let tile_str = fmt_num(tile);
        let fill_url = format!("url(#{tile_id})");
        let gradient_id = format!("{instance_id}-sunwash-gradient");
        let gradient_url = format!("url(#{gradient_id})");
        let center_str = fmt_num(tile / 2.0);

        rsx! {
            svg {
                "data-slot": "pattern-background-svg",
                "data-pattern": pattern.as_str(),
                id: "{svg_id}",
                "aria-hidden": "true",
                "focusable": "false",
                defs {
                    pattern {
                        id: "{tile_id}",
                        "data-slot": "pattern-background-tile",
                        "patternUnits": "userSpaceOnUse",
                        x: "50%",
                        y: "50%",
                        "patternTransform": "{pattern_transform}",
                        width: "{tile_str}",
                        height: "{tile_str}",
                        match pattern {
                            PatternBackgroundVariant::Contours => rsx! {
                                g {
                                    fill: "none",
                                    stroke: "currentColor",
                                    "vector-effect": "non-scaling-stroke",
                                    "stroke-width": ".6",
                                    transform: "{scale_attr}",
                                    path { d: "M49 12C67 9 84 22 80 40C76 58 88 78 67 84C45 91 17 76 19 56C21 38 25 16 49 12Z" }
                                    path { d: "M49 22C63 18 75 29 70 44C66 58 76 72 62 75C44 81 28 69 29 54C30 40 32 26 49 22Z" }
                                    path { d: "M49 33C59 29 64 38 61 48C58 58 65 64 56 66C45 70 38 60 40 52C41 43 39 37 49 33Z" }
                                }
                            },
                            PatternBackgroundVariant::Weave => rsx! {
                                g {
                                    fill: "none",
                                    stroke: "currentColor",
                                    "vector-effect": "non-scaling-stroke",
                                    "stroke-width": ".8",
                                    "stroke-linecap": "round",
                                    transform: "{scale_attr}",
                                    path { "data-thread": "horizontal", d: "M0 25H69M81 25H100M0 75H19M31 75H100" }
                                    path { "data-thread": "vertical", d: "M25 0V19M25 31V100M75 0V69M75 81V100" }
                                }
                            },
                            PatternBackgroundVariant::Pebbles => rsx! {
                                g {
                                    fill: "none",
                                    stroke: "currentColor",
                                    "vector-effect": "non-scaling-stroke",
                                    "stroke-width": ".8",
                                    transform: "{scale_attr}",
                                    path { d: "M14 17c-7-7 4-15 12-9 8 5 4 16-5 17-6 1-10-3-7-8Z" }
                                    path { d: "M70 15c9-6 18 3 13 12-5 8-17 6-19-2-1-4 2-7 6-10Z" }
                                    path { d: "M45 66c8-6 17 3 12 12-5 8-16 5-17-3-1-4 2-7 5-9Z" }
                                }
                            },
                            PatternBackgroundVariant::Sunwash => rsx! {
                                radialGradient {
                                    id: "{gradient_id}",
                                    "gradientUnits": "userSpaceOnUse",
                                    cx: "{center_str}",
                                    cy: "{center_str}",
                                    r: "{center_str}",
                                    stop { "stop-color": "currentColor", "stop-opacity": ".65" }
                                    stop { offset: ".55", "stop-color": "currentColor", "stop-opacity": ".18" }
                                    stop { offset: "1", "stop-color": "currentColor", "stop-opacity": "0" }
                                }
                                rect {
                                    width: "{tile_str}",
                                    height: "{tile_str}",
                                    fill: "{gradient_url}",
                                }
                            },
                            PatternBackgroundVariant::Folds => rsx! {
                                g {
                                    transform: "{scale_attr}",
                                    fill: "currentColor",
                                    path { opacity: ".2", d: "M0 0h42L18 31 0 58ZM42 0h58L68 24 18 31ZM18 31l50-7 32 76H0Z" }
                                    path { opacity: ".11", d: "m18 31 24-31 26 24-19 76Z" }
                                }
                            },
                            PatternBackgroundVariant::Sprouts => rsx! {
                                g {
                                    fill: "none",
                                    stroke: "currentColor",
                                    "vector-effect": "non-scaling-stroke",
                                    "stroke-width": ".85",
                                    "stroke-linecap": "round",
                                    transform: "{scale_attr}",
                                    path { d: "M18 78c2-13 2-25 0-37m0 16c-11-2-12-10-5-12 6 2 7 9 5 12Zm0-6c11-3 13-11 6-14-7 2-8 9-6 14ZM68 83c2-13 2-25 0-37m0 16c-11-2-12-10-5-12 6 2 7 9 5 12Zm0-6c11-3 13-11 6-14-7 2-8 9-6 14Z" }
                                }
                            },
                            PatternBackgroundVariant::Dots
                            | PatternBackgroundVariant::Grid
                            | PatternBackgroundVariant::None => rsx! {},
                        }
                    }
                }
                rect {
                    width: "100%",
                    height: "100%",
                    fill: "{fill_url}",
                }
            }
        }
    } else {
        rsx! {}
    };

    rsx! {
        span { ..merged, {svg_paint} }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_spacing_and_opacity_with_fallbacks() {
        assert_eq!(clamp_spacing(4.0), 8.0);
        assert_eq!(clamp_spacing(999.0), 80.0);
        assert_eq!(clamp_spacing(f64::NAN), 24.0);
        assert_eq!(clamp_spacing(f64::INFINITY), 24.0);
        assert_eq!(clamp_spacing(32.0), 32.0);

        assert_eq!(clamp_opacity(-1.0), 0.0);
        assert_eq!(clamp_opacity(2.5), 1.0);
        assert_eq!(clamp_opacity(f64::NAN), 0.12);
        assert_eq!(clamp_opacity(f64::NEG_INFINITY), 0.12);
        assert_eq!(clamp_opacity(0.25), 0.25);
    }

    #[test]
    fn computes_tile_size_from_variant_multiplier() {
        assert_eq!(tile_size(PatternBackgroundVariant::Contours, 20.0), 80.0);
        assert_eq!(tile_size(PatternBackgroundVariant::Folds, 20.0), 160.0);
        assert_eq!(tile_size(PatternBackgroundVariant::Sunwash, 20.0), 320.0);
        assert_eq!(tile_size(PatternBackgroundVariant::Contours, 12.0), 48.0);
        assert_eq!(tile_size(PatternBackgroundVariant::Contours, 48.0), 192.0);
    }

    #[test]
    fn catalogue_exposes_eight_selectable_variants_without_none() {
        let values: Vec<_> = SUBTLE_BACKGROUNDS
            .iter()
            .map(|b| b.value.as_str())
            .collect();
        assert_eq!(
            values,
            vec![
                "dots", "grid", "contours", "weave", "pebbles", "sunwash", "folds", "sprouts"
            ]
        );
        assert!(
            SUBTLE_BACKGROUNDS
                .iter()
                .all(|b| !b.label.is_empty() && !b.description.is_empty())
        );
    }
}
