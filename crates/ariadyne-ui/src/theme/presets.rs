//! Built-in Cojeev palettes and the pinned Rosé Pine theme family.

use super::{
    color::Rgb,
    spec::{
        ChartPaletteSpec, RoleOverrides, SemanticSeeds, StructureColors, ThemeAccents, ThemeSpec,
        ThemeSurfaces, ThemeVariant,
    },
};
use crate::motion::theme_transition::ThemeMode;

/// Attribution notice for the Rosé Pine colour palette (MIT License).
pub const ROSE_PINE_ATTRIBUTION: &str =
    "Rosé Pine colour palette (MIT License) — https://rosepinetheme.com/palette";

/// Official source colours for one Rosé Pine flavour (Dawn, Main, or Moon).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RosePineSource {
    /// Primary background (`base`).
    pub base: Rgb,
    /// Card and panel surface (`surface`).
    pub surface: Rgb,
    /// Elevated overlay surface (`overlay`).
    pub overlay: Rgb,
    /// Muted foreground (`muted`).
    pub muted: Rgb,
    /// Subtle foreground (`subtle`).
    pub subtle: Rgb,
    /// Primary foreground (`text`).
    pub text: Rgb,
    /// Reddish love accent (`love`).
    pub love: Rgb,
    /// Warm gold accent (`gold`).
    pub gold: Rgb,
    /// Soft rose accent (`rose`).
    pub rose: Rgb,
    /// Deep pine accent (`pine`).
    pub pine: Rgb,
    /// Cool foam accent (`foam`).
    pub foam: Rgb,
    /// Soft iris accent (`iris`).
    pub iris: Rgb,
}

/// Pinned Rosé Pine Dawn (light) source colours from `rosepinetheme.com/palette`.
pub const ROSE_PINE_DAWN_SOURCE: RosePineSource = RosePineSource {
    base: Rgb::new(0xfa, 0xf4, 0xed),
    surface: Rgb::new(0xff, 0xfa, 0xf3),
    overlay: Rgb::new(0xf2, 0xe9, 0xe1),
    muted: Rgb::new(0x98, 0x93, 0xa5),
    subtle: Rgb::new(0x79, 0x75, 0x93),
    text: Rgb::new(0x57, 0x52, 0x79),
    love: Rgb::new(0xb4, 0x63, 0x7a),
    gold: Rgb::new(0xea, 0x9d, 0x34),
    rose: Rgb::new(0xd7, 0x82, 0x7e),
    pine: Rgb::new(0x28, 0x69, 0x83),
    foam: Rgb::new(0x56, 0x94, 0x9f),
    iris: Rgb::new(0x90, 0x7a, 0xa9),
};

/// Pinned Rosé Pine Main (dark) source colours from `rosepinetheme.com/palette`.
pub const ROSE_PINE_MAIN_SOURCE: RosePineSource = RosePineSource {
    base: Rgb::new(0x19, 0x17, 0x24),
    surface: Rgb::new(0x1f, 0x1d, 0x2e),
    overlay: Rgb::new(0x26, 0x23, 0x3a),
    muted: Rgb::new(0x6e, 0x6a, 0x86),
    subtle: Rgb::new(0x90, 0x8c, 0xaa),
    text: Rgb::new(0xe0, 0xde, 0xf4),
    love: Rgb::new(0xeb, 0x6f, 0x92),
    gold: Rgb::new(0xf6, 0xc1, 0x77),
    rose: Rgb::new(0xeb, 0xbc, 0xba),
    pine: Rgb::new(0x31, 0x74, 0x8f),
    foam: Rgb::new(0x9c, 0xcf, 0xd8),
    iris: Rgb::new(0xc4, 0xa7, 0xe7),
};

/// Pinned Rosé Pine Moon (dark) source colours from `rosepinetheme.com/palette`.
pub const ROSE_PINE_MOON_SOURCE: RosePineSource = RosePineSource {
    base: Rgb::new(0x23, 0x21, 0x36),
    surface: Rgb::new(0x2a, 0x27, 0x3f),
    overlay: Rgb::new(0x39, 0x35, 0x52),
    muted: Rgb::new(0x6e, 0x6a, 0x86),
    subtle: Rgb::new(0x90, 0x8c, 0xaa),
    text: Rgb::new(0xe0, 0xde, 0xf4),
    love: Rgb::new(0xeb, 0x6f, 0x92),
    gold: Rgb::new(0xf6, 0xc1, 0x77),
    rose: Rgb::new(0xea, 0x9a, 0x97),
    pine: Rgb::new(0x3e, 0x8f, 0xb0),
    foam: Rgb::new(0x9c, 0xcf, 0xd8),
    iris: Rgb::new(0xc4, 0xa7, 0xe7),
};

