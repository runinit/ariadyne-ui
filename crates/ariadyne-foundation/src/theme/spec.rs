//! Data-driven theme definitions and semantic chart role identifiers.

use super::{
    color::{Rgb, Rgba},
    resolve::ThemeError,
};
use crate::motion::theme_transition::ThemeMode;
use std::fmt;

/// Validated ASCII theme or variant identifier (`[a-z0-9-_]+`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ThemeId(String);

impl ThemeId {
    /// Validates a non-empty lowercase ASCII identifier containing only `a..=z`, `0..=9`, `-`, or `_`.
    pub fn new(raw: &str) -> Result<Self, ThemeError> {
        if !is_valid_id(raw) {
            return Err(ThemeError::InvalidId(raw.to_string()));
        }
        Ok(Self(raw.to_string()))
    }

    /// Returns the validated identifier string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for ThemeId {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl From<ThemeId> for String {
    fn from(id: ThemeId) -> Self {
        id.0
    }
}

impl fmt::Display for ThemeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[doc(hidden)]
#[allow(missing_docs)]
pub fn is_valid_id(raw: &str) -> bool {
    !raw.is_empty()
        && raw
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

/// Core three-tier surface ramp for a [`ThemeVariant`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeSurfaces {
    /// Primary page backdrop (`--v-canvas`).
    pub canvas: Rgb,
    /// Elevated card, panel, and popover surface (`--v-paper`).
    pub paper: Rgb,
    /// Sunken inset and control track surface (`--v-beige`).
    pub inset: Rgb,
}

impl ThemeSurfaces {
    /// Constructs a surface ramp from canvas, elevated paper, and inset colours.
    #[must_use]
    pub const fn new(canvas: Rgb, paper: Rgb, inset: Rgb) -> Self {
        Self {
            canvas,
            paper,
            inset,
        }
    }
}

/// Four coordinated accent hue seeds for a [`ThemeVariant`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeAccents {
    /// Primary accent fill (`--v-pink`).
    pub pink: Rgb,
    /// Secondary green/botanical accent fill (`--v-olive`).
    pub olive: Rgb,
    /// Secondary cool/blue accent fill (`--v-blue`).
    pub blue: Rgb,
    /// Warm highlight accent fill (`--v-yellow`).
    pub yellow: Rgb,
}

impl ThemeAccents {
    /// Constructs a four-accent hue set (`pink`, `olive`, `blue`, `yellow`).
    #[must_use]
    pub const fn new(pink: Rgb, olive: Rgb, blue: Rgb, yellow: Rgb) -> Self {
        Self {
            pink,
            olive,
            blue,
            yellow,
        }
    }

    /// Returns `[pink, olive, blue, yellow]`.
    #[must_use]
    pub const fn as_array(self) -> [Rgb; 4] {
        [self.pink, self.olive, self.blue, self.yellow]
    }
}

/// Semantic status and alert seed colours overriding Cojeev's shared defaults.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SemanticSeeds {
    /// Positive / ok seed hue.
    pub positive: Rgb,
    /// Negative / danger accent and border hue (`--v-danger`).
    pub negative: Rgb,
    /// Filled destructive button surface (`--v-danger-fill`).
    pub negative_fill: Rgb,
    /// Text seed for `--v-danger-ink`.
    pub negative_ink_seed: Rgb,
    /// Tint seed for `--surface-alert`.
    pub alert_surface: Rgb,
    /// Warning status seed hue.
    pub warning: Rgb,
    /// Informational status seed hue.
    pub info: Rgb,
    /// Optional neutral/pending seed; defaults to resolved secondary text.
    pub neutral: Option<Rgb>,
}

/// Dedicated chart palette seeds independent from decorative UI accents.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChartPaletteSpec {
    /// Optional explicit categorical series seeds for `--chart-1..--chart-5`.
    pub categorical: [Option<Rgb>; 5],
    /// Optional explicit 5-step sequential ramp (`--chart-seq-1..--chart-seq-5`).
    pub sequential: Option<[Rgb; 5]>,
    /// Optional explicit 3-step diverging ramp (`[negative, midpoint, positive]`).
    pub diverging: Option<[Rgb; 3]>,
    /// Optional explicit positive semantic chart series seed (`--chart-positive`).
    pub positive: Option<Rgb>,
    /// Optional explicit negative semantic chart series seed (`--chart-negative`).
    pub negative: Option<Rgb>,
    /// Optional explicit neutral semantic chart series seed (`--chart-neutral`).
    pub neutral: Option<Rgb>,
}

