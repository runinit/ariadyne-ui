//! sRGB palette roles and contrast token generation for [`AppearanceProvider`].
//!
//! Contrast adjusts semantic text and boundary inks; it never filters artwork or alters accent
//! fills.

use crate::motion::geometry::js_round;

/// Identifier for one of the six built-in colour palettes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PaletteName {
    /// Warm paper, crisp ink.
    #[default]
    Paper,
    /// Clear blue, sea glass.
    Tide,
    /// Leaf greens, quiet light.
    Grove,
    /// Terracotta, golden warmth.
    Clay,
    /// Lavender, soft violet.
    Orchid,
    /// Cool neutrals, clean focus.
    Graphite,
}

impl PaletteName {
    /// Upstream string id stored in `localStorage` and `data-palette`.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Paper => "paper",
            Self::Tide => "tide",
            Self::Grove => "grove",
            Self::Clay => "clay",
            Self::Orchid => "orchid",
            Self::Graphite => "graphite",
        }
    }

    /// Parses an upstream palette id string.
    pub fn parse(id: &str) -> Option<Self> {
        match id {
            "paper" => Some(Self::Paper),
            "tide" => Some(Self::Tide),
            "grove" => Some(Self::Grove),
            "clay" => Some(Self::Clay),
            "orchid" => Some(Self::Orchid),
            "graphite" => Some(Self::Graphite),
            _ => None,
        }
    }
}

/// Definition of a coordinated light/dark palette and its four accent hues.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    /// Stable palette identifier.
    pub id: PaletteName,
    /// Human-readable palette name.
    pub name: &'static str,
    /// Short description shown under the palette selector.
    pub description: &'static str,
    /// Light-mode `[canvas, paper, inset]` hex colours.
    pub light: [&'static str; 3],
    /// Dark-mode `[canvas, paper, inset]` hex colours.
    pub dark: [&'static str; 3],
    /// Accent `[pink, olive, blue, yellow]` hex colours.
    pub accents: [&'static str; 4],
}

/// Palette and reading-contrast preferences.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AppearanceSettings {
    /// Active colour palette.
    pub palette: PaletteName,
    /// Contrast level in `0.0..=100.0`.
    pub contrast: f64,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        default_appearance()
    }
}

const PALETTES: [Palette; 6] = [
    Palette {
        id: PaletteName::Paper,
        name: "Paper",
        description: "Warm paper, crisp ink",
        light: ["#F8F6F1", "#FFFFFF", "#EEE9E1"],
        dark: ["#15171A", "#20242A", "#292F37"],
        accents: ["#F0A4CC", "#A8BC75", "#95BAE8", "#F1D369"],
    },
    Palette {
        id: PaletteName::Tide,
        name: "Tide",
        description: "Clear blue, sea glass",
        light: ["#F1F6F9", "#FFFFFF", "#DFE9F0"],
        dark: ["#101B24", "#192A37", "#233947"],
        accents: ["#DAA8D5", "#8BC3B2", "#82BCEB", "#EFCD79"],
    },
    Palette {
        id: PaletteName::Grove,
        name: "Grove",
        description: "Leaf greens, quiet light",
        light: ["#F4F6ED", "#FCFEF8", "#E4EADA"],
        dark: ["#141C15", "#213026", "#2D3D30"],
        accents: ["#E4A8B2", "#B1CA78", "#A5C7D9", "#E7CE85"],
    },
    Palette {
        id: PaletteName::Clay,
        name: "Clay",
        description: "Terracotta, golden warmth",
        light: ["#FBF3EB", "#FFFCF7", "#EFDFD2"],
        dark: ["#211814", "#30231F", "#3F3028"],
        accents: ["#EDA992", "#B7C281", "#A4BCCF", "#F1CB7A"],
    },
    Palette {
        id: PaletteName::Orchid,
        name: "Orchid",
        description: "Lavender, soft violet",
        light: ["#F7F3FA", "#FFFCFF", "#E9E0F0"],
        dark: ["#1B1521", "#2A2133", "#382C43"],
        accents: ["#D6ADEE", "#B7C993", "#A6BCEC", "#F0D18C"],
    },
    Palette {
        id: PaletteName::Graphite,
        name: "Graphite",
        description: "Cool neutrals, clean focus",
        light: ["#F4F5F6", "#FFFFFF", "#E5E8EB"],
        dark: ["#111418", "#20252C", "#2C333D"],
        accents: ["#E9ACC5", "#B4C3A0", "#ABBEDC", "#E7CF98"],
    },
];

