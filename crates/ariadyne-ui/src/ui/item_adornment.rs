//! Deterministic visual identities (organic silhouette + animated icon) for list and menu rows.
//!
//! Pure identity resolution lives in [`resolve_item_adornment`]. Because Dioxus [`Element`] values
//! are opaque, this port adapts upstream's React helpers as follows:
//!
//! - [`adorn_item`] and [`adorn_menu_item`] take an explicit `has_visual: bool` parameter instead of
//!   inspecting the child tree (`hasItemVisual`), and callers use [`crate::AsChild`] instead of
//!   React `cloneElement` for `asChild` composition.
//! - `itemText` is omitted; pass an explicit `identity` string instead of extracting text from
//!   opaque child elements.
//! - [`ItemAdornmentConfig`] splits upstream's `icon?: string | React.ReactNode` into
//!   `icon: Option<IconData>` and `icon_node: Option<Element>`, and uses `show_icon: Some(false)`
//!   to hide the glyph.
//! - `ItemAdornmentItemProps` is omitted; future item components expose `adornment` and
//!   `adornment_id` directly as props.

use super::{
    animated_icon::{AnimatedIcon, IconMotion},
    icon::{IconData, IconSize, icons},
    shape::{ShapeMorph, SignatureShape},
};
use crate::attributes::{merge, style};
use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;

const COLORS: &[ItemAdornmentColor] = &[
    ItemAdornmentColor::Pink,
    ItemAdornmentColor::Blue,
    ItemAdornmentColor::Yellow,
    ItemAdornmentColor::Olive,
];

const FALLBACK_GLYPHS: &[IconData] = &[
    icons::SPARKLES,
    icons::FLOWER,
    icons::LEAF,
    icons::STAR,
    icons::CIRCLE_PLUS,
    icons::ZAP,
];

const NAMED_GLYPHS: &[(&[&str], IconData)] = &[
    (&["github"], icons::GITHUB),
    (&["setting", "preference"], icons::SETTINGS),
    (&["save"], icons::SAVE),
    (&["copy", "duplicate"], icons::COPY),
    (&["delete", "remove", "trash"], icons::TRASH_2),
    (&["share"], icons::SHARE_2),
    (&["download", "export"], icons::DOWNLOAD),
    (&["upload", "import"], icons::UPLOAD),
    (&["file", "document"], icons::FILE_TEXT),
    (&["folder", "project"], icons::FOLDER),
    (&["home", "overview"], icons::HOUSE),
    (&["search", "find"], icons::SEARCH),
    (&["calendar", "date"], icons::CALENDAR),
    (&["user", "profile", "account"], icons::USER),
    (&["help", "support"], icons::CIRCLE_HELP),
];

/// Palette colour assigned deterministically by [`resolve_item_adornment`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemAdornmentColor {
    /// Pink palette token (`--v-pink`).
    Pink,
    /// Blue palette token (`--v-blue`).
    Blue,
    /// Yellow palette token (`--v-yellow`).
    Yellow,
    /// Olive palette token (`--v-olive`).
    Olive,
}

impl ItemAdornmentColor {
    /// The `data-color` attribute value for this palette tone.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Pink => "pink",
            Self::Blue => "blue",
            Self::Yellow => "yellow",
            Self::Olive => "olive",
        }
    }

    /// The CSS token expression for this palette tone.
    pub const fn css_var(self) -> &'static str {
        match self {
            Self::Pink => "var(--v-pink)",
            Self::Blue => "var(--v-blue)",
            Self::Yellow => "var(--v-yellow)",
            Self::Olive => "var(--v-olive)",
        }
    }
}

/// Footprint of an [`ItemAdornment`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ItemAdornmentSize {
    /// 24px square, for dense rows.
    Sm,
    /// 30px square.
    #[default]
    Default,
    /// 44px square, with a 21px glyph.
    Lg,
}

impl ItemAdornmentSize {
    /// The `data-size` attribute value for this size.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Default => "default",
            Self::Lg => "lg",
        }
    }
}