const COJEEV_LIGHT_SEED: Rgb = Rgb::new(0x72, 0x77, 0x81);
const COJEEV_DARK_SEED: Rgb = Rgb::new(0x7e, 0x85, 0x8e);

#[allow(clippy::too_many_arguments)]
fn cojeev_theme(
    id: &str,
    name: &str,
    description: &str,
    light: [Rgb; 3],
    dark: [Rgb; 3],
    accents: [Rgb; 4],
) -> ThemeSpec {
    let accent_set = ThemeAccents {
        pink: accents[0],
        olive: accents[1],
        blue: accents[2],
        yellow: accents[3],
    };
    ThemeSpec {
        id: id.to_string(),
        name: name.to_string(),
        description: description.to_string(),
        attribution: Some("Cojeev UI colour palette (MIT License)".to_string()),
        light: ThemeVariant {
            id: format!("{id}-light"),
            name: format!("{name} Light"),
            mode: ThemeMode::Light,
            surfaces: ThemeSurfaces {
                canvas: light[0],
                paper: light[1],
                inset: light[2],
            },
            foreground_seed: COJEEV_LIGHT_SEED,
            ink_pole: None,
            accents: accent_set,
            semantics: None,
            charts: None,
            structure: None,
            scrim: None,
            overrides: RoleOverrides::default(),
        },
        dark: ThemeVariant {
            id: format!("{id}-dark"),
            name: format!("{name} Dark"),
            mode: ThemeMode::Dark,
            surfaces: ThemeSurfaces {
                canvas: dark[0],
                paper: dark[1],
                inset: dark[2],
            },
            foreground_seed: COJEEV_DARK_SEED,
            ink_pole: None,
            accents: accent_set,
            semantics: None,
            charts: None,
            structure: None,
            scrim: None,
            overrides: RoleOverrides::default(),
        },
        extra_variants: Vec::new(),
    }
}

/// Built-in default **Paper** theme matching `crates/ariadyne-ui/styles/tokens.css`.
pub fn paper_theme() -> ThemeSpec {
    cojeev_theme(
        "paper",
        "Paper",
        "Warm paper, crisp ink",
        [
            Rgb::new(0xf8, 0xf6, 0xf1),
            Rgb::new(0xff, 0xff, 0xff),
            Rgb::new(0xee, 0xe9, 0xe1),
        ],
        [
            Rgb::new(0x15, 0x17, 0x1a),
            Rgb::new(0x20, 0x24, 0x2a),
            Rgb::new(0x29, 0x2f, 0x37),
        ],
        [
            Rgb::new(0xf0, 0xa4, 0xcc),
            Rgb::new(0xa8, 0xbc, 0x75),
            Rgb::new(0x95, 0xba, 0xe8),
            Rgb::new(0xf1, 0xd3, 0x69),
        ],
    )
}

/// Built-in **Tide** theme (clear blue, sea glass).
pub fn tide_theme() -> ThemeSpec {
    cojeev_theme(
        "tide",
        "Tide",
        "Clear blue, sea glass",
        [
            Rgb::new(0xf1, 0xf6, 0xf9),
            Rgb::new(0xff, 0xff, 0xff),
            Rgb::new(0xdf, 0xe9, 0xf0),
        ],
        [
            Rgb::new(0x10, 0x1b, 0x24),
            Rgb::new(0x19, 0x2a, 0x37),
            Rgb::new(0x23, 0x39, 0x47),
        ],
        [
            Rgb::new(0xda, 0xa8, 0xd5),
            Rgb::new(0x8b, 0xc3, 0xb2),
            Rgb::new(0x82, 0xbc, 0xeb),
            Rgb::new(0xef, 0xcd, 0x79),
        ],
    )
}

/// Built-in **Grove** theme (leaf greens, quiet light).
pub fn grove_theme() -> ThemeSpec {
    cojeev_theme(
        "grove",
        "Grove",
        "Leaf greens, quiet light",
        [
            Rgb::new(0xf4, 0xf6, 0xed),
            Rgb::new(0xfc, 0xfe, 0xf8),
            Rgb::new(0xe4, 0xea, 0xda),
        ],
        [
            Rgb::new(0x14, 0x1c, 0x15),
            Rgb::new(0x21, 0x30, 0x26),
            Rgb::new(0x2d, 0x3d, 0x30),
        ],
        [
            Rgb::new(0xe4, 0xa8, 0xb2),
            Rgb::new(0xb1, 0xca, 0x78),
            Rgb::new(0xa5, 0xc7, 0xd9),
            Rgb::new(0xe7, 0xce, 0x85),
        ],
    )
}

