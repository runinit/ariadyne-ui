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

fn baseline_cojeev_semantics(orig_accents: [Rgb; 4]) -> SemanticSeeds {
    SemanticSeeds {
        positive: orig_accents[1],
        negative: Rgb::new(0xd7, 0x47, 0x3c),
        negative_fill: Rgb::new(0xb9, 0x2d, 0x28),
        negative_ink_seed: Rgb::new(0xdb, 0x51, 0x46),
        alert_surface: Rgb::new(0xe8, 0x8b, 0x7a),
        warning: orig_accents[3],
        info: orig_accents[2],
        neutral: None,
    }
}

fn chart_palette(
    seq_paper: Rgb,
    seq_blue: Rgb,
    div_neg: Rgb,
    div_mid: Rgb,
    div_pos: Rgb,
    categorical: [Rgb; 5],
    positive: Option<Rgb>,
) -> ChartPaletteSpec {
    ChartPaletteSpec {
        categorical: categorical.map(Some),
        // Pin the baseline sequential and diverging ramps so overriding categorical
        // series, positive marks, or dark card elevation never drifts unrelated chart scales.
        sequential: Some([
            seq_paper.mix(seq_blue, 0.18),
            seq_paper.mix(seq_blue, 0.36),
            seq_paper.mix(seq_blue, 0.56),
            seq_paper.mix(seq_blue, 0.78),
            seq_blue,
        ]),
        diverging: Some([div_neg, div_mid, div_pos]),
        positive,
        negative: None,
        neutral: None,
    }
}

/// Built-in default **Paper** theme matching `crates/ariadyne-ui/styles/tokens.css`.
pub fn paper_theme() -> ThemeSpec {
    let mut theme = cojeev_theme(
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
    );
    theme.light.charts = Some(chart_palette(
        theme.light.surfaces.paper,
        theme.light.accents.blue,
        Rgb::new(0xd7, 0x47, 0x3c),
        theme.light.surfaces.inset,
        Rgb::new(0x85, 0x95, 0x5f),
        [
            Rgb::new(0xb7, 0x6e, 0x97),
            Rgb::new(0x3d, 0x91, 0xdd),
            Rgb::new(0x74, 0x96, 0x4f),
            Rgb::new(0x8d, 0x68, 0x04),
            Rgb::new(0x77, 0x5e, 0xba),
        ],
        Some(Rgb::new(0x01, 0x67, 0x66)),
    ));
    theme.dark.charts = Some(chart_palette(
        theme.dark.surfaces.paper,
        theme.dark.accents.blue,
        Rgb::new(0xd7, 0x47, 0x3c),
        theme.dark.surfaces.inset,
        Rgb::new(0xa8, 0xbc, 0x75),
        [
            Rgb::new(0xf7, 0x91, 0xca),
            Rgb::new(0x87, 0xc3, 0xff),
            Rgb::new(0xa7, 0xcc, 0x83),
            Rgb::new(0xbb, 0x95, 0x49),
            Rgb::new(0xa4, 0x8c, 0xec),
        ],
        None,
    ));
    theme
}

/// Built-in **Tide** theme (clear blue, sea glass).
pub fn tide_theme() -> ThemeSpec {
    let orig_accents = [
        Rgb::new(0xda, 0xa8, 0xd5),
        Rgb::new(0x8b, 0xc3, 0xb2),
        Rgb::new(0x82, 0xbc, 0xeb),
        Rgb::new(0xef, 0xcd, 0x79),
    ];
    let mut theme = cojeev_theme(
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
            Rgb::new(0x73, 0xc0, 0xfa),
            Rgb::new(0x8a, 0xd3, 0xbf),
            Rgb::new(0xd2, 0xac, 0xd1),
            Rgb::new(0xf7, 0xcf, 0x6e),
        ],
    );
    let semantics = baseline_cojeev_semantics(orig_accents);
    theme.light.semantics = Some(semantics);
    theme.dark.semantics = Some(semantics);
    theme.light.charts = Some(chart_palette(
        theme.light.surfaces.paper,
        orig_accents[2],
        Rgb::new(0xd7, 0x47, 0x3c),
        theme.light.surfaces.inset,
        Rgb::new(0x6b, 0x97, 0x8a),
        [
            Rgb::new(0x92, 0x50, 0xa0),
            Rgb::new(0x0a, 0x88, 0xcc),
            Rgb::new(0x0e, 0x82, 0x64),
            Rgb::new(0xa8, 0x84, 0x04),
            Rgb::new(0xbc, 0x51, 0x46),
        ],
        Some(Rgb::new(0x6a, 0x95, 0x89)),
    ));
    theme.dark.charts = Some(chart_palette(
        theme.dark.surfaces.paper,
        orig_accents[2],
        Rgb::new(0xd7, 0x47, 0x3c),
        theme.dark.surfaces.inset,
        orig_accents[1],
        [
            Rgb::new(0xb8, 0x86, 0xc4),
            Rgb::new(0x48, 0xb1, 0xf8),
            Rgb::new(0x76, 0xd7, 0xb5),
            Rgb::new(0xe2, 0xb8, 0x42),
            Rgb::new(0xf3, 0x82, 0x75),
        ],
        None,
    ));
    theme
}