/// Options overriding the deterministic identity resolved for an [`ItemAdornment`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemAdornmentConfig {
    /// Background silhouette shape.
    pub shape: Option<SignatureShape>,
    /// A palette name (`"pink"`, `"blue"`, `"yellow"`, `"olive"`) or CSS colour.
    /// Supply `foreground` for a custom dark colour.
    pub color: Option<String>,
    /// Foreground colour for the glyph. Defaults to `var(--v-on-accent)` with a background or
    /// `currentColor` without one.
    pub foreground: Option<String>,
    /// Explicit icon override rendered via [`AnimatedIcon`].
    pub icon: Option<IconData>,
    /// Custom decorative node rendered inside the glyph slot instead of [`AnimatedIcon`].
    pub icon_node: Option<Element>,
    /// Hide the glyph independently of its background silhouette when set to `Some(false)`.
    pub show_icon: Option<bool>,
    /// Hide the silhouette while keeping the glyph in the row's foreground when set to `Some(false)`.
    pub show_background: Option<bool>,
    /// Motion preset passed to [`AnimatedIcon`]. Defaults to [`IconMotion::Auto`].
    pub effect: Option<IconMotion>,
}

/// Controls whether and how an [`ItemAdornment`] is rendered.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum ItemAdornmentValue {
    /// Derive shape, colour and icon deterministically from the item's identity.
    #[default]
    Auto,
    /// Render nothing.
    None,
    /// Override individual parts of the resolved adornment.
    Config(ItemAdornmentConfig),
    /// Render an arbitrary decorative element directly inside the adornment wrapper.
    Custom(Element),
}

/// Deterministic shape, palette colour and icon mapped from an item's identity string.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedItemAdornment {
    /// Background silhouette shape.
    pub shape: SignatureShape,
    /// Palette colour.
    pub color: ItemAdornmentColor,
    /// Icon matched by keyword or fallback glyph pool.
    pub icon: IconData,
}

fn fnv1a_hash(identity: &str) -> u32 {
    let mut hash: u32 = 2_166_136_261;
    for ch in identity.chars() {
        hash = (hash ^ u32::from(ch)).wrapping_mul(16_777_619);
    }
    hash
}

fn resolve_named_glyph(identity: &str) -> Option<IconData> {
    let lower = identity.to_ascii_lowercase();
    NAMED_GLYPHS
        .iter()
        .find(|(keywords, _)| keywords.iter().any(|keyword| lower.contains(keyword)))
        .map(|(_, icon)| *icon)
}

/// Pure identity mapping using 32-bit FNV-1a over Unicode code points.
///
/// The result is independent of list order, filtering and hydration.
pub fn resolve_item_adornment(identity: &str) -> ResolvedItemAdornment {
    let hash = fnv1a_hash(identity);
    let shape = SignatureShape::ALL[(hash as usize) % SignatureShape::ALL.len()];
    let color = COLORS[((hash >> 8) as usize) % COLORS.len()];
    let icon = resolve_named_glyph(identity)
        .unwrap_or(FALLBACK_GLYPHS[((hash >> 16) as usize) % FALLBACK_GLYPHS.len()]);
    ResolvedItemAdornment { shape, color, icon }
}

fn color_css_value(color: &str) -> &str {
    match color {
        "pink" => ItemAdornmentColor::Pink.css_var(),
        "blue" => ItemAdornmentColor::Blue.css_var(),
        "yellow" => ItemAdornmentColor::Yellow.css_var(),
        "olive" => ItemAdornmentColor::Olive.css_var(),
        custom => custom,
    }
}