/// Structural dark-chrome colours shared by navigation rails and travelling flow pills.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructureColors {
    /// Navigation rail / structural container background (`--v-structure`).
    pub surface: Rgb,
    /// Primary foreground on structural chrome (`--on-structure`).
    pub foreground: Rgb,
    /// Secondary body copy on structural chrome (`--structure-text`).
    pub text: Rgb,
    /// Subtle nested fill on structural chrome (`--structure-quiet`).
    pub quiet: Rgb,
    /// Structural divider line (`--structure-line`).
    pub line: Rgb,
    /// Muted sidebar caption ink (`--sidebar-muted`).
    pub muted: Rgb,
    /// Travelling selection pill fill (`--glide-bg`).
    pub glide_bg: Rgb,
    /// Travelling selection pill label (`--glide-fg`).
    pub glide_fg: Rgb,
}

impl Default for StructureColors {
    fn default() -> Self {
        Self {
            surface: Rgb::new(0x14, 0x17, 0x1b),
            foreground: Rgb::new(0xf9, 0xfa, 0xfc),
            text: Rgb::new(0xe2, 0xe6, 0xed),
            quiet: Rgb::new(0x24, 0x29, 0x31),
            line: Rgb::new(0x56, 0x5d, 0x68),
            muted: Rgb::new(0xb4, 0xbd, 0xca),
            glide_bg: Rgb::new(0x14, 0x17, 0x1b),
            glide_fg: Rgb::new(0xf9, 0xfa, 0xfc),
        }
    }
}

/// Optional explicit role overrides validated strictly against WCAG 2.2 minimums.
///
/// Any override that fails its required contrast ratio (including composited opacity checks such
/// as 78% hint text over accent fills) returns `Err(ThemeError::UnsafeOverride { .. })`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RoleOverrides {
    /// Explicit primary text colour (`--v-text`, `--v-ink`), requires `>= 4.5:1`.
    pub text: Option<Rgb>,
    /// Explicit secondary text colour (`--v-text-2`, `--v-ink-soft`), requires `>= 4.5:1`.
    pub text_secondary: Option<Rgb>,
    /// Explicit muted text colour (`--v-text-3`), requires `>= 4.5:1`.
    pub text_muted: Option<Rgb>,
    /// Explicit interactive control edge (`--v-edge`), requires `>= 3.0:1`.
    pub edge: Option<Rgb>,
    /// Explicit decorative hairline border (`--v-border`).
    pub border: Option<Rgb>,
    /// Explicit focus ring colour (`--v-brand` / `--ring`), requires `>= 3.0:1`.
    pub focus_ring: Option<Rgb>,
    /// Explicit foreground on accent fills (`--v-on-accent`), requires `>= 4.5:1` solid and at 78%.
    pub on_accent: Option<Rgb>,
    /// Explicit accent text colour (`--v-accent-ink`), requires `>= 4.5:1`.
    pub accent_ink: Option<Rgb>,
    /// Explicit olive text colour (`--v-olive-ink`), requires `>= 4.5:1`.
    pub olive_ink: Option<Rgb>,
    /// Explicit danger text colour (`--v-danger-ink`), requires `>= 4.5:1`.
    pub danger_ink: Option<Rgb>,
    /// Explicit selection surface background (`--sel-bg`).
    pub selection_bg: Option<Rgb>,
    /// Explicit selection foreground ink (`--sel-ink`), requires `>= 4.5:1` on selection surface.
    pub selection_ink: Option<Rgb>,
    /// Explicit selection boundary edge (`--sel-edge`), requires `>= 3.0:1`.
    pub selection_edge: Option<Rgb>,
    /// Explicit primary action face colour (checked against `action_foreground`).
    pub action_face: Option<Rgb>,
    /// Explicit primary action foreground colour (checked against `action_face`, requires `>= 4.5:1`).
    pub action_foreground: Option<Rgb>,
}