/// Built-in **Grove** theme (leaf greens, quiet light).
pub fn grove_theme() -> ThemeSpec {
    let orig_accents = [
        Rgb::new(0xe4, 0xa8, 0xb2),
        Rgb::new(0xb1, 0xca, 0x78),
        Rgb::new(0xa5, 0xc7, 0xd9),
        Rgb::new(0xe7, 0xce, 0x85),
    ];
    let mut theme = cojeev_theme(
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
            Rgb::new(0x7e, 0xc4, 0x9c),
            Rgb::new(0xe8, 0xa4, 0xa9),
            Rgb::new(0x99, 0xc7, 0xe0),
            Rgb::new(0xea, 0xcd, 0x76),
        ],
    );
    let semantics = baseline_cojeev_semantics(orig_accents);
    theme.light.semantics = Some(semantics);
    theme.dark.semantics = Some(semantics);
    theme.light.charts = Some(chart_palette(
        theme.light.surfaces.paper,
        orig_accents[2],
        Rgb::new(0xd7, 0x47, 0x3c),
        theme.light.surfaces.inset,
        Rgb::new(0x83, 0x95, 0x5b),
        [
            Rgb::new(0xb0, 0x45, 0x59),
            Rgb::new(0x01, 0x76, 0x9a),
            Rgb::new(0x57, 0x9d, 0x47),
            Rgb::new(0x92, 0x6f, 0x05),
            Rgb::new(0x84, 0x69, 0xc7),
        ],
        Some(Rgb::new(0x05, 0x68, 0x5d)),
    ));
    theme.dark.charts = Some(chart_palette(
        theme.dark.surfaces.paper,
        orig_accents[2],
        Rgb::new(0xd7, 0x47, 0x3c),
        theme.dark.surfaces.inset,
        orig_accents[1],
        [
            Rgb::new(0xe4, 0x73, 0x84),
            Rgb::new(0x60, 0xd0, 0xfe),
            Rgb::new(0x99, 0xcf, 0x8e),
            Rgb::new(0xd8, 0xaa, 0x32),
            Rgb::new(0xa8, 0x8e, 0xef),
        ],
        None,
    ));
    theme
}