/// Built-in **Clay** theme (terracotta, golden warmth).
pub fn clay_theme() -> ThemeSpec {
    cojeev_theme(
        "clay",
        "Clay",
        "Terracotta, golden warmth",
        [
            Rgb::new(0xfb, 0xf3, 0xeb),
            Rgb::new(0xff, 0xfc, 0xf7),
            Rgb::new(0xef, 0xdf, 0xd2),
        ],
        [
            Rgb::new(0x21, 0x18, 0x14),
            Rgb::new(0x30, 0x23, 0x1f),
            Rgb::new(0x3f, 0x30, 0x28),
        ],
        [
            Rgb::new(0xed, 0xa9, 0x92),
            Rgb::new(0xb7, 0xc2, 0x81),
            Rgb::new(0xa4, 0xbc, 0xcf),
            Rgb::new(0xf1, 0xcb, 0x7a),
        ],
    )
}

/// Built-in **Orchid** theme (lavender, soft violet).
pub fn orchid_theme() -> ThemeSpec {
    cojeev_theme(
        "orchid",
        "Orchid",
        "Lavender, soft violet",
        [
            Rgb::new(0xf7, 0xf3, 0xfa),
            Rgb::new(0xff, 0xfc, 0xff),
            Rgb::new(0xe9, 0xe0, 0xf0),
        ],
        [
            Rgb::new(0x1b, 0x15, 0x21),
            Rgb::new(0x2a, 0x21, 0x33),
            Rgb::new(0x38, 0x2c, 0x43),
        ],
        [
            Rgb::new(0xd6, 0xad, 0xee),
            Rgb::new(0xb7, 0xc9, 0x93),
            Rgb::new(0xa6, 0xbc, 0xec),
            Rgb::new(0xf0, 0xd1, 0x8c),
        ],
    )
}

/// Built-in **Graphite** theme (cool neutrals, clean focus).
pub fn graphite_theme() -> ThemeSpec {
    cojeev_theme(
        "graphite",
        "Graphite",
        "Cool neutrals, clean focus",
        [
            Rgb::new(0xf4, 0xf5, 0xf6),
            Rgb::new(0xff, 0xff, 0xff),
            Rgb::new(0xe5, 0xe8, 0xeb),
        ],
        [
            Rgb::new(0x11, 0x14, 0x18),
            Rgb::new(0x20, 0x25, 0x2c),
            Rgb::new(0x2c, 0x33, 0x3d),
        ],
        [
            Rgb::new(0xe9, 0xac, 0xc5),
            Rgb::new(0xb4, 0xc3, 0xa0),
            Rgb::new(0xab, 0xbe, 0xdc),
            Rgb::new(0xe7, 0xcf, 0x98),
        ],
    )
}

fn rose_pine_structure() -> StructureColors {
    let main = ROSE_PINE_MAIN_SOURCE;
    StructureColors {
        surface: main.base,
        foreground: main.text,
        text: main.text,
        quiet: main.overlay,
        line: main.muted,
        muted: main.subtle,
        glide_bg: main.base,
        glide_fg: main.text,
    }
}

/// Rosé Pine **Dawn** light variant built from pinned source colours.
pub fn rose_pine_dawn_variant() -> ThemeVariant {
    let src = ROSE_PINE_DAWN_SOURCE;
    ThemeVariant {
        id: "rose-pine-dawn".to_string(),
        name: "Rosé Pine Dawn".to_string(),
        mode: ThemeMode::Light,
        surfaces: ThemeSurfaces {
            canvas: src.base,
            paper: src.surface,
            inset: src.overlay,
        },
        foreground_seed: src.subtle,
        ink_pole: Some(ROSE_PINE_MAIN_SOURCE.base),
        accents: ThemeAccents {
            pink: src.rose,
            olive: src.foam,
            blue: src.iris,
            yellow: src.gold,
        },
        semantics: Some(SemanticSeeds {
            positive: src.foam,
            negative: src.love,
            negative_fill: Rgb::new(0x9c, 0x41, 0x5b),
            negative_ink_seed: src.love,
            alert_surface: src.love,
            warning: src.gold,
            info: src.pine,
            neutral: None,
        }),
        charts: Some(ChartPaletteSpec {
            categorical: [
                Some(src.rose),
                Some(src.pine),
                Some(src.foam),
                Some(src.gold),
                Some(src.iris),
            ],
            sequential: None,
            diverging: None,
            positive: Some(src.pine),
            negative: Some(src.love),
            neutral: Some(src.subtle),
        }),
        structure: Some(rose_pine_structure()),
        scrim: None,
        overrides: RoleOverrides::default(),
    }
}