/// Returns all six built-in colour palettes in display order.
pub fn palettes() -> &'static [Palette] {
    &PALETTES
}

/// Looks up a built-in palette by its identifier.
pub(crate) fn find_palette(id: PaletteName) -> &'static Palette {
    PALETTES
        .iter()
        .find(|palette| palette.id == id)
        .unwrap_or(&PALETTES[0])
}

/// Returns the default appearance settings (`Paper`, contrast `60`).
pub const fn default_appearance() -> AppearanceSettings {
    AppearanceSettings {
        palette: PaletteName::Paper,
        contrast: 60.0,
    }
}

/// Validates raw palette and contrast inputs, falling back to [`default_appearance`] fields.
pub fn normalize_appearance(palette: Option<&str>, contrast: Option<f64>) -> AppearanceSettings {
    let default = default_appearance();
    let palette = palette
        .and_then(PaletteName::parse)
        .unwrap_or(default.palette);
    let contrast = match contrast {
        Some(value) if value.is_finite() => value.clamp(0.0, 100.0),
        _ => default.contrast,
    };
    AppearanceSettings { palette, contrast }
}

fn normalize_settings(settings: AppearanceSettings) -> AppearanceSettings {
    normalize_appearance(Some(settings.palette.id()), Some(settings.contrast))
}

fn rgb(hex: &str) -> [u8; 3] {
    let parse = |start: usize, end: usize| {
        hex.get(start..end)
            .and_then(|s| u8::from_str_radix(s, 16).ok())
            .unwrap_or(0)
    };
    [parse(1, 3), parse(3, 5), parse(5, 7)]
}

/// Linearly blends two `#RRGGBB` colours in sRGB space.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn mix_color(a: &str, b: &str, amount: f64) -> String {
    let av = rgb(a);
    let bv = rgb(b);
    let t = amount.clamp(0.0, 1.0);
    let channel = |x: u8, y: u8| -> u8 {
        let xf = f64::from(x);
        let yf = f64::from(y);
        js_round(xf + (yf - xf) * t).clamp(0.0, 255.0) as u8
    };
    format!(
        "#{:02x}{:02x}{:02x}",
        channel(av[0], bv[0]),
        channel(av[1], bv[1]),
        channel(av[2], bv[2])
    )
}