/// Built-in **Clay** theme (terracotta, golden warmth).
pub fn clay_theme() -> ThemeSpec {
    let orig_accents = [
        Rgb::new(0xed, 0xa9, 0x92),
        Rgb::new(0xb7, 0xc2, 0x81),
        Rgb::new(0xa4, 0xbc, 0xcf),
        Rgb::new(0xf1, 0xcb, 0x7a),
    ];
    let mut theme = cojeev_theme(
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
            Rgb::new(0xf1, 0x99, 0x77),
            Rgb::new(0x75, 0xc2, 0xc5),
            Rgb::new(0xa4, 0xbf, 0xdc),
            Rgb::new(0xf3, 0xc2, 0x70),
        ],
    );
    let semantics = baseline_cojeev_semantics(orig_accents);
    theme.light.semantics = Some(semantics);
    theme.dark.semantics = Some(semantics);
    theme.light.charts = Some(chart_palette(
        theme.light.surfaces.paper,
        orig_accents[2],
        Rgb::new(0xd7, 0x47, 0x3c),
        theme.light.surfaces.inset,
        Rgb::new(0x8a, 0x92, 0x63),
        [
            Rgb::new(0xb3, 0x50, 0x25),
            Rgb::new(0x49, 0x7d, 0xb7),
            Rgb::new(0x3f, 0x7c, 0x45),
            Rgb::new(0xa3, 0x81, 0x31),
            Rgb::new(0x10, 0x9d, 0x97),
        ],
        Some(Rgb::new(0x01, 0x66, 0x70)),
    ));
    theme.dark.charts = Some(chart_palette(
        theme.dark.surfaces.paper,
        orig_accents[2],
        Rgb::new(0xd7, 0x47, 0x3c),
        theme.dark.surfaces.inset,
        orig_accents[1],
        [
            Rgb::new(0xf0, 0x87, 0x5e),
            Rgb::new(0x6a, 0x9f, 0xdb),
            Rgb::new(0x94, 0xd3, 0x98),
            Rgb::new(0xe7, 0xb6, 0x43),
            Rgb::new(0x52, 0xc6, 0xc0),
        ],
        None,
    ));
    theme
}

/// Built-in **Orchid** theme (lavender, soft violet).
pub fn orchid_theme() -> ThemeSpec {
    let orig_accents = [
        Rgb::new(0xd6, 0xad, 0xee),
        Rgb::new(0xb7, 0xc9, 0x93),
        Rgb::new(0xa6, 0xbc, 0xec),
        Rgb::new(0xf0, 0xd1, 0x8c),
    ];
    let mut theme = cojeev_theme(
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
            Rgb::new(0xc4, 0x9c, 0xee),
            Rgb::new(0xb8, 0xce, 0x95),
            Rgb::new(0x73, 0xcf, 0xe0),
            Rgb::new(0xf2, 0xd0, 0x81),
        ],
    );
    let semantics = baseline_cojeev_semantics(orig_accents);
    theme.light.semantics = Some(semantics);
    theme.dark.semantics = Some(semantics);
    theme.light.charts = Some(chart_palette(
        theme.light.surfaces.paper,
        orig_accents[2],
        Rgb::new(0xd7, 0x47, 0x3c),
        theme.light.surfaces.inset,
        Rgb::new(0x85, 0x92, 0x6d),
        [
            Rgb::new(0x81, 0x52, 0xaa),
            Rgb::new(0x01, 0x8f, 0xa9),
            Rgb::new(0x57, 0x78, 0x32),
            Rgb::new(0xa9, 0x87, 0x38),
            Rgb::new(0xad, 0x49, 0x79),
        ],
        Some(Rgb::new(0x85, 0x92, 0x6d)),
    ));
    theme.dark.charts = Some(chart_palette(
        theme.dark.surfaces.paper,
        orig_accents[2],
        Rgb::new(0xd7, 0x47, 0x3c),
        theme.dark.surfaces.inset,
        orig_accents[1],
        [
            Rgb::new(0xac, 0x8a, 0xce),
            Rgb::new(0x03, 0xd0, 0xf3),
            Rgb::new(0x9d, 0xcc, 0x68),
            Rgb::new(0xc3, 0x93, 0x08),
            Rgb::new(0xf3, 0xa1, 0xc4),
        ],
        None,
    ));
    theme
}