/// A decorative organic silhouette and animated glyph derived from an item's identity.
#[component]
pub fn ItemAdornment(
    /// Stable string used to derive shape, colour and icon when not overridden.
    #[props(into)]
    identity: String,
    /// Adornment mode or override configuration.
    #[props(default)]
    value: ItemAdornmentValue,
    /// Footprint size (`sm`, `default`, or `lg`).
    #[props(default)]
    size: ItemAdornmentSize,
    #[props(extends = GlobalAttributes, extends = span)] attributes: Vec<Attribute>,
) -> Element {
    let custom = match value {
        ItemAdornmentValue::None => return rsx! {},
        ItemAdornmentValue::Custom(node) => {
            let base = attributes!(span {
                class: "v-item-adornment",
                "data-slot": "item-adornment",
                "data-custom": "",
                "aria-hidden": "true",
                "data-size": size.as_str(),
            });
            return rsx! {
                span { ..merge(vec![base, attributes]), {node} }
            };
        }
        ItemAdornmentValue::Auto => ItemAdornmentConfig::default(),
        ItemAdornmentValue::Config(config) => config,
    };

    let auto = resolve_item_adornment(&identity);
    let shape = custom.shape.unwrap_or(auto.shape);
    let color_key = custom.color.as_deref().unwrap_or(auto.color.name());
    let icon_data = custom.icon.unwrap_or(auto.icon);
    let show_icon = custom.show_icon.unwrap_or(true);
    let show_background = custom.show_background.unwrap_or(true);
    if !show_icon && !show_background {
        return rsx! {};
    }

    let color_css = color_css_value(color_key);
    let foreground_css = custom.foreground.as_deref().unwrap_or(if show_background {
        "var(--v-on-accent)"
    } else {
        "currentColor"
    });
    let effect = custom.effect.unwrap_or(IconMotion::Auto);

    // Emit presence attributes as Option<&'static str> so false omits the attribute.
    let mut base = attributes!(span {
        class: "v-item-adornment",
        "data-slot": "item-adornment",
        "data-shape": shape.name(),
        "data-color": color_key,
        "data-size": size.as_str(),
        "data-background": show_background.then_some("true"),
        "data-icon": show_icon.then_some("true"),
        "aria-hidden": "true",
    });
    base.extend([
        style("--adornment-color", color_css),
        style("--adornment-foreground", foreground_css),
    ]);

    rsx! {
        span { ..merge(vec![base, attributes]),
            if show_background {
                ShapeMorph { name: shape, class: "v-item-adornment__shape" }
            }
            if show_icon {
                span { class: "v-item-adornment__icon",
                    if let Some(node) = custom.icon_node {
                        {node}
                    } else {
                        AnimatedIcon { icon: icon_data, preset: effect, size: IconSize::Sm }
                    }
                }
            }
        }
    }
}

/// Prepends an [`ItemAdornment`] before `children` unless `has_visual` is `true` and no explicit
/// `adornment` was supplied, then appends `trailing`.
///
/// Because Dioxus [`Element`] values are opaque, callers pass `has_visual` explicitly instead of
/// relying on element-tree inspection.
pub fn adorn_item(
    children: Element,
    adornment: Option<ItemAdornmentValue>,
    identity: &str,
    has_visual: bool,
    trailing: Option<Element>,
) -> Element {
    let show = !has_visual || adornment.is_some();
    let value = adornment.unwrap_or_default();
    let identity = identity.to_string();
    rsx! {
        if show {
            ItemAdornment { identity, value }
        }
        {children}
        if let Some(trailing) = trailing {
            {trailing}
        }
    }
}

/// Simplifies an [`ItemAdornmentValue`] for menu rows: one glyph by default, or an explicit
/// silhouette without a glyph when `show_background: Some(true)` or `show_icon: Some(false)`.
pub fn menu_adornment(value: Option<ItemAdornmentValue>) -> ItemAdornmentValue {
    match value {
        Some(ItemAdornmentValue::None) => ItemAdornmentValue::None,
        Some(ItemAdornmentValue::Custom(node)) => ItemAdornmentValue::Custom(node),
        Some(ItemAdornmentValue::Config(mut config)) => {
            let silhouette =
                config.show_background == Some(true) || config.show_icon == Some(false);
            if silhouette {
                config.show_icon = Some(false);
            } else {
                config.show_background = Some(false);
            }
            ItemAdornmentValue::Config(config)
        }
        Some(ItemAdornmentValue::Auto) | None => ItemAdornmentValue::Config(ItemAdornmentConfig {
            show_background: Some(false),
            ..Default::default()
        }),
    }
}