/// Complete colour input specification for a single light or dark theme variant.
#[derive(Clone, Debug, PartialEq)]
pub struct ThemeVariant {
    /// Stable variant identifier (e.g. `"paper-light"`, `"rose-pine-moon"`).
    pub id: String,
    /// Human-readable variant display name.
    pub name: String,
    /// Base luminance mode (`Light` or `Dark`).
    pub mode: ThemeMode,
    /// Surface ramp (`canvas`, `paper`, `inset`).
    pub surfaces: ThemeSurfaces,
    /// Starting ink seed before contrast bisection.
    pub foreground_seed: Rgb,
    /// Optional high-contrast ink pole (defaults to `#FFFFFF` dark, `#080A0D` light).
    pub ink_pole: Option<Rgb>,
    /// Four accent hues (`pink`, `olive`, `blue`, `yellow`).
    pub accents: ThemeAccents,
    /// Optional custom semantic seeds (defaults to Cojeev semantic seeds).
    pub semantics: Option<SemanticSeeds>,
    /// Optional dedicated chart palette seeds.
    pub charts: Option<ChartPaletteSpec>,
    /// Optional structural navigation chrome overrides.
    pub structure: Option<StructureColors>,
    /// Optional modal backdrop scrim (`--v-scrim`).
    pub scrim: Option<Rgba>,
    /// Optional explicit role overrides validated against WCAG 2.2 minimums.
    pub overrides: RoleOverrides,
}

/// Data-driven theme family pairing light and dark [`ThemeVariant`]s plus optional extras.
#[derive(Clone, Debug, PartialEq)]
pub struct ThemeSpec {
    /// Stable theme identifier (e.g. `"paper"`, `"rose-pine"`).
    pub id: String,
    /// Human-readable theme name.
    pub name: String,
    /// Short description shown in appearance pickers.
    pub description: String,
    /// Optional upstream colour palette attribution or license note.
    pub attribution: Option<String>,
    /// Default light-mode variant.
    pub light: ThemeVariant,
    /// Default dark-mode variant.
    pub dark: ThemeVariant,
    /// Additional named variants belonging to this theme family (e.g. Rosé Pine Moon).
    pub extra_variants: Vec<ThemeVariant>,
}

impl ThemeVariant {
    /// Constructs a [`ThemeVariant`] using default semantic, chart, structure, scrim, and override settings.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        mode: ThemeMode,
        surfaces: ThemeSurfaces,
        foreground_seed: Rgb,
        accents: ThemeAccents,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            mode,
            surfaces,
            foreground_seed,
            ink_pole: None,
            accents,
            semantics: None,
            charts: None,
            structure: None,
            scrim: None,
            overrides: RoleOverrides::default(),
        }
    }

    /// Sets the high-contrast ink pole used during contrast bisection.
    #[must_use]
    pub const fn with_ink_pole(mut self, ink_pole: Rgb) -> Self {
        self.ink_pole = Some(ink_pole);
        self
    }

    /// Sets custom semantic status and alert seeds.
    #[must_use]
    pub const fn with_semantics(mut self, semantics: SemanticSeeds) -> Self {
        self.semantics = Some(semantics);
        self
    }

    /// Sets dedicated chart palette seeds.
    #[must_use]
    pub const fn with_charts(mut self, charts: ChartPaletteSpec) -> Self {
        self.charts = Some(charts);
        self
    }

    /// Sets structural navigation chrome colour overrides.
    #[must_use]
    pub const fn with_structure(mut self, structure: StructureColors) -> Self {
        self.structure = Some(structure);
        self
    }

    /// Sets the modal backdrop scrim colour (`--v-scrim`).
    #[must_use]
    pub const fn with_scrim(mut self, scrim: Rgba) -> Self {
        self.scrim = Some(scrim);
        self
    }

    /// Sets explicit WCAG-checked role overrides.
    #[must_use]
    pub const fn with_overrides(mut self, overrides: RoleOverrides) -> Self {
        self.overrides = overrides;
        self
    }
}