/// Built-in **Graphite** theme (cool neutrals, clean focus).
pub fn graphite_theme() -> ThemeSpec {
    let orig_accents = [
        Rgb::new(0xe9, 0xac, 0xc5),
        Rgb::new(0xb4, 0xc3, 0xa0),
        Rgb::new(0xab, 0xbe, 0xdc),
        Rgb::new(0xe7, 0xcf, 0x98),
    ];
    let mut theme = cojeev_theme(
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
            Rgb::new(0x89, 0xb0, 0xe7),
            Rgb::new(0xab, 0xc2, 0xa8),
            Rgb::new(0xdf, 0xb0, 0xc2),
            Rgb::new(0xe6, 0xcf, 0xa2),
        ],
    );
    let semantics = baseline_cojeev_semantics(orig_accents);
    theme.light.semantics = Some(semantics);
    theme.dark.semantics = Some(semantics);
    theme.light.charts = Some(chart_palette(
        theme.light.surfaces.paper,
        orig_accents[2],
        Rgb::new(0xd7, 0x47, 0x3c),
        theme.light.surfaces.inset,
        Rgb::new(0x86, 0x92, 0x79),
        [
            Rgb::new(0xab, 0x4a, 0x7e),
            Rgb::new(0x16, 0x6e, 0xb9),
            Rgb::new(0x5e, 0x9a, 0x61),
            Rgb::new(0x94, 0x71, 0x1f),
            Rgb::new(0x9a, 0x80, 0xc5),
        ],
        Some(Rgb::new(0x85, 0x90, 0x78)),
    ));
    theme.dark.charts = Some(chart_palette(
        theme.dark.surfaces.paper,
        orig_accents[2],
        Rgb::new(0xd7, 0x47, 0x3c),
        theme.dark.surfaces.inset,
        orig_accents[1],
        [
            Rgb::new(0xf5, 0x8d, 0xc2),
            Rgb::new(0x8f, 0xc6, 0xff),
            Rgb::new(0x77, 0xb3, 0x78),
            Rgb::new(0xc4, 0x92, 0x09),
            Rgb::new(0xaa, 0x85, 0xe4),
        ],
        None,
    ));
    theme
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
                Some(Rgb::new(0xac, 0x42, 0x59)),
                Some(Rgb::new(0x26, 0x76, 0xa5)),
                Some(Rgb::new(0x15, 0x9d, 0x98)),
                Some(Rgb::new(0xb5, 0x7d, 0x00)),
                Some(Rgb::new(0x9a, 0x7a, 0xd9)),
            ],
            sequential: Some([
                src.surface.mix(src.pine, 0.18),
                src.surface.mix(src.pine, 0.36),
                src.surface.mix(src.pine, 0.56),
                src.surface.mix(src.pine, 0.78),
                src.pine,
            ]),
            diverging: Some([src.love, src.overlay, src.pine]),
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
            // Lift dark card slightly above canvas (OKLab ΔL 0.028 -> 0.049) while keeping source constants pinned.
            paper: Rgb::new(0x24, 0x22, 0x34),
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
                Some(Rgb::new(0xd7, 0x82, 0x8f)),
                Some(Rgb::new(0x58, 0xa4, 0xd5)),
                Some(Rgb::new(0x55, 0xca, 0xc4)),
                Some(Rgb::new(0xda, 0xab, 0x64)),
                Some(Rgb::new(0xc9, 0xb2, 0xff)),
            ],
            sequential: Some([
                src.surface.mix(src.foam, 0.18),
                src.surface.mix(src.foam, 0.36),
                src.surface.mix(src.foam, 0.56),
                src.surface.mix(src.foam, 0.78),
                src.foam,
            ]),
            diverging: Some([src.love, src.overlay, src.foam]),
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
            // Lift dark card slightly above canvas (OKLab ΔL 0.028 -> 0.051) while keeping source constants pinned.
            paper: Rgb::new(0x30, 0x2d, 0x45),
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
                Some(Rgb::new(0xd7, 0x82, 0x8f)),
                Some(Rgb::new(0x58, 0xa4, 0xd5)),
                Some(Rgb::new(0x55, 0xca, 0xc4)),
                Some(Rgb::new(0xda, 0xab, 0x64)),
                Some(Rgb::new(0xc9, 0xb2, 0xff)),
            ],
            sequential: Some([
                src.surface.mix(src.foam, 0.18),
                src.surface.mix(src.foam, 0.36),
                src.surface.mix(src.foam, 0.56),
                src.surface.mix(src.foam, 0.78),
                src.foam,
            ]),
            diverging: Some([src.love, src.overlay, src.foam]),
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

/// Returns a cached static slice of all built-in themes in display order.
#[doc(hidden)]
#[allow(missing_docs)]
pub fn builtin_themes_slice() -> &'static [ThemeSpec] {
    static BUILTINS: std::sync::OnceLock<Vec<ThemeSpec>> = std::sync::OnceLock::new();
    BUILTINS.get_or_init(|| {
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
    })
}

/// Returns all built-in themes in display order (6 Cojeev palettes + Rosé Pine + Rosé Pine Moon).
pub fn builtin_themes() -> Vec<ThemeSpec> {
    builtin_themes_slice().to_vec()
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