/// Keeps precomposed visual handling while simplifying menu rows to a single adornment layer.
pub fn adorn_menu_item(
    children: Element,
    adornment: Option<ItemAdornmentValue>,
    identity: &str,
    has_visual: bool,
    trailing: Option<Element>,
) -> Element {
    let value = if adornment.is_none() && has_visual {
        ItemAdornmentValue::None
    } else {
        menu_adornment(adornment)
    };
    adorn_item(children, Some(value), identity, has_visual, trailing)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn visual_identities_are_deterministic_across_reorder_and_filtering() {
        let identities = [
            "Save document",
            "Share link",
            "Open settings",
            "Visit GitHub",
            "Create project",
        ];
        let original: Vec<_> = identities
            .iter()
            .map(|id| (*id, resolve_item_adornment(id)))
            .collect();
        for (id, expected) in original
            .iter()
            .rev()
            .filter(|(id, _)| *id != "Open settings")
        {
            assert_eq!(resolve_item_adornment(id), *expected);
        }
        let shapes: HashSet<_> = original.iter().map(|(_, r)| r.shape.name()).collect();
        let colors: HashSet<_> = original.iter().map(|(_, r)| r.color.name()).collect();
        assert!(shapes.len() > 1);
        assert!(colors.len() > 1);
    }

    #[test]
    fn named_glyph_patterns_match_case_insensitively_in_upstream_order() {
        let cases = [
            ("Visit GitHub", "github"),
            ("User preferences", "settings"),
            ("Open Settings", "settings"),
            ("SAVE", "save"),
            ("Duplicate row", "copy"),
            ("Remove item", "trash-2"),
            ("Share link", "share-2"),
            ("Export CSV", "download"),
            ("Import notes", "upload"),
            ("Document draft", "file-text"),
            ("Create project", "folder"),
            ("Overview", "house"),
            ("Find text", "search"),
            ("Due date", "calendar"),
            ("Account info", "user"),
            ("Contact support", "circle-help"),
        ];
        for (identity, expected_icon) in cases {
            assert_eq!(
                resolve_item_adornment(identity).icon.name(),
                expected_icon,
                "unexpected icon for {identity:?}"
            );
        }
        // Precedence: "github" appears before "setting" in NAMED_GLYPHS.
        assert_eq!(
            resolve_item_adornment("GitHub settings").icon.name(),
            "github"
        );
    }

    #[test]
    fn fnv1a_handles_empty_and_unicode_code_points() {
        assert_eq!(fnv1a_hash(""), 2_166_136_261);
        // U+1F680 (ROCKET) is hashed as a single Unicode code point, not UTF-16 surrogates.
        let expected = (2_166_136_261u32 ^ u32::from('🚀')).wrapping_mul(16_777_619);
        assert_eq!(fnv1a_hash("🚀"), expected);

        let vectors = [
            ("", "petal-7", "blue", "circle-plus"),
            ("Save document", "scalloped-square", "pink", "save"),
            ("Share link", "clover-soft", "olive", "share-2"),
            ("Open settings", "aster-9", "pink", "settings"),
            ("Visit GitHub", "seed-wing", "pink", "github"),
            ("Create project", "ribbon-soft", "yellow", "folder"),
            ("alpha", "seed-wing", "blue", "flower"),
            ("🚀", "seed-wing", "blue", "star"),
        ];
        for (identity, shape, color, icon) in vectors {
            let resolved = resolve_item_adornment(identity);
            assert_eq!(
                (
                    resolved.shape.name(),
                    resolved.color.name(),
                    resolved.icon.name()
                ),
                (shape, color, icon),
                "hash vector mismatch for {identity:?}"
            );
        }
    }

    #[test]
    fn menu_adornment_keeps_one_layer() {
        assert_eq!(
            menu_adornment(None),
            ItemAdornmentValue::Config(ItemAdornmentConfig {
                show_background: Some(false),
                ..Default::default()
            })
        );
        assert_eq!(
            menu_adornment(Some(ItemAdornmentValue::Auto)),
            ItemAdornmentValue::Config(ItemAdornmentConfig {
                show_background: Some(false),
                ..Default::default()
            })
        );
        assert_eq!(
            menu_adornment(Some(ItemAdornmentValue::None)),
            ItemAdornmentValue::None
        );
        assert_eq!(
            menu_adornment(Some(ItemAdornmentValue::Config(ItemAdornmentConfig {
                icon: Some(icons::SAVE),
                color: Some("pink".into()),
                ..Default::default()
            }))),
            ItemAdornmentValue::Config(ItemAdornmentConfig {
                icon: Some(icons::SAVE),
                color: Some("pink".into()),
                show_background: Some(false),
                ..Default::default()
            })
        );
        assert_eq!(
            menu_adornment(Some(ItemAdornmentValue::Config(ItemAdornmentConfig {
                show_background: Some(true),
                icon: Some(icons::SAVE),
                ..Default::default()
            }))),
            ItemAdornmentValue::Config(ItemAdornmentConfig {
                show_background: Some(true),
                show_icon: Some(false),
                icon: Some(icons::SAVE),
                ..Default::default()
            })
        );
        assert_eq!(
            menu_adornment(Some(ItemAdornmentValue::Config(ItemAdornmentConfig {
                show_icon: Some(false),
                ..Default::default()
            }))),
            ItemAdornmentValue::Config(ItemAdornmentConfig {
                show_icon: Some(false),
                ..Default::default()
            })
        );
    }
}