/// Rosé Pine **Main** dark variant built from pinned source colours.
pub fn rose_pine_main_variant() -> ThemeVariant {
    let src = ROSE_PINE_MAIN_SOURCE;
    ThemeVariant {
        id: "rose-pine-main".to_string(),
        name: "Rosé Pine".to_string(),
        mode: ThemeMode::Dark,
        surfaces: ThemeSurfaces {
            canvas: src.base,
            paper: src.surface,
            inset: src.overlay,
        },
        foreground_seed: src.subtle,
        ink_pole: None,
        accents: ThemeAccents {
            pink: src.rose,
            olive: src.foam,
            blue: src.iris,
            yellow: src.gold,
        },
        semantics: Some(SemanticSeeds {
            positive: src.foam,
            negative: src.love,
            negative_fill: Rgb::new(0xa5, 0x38, 0x5a),
            negative_ink_seed: src.love,
            alert_surface: src.love,
            warning: src.gold,
            info: src.iris,
            neutral: None,
        }),
        charts: Some(ChartPaletteSpec {
            categorical: [
                Some(src.rose),
                Some(src.foam),
                Some(src.iris),
                Some(src.gold),
                Some(src.love),
            ],
            sequential: None,
            diverging: None,
            positive: Some(src.foam),
            negative: Some(src.love),
            neutral: Some(src.subtle),
        }),
        structure: Some(rose_pine_structure()),
        scrim: None,
        overrides: RoleOverrides::default(),
    }
}

/// Rosé Pine **Moon** dark variant built from pinned source colours.
pub fn rose_pine_moon_variant() -> ThemeVariant {
    let src = ROSE_PINE_MOON_SOURCE;
    ThemeVariant {
        id: "rose-pine-moon".to_string(),
        name: "Rosé Pine Moon".to_string(),
        mode: ThemeMode::Dark,
        surfaces: ThemeSurfaces {
            canvas: src.base,
            paper: src.surface,
            inset: src.overlay,
        },
        foreground_seed: src.subtle,
        ink_pole: None,
        accents: ThemeAccents {
            pink: src.rose,
            olive: src.foam,
            blue: src.iris,
            yellow: src.gold,
        },
        semantics: Some(SemanticSeeds {
            positive: src.foam,
            negative: src.love,
            negative_fill: Rgb::new(0xa5, 0x38, 0x5a),
            negative_ink_seed: src.love,
            alert_surface: src.love,
            warning: src.gold,
            info: src.iris,
            neutral: None,
        }),
        charts: Some(ChartPaletteSpec {
            categorical: [
                Some(src.rose),
                Some(src.foam),
                Some(src.iris),
                Some(src.gold),
                Some(src.love),
            ],
            sequential: None,
            diverging: None,
            positive: Some(src.foam),
            negative: Some(src.love),
            neutral: Some(src.subtle),
        }),
        structure: Some(rose_pine_structure()),
        scrim: None,
        overrides: RoleOverrides::default(),
    }
}

/// Built-in **Rosé Pine** theme pairing Dawn (light) with Main (dark), plus Moon as an extra variant.
pub fn rose_pine_theme() -> ThemeSpec {
    ThemeSpec {
        id: "rose-pine".to_string(),
        name: "Rosé Pine".to_string(),
        description: "All natural pine, faux fur and a bit of soho vibes".to_string(),
        attribution: Some(ROSE_PINE_ATTRIBUTION.to_string()),
        light: rose_pine_dawn_variant(),
        dark: rose_pine_main_variant(),
        extra_variants: vec![rose_pine_moon_variant()],
    }
}

/// Built-in **Rosé Pine Moon** theme pairing Dawn (light) with Moon (dark), plus Main as an extra variant.
pub fn rose_pine_moon_theme() -> ThemeSpec {
    ThemeSpec {
        id: "rose-pine-moon".to_string(),
        name: "Rosé Pine Moon".to_string(),
        description: "Soft dusk surfaces with muted pine and rose".to_string(),
        attribution: Some(ROSE_PINE_ATTRIBUTION.to_string()),
        light: rose_pine_dawn_variant(),
        dark: rose_pine_moon_variant(),
        extra_variants: vec![rose_pine_main_variant()],
    }
}

/// Returns all built-in themes in display order (6 Cojeev palettes + Rosé Pine + Rosé Pine Moon).
pub fn builtin_themes() -> Vec<ThemeSpec> {
    vec![
        paper_theme(),
        tide_theme(),
        grove_theme(),
        clay_theme(),
        orchid_theme(),
        graphite_theme(),
        rose_pine_theme(),
        rose_pine_moon_theme(),
    ]
}

/// Finds a theme in `themes` by its exact theme id.
pub fn find_theme<'a>(themes: &'a [ThemeSpec], id: &str) -> Option<&'a ThemeSpec> {
    themes.iter().find(|theme| theme.id == id)
}

/// Finds the first `(ThemeSpec, ThemeVariant)` matching `variant_id`.
pub fn find_variant_in<'a>(
    themes: &'a [ThemeSpec],
    variant_id: &str,
) -> Option<(&'a ThemeSpec, &'a ThemeVariant)> {
    for theme in themes {
        if let Some(variant) = theme.find_variant(variant_id) {
            return Some((theme, variant));
        }
    }
    None
}