impl ThemeSpec {
    /// Constructs a [`ThemeSpec`] pairing default light and dark variants.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        description: impl Into<String>,
        light: ThemeVariant,
        dark: ThemeVariant,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            description: description.into(),
            attribution: None,
            light,
            dark,
            extra_variants: Vec::new(),
        }
    }

    /// Attaches an upstream palette attribution or license notice.
    #[must_use]
    pub fn with_attribution(mut self, attribution: impl Into<String>) -> Self {
        self.attribution = Some(attribution.into());
        self
    }

    /// Registers an additional named variant belonging to this theme family.
    #[must_use]
    pub fn with_extra_variant(mut self, variant: ThemeVariant) -> Self {
        self.extra_variants.push(variant);
        self
    }

    /// Finds a variant inside this theme by its exact variant id.
    #[must_use]
    pub fn find_variant(&self, variant_id: &str) -> Option<&ThemeVariant> {
        if self.light.id == variant_id {
            Some(&self.light)
        } else if self.dark.id == variant_id {
            Some(&self.dark)
        } else {
            self.extra_variants
                .iter()
                .find(|variant| variant.id == variant_id)
        }
    }

    /// Selects the variant matching `variant_id` when present, else the default for `mode`.
    #[must_use]
    pub fn variant_for(&self, mode: ThemeMode, variant_id: Option<&str>) -> &ThemeVariant {
        if let Some(id) = variant_id
            && let Some(found) = self.find_variant(id)
        {
            return found;
        }
        match mode {
            ThemeMode::Light => &self.light,
            ThemeMode::Dark => &self.dark,
        }
    }

    /// Returns the representative four-colour swatch strip for `mode`.
    #[must_use]
    pub fn swatches(&self, mode: ThemeMode) -> [Rgb; 4] {
        self.variant_for(mode, None).accents.as_array()
    }
}

/// Dedicated semantic and categorical chart roles independent of decorative UI accents.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChartRole {
    /// Categorical series 1 (`--chart-1`).
    #[default]
    Series1,
    /// Categorical series 2 (`--chart-2`).
    Series2,
    /// Categorical series 3 (`--chart-3`).
    Series3,
    /// Categorical series 4 (`--chart-4`).
    Series4,
    /// Categorical series 5 (`--chart-5`).
    Series5,
    /// Positive / favourable semantic series (`--chart-positive`).
    Positive,
    /// Negative / unfavourable semantic series (`--chart-negative`).
    Negative,
    /// Neutral / baseline semantic series (`--chart-neutral`).
    Neutral,
}

/// Ordered default categorical chart series cycle (`Series1..=Series5`).
pub const CHART_ROLES: [ChartRole; 5] = [
    ChartRole::Series1,
    ChartRole::Series2,
    ChartRole::Series3,
    ChartRole::Series4,
    ChartRole::Series5,
];

impl ChartRole {
    /// Returns the CSS custom property name for this role (e.g. `"--chart-1"`).
    #[must_use]
    pub const fn token_name(self) -> &'static str {
        match self {
            Self::Series1 => "--chart-1",
            Self::Series2 => "--chart-2",
            Self::Series3 => "--chart-3",
            Self::Series4 => "--chart-4",
            Self::Series5 => "--chart-5",
            Self::Positive => "--chart-positive",
            Self::Negative => "--chart-negative",
            Self::Neutral => "--chart-neutral",
        }
    }

    /// Returns the CSS `var(...)` expression referencing this role's token.
    #[must_use]
    pub const fn css_var(self) -> &'static str {
        match self {
            Self::Series1 => "var(--chart-1)",
            Self::Series2 => "var(--chart-2)",
            Self::Series3 => "var(--chart-3)",
            Self::Series4 => "var(--chart-4)",
            Self::Series5 => "var(--chart-5)",
            Self::Positive => "var(--chart-positive)",
            Self::Negative => "var(--chart-negative)",
            Self::Neutral => "var(--chart-neutral)",
        }
    }

    /// Returns the short stable role identifier string.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Series1 => "series-1",
            Self::Series2 => "series-2",
            Self::Series3 => "series-3",
            Self::Series4 => "series-4",
            Self::Series5 => "series-5",
            Self::Positive => "positive",
            Self::Negative => "negative",
            Self::Neutral => "neutral",
        }
    }
}

/// Financial market direction and book-side semantic colour roles distinct from form errors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MarketRole {
    /// Positive price move or gain (`--v-market-up`).
    Up,
    /// Negative price move or loss (`--v-market-down`).
    Down,
    /// Unchanged or baseline price move (`--v-market-flat`).
    #[default]
    Flat,
    /// Best bid / buy-side quote tone (`--v-market-bid`).
    Bid,
    /// Best ask / sell-side quote tone (`--v-market-ask`).
    Ask,
}