/// Computes the WCAG relative luminance of a `#RRGGBB` colour.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn luminance(hex: &str) -> f64 {
    let [r, g, b] = rgb(hex).map(|v| {
        let c = f64::from(v) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    r * 0.2126 + g * 0.7152 + b * 0.0722
}

/// Computes the WCAG contrast ratio between two `#RRGGBB` colours.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn contrast_ratio(a: &str, b: &str) -> f64 {
    let x = luminance(a);
    let y = luminance(b);
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// Finds the nearest blend from `seed` toward the mode's ink that clears `target` on every
/// surface in `surfaces`.
pub(crate) fn readable_ink(seed: &str, surfaces: &[&str], target: f64, dark: bool) -> String {
    let end = if dark { "#FFFFFF" } else { "#080A0D" };
    if surfaces.iter().all(|bg| contrast_ratio(seed, bg) >= target) {
        return seed.to_string();
    }
    let mut low = 0.0;
    let mut high = 1.0;
    for _ in 0..18 {
        let mid = (low + high) / 2.0;
        let candidate = mix_color(seed, end, mid);
        if surfaces
            .iter()
            .all(|bg| contrast_ratio(&candidate, bg) >= target)
        {
            high = mid;
        } else {
            low = mid;
        }
    }
    mix_color(seed, end, high)
}

/// Computes the CSS custom property map for the given settings and theme mode.
pub fn appearance_tokens(settings: AppearanceSettings, dark: bool) -> Vec<(&'static str, String)> {
    let normalized = normalize_settings(settings);
    let palette = find_palette(normalized.palette);
    let amount = normalized.contrast / 100.0;
    let [canvas, paper, inset] = if dark { palette.dark } else { palette.light };
    let surfaces = [canvas, paper, inset];
    let seed = if dark { "#7E858E" } else { "#727781" };
    let text = readable_ink(seed, &surfaces, 8.0 + amount * 7.0, dark);
    let secondary = readable_ink(seed, &surfaces, 5.0 + amount * 4.0, dark);
    let muted = readable_ink(seed, &surfaces, 4.6 + amount * 2.4, dark);
    let edge = readable_ink(inset, &surfaces, 3.1 + amount * 1.8, dark);
    let line = readable_ink(inset, &[canvas, paper], 1.45 + amount * 0.9, dark);
    let [pink, olive, blue, yellow] = palette.accents;
    let default_weight = if dark { 0.12 } else { 0.13 };
    let tint = |accent: &str, weight: f64| mix_color(paper, accent, weight);
    let selection = tint(pink, if dark { 0.17 } else { 0.24 });
    let selection_ink = readable_ink(&text, &[selection.as_str()], 7.0 + amount * 3.0, dark);
    let accent_ink = "#14171B";
    let sel_edge_surfaces = [canvas, paper, inset, selection.as_str()];

    let mut tokens: Vec<(&'static str, String)> = vec![
        ("--v-canvas", canvas.to_string()),
        ("--v-paper", paper.to_string()),
        ("--v-beige", inset.to_string()),
        ("--v-beige-2", mix_color(canvas, inset, 0.55)),
        ("--v-cream-pill", paper.to_string()),
        ("--v-text", text.clone()),
        ("--v-text-2", secondary.clone()),
        ("--v-text-3", muted.clone()),
        ("--v-ink", text),
        ("--v-ink-soft", secondary.clone()),
        ("--v-on-ink", canvas.to_string()),
        ("--v-border", line.clone()),
        ("--v-edge", edge.clone()),
        ("--v-on-accent", accent_ink.to_string()),
        ("--v-brand", readable_ink(pink, &surfaces, 4.6, dark)),
        (
            "--v-accent-ink",
            readable_ink(pink, &surfaces, 4.6 + amount * 2.0, dark),
        ),
        (
            "--v-olive-ink",
            readable_ink(olive, &surfaces, 4.6 + amount * 2.0, dark),
        ),
        ("--v-disabled-face", inset.to_string()),
        ("--v-disabled-ink", muted.clone()),
        ("--v-disabled-edge", edge),
        ("--v-disabled-fill", inset.to_string()),
        ("--btn-disabled-ink", muted.clone()),
        ("--unavail-ink", muted.clone()),
        ("--alert-ink", secondary.clone()),
        ("--nav-group-ink", muted),
        ("--v-skel-face", inset.to_string()),
        ("--v-skel-sheen", paper.to_string()),
        ("--v-skel-edge", line),
        ("--sel-bg", selection.clone()),
        ("--sel-ink", selection_ink),
        (
            "--sel-edge",
            readable_ink(pink, &sel_edge_surfaces, 3.1, dark),
        ),
        ("--switch-knob", paper.to_string()),
        ("--switch-knob-on", accent_ink.to_string()),
        ("--v-structure", "#14171B".to_string()),
        ("--on-structure", "#F9FAFC".to_string()),
        ("--structure-text", "#E2E6ED".to_string()),
        ("--structure-quiet", "#242931".to_string()),
        ("--structure-line", "#565D68".to_string()),
        ("--sidebar-muted", "#B4BDCA".to_string()),
        ("--surface-quiet", paper.to_string()),
        ("--surface-work", tint(blue, default_weight)),
        ("--surface-automation", tint(yellow, default_weight)),
        ("--surface-memory", tint(olive, default_weight)),
        ("--surface-library", tint(pink, default_weight)),
        ("--surface-ai", tint(blue, default_weight)),
        ("--surface-alert", tint("#E88B7A", default_weight)),
        ("--v-danger", "#D7473C".to_string()),
        ("--v-danger-fill", "#B92D28".to_string()),
        (
            "--v-danger-ink",
            readable_ink("#DB5146", &surfaces, 4.6, dark),
        ),
        ("--v-danger-soft", tint("#D7473C", default_weight)),
        (
            "--v-scrim",
            if dark {
                "rgba(0,0,0,.66)".to_string()
            } else {
                "rgba(19,24,32,.46)".to_string()
            },
        ),
        ("--glide-bg", "#14171B".to_string()),
        ("--glide-fg", "#F9FAFC".to_string()),
        ("--card", "var(--v-paper)".to_string()),
        ("--popover", "var(--v-paper)".to_string()),
        ("--accent-foreground", "var(--v-on-accent)".to_string()),
        ("--destructive", "var(--v-danger-fill)".to_string()),
    ];

    let tone_keys = [
        ("--v-pink", "--v-pink-deep", "--v-pink-soft"),
        ("--v-olive", "--v-olive-deep", "--v-olive-soft"),
        ("--v-blue", "--v-blue-deep", "--v-blue-soft"),
        ("--v-yellow", "--v-yellow-deep", "--v-yellow-soft"),
    ];
    let soft_weight = if dark { 0.15 } else { 0.24 };
    for (i, (base_k, deep_k, soft_k)) in tone_keys.into_iter().enumerate() {
        let color = palette.accents[i];
        tokens.push((base_k, color.to_string()));
        tokens.push((deep_k, mix_color(color, "#14171B", 0.12)));
        tokens.push((soft_k, tint(color, soft_weight)));
    }

    let status_defs = [
        ("--status-ok-bg", "--status-ok-ink", olive),
        ("--status-warn-bg", "--status-warn-ink", yellow),
        ("--status-danger-bg", "--status-danger-ink", "#D7473C"),
        ("--status-info-bg", "--status-info-ink", blue),
        (
            "--status-pending-bg",
            "--status-pending-ink",
            secondary.as_str(),
        ),
    ];
    for (bg_k, ink_k, color) in status_defs {
        let bg = tint(color, default_weight);
        let ink = readable_ink(color, &[bg.as_str()], 5.0 + amount * 2.0, dark);
        tokens.push((bg_k, bg));
        tokens.push((ink_k, ink));
    }

    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token<'a>(tokens: &'a [(&'static str, String)], key: &str) -> &'a str {
        tokens
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.as_str())
            .expect("missing token")
    }

    #[test]
    fn all_palettes_retain_readable_role_pairs_at_every_contrast_level_in_both_modes() {
        for palette in palettes() {
            for dark in [false, true] {
                for contrast in [0.0, 25.0, 50.0, 75.0, 100.0] {
                    let t = appearance_tokens(
                        AppearanceSettings {
                            palette: palette.id,
                            contrast,
                        },
                        dark,
                    );
                    for surface in ["--v-canvas", "--v-paper", "--v-beige"] {
                        for ink in ["--v-text", "--v-text-2", "--v-text-3"] {
                            assert!(
                                contrast_ratio(token(&t, ink), token(&t, surface)) >= 4.5,
                                "{:?}/{dark}/{contrast} {ink} on {surface}",
                                palette.id
                            );
                        }
                        assert!(
                            contrast_ratio(token(&t, "--v-edge"), token(&t, surface)) >= 3.0,
                            "{:?}/{dark} control edge",
                            palette.id
                        );
                    }
                    assert!(contrast_ratio(token(&t, "--sel-ink"), token(&t, "--sel-bg")) >= 4.5);
                    for (bg_k, ink_k) in [
                        ("--status-ok-bg", "--status-ok-ink"),
                        ("--status-warn-bg", "--status-warn-ink"),
                        ("--status-danger-bg", "--status-danger-ink"),
                        ("--status-info-bg", "--status-info-ink"),
                        ("--status-pending-bg", "--status-pending-ink"),
                    ] {
                        assert!(contrast_ratio(token(&t, ink_k), token(&t, bg_k)) >= 4.5);
                    }
                    for accent in palette.accents {
                        assert!(contrast_ratio(token(&t, "--v-on-accent"), accent) >= 4.5);
                    }
                }
            }
        }
    }

    #[test]
    fn contrast_strengthens_secondary_text_without_filtering_or_changing_accents() {
        for palette in palettes() {
            for dark in [false, true] {
                let low = appearance_tokens(
                    AppearanceSettings {
                        palette: palette.id,
                        contrast: 0.0,
                    },
                    dark,
                );
                let high = appearance_tokens(
                    AppearanceSettings {
                        palette: palette.id,
                        contrast: 100.0,
                    },
                    dark,
                );
                assert!(
                    contrast_ratio(token(&high, "--v-text-2"), token(&high, "--v-paper"))
                        > contrast_ratio(token(&low, "--v-text-2"), token(&low, "--v-paper"))
                );
                assert_eq!(token(&low, "--v-pink"), token(&high, "--v-pink"));
                assert_eq!(token(&low, "--v-paper"), token(&high, "--v-paper"));
            }
        }
    }

    #[test]
    fn stored_or_controlled_preferences_are_validated() {
        assert_eq!(
            normalize_appearance(Some("unknown"), Some(f64::NAN)),
            AppearanceSettings {
                palette: PaletteName::Paper,
                contrast: 60.0,
            }
        );
        assert_eq!(normalize_appearance(None, Some(-100.0)).contrast, 0.0);
        assert_eq!(normalize_appearance(None, Some(1000.0)).contrast, 100.0);
        assert_eq!(
            normalize_appearance(None, None),
            AppearanceSettings {
                palette: PaletteName::Paper,
                contrast: 60.0,
            }
        );
    }
}