impl MarketRole {
    /// Returns the foreground CSS custom property name for this market role.
    #[must_use]
    pub const fn token_name(self) -> &'static str {
        match self {
            Self::Up => "--v-market-up",
            Self::Down => "--v-market-down",
            Self::Flat => "--v-market-flat",
            Self::Bid => "--v-market-bid",
            Self::Ask => "--v-market-ask",
        }
    }

    /// Returns the soft surface CSS custom property name paired with this market role.
    #[must_use]
    pub const fn soft_token_name(self) -> &'static str {
        match self {
            Self::Up => "--v-market-up-soft",
            Self::Down => "--v-market-down-soft",
            Self::Flat => "--v-market-flat-soft",
            Self::Bid => "--v-market-bid-soft",
            Self::Ask => "--v-market-ask-soft",
        }
    }

    /// Returns the CSS `var(...)` expression for this role's foreground token.
    #[must_use]
    pub const fn css_var(self) -> &'static str {
        match self {
            Self::Up => "var(--v-market-up)",
            Self::Down => "var(--v-market-down)",
            Self::Flat => "var(--v-market-flat)",
            Self::Bid => "var(--v-market-bid)",
            Self::Ask => "var(--v-market-ask)",
        }
    }

    /// Returns the CSS `var(...)` expression for this role's soft background token.
    #[must_use]
    pub const fn soft_css_var(self) -> &'static str {
        match self {
            Self::Up => "var(--v-market-up-soft)",
            Self::Down => "var(--v-market-down-soft)",
            Self::Flat => "var(--v-market-flat-soft)",
            Self::Bid => "var(--v-market-bid-soft)",
            Self::Ask => "var(--v-market-ask-soft)",
        }
    }

    /// Returns the stable short identifier string for this market role.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Up => "up",
            Self::Down => "down",
            Self::Flat => "flat",
            Self::Bid => "bid",
            Self::Ask => "ask",
        }
    }
}

/// Order execution and data-feed status tones distinct from form validation/destructive errors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ExecutionTone {
    /// Completely filled order (`--v-exec-filled`).
    Filled,
    /// Partially filled order (`--v-exec-partial`).
    Partial,
    /// Open or working order (`--v-exec-working`).
    #[default]
    Working,
    /// Delayed or stale market/execution feed (`--v-exec-stale`).
    Stale,
    /// Venue-rejected execution (`--v-exec-rejected`).
    Rejected,
}

impl ExecutionTone {
    /// Returns the foreground CSS custom property name for this execution tone.
    #[must_use]
    pub const fn token_name(self) -> &'static str {
        match self {
            Self::Filled => "--v-exec-filled",
            Self::Partial => "--v-exec-partial",
            Self::Working => "--v-exec-working",
            Self::Stale => "--v-exec-stale",
            Self::Rejected => "--v-exec-rejected",
        }
    }

    /// Returns the background CSS custom property name paired with this execution tone.
    #[must_use]
    pub const fn bg_token_name(self) -> &'static str {
        match self {
            Self::Filled => "--v-exec-filled-bg",
            Self::Partial => "--v-exec-partial-bg",
            Self::Working => "--v-exec-working-bg",
            Self::Stale => "--v-exec-stale-bg",
            Self::Rejected => "--v-exec-rejected-bg",
        }
    }

    /// Returns the CSS `var(...)` expression for this tone's foreground token.
    #[must_use]
    pub const fn css_var(self) -> &'static str {
        match self {
            Self::Filled => "var(--v-exec-filled)",
            Self::Partial => "var(--v-exec-partial)",
            Self::Working => "var(--v-exec-working)",
            Self::Stale => "var(--v-exec-stale)",
            Self::Rejected => "var(--v-exec-rejected)",
        }
    }

    /// Returns the CSS `var(...)` expression for this tone's background token.
    #[must_use]
    pub const fn bg_css_var(self) -> &'static str {
        match self {
            Self::Filled => "var(--v-exec-filled-bg)",
            Self::Partial => "var(--v-exec-partial-bg)",
            Self::Working => "var(--v-exec-working-bg)",
            Self::Stale => "var(--v-exec-stale-bg)",
            Self::Rejected => "var(--v-exec-rejected-bg)",
        }
    }

    /// Returns the stable short identifier string for this execution tone.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Filled => "filled",
            Self::Partial => "partial",
            Self::Working => "working",
            Self::Stale => "stale",
            Self::Rejected => "rejected",
        }
    }
}
